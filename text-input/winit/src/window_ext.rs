//! Application to system requests.

use std::cell::RefCell;
use std::collections::HashMap;

use text_input_client::TextInputUpdate;
use winit_core::window::{Window, WindowId};

/// What the application asked for since [`TextInputApp`](crate::TextInputApp) last looked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Pending {
    /// Show (`true`) or hide (`false`) the input method.
    pub(crate) active: Option<bool>,
    /// The document, its layout or its traits changed.
    pub(crate) changed: bool,
    /// The input method's own state is stale and has to be discarded.
    pub(crate) reset: bool,
}

thread_local! {
    // Requests are made through `&dyn Window`, which cannot reach the `TextInputApp` wrapped
    // around the application; they wait here until the current handler callback returns.
    // winit windows are only usable for this on the event loop's thread.
    static PENDING: RefCell<HashMap<WindowId, Pending>> = RefCell::default();
}

pub(crate) fn take_pending() -> Vec<(WindowId, Pending)> {
    PENDING.with_borrow_mut(|pending| pending.drain().collect())
}

pub(crate) fn forget(window: WindowId) {
    PENDING.with_borrow_mut(|pending| pending.remove(&window));
}

fn with_pending(window: WindowId, f: impl FnOnce(&mut Pending)) {
    PENDING.with_borrow_mut(|pending| f(pending.entry(window).or_default()));
}

/// Text input requests from the application to the system.
///
/// These take effect when the current
/// [`ApplicationHandler`](winit_core::application::ApplicationHandler) callback returns, at
/// which point the document is read through
/// [`TextInputHandler::text_input`](crate::TextInputHandler::text_input). They must be called on
/// the event loop's thread, from an application run through
/// [`TextInputApp`](crate::TextInputApp).
pub trait WindowTextInputExt {
    /// Start text input to the client that `text_input` returns for this window: enable the
    /// input method and, where there is one, show the on-screen keyboard.
    ///
    /// Call this when a text field gains focus, and again when focus moves from one text field
    /// to another.
    fn start_text_input(&self);

    /// Stop text input: disable the input method and hide the on-screen keyboard.
    fn stop_text_input(&self);

    /// Tell the system that the application changed the document, its selection, its layout or
    /// its traits by itself.
    ///
    /// Changes made by the system through the `TextInputClient` must not be reported.
    fn text_input_changed(&self, update: TextInputUpdate);
}

impl WindowTextInputExt for dyn Window + '_ {
    fn start_text_input(&self) {
        with_pending(self.id(), |pending| {
            // Moving between fields: whatever the input method was composing is not ours.
            pending.reset |= pending.active != Some(false);
            pending.active = Some(true);
        });
    }

    fn stop_text_input(&self) {
        with_pending(self.id(), |pending| pending.active = Some(false));
    }

    fn text_input_changed(&self, update: TextInputUpdate) {
        with_pending(self.id(), |pending| {
            pending.changed = true;
            pending.reset |= matches!(update, TextInputUpdate::Reset);
        });
    }
}
