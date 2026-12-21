//! The `ApplicationHandler` extension and the wrapper that implements it over stock winit.

use std::collections::HashMap;

use text_input_client::{TextInputClient, TextInputUpdate};
use winit_core::application::ApplicationHandler;
use winit_core::application::macos::ApplicationHandlerExtMacOS;
use winit_core::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit_core::event_loop::ActiveEventLoop;
use winit_core::window::{
    ImeCapabilities, ImeEnableRequest, ImeRequest, ImeRequestData, Window, WindowId,
};

use crate::translate::{apply_ime_event, ime_request_data};
use crate::window_ext::{self, Pending};

/// An [`ApplicationHandler`] that can take text input.
///
/// Run it with [`TextInputApp`].
pub trait TextInputHandler: ApplicationHandler {
    /// The document that has keyboard focus in `window`, if any.
    ///
    /// The system reads and edits it between handler callbacks, always on the event loop's
    /// thread. Geometry it reports must be in the window's surface coordinates, in physical
    /// pixels.
    fn text_input(&mut self, window: WindowId) -> Option<&mut dyn TextInputClient> {
        let _ = window;
        None
    }

    /// The system edited the document returned by [`text_input`](Self::text_input).
    ///
    /// This is where to request a redraw. The change must not be reported back through
    /// [`WindowTextInputExt::text_input_changed`](crate::WindowTextInputExt::text_input_changed).
    fn text_input_edited(
        &mut self,
        event_loop: &dyn ActiveEventLoop,
        window: WindowId,
        update: TextInputUpdate,
    ) {
        let _ = (event_loop, window, update);
    }

    /// The window with the given id.
    ///
    /// Only this stock-winit layer needs it, to call `Window::request_ime_update`: the
    /// application owns its windows and winit offers no way to look one up. Without it the
    /// input method is never enabled.
    fn window(&self, window: WindowId) -> Option<&dyn Window> {
        let _ = window;
        None
    }
}

/// An [`ApplicationHandler`] without text input, as a [`TextInputHandler`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Plain<A>(pub A);

impl<A: ApplicationHandler> TextInputHandler for Plain<A> {}

#[derive(Debug, Default)]
struct WindowState {
    /// The application asked for text input.
    active: bool,
    /// What the input method was last told, if it is enabled.
    sent: Option<ImeRequestData>,
    /// The backend refused to enable the input method.
    unsupported: bool,
}

/// Runs a [`TextInputHandler`] on stock winit.
///
/// `Ime` events for a window with a [`text_input`](TextInputHandler::text_input) are applied to
/// it and not passed on; everything else is passed through unchanged.
#[derive(Debug)]
pub struct TextInputApp<H> {
    handler: H,
    windows: HashMap<WindowId, WindowState>,
}

impl<H: TextInputHandler> TextInputApp<H> {
    pub fn new(handler: H) -> Self {
        Self {
            handler,
            windows: HashMap::new(),
        }
    }

    pub fn handler(&self) -> &H {
        &self.handler
    }

    pub fn handler_mut(&mut self) -> &mut H {
        &mut self.handler
    }

    pub fn into_handler(self) -> H {
        self.handler
    }

    /// Carry out what the application asked for through `WindowTextInputExt`.
    fn flush(&mut self) {
        for (id, pending) in window_ext::take_pending() {
            self.sync(id, pending);
        }
    }

    fn sync(&mut self, id: WindowId, pending: Pending) {
        let state = self.windows.entry(id).or_default();
        if let Some(active) = pending.active {
            state.active = active;
        }
        if state.unsupported || (!state.active && state.sent.is_none()) {
            return;
        }
        let data = match self.handler.text_input(id) {
            Some(client) if state.active => Some(ime_request_data(client)),
            _ => None,
        };
        let Some(window) = self.handler.window(id) else {
            return;
        };
        let (disable, request) = plan_requests(state.sent.as_ref(), pending.reset, data.as_ref());
        if disable {
            let _ = window.request_ime_update(ImeRequest::Disable);
            state.sent = None;
        }
        if let Some(request) = request {
            match window.request_ime_update(request) {
                Ok(()) => state.sent = data,
                Err(_) if state.sent.is_none() => state.unsupported = true,
                Err(_) => {}
            }
        }
    }
}

/// The requests that bring an input method that was last told `sent` (`None`: it is disabled)
/// to `data` (`None`: it should be disabled): whether to disable it, and what to send after.
pub(crate) fn plan_requests(
    sent: Option<&ImeRequestData>,
    reset: bool,
    data: Option<&ImeRequestData>,
) -> (bool, Option<ImeRequest>) {
    // Disabling is also the only way winit has to make an input method drop its state.
    let disable = sent.is_some() && (reset || data.is_none());
    let request = match (sent.filter(|_| !disable), data) {
        (_, None) => None,
        (Some(sent), Some(data)) if sent == data => None,
        (Some(_), Some(data)) => Some(ImeRequest::Update(data.clone())),
        (None, Some(data)) => {
            let capabilities = ImeCapabilities::new()
                .with_hint_and_purpose()
                .with_cursor_area()
                .with_surrounding_text();
            let request = ImeEnableRequest::new(capabilities, data.clone())
                .expect("the request data matches the capabilities");
            Some(ImeRequest::Enable(request))
        }
    };
    (disable, request)
}

impl<H: TextInputHandler> ApplicationHandler for TextInputApp<H> {
    fn new_events(&mut self, event_loop: &dyn ActiveEventLoop, cause: StartCause) {
        self.handler.new_events(event_loop, cause);
        self.flush();
    }

    fn resumed(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.handler.resumed(event_loop);
        self.flush();
    }

    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.handler.can_create_surfaces(event_loop);
        self.flush();
    }

    fn proxy_wake_up(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.handler.proxy_wake_up(event_loop);
        self.flush();
    }

    fn window_event(
        &mut self,
        event_loop: &dyn ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::Ime(ime) => match self.handler.text_input(window_id) {
                Some(client) => {
                    if let Some(update) = apply_ime_event(client, &ime) {
                        self.handler
                            .text_input_edited(event_loop, window_id, update);
                        // The caret moved: the candidate window has to follow it.
                        self.sync(window_id, Pending::default());
                    }
                }
                None => {
                    self.handler
                        .window_event(event_loop, window_id, WindowEvent::Ime(ime));
                }
            },
            WindowEvent::Destroyed => {
                self.handler.window_event(event_loop, window_id, event);
                self.windows.remove(&window_id);
                window_ext::forget(window_id);
            }
            event => self.handler.window_event(event_loop, window_id, event),
        }
        self.flush();
    }

    fn device_event(
        &mut self,
        event_loop: &dyn ActiveEventLoop,
        device_id: Option<DeviceId>,
        event: DeviceEvent,
    ) {
        self.handler.device_event(event_loop, device_id, event);
        self.flush();
    }

    fn about_to_wait(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.handler.about_to_wait(event_loop);
        self.flush();
    }

    fn suspended(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.handler.suspended(event_loop);
        self.flush();
    }

    fn destroy_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.handler.destroy_surfaces(event_loop);
        self.flush();
    }

    fn memory_warning(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.handler.memory_warning(event_loop);
        self.flush();
    }

    fn macos_handler(&mut self) -> Option<&mut dyn ApplicationHandlerExtMacOS> {
        self.handler.macos_handler()
    }
}

macro_rules! forward_application_handler {
    () => {
        fn new_events(&mut self, event_loop: &dyn ActiveEventLoop, cause: StartCause) {
            self.0.new_events(event_loop, cause);
        }
        fn resumed(&mut self, event_loop: &dyn ActiveEventLoop) {
            self.0.resumed(event_loop);
        }
        fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
            self.0.can_create_surfaces(event_loop);
        }
        fn proxy_wake_up(&mut self, event_loop: &dyn ActiveEventLoop) {
            self.0.proxy_wake_up(event_loop);
        }
        fn window_event(
            &mut self,
            event_loop: &dyn ActiveEventLoop,
            window_id: WindowId,
            event: WindowEvent,
        ) {
            self.0.window_event(event_loop, window_id, event);
        }
        fn device_event(
            &mut self,
            event_loop: &dyn ActiveEventLoop,
            device_id: Option<DeviceId>,
            event: DeviceEvent,
        ) {
            self.0.device_event(event_loop, device_id, event);
        }
        fn about_to_wait(&mut self, event_loop: &dyn ActiveEventLoop) {
            self.0.about_to_wait(event_loop);
        }
        fn suspended(&mut self, event_loop: &dyn ActiveEventLoop) {
            self.0.suspended(event_loop);
        }
        fn destroy_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
            self.0.destroy_surfaces(event_loop);
        }
        fn memory_warning(&mut self, event_loop: &dyn ActiveEventLoop) {
            self.0.memory_warning(event_loop);
        }
        fn macos_handler(&mut self) -> Option<&mut dyn ApplicationHandlerExtMacOS> {
            self.0.macos_handler()
        }
    };
}

impl<A: ApplicationHandler> ApplicationHandler for Plain<A> {
    forward_application_handler!();
}
