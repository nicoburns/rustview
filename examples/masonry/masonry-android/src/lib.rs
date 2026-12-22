// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

use android_view::{
    jni::{
        Env,
        sys::{jint, jlong},
    },
    ndk::{event::Keycode, native_window::NativeWindow},
    *,
};
use imaging_vello::VelloRenderer;
use imaging_wgpu::{TextureRenderer, TextureViewTarget};
use masonry_core::{
    accesskit::{ActionHandler, ActionRequest, ActivationHandler, TreeUpdate},
    app::{RenderRoot, RenderRootOptions, RenderRootSignal, VisualLayerKind, WindowSizePolicy},
    core::{DefaultProperties, Handled, NewWidget, TextEvent, Widget, WindowEvent},
    dpi::PhysicalSize,
    imaging::{
        Painter,
        record::{Scene, replay_transformed},
    },
    kurbo::{self, Affine},
    peniko::Color,
    util::Instant,
};
use std::sync::{
    Arc,
    mpsc::{self, Receiver},
};
use tracing::{debug, info, info_span};
use vello::{
    util::{RenderContext, RenderSurface},
    wgpu::{
        self, CurrentSurfaceTexture, PresentMode,
        rwh::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle},
    },
};

mod app_driver;
pub use app_driver::*;

// From VelloCompose
struct AndroidWindowHandle {
    window: NativeWindow,
}

impl HasDisplayHandle for AndroidWindowHandle {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::android())
    }
}

impl HasWindowHandle for AndroidWindowHandle {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.window.window_handle()
    }
}

/// Get the surface's texture, reconfiguring the surface first if it is outdated.
fn acquire_surface_texture(
    render_cx: &RenderContext,
    surface: &RenderSurface<'_>,
) -> CurrentSurfaceTexture {
    // Without an error scope, wgpu panics on validation errors by default.
    let device = &render_cx.devices[surface.dev_id].device;
    let error_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut current = surface.surface.get_current_texture();
    if matches!(current, CurrentSurfaceTexture::Outdated) {
        render_cx.configure_surface(surface);
        current = surface.surface.get_current_texture();
    }
    if let Some(error) = pollster::block_on(error_scope.pop()) {
        tracing::error!("Error getting the surface texture: {error}");
    }
    current
}

fn scale_factor<'local>(env: &mut Env<'local>, android_ctx: &Context<'local>) -> f64 {
    let res = android_ctx.get_resources(env).unwrap();
    let metrics = res.get_display_metrics(env).unwrap();
    metrics.density(env).unwrap() as f64
}

fn show_soft_input<'local>(env: &mut Env<'local>, view: &RustView<'local>) {
    let imm = view.input_method_manager(env).unwrap();
    imm.show_soft_input(env, view, 0).unwrap();
}

fn hide_soft_input<'local>(env: &mut Env<'local>, view: &RustView<'local>) {
    let imm = view.input_method_manager(env).unwrap();
    let window_token = view.as_view().get_window_token(env).unwrap();
    imm.hide_soft_input_from_window(env, &window_token, 0)
        .unwrap();
}

pub struct MasonryState {
    render_cx: RenderContext,
    render_root: RenderRoot,
    signal_receiver: Receiver<RenderRootSignal>,
    tap_counter: TapCounter,
    renderer: Option<VelloRenderer>,
    render_surface: Option<RenderSurface<'static>>,
    // The window that `render_surface` draws to, kept so that a lost surface can be recreated.
    native_window: Option<NativeWindow>,
    // Is `Some` if the most recently displayed frame was an animation frame.
    last_anim: Option<Instant>,
    // The deadline that the delayed callback is currently scheduled for.
    timer_deadline: Option<Instant>,
    accesskit_adapter: accesskit_android::Adapter,
}

impl MasonryState {
    pub fn new(
        root_widget: NewWidget<dyn Widget>,
        default_properties: Arc<DefaultProperties>,
        scale_factor: f64,
    ) -> Self {
        let render_cx = RenderContext::new();
        let (signal_sender, signal_receiver) = mpsc::channel();

        Self {
            render_cx,
            render_root: RenderRoot::new(
                root_widget,
                move |signal| {
                    signal_sender.send(signal).unwrap();
                },
                RenderRootOptions {
                    default_properties,
                    use_system_fonts: true,
                    size_policy: WindowSizePolicy::User,
                    // The real size is set once the surface is created.
                    size: PhysicalSize::new(0, 0),
                    scale_factor,
                    test_font: None,
                },
            ),
            signal_receiver,
            renderer: None,
            tap_counter: TapCounter::default(),
            render_surface: None,
            native_window: None,
            last_anim: None,
            timer_deadline: None,
            accesskit_adapter: Default::default(),
        }
    }
}

#[derive(Default)]
struct MasonryAccessActivationHandler {
    requested_initial_tree: bool,
}

impl ActivationHandler for MasonryAccessActivationHandler {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.requested_initial_tree = true;
        None
    }
}

struct MasonryAccessActionHandler<'a> {
    render_root: &'a mut RenderRoot,
}

impl ActionHandler for MasonryAccessActionHandler<'_> {
    fn do_action(&mut self, request: ActionRequest) {
        self.render_root.handle_access_event(request);
    }
}

struct MasonryViewPeer<Driver: AppDriver> {
    state: MasonryState,
    app_driver: Driver,
}

impl<Driver: AppDriver> MasonryViewPeer<Driver> {
    fn handle_signals(&mut self, ctx: &mut CallbackCtx) {
        let mut needs_redraw = false;
        while let Ok(signal) = self.state.signal_receiver.try_recv() {
            match signal {
                RenderRootSignal::Action(action, widget_id) => {
                    let mut driver_ctx = DriverCtx {
                        render_root: &mut self.state.render_root,
                    };
                    debug!("Action {:?} on widget {:?}", action, widget_id);
                    self.app_driver
                        .on_action(&mut driver_ctx, widget_id, action);
                }
                RenderRootSignal::StartIme => {
                    ctx.push_static_deferred_callback(show_soft_input);
                }
                RenderRootSignal::EndIme => {
                    ctx.push_static_deferred_callback(hide_soft_input);
                }
                RenderRootSignal::ImeMoved(_position, _size) => {
                    // TODO
                }
                RenderRootSignal::RequestRedraw => {
                    needs_redraw = true;
                }
                RenderRootSignal::RequestAnimFrame => {
                    // Does this need to do something different from RequestRedraw?
                    needs_redraw = true;
                }
                RenderRootSignal::TakeFocus => {
                    // TODO
                }
                RenderRootSignal::SetCursor(_cursor) => {
                    // TODO?
                }
                RenderRootSignal::SetSize(_size) => {
                    // TODO: Does this ever apply, maybe for embedded views?
                }
                RenderRootSignal::SetTitle(_title) => {
                    // TODO: Does this ever apply?
                }
                RenderRootSignal::DragWindow => {
                    // TODO: Does this ever apply?
                }
                RenderRootSignal::DragResizeWindow(_direction) => {
                    // TODO: Does this ever apply?
                }
                RenderRootSignal::ToggleMaximized => {
                    // TODO: Does this ever apply?
                }
                RenderRootSignal::Minimize => {
                    // TODO: Does this ever apply?
                }
                RenderRootSignal::Exit => {
                    // TODO: Should we do something with this?
                }
                RenderRootSignal::ShowWindowMenu(_position) => {
                    // TODO: Does this ever apply?
                }
                RenderRootSignal::WidgetSelectedInInspector(widget_id) => {
                    let Some(widget) = self.state.render_root.get_widget(widget_id) else {
                        return;
                    };
                    let widget_name = widget.short_type_name();
                    let display_name = if let Some(debug_text) = widget.get_debug_text() {
                        format!("{widget_name}<{debug_text}>")
                    } else {
                        widget_name.into()
                    };
                    info!("Widget selected in inspector: {widget_id} - {display_name}");
                }
                RenderRootSignal::ClipboardStore(_text) => {
                    // TODO
                }
                RenderRootSignal::UnhandledTextEvent(_event) => {
                    // The view reports whether each key event was handled when it receives it.
                }
                RenderRootSignal::NewSubwindow(id, _type, root, pos) => {
                    self.state.render_root.add_subwindow(id, root, pos);
                }
                RenderRootSignal::RemoveSubwindow(id) => {
                    self.state.render_root.remove_subwindow(id);
                }
                RenderRootSignal::RepositionSubwindow(id, new_pos) => {
                    self.state.render_root.reposition_subwindow(id, new_pos);
                }
            }
        }

        // If we're processing a lot of actions, we may have a lot of pending redraws.
        // We batch them up to avoid redundant requests.
        if needs_redraw && self.state.render_surface.is_some() {
            ctx.view.post_frame_callback(ctx.env).unwrap();
        }

        self.schedule_timers(ctx);
    }

    fn schedule_timers(&mut self, ctx: &mut CallbackCtx) {
        let deadline = self.state.render_root.next_timer_deadline();
        if deadline == self.state.timer_deadline {
            return;
        }
        self.state.timer_deadline = deadline;
        ctx.view.remove_delayed_callbacks(ctx.env).unwrap();
        if let Some(deadline) = deadline {
            // Round up, so that the timer has expired by the time the callback runs.
            let delay = deadline
                .saturating_duration_since(Instant::now())
                .as_millis()
                + 1;
            ctx.view.post_delayed(ctx.env, delay as _).unwrap();
        }
    }

    /// Create the surface for the current native window, replacing any existing one.
    fn create_surface(&mut self, width: u32, height: u32) {
        let Some(window) = self.state.native_window.clone() else {
            return;
        };
        // Drop the old surface, if any, that owned the native window
        // before creating a new one. Otherwise, we crash with
        // ERROR_NATIVE_WINDOW_IN_USE_KHR.
        self.state.render_surface = None;
        let surface = self
            .state
            .render_cx
            .instance
            .create_surface(wgpu::SurfaceTarget::from(AndroidWindowHandle { window }))
            .expect("Error creating surface");
        let dev_id = pollster::block_on(self.state.render_cx.device(Some(&surface)))
            .expect("No compatible device");
        let device_handle = &self.state.render_cx.devices[dev_id];
        let capabilities = surface.get_capabilities(device_handle.adapter());
        let present_mode = if capabilities.present_modes.contains(&PresentMode::Mailbox) {
            PresentMode::Mailbox
        } else {
            PresentMode::AutoVsync
        };

        let surface_future =
            self.state
                .render_cx
                .create_render_surface(surface, width, height, present_mode);
        let surface = pollster::block_on(surface_future).expect("Error creating surface");

        // Create a vello Renderer for the surface (using its device id)
        self.state.renderer.get_or_insert_with(|| {
            let device_handle = &self.state.render_cx.devices[surface.dev_id];
            VelloRenderer::new(device_handle.device.clone(), device_handle.queue.clone())
                .expect("Couldn't create renderer")
        });
        self.state.render_surface = Some(surface);
    }

    fn redraw(&mut self, ctx: &mut CallbackCtx) {
        let _span = info_span!("redraw");

        let (visual_layers, tree_update) = self.state.render_root.redraw();

        if let Some(tree_update) = tree_update
            && let Some(events) = self
                .state
                .accesskit_adapter
                .update_if_active(|| tree_update)
        {
            ctx.push_dynamic_deferred_callback(move |env, view| {
                events.raise(env, view).unwrap();
            });
        }

        // Get the RenderSurface (surface + config).
        let surface = self.state.render_surface.as_ref().unwrap();

        // Get the window size.
        let width = surface.config.width;
        let height = surface.config.height;

        let mut scene = Scene::new();
        Painter::new(&mut scene).fill_rect(
            kurbo::Rect::new(0.0, 0.0, width.into(), height.into()),
            Color::BLACK,
        );
        // Masonry paints in logical pixels.
        let scale = Affine::scale(self.state.render_root.scale_factor());
        for layer in visual_layers
            .root_layer()
            .into_iter()
            .chain(visual_layers.overlay_layers())
        {
            // Masonry only produces external layers for widgets which ask for them.
            if let VisualLayerKind::Scene(layer_scene) = &layer.kind {
                replay_transformed(layer_scene, &mut scene, scale * layer.transform);
            }
        }

        // Get a handle to the device.
        let device_handle = &self.state.render_cx.devices[surface.dev_id];

        // Render to the surface's texture.
        self.state
            .renderer
            .as_mut()
            .unwrap()
            .render_source_into_texture(
                &mut scene,
                TextureViewTarget::new(&surface.target_view, width, height),
            )
            .expect("failed to render to surface");

        // Get the surface's texture.
        let surface_texture = match acquire_surface_texture(&self.state.render_cx, surface) {
            CurrentSurfaceTexture::Success(texture)
            | CurrentSurfaceTexture::Suboptimal(texture) => texture,
            CurrentSurfaceTexture::Timeout
            | CurrentSurfaceTexture::Occluded
            | CurrentSurfaceTexture::Outdated => {
                // The surface isn't ready to be drawn to, so try again next frame.
                ctx.view.post_frame_callback(ctx.env).unwrap();
                return;
            }
            CurrentSurfaceTexture::Lost => {
                tracing::warn!("Surface lost, recreating it");
                self.create_surface(width, height);
                ctx.view.post_frame_callback(ctx.env).unwrap();
                return;
            }
            CurrentSurfaceTexture::Validation => {
                // Retrying every frame is unlikely to help, so wait for the next redraw.
                return;
            }
        };

        // Perform the copy.
        let mut encoder =
            device_handle
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Surface Blit"),
                });
        surface.blitter.copy(
            &device_handle.device,
            &mut encoder,
            &surface.target_view,
            &surface_texture
                .texture
                .create_view(&wgpu::TextureViewDescriptor::default()),
        );
        device_handle.queue.submit([encoder.finish()]);
        // Queue the texture to be presented on the surface.
        device_handle.queue.present(surface_texture);

        let _ = device_handle.device.poll(wgpu::PollType::Poll);
    }

    fn on_key_event<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        event: &KeyEvent<'local>,
    ) -> bool {
        let handled = self
            .state
            .render_root
            .handle_text_event(TextEvent::Keyboard(event.to_keyboard_event(ctx.env)));
        self.handle_signals(ctx);
        matches!(handled, Handled::Yes)
    }

    fn with_access_activation_handler<'local, T>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        f: impl FnOnce(
            &mut CallbackCtx<'_, 'local>,
            &mut accesskit_android::Adapter,
            &mut MasonryAccessActivationHandler,
        ) -> T,
    ) -> T {
        let mut handler = MasonryAccessActivationHandler::default();
        let result = f(ctx, &mut self.state.accesskit_adapter, &mut handler);
        if handler.requested_initial_tree {
            self.state
                .render_root
                .handle_window_event(WindowEvent::EnableAccessTree);
            self.handle_signals(ctx);
        }
        result
    }
}

impl<Driver: AppDriver> ViewPeer for MasonryViewPeer<Driver> {
    fn on_key_down<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        _: Keycode,
        event: &KeyEvent<'local>,
    ) -> bool {
        self.on_key_event(ctx, event)
    }

    fn on_key_up<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        _: Keycode,
        event: &KeyEvent<'local>,
    ) -> bool {
        self.on_key_event(ctx, event)
    }

    fn on_touch_event<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        event: &MotionEvent<'local>,
    ) -> bool {
        let Some(ev) = event.to_pointer_event(
            ctx.env,
            &self.state.tap_counter.vc,
            self.state.render_root.scale_factor(),
        ) else {
            return false;
        };
        let ev = self.state.tap_counter.attach_count(ev);
        self.state.render_root.handle_pointer_event(ev);
        self.handle_signals(ctx);
        true
    }

    fn on_generic_motion_event<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        event: &MotionEvent<'local>,
    ) -> bool {
        self.on_touch_event(ctx, event)
    }

    fn on_hover_event<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        event: &MotionEvent<'local>,
    ) -> bool {
        let action = event.get_action(ctx.env).unwrap();
        let x = event.get_x(ctx.env).unwrap();
        let y = event.get_y(ctx.env).unwrap();
        if let Some(events) = self.with_access_activation_handler(ctx, |_ctx, adapter, handler| {
            adapter.on_hover_event(handler, action, x, y)
        }) {
            ctx.push_dynamic_deferred_callback(move |env, view| {
                events.raise(env, view).unwrap();
            });
            true
        } else {
            self.on_touch_event(ctx, event)
        }
    }

    fn on_focus_changed<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        gain_focus: bool,
        _direction: jint,
        _previously_focused_rect: Option<&Rect<'local>>,
    ) {
        self.state
            .render_root
            .handle_text_event(TextEvent::WindowFocusChange(gain_focus));
        self.handle_signals(ctx);
    }

    fn surface_changed<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        holder: &SurfaceHolder<'local>,
        _format: jint,
        width: jint,
        height: jint,
    ) {
        self.state.tap_counter = TapCounter::new(ctx.view.as_view().view_configuration(ctx.env));
        let android_ctx = ctx.view.as_view().get_context(ctx.env).unwrap();
        let scale_factor = scale_factor(ctx.env, &android_ctx);
        self.state
            .render_root
            .handle_window_event(WindowEvent::Rescale(scale_factor));
        let size = PhysicalSize {
            width: width as u32,
            height: height as u32,
        };
        self.state
            .render_root
            .handle_window_event(WindowEvent::Resize(size));
        self.handle_signals(ctx);

        let window = holder
            .get_surface(ctx.env)
            .unwrap()
            .to_native_window(ctx.env);
        self.state.native_window = Some(window);
        self.create_surface(width as u32, height as u32);

        self.redraw(ctx);
    }

    fn surface_destroyed<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        _holder: &SurfaceHolder<'local>,
    ) {
        self.state.render_surface = None;
        self.state.native_window = None;
        ctx.view.remove_frame_callback(ctx.env).unwrap();
    }

    fn do_frame(&mut self, ctx: &mut CallbackCtx, _frame_time_nanos: jlong) {
        let _span = info_span!("do_frame");

        let now = Instant::now();
        // TODO: this calculation uses wall-clock time of the paint call, which
        // potentially has jitter.
        //
        // See https://github.com/linebender/druid/issues/85 for discussion.
        let last = self.state.last_anim.take();
        let elapsed = last.map(|t| now.duration_since(t)).unwrap_or_default();
        self.state
            .render_root
            .handle_window_event(WindowEvent::AnimFrame(elapsed));

        // Make sure we handle any signals emitted in response to the
        // `AnimFrame` event before we redraw.
        self.handle_signals(ctx);

        // If this animation will continue, store the time.
        // If a new animation starts, then it will have zero reported elapsed time.
        let animation_continues = self.state.render_root.needs_anim();
        self.state.last_anim = animation_continues.then_some(now);

        self.redraw(ctx);
    }

    fn delayed_callback(&mut self, ctx: &mut CallbackCtx) {
        self.state.timer_deadline = None;
        self.state.render_root.handle_timers();
        self.handle_signals(ctx);
    }

    fn as_accessibility_node_provider(&mut self) -> Option<&mut dyn AccessibilityNodeProvider> {
        Some(self)
    }

    fn as_input_connection(&mut self) -> Option<&mut dyn InputConnection> {
        // TODO
        None
    }
}

impl<Driver: AppDriver> AccessibilityNodeProvider for MasonryViewPeer<Driver> {
    fn create_accessibility_node_info<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        virtual_view_id: jint,
    ) -> AccessibilityNodeInfo<'local> {
        self.with_access_activation_handler(ctx, |ctx, adapter, handler| {
            let info = adapter
                .create_accessibility_node_info(handler, ctx.env, &ctx.view, virtual_view_id)
                .unwrap();
            ctx.env.cast_local::<AccessibilityNodeInfo>(info).unwrap()
        })
    }

    fn find_focus<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        focus_type: jint,
    ) -> AccessibilityNodeInfo<'local> {
        self.with_access_activation_handler(ctx, |ctx, adapter, handler| {
            let info = adapter
                .find_focus(handler, ctx.env, &ctx.view, focus_type)
                .unwrap();
            ctx.env.cast_local::<AccessibilityNodeInfo>(info).unwrap()
        })
    }

    fn perform_action<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        virtual_view_id: jint,
        action: jint,
        arguments: &Bundle<'local>,
    ) -> bool {
        let Some(action) =
            accesskit_android::PlatformAction::from_java(ctx.env, action, arguments).unwrap()
        else {
            return false;
        };
        let mut action_handler = MasonryAccessActionHandler {
            render_root: &mut self.state.render_root,
        };
        if let Some(events) = self.state.accesskit_adapter.perform_action(
            &mut action_handler,
            virtual_view_id,
            &action,
        ) {
            ctx.push_dynamic_deferred_callback(move |env, view| {
                events.raise(env, view).unwrap();
            });
            self.handle_signals(ctx);
            true
        } else {
            false
        }
    }
}

// TODO: InputConnection

pub fn new_view_peer<'local>(
    env: &mut Env<'local>,
    android_ctx: &Context<'local>,
    root_widget: NewWidget<dyn Widget>,
    mut app_driver: impl AppDriver + 'static,
    default_properties: Arc<DefaultProperties>,
) -> jlong {
    let scale_factor = scale_factor(env, android_ctx);
    let mut state = MasonryState::new(root_widget, default_properties, scale_factor);
    app_driver.on_start(&mut state);
    register_view_peer(MasonryViewPeer { state, app_driver })
}
