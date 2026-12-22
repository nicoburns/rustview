use jni::{
    Env, EnvUnowned, NativeMethod,
    descriptors::Desc,
    errors::Result,
    jni_sig, jni_str, native_method,
    objects::{JClass, JIntArray},
    sys::{jboolean, jint, jlong},
};
use ndk::event::Keycode;
use num_enum::FromPrimitive;
use send_wrapper::SendWrapper;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    ffi::c_void,
    rc::Rc,
    sync::{
        Mutex, Once,
        atomic::{AtomicI64, Ordering},
    },
};

pub use crate::bindings::android::view::View;
use crate::{
    Bundle, Rect, accessibility::*, callback_ctx::*, context::*, events::*, handle::*, ime::*,
    insets::*, surface::*, view_configuration::*,
};

impl<'local> View<'local> {
    pub fn post_frame_callback(&self, env: &mut Env<'local>) {
        env.call_method(self, jni_str!("postFrameCallback"), jni_sig!("()V"), &[])
            .unwrap()
            .v()
            .unwrap()
    }

    pub fn remove_frame_callback(&self, env: &mut Env<'local>) {
        env.call_method(self, jni_str!("removeFrameCallback"), jni_sig!("()V"), &[])
            .unwrap()
            .v()
            .unwrap()
    }

    pub fn post_delayed(&self, env: &mut Env<'local>, delay_millis: jlong) -> bool {
        env.call_method(
            self,
            jni_str!("postDelayed"),
            jni_sig!("(J)Z"),
            &[delay_millis.into()],
        )
        .unwrap()
        .z()
        .unwrap()
    }

    pub fn remove_delayed_callbacks(&self, env: &mut Env<'local>) -> bool {
        env.call_method(
            self,
            jni_str!("removeDelayedCallbacks"),
            jni_sig!("()Z"),
            &[],
        )
        .unwrap()
        .z()
        .unwrap()
    }

    /// Schedules a call to [`ViewPeer::wake_up`] on the UI thread.
    ///
    /// The underlying Java method is thread-safe; use [`ViewHandle::wake_up`]
    /// to call it from a thread other than the UI thread.
    pub fn post_wake_up(&self, env: &mut Env<'local>) {
        env.call_method(self, jni_str!("postWakeUp"), jni_sig!("()V"), &[])
            .unwrap()
            .v()
            .unwrap()
    }

    pub fn remove_wake_up_callbacks(&self, env: &mut Env<'local>) {
        env.call_method(
            self,
            jni_str!("removeWakeUpCallbacks"),
            jni_sig!("()V"),
            &[],
        )
        .unwrap()
        .v()
        .unwrap()
    }

    /// Creates an owned handle to this view which can be stored, and used
    /// to wake the view up outside of [`ViewPeer`] callbacks and from other
    /// threads.
    pub fn handle(&self, env: &mut Env<'local>) -> ViewHandle {
        ViewHandle::new(env, self)
    }

    /// The insets that the given types cause together in the window this view is attached to:
    /// for each edge, the largest of theirs (`WindowInsetsCompat.getInsets`). `None` while the
    /// view is detached.
    ///
    /// Before API level 30, where the platform's insets have no types, `WindowInsetsCompat`
    /// works them out from what the platform does report.
    pub fn window_insets(&self, env: &mut Env<'local>, types: InsetsType) -> Option<Insets> {
        let edges = JIntArray::new(env, 4).unwrap();
        let attached = env
            .call_static_method(
                jni_str!("org/linebender/android/rustview/RustView"),
                jni_str!("windowInsets"),
                jni_sig!("(Landroid/view/View;I[I)Z"),
                &[self.into(), types.bits().into(), (&edges).into()],
            )
            .unwrap()
            .z()
            .unwrap();
        if !attached {
            return None;
        }
        let mut result = [0; 4];
        edges.get_region(env, 0, &mut result).unwrap();
        let [left, top, right, bottom] = result;
        Some(Insets {
            left,
            top,
            right,
            bottom,
        })
    }

    /// Whether all of the given types are visible in the window this view is attached to
    /// (`WindowInsetsCompat.isVisible`). `false` while the view is detached.
    pub fn window_insets_visible(&self, env: &mut Env<'local>, types: InsetsType) -> bool {
        env.call_static_method(
            jni_str!("org/linebender/android/rustview/RustView"),
            jni_str!("windowInsetsVisible"),
            jni_sig!("(Landroid/view/View;I)Z"),
            &[self.into(), types.bits().into()],
        )
        .unwrap()
        .z()
        .unwrap()
    }

    /// The position of this view's top left corner in its window, in pixels. Like
    /// [`View::root_view_size`], this is only up to date from [`ViewPeer::on_layout`] onwards.
    pub fn location_in_window(&self, env: &mut Env<'local>) -> (jint, jint) {
        let location = JIntArray::new(env, 2).unwrap();
        self.get_location_in_window(env, &location).unwrap();
        let mut result = [0; 2];
        location.get_region(env, 0, &mut result).unwrap();
        (result[0], result[1])
    }

    /// The size in pixels of the root view of the window this view is attached to, which is
    /// what window insets are relative to.
    ///
    /// This is `(0, 0)` before the first layout, and the old size between a resize and the
    /// layout that follows it. It is up to date in [`ViewPeer::on_layout`].
    pub fn root_view_size(&self, env: &mut Env<'local>) -> (jint, jint) {
        let root = self.get_root_view(env).unwrap();
        (root.get_width(env).unwrap(), root.get_height(env).unwrap())
    }

    pub fn input_method_manager(&self, env: &mut Env<'local>) -> InputMethodManager<'local> {
        let imm = env
            .get_field(
                self,
                jni_str!("mInputMethodManager"),
                jni_sig!("Landroid/view/inputmethod/InputMethodManager;"),
            )
            .unwrap()
            .l()
            .unwrap();
        env.cast_local::<InputMethodManager>(imm).unwrap()
    }

    pub fn view_configuration(&self, env: &mut Env<'local>) -> ViewConfiguration {
        ViewConfiguration::new(self, env)
    }
}

#[allow(unused_variables)]
pub trait ViewPeer {
    fn on_measure(
        &mut self,
        ctx: &mut CallbackCtx,
        width_spec: jint,
        height_spec: jint,
    ) -> Option<(jint, jint)> {
        None
    }

    fn on_layout(
        &mut self,
        ctx: &mut CallbackCtx,
        changed: bool,
        left: jint,
        top: jint,
        right: jint,
        bottom: jint,
    ) {
    }

    fn on_size_changed(&mut self, ctx: &mut CallbackCtx, w: jint, h: jint, oldw: jint, oldh: jint) {
    }

    fn on_key_down<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        key_code: Keycode,
        event: &KeyEvent<'local>,
    ) -> bool {
        false
    }

    fn on_key_up<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        key_code: Keycode,
        event: &KeyEvent<'local>,
    ) -> bool {
        false
    }

    fn on_trackball_event<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        event: &MotionEvent<'local>,
    ) -> bool {
        false
    }

    fn on_touch_event<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        event: &MotionEvent<'local>,
    ) -> bool {
        false
    }

    fn on_generic_motion_event<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        event: &MotionEvent<'local>,
    ) -> bool {
        false
    }

    fn on_hover_event<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        event: &MotionEvent<'local>,
    ) -> bool {
        false
    }

    fn on_focus_changed<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        gain_focus: bool,
        direction: jint,
        previously_focused_rect: Option<&Rect<'local>>,
    ) {
    }

    fn on_window_focus_changed(&mut self, ctx: &mut CallbackCtx, has_window_focus: bool) {}

    /// The window's insets changed (`View.onApplyWindowInsets`), for example because the soft
    /// keyboard was shown or hidden. [`View::window_insets`] has the new values. The view does
    /// not consume them.
    ///
    /// This can be called before the layout that goes with the new insets, such as at launch or
    /// on rotation, when [`View::root_view_size`] and [`View::location_in_window`] are not up to
    /// date yet. To work out which part of the view the insets cover, do so both here and in
    /// [`ViewPeer::on_layout`].
    fn on_apply_window_insets(&mut self, ctx: &mut CallbackCtx) {}

    fn on_attached_to_window(&mut self, ctx: &mut CallbackCtx) {}

    fn on_detached_from_window(&mut self, ctx: &mut CallbackCtx) {}

    fn on_window_visibility_changed(&mut self, ctx: &mut CallbackCtx, visibility: jint) {}

    fn surface_created<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        holder: &SurfaceHolder<'local>,
    ) {
    }

    fn surface_changed<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        holder: &SurfaceHolder<'local>,
        format: jint,
        width: jint,
        height: jint,
    ) {
    }

    fn surface_destroyed<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        holder: &SurfaceHolder<'local>,
    ) {
    }

    fn do_frame(&mut self, ctx: &mut CallbackCtx, frame_time_nanos: jlong) {}

    fn delayed_callback(&mut self, ctx: &mut CallbackCtx) {}

    /// Called on the UI thread some time after [`View::post_wake_up`] or
    /// [`ViewHandle::wake_up`] was called.
    fn wake_up(&mut self, ctx: &mut CallbackCtx) {}

    fn on_configuration_changed<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        new_config: &Configuration<'local>,
    ) {
    }

    fn as_accessibility_node_provider(&mut self) -> Option<&mut dyn AccessibilityNodeProvider> {
        None
    }

    fn as_input_connection(&mut self) -> Option<&mut dyn InputConnection> {
        None
    }
}

static NEXT_PEER_ID: AtomicI64 = AtomicI64::new(0);
static PEER_MAP: Mutex<BTreeMap<jlong, SendWrapper<Rc<RefCell<Box<dyn ViewPeer>>>>>> =
    Mutex::new(BTreeMap::new());

pub(crate) fn with_peer<'local, F, T: Default>(
    env: &mut Env<'local>,
    view: View<'local>,
    id: jlong,
    f: F,
) -> Result<T>
where
    F: FnOnce(&mut CallbackCtx<'_, 'local>, &mut dyn ViewPeer) -> T,
{
    let map = PEER_MAP.lock().unwrap();
    let Some(peer) = map.get(&id) else {
        return Ok(T::default());
    };
    let peer = Rc::clone(&**peer);
    drop(map);
    let mut peer = peer.borrow_mut();
    let mut ctx = CallbackCtx::new(env, view);
    let result = f(&mut ctx, &mut **peer);
    drop(peer);
    ctx.finish();
    Ok(result)
}

fn on_measure_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    width_spec: jint,
    height_spec: jint,
) -> Result<JIntArray<'local>> {
    with_peer(env, view, peer, |ctx, peer| {
        if let Some((width, height)) = peer.on_measure(ctx, width_spec, height_spec) {
            let result = JIntArray::new(ctx.env, 2).unwrap();
            result.set_region(ctx.env, 0, &[width, height]).unwrap();
            result
        } else {
            JIntArray::null()
        }
    })
}

fn on_layout_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    changed: jboolean,
    left: jint,
    top: jint,
    right: jint,
    bottom: jint,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_layout(ctx, changed, left, top, right, bottom);
    })
}

fn on_size_changed_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    w: jint,
    h: jint,
    oldw: jint,
    oldh: jint,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_size_changed(ctx, w, h, oldw, oldh);
    })
}

fn on_key_down_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    key_code: jint,
    event: KeyEvent<'local>,
) -> Result<jboolean> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_key_down(ctx, Keycode::from_primitive(key_code), &event)
    })
}

fn on_key_up_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    key_code: jint,
    event: KeyEvent<'local>,
) -> Result<jboolean> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_key_up(ctx, Keycode::from_primitive(key_code), &event)
    })
}

fn on_trackball_event_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    event: MotionEvent<'local>,
) -> Result<jboolean> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_trackball_event(ctx, &event)
    })
}

fn on_touch_event_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    event: MotionEvent<'local>,
) -> Result<jboolean> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_touch_event(ctx, &event)
    })
}

fn on_generic_motion_event_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    event: MotionEvent<'local>,
) -> Result<jboolean> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_generic_motion_event(ctx, &event)
    })
}

fn on_hover_event_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    event: MotionEvent<'local>,
) -> Result<jboolean> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_hover_event(ctx, &event)
    })
}

fn on_focus_changed_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    gain_focus: jboolean,
    direction: jint,
    previously_focused_rect: Rect<'local>,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_focus_changed(
            ctx,
            gain_focus,
            direction,
            (!previously_focused_rect.is_null()).then_some(&previously_focused_rect),
        );
    })
}

fn on_window_focus_changed_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    has_window_focus: jboolean,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_window_focus_changed(ctx, has_window_focus);
    })
}

fn on_apply_window_insets_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_apply_window_insets(ctx);
    })
}

fn on_attached_to_window_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_attached_to_window(ctx);
    })
}

fn on_detached_from_window_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
) -> Result<()> {
    // The lock must be released before unwrapping, as a panic would poison it.
    let peer = PEER_MAP.lock().unwrap().remove(&peer);
    let peer = peer.unwrap();
    let mut peer = peer.borrow_mut();
    let mut ctx = CallbackCtx::new(env, view);
    peer.on_detached_from_window(&mut ctx);
    drop(peer);
    ctx.view.remove_frame_callback(ctx.env);
    ctx.view.remove_delayed_callbacks(ctx.env);
    ctx.view.remove_wake_up_callbacks(ctx.env);
    ctx.finish();
    Ok(())
}

fn on_window_visibility_changed_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    visibility: jint,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_window_visibility_changed(ctx, visibility);
    })
}

fn surface_created_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    holder: SurfaceHolder<'local>,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.surface_created(ctx, &holder);
    })
}

fn surface_changed_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    holder: SurfaceHolder<'local>,
    format: jint,
    width: jint,
    height: jint,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.surface_changed(ctx, &holder, format, width, height);
    })
}

fn surface_destroyed_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    holder: SurfaceHolder<'local>,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.surface_destroyed(ctx, &holder);
    })
}

fn do_frame_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    frame_time_nanos: jlong,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.do_frame(ctx, frame_time_nanos);
    })
}

fn delayed_callback_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.delayed_callback(ctx);
    })
}

fn wake_up_native<'local>(env: &mut Env<'local>, view: View<'local>, peer: jlong) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.wake_up(ctx);
    })
}

fn on_configuration_changed_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    new_config: Configuration<'local>,
) -> Result<()> {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_configuration_changed(ctx, &new_config);
    })
}

pub fn register_view_peer(peer: impl 'static + ViewPeer) -> jlong {
    let id = NEXT_PEER_ID.fetch_add(1, Ordering::Relaxed);
    let mut map = PEER_MAP.lock().unwrap();
    map.insert(id, SendWrapper::new(Rc::new(RefCell::new(Box::new(peer)))));
    id
}

/// Bind a function to the method of `RustView` with the same name in `lowerCamelCase`.
///
/// This checks that the function's arguments and return type match the signature.
macro_rules! rust_view_method {
    ($($method:tt)*) => {
        native_method! {
            rust_type = View,
            type_map = {
                AccessibilityNodeInfo => android.view.accessibility.AccessibilityNodeInfo,
                Bundle => android.os.Bundle,
                Configuration => android.content.res.Configuration,
                EditorInfo => android.view.inputmethod.EditorInfo,
                KeyEvent => android.view.KeyEvent,
                MotionEvent => android.view.MotionEvent,
                Rect => android.graphics.Rect,
                SurfaceHolder => android.view.SurfaceHolder,
            },
            $($method)*
        }
    };
}

const RUST_VIEW_METHODS: &[NativeMethod] = &[
    rust_view_method! {
        fn on_measure_native(peer: jlong, width_spec: jint, height_spec: jint) -> jint[],
    },
    rust_view_method! {
        fn on_layout_native(peer: jlong, changed: jboolean, left: jint, top: jint, right: jint, bottom: jint),
    },
    rust_view_method! {
        fn on_size_changed_native(peer: jlong, w: jint, h: jint, oldw: jint, oldh: jint),
    },
    rust_view_method! {
        fn on_key_down_native(peer: jlong, key_code: jint, event: KeyEvent) -> jboolean,
    },
    rust_view_method! {
        fn on_key_up_native(peer: jlong, key_code: jint, event: KeyEvent) -> jboolean,
    },
    rust_view_method! {
        fn on_trackball_event_native(peer: jlong, event: MotionEvent) -> jboolean,
    },
    rust_view_method! {
        fn on_touch_event_native(peer: jlong, event: MotionEvent) -> jboolean,
    },
    rust_view_method! {
        fn on_generic_motion_event_native(peer: jlong, event: MotionEvent) -> jboolean,
    },
    rust_view_method! {
        fn on_hover_event_native(peer: jlong, event: MotionEvent) -> jboolean,
    },
    rust_view_method! {
        fn on_focus_changed_native(peer: jlong, gain_focus: jboolean, direction: jint, previously_focused_rect: Rect),
    },
    rust_view_method! {
        fn on_window_focus_changed_native(peer: jlong, has_window_focus: jboolean),
    },
    rust_view_method! {
        fn on_apply_window_insets_native(peer: jlong),
    },
    rust_view_method! {
        fn on_attached_to_window_native(peer: jlong),
    },
    rust_view_method! {
        fn on_detached_from_window_native(peer: jlong),
    },
    rust_view_method! {
        fn on_window_visibility_changed_native(peer: jlong, visibility: jint),
    },
    rust_view_method! {
        fn surface_created_native(peer: jlong, holder: SurfaceHolder),
    },
    rust_view_method! {
        fn surface_changed_native(peer: jlong, holder: SurfaceHolder, format: jint, width: jint, height: jint),
    },
    rust_view_method! {
        fn surface_destroyed_native(peer: jlong, holder: SurfaceHolder),
    },
    rust_view_method! {
        fn do_frame_native(peer: jlong, frame_time_nanos: jlong),
    },
    rust_view_method! {
        fn delayed_callback_native(peer: jlong),
    },
    rust_view_method! {
        fn wake_up_native(peer: jlong),
    },
    rust_view_method! {
        fn on_configuration_changed_native(peer: jlong, new_config: Configuration),
    },
    rust_view_method! {
        fn has_accessibility_node_provider_native(peer: jlong) -> jboolean,
    },
    rust_view_method! {
        fn create_accessibility_node_info_native(peer: jlong, virtual_view_id: jint) -> AccessibilityNodeInfo,
    },
    rust_view_method! {
        fn accessibility_find_focus_native(peer: jlong, focus_type: jint) -> AccessibilityNodeInfo,
    },
    rust_view_method! {
        fn perform_accessibility_action_native(peer: jlong, virtual_view_id: jint, action: jint, arguments: Bundle) -> jboolean,
    },
    rust_view_method! {
        fn on_create_input_connection_native(peer: jlong, out_attrs: EditorInfo) -> jboolean,
    },
    rust_view_method! {
        fn get_text_before_cursor_native(peer: jlong, n: jint) -> JString,
    },
    rust_view_method! {
        fn get_text_after_cursor_native(peer: jlong, n: jint) -> JString,
    },
    rust_view_method! {
        fn get_selected_text_native(peer: jlong) -> JString,
    },
    rust_view_method! {
        fn get_cursor_caps_mode_native(peer: jlong, req_modes: jint) -> jint,
    },
    rust_view_method! {
        fn delete_surrounding_text_native(peer: jlong, before_length: jint, after_length: jint) -> jboolean,
    },
    rust_view_method! {
        fn delete_surrounding_text_in_code_points_native(peer: jlong, before_length: jint, after_length: jint) -> jboolean,
    },
    rust_view_method! {
        fn set_composing_text_native(peer: jlong, text: JString, new_cursor_position: jint) -> jboolean,
    },
    rust_view_method! {
        fn set_composing_region_native(peer: jlong, start: jint, end: jint) -> jboolean,
    },
    rust_view_method! {
        fn finish_composing_text_native(peer: jlong) -> jboolean,
    },
    rust_view_method! {
        fn commit_text_native(peer: jlong, text: JString, new_cursor_position: jint) -> jboolean,
    },
    rust_view_method! {
        fn set_selection_native(peer: jlong, start: jint, end: jint) -> jboolean,
    },
    rust_view_method! {
        fn perform_editor_action_native(peer: jlong, editor_action: jint) -> jboolean,
    },
    rust_view_method! {
        fn perform_context_menu_action_native(peer: jlong, id: jint) -> jboolean,
    },
    rust_view_method! {
        fn begin_batch_edit_native(peer: jlong) -> jboolean,
    },
    rust_view_method! {
        fn end_batch_edit_native(peer: jlong) -> jboolean,
    },
    rust_view_method! {
        fn input_connection_send_key_event_native(peer: jlong, event: KeyEvent) -> jboolean,
    },
    rust_view_method! {
        fn input_connection_clear_meta_key_states_native(peer: jlong, states: jint) -> jboolean,
    },
    rust_view_method! {
        fn input_connection_report_fullscreen_mode_native(peer: jlong, enabled: jboolean) -> jboolean,
    },
    rust_view_method! {
        fn request_cursor_updates_native(peer: jlong, cursor_update_mode: jint) -> jboolean,
    },
    rust_view_method! {
        fn close_input_connection_native(peer: jlong),
    },
];

/// Registers the native methods of the `RustView` base class.
///
/// Only the first call in the process has an effect. [`register_view_class`] calls this, so
/// it is only needed when a subclass's `newViewPeer` is bound without `register_view_class`
/// (as an exported `Java_...` symbol, for example). It must run before any other native
/// method of the view is called, which the start of `newViewPeer` guarantees.
pub fn register_view_natives(env: &mut Env<'_>) {
    static REGISTER_BASE_NATIVES: Once = Once::new();
    REGISTER_BASE_NATIVES.call_once(|| {
        // SAFETY: `native_method!` checks each function against the signature it is bound to.
        unsafe {
            env.register_native_methods(
                jni_str!("org/linebender/android/rustview/RustView"),
                RUST_VIEW_METHODS,
            )
        }
        .unwrap();
    });
}

pub fn register_view_class<'local, 'other_local>(
    env: &mut Env<'local>,
    class: impl Desc<'local, JClass<'other_local>>,
    new_peer: for<'a> extern "system" fn(EnvUnowned<'a>, View<'a>, Context<'a>) -> jlong,
) {
    register_view_natives(env);
    // SAFETY: the type of `new_peer` matches the signature of `newViewPeer`.
    unsafe {
        env.register_native_methods(
            class,
            &[NativeMethod::from_raw_parts(
                jni_str!("newViewPeer"),
                jni_str!("(Landroid/content/Context;)J"),
                new_peer as *mut c_void,
            )],
        )
    }
    .unwrap();
}
