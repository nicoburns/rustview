use jni::{
    Env, EnvUnowned, NativeMethod,
    descriptors::Desc,
    errors::{Result, ThrowRuntimeExAndDefault},
    jni_sig, jni_str,
    objects::{JClass, JIntArray, JObject},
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

use crate::{
    accessibility::*, binder::*, callback_ctx::*, context::*, events::*, graphics::*, handle::*,
    ime::*, insets::*, surface::*, view_configuration::*,
};

#[repr(transparent)]
pub struct View<'local>(pub JObject<'local>);

impl<'local> View<'local> {
    pub fn post_frame_callback(&self, env: &mut Env<'local>) {
        env.call_method(&self.0, jni_str!("postFrameCallback"), jni_sig!("()V"), &[])
            .unwrap()
            .v()
            .unwrap()
    }

    pub fn remove_frame_callback(&self, env: &mut Env<'local>) {
        env.call_method(
            &self.0,
            jni_str!("removeFrameCallback"),
            jni_sig!("()V"),
            &[],
        )
        .unwrap()
        .v()
        .unwrap()
    }

    pub fn post_delayed(&self, env: &mut Env<'local>, delay_millis: jlong) -> bool {
        env.call_method(
            &self.0,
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
            &self.0,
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
        env.call_method(&self.0, jni_str!("postWakeUp"), jni_sig!("()V"), &[])
            .unwrap()
            .v()
            .unwrap()
    }

    pub fn remove_wake_up_callbacks(&self, env: &mut Env<'local>) {
        env.call_method(
            &self.0,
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
                &[(&self.0).into(), types.bits().into(), (&edges).into()],
            )
            .unwrap()
            .z()
            .unwrap();
        if !attached {
            return None;
        }
        let mut result = [0; 4];
        edges.get_region(env, 0, &mut result).unwrap();
        Some(Insets {
            left: result[0],
            top: result[1],
            right: result[2],
            bottom: result[3],
        })
    }

    /// Whether all of the given types are visible in the window this view is attached to
    /// (`WindowInsetsCompat.isVisible`). `false` while the view is detached.
    pub fn window_insets_visible(&self, env: &mut Env<'local>, types: InsetsType) -> bool {
        env.call_static_method(
            jni_str!("org/linebender/android/rustview/RustView"),
            jni_str!("windowInsetsVisible"),
            jni_sig!("(Landroid/view/View;I)Z"),
            &[(&self.0).into(), types.bits().into()],
        )
        .unwrap()
        .z()
        .unwrap()
    }

    /// The position of this view's top left corner in its window, in pixels.
    pub fn location_in_window(&self, env: &mut Env<'local>) -> (jint, jint) {
        let location = JIntArray::new(env, 2).unwrap();
        env.call_method(
            &self.0,
            jni_str!("getLocationInWindow"),
            jni_sig!("([I)V"),
            &[(&location).into()],
        )
        .unwrap()
        .v()
        .unwrap();
        let mut result = [0; 2];
        location.get_region(env, 0, &mut result).unwrap();
        (result[0], result[1])
    }

    /// The size in pixels of the root view of the window this view is attached to, which is
    /// what window insets are relative to.
    pub fn root_view_size(&self, env: &mut Env<'local>) -> (jint, jint) {
        let root = env
            .call_method(
                &self.0,
                jni_str!("getRootView"),
                jni_sig!("()Landroid/view/View;"),
                &[],
            )
            .unwrap()
            .l()
            .unwrap();
        let width = env
            .call_method(&root, jni_str!("getWidth"), jni_sig!("()I"), &[])
            .unwrap()
            .i()
            .unwrap();
        let height = env
            .call_method(&root, jni_str!("getHeight"), jni_sig!("()I"), &[])
            .unwrap()
            .i()
            .unwrap();
        (width, height)
    }

    pub fn is_focused(&self, env: &mut Env<'local>) -> bool {
        env.call_method(&self.0, jni_str!("isFocused"), jni_sig!("()Z"), &[])
            .unwrap()
            .z()
            .unwrap()
    }

    pub fn input_method_manager(&self, env: &mut Env<'local>) -> InputMethodManager<'local> {
        InputMethodManager(
            env.get_field(
                &self.0,
                jni_str!("mInputMethodManager"),
                jni_sig!("Landroid/view/inputmethod/InputMethodManager;"),
            )
            .unwrap()
            .l()
            .unwrap(),
        )
    }

    pub fn context(&self, env: &mut Env<'local>) -> Context<'local> {
        Context(
            env.call_method(
                &self.0,
                jni_str!("getContext"),
                jni_sig!("()Landroid/content/Context;"),
                &[],
            )
            .unwrap()
            .l()
            .unwrap(),
        )
    }

    pub fn view_configuration(&self, env: &mut Env<'local>) -> ViewConfiguration {
        ViewConfiguration::new(&self.0, env)
    }

    pub fn window_token(&self, env: &mut Env<'local>) -> IBinder<'local> {
        IBinder(
            env.call_method(
                &self.0,
                jni_str!("getWindowToken"),
                jni_sig!("()Landroid/os/IBinder;"),
                &[],
            )
            .unwrap()
            .l()
            .unwrap(),
        )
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
    mut env: EnvUnowned<'local>,
    view: View<'local>,
    id: jlong,
    f: F,
) -> T
where
    F: FnOnce(&mut CallbackCtx<'_, 'local>, &mut dyn ViewPeer) -> T,
{
    env.with_env(|env| -> Result<T> {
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
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

extern "system" fn on_measure<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    width_spec: jint,
    height_spec: jint,
) -> JIntArray<'local> {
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

extern "system" fn on_layout<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    changed: jboolean,
    left: jint,
    top: jint,
    right: jint,
    bottom: jint,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_layout(ctx, changed, left, top, right, bottom);
    })
}

extern "system" fn on_size_changed<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    w: jint,
    h: jint,
    oldw: jint,
    oldh: jint,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_size_changed(ctx, w, h, oldw, oldh);
    })
}

extern "system" fn on_key_down<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    key_code: jint,
    event: KeyEvent<'local>,
) -> jboolean {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_key_down(ctx, Keycode::from_primitive(key_code), &event)
    })
}

extern "system" fn on_key_up<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    key_code: jint,
    event: KeyEvent<'local>,
) -> jboolean {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_key_up(ctx, Keycode::from_primitive(key_code), &event)
    })
}

extern "system" fn on_trackball_event<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    event: MotionEvent<'local>,
) -> jboolean {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_trackball_event(ctx, &event)
    })
}

extern "system" fn on_touch_event<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    event: MotionEvent<'local>,
) -> jboolean {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_touch_event(ctx, &event)
    })
}

extern "system" fn on_generic_motion_event<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    event: MotionEvent<'local>,
) -> jboolean {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_generic_motion_event(ctx, &event)
    })
}

extern "system" fn on_hover_event<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    event: MotionEvent<'local>,
) -> jboolean {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_hover_event(ctx, &event)
    })
}

extern "system" fn on_focus_changed<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    gain_focus: jboolean,
    direction: jint,
    previously_focused_rect: Rect<'local>,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_focus_changed(
            ctx,
            gain_focus,
            direction,
            (!previously_focused_rect.0.as_raw().is_null()).then_some(&previously_focused_rect),
        );
    })
}

extern "system" fn on_window_focus_changed<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    has_window_focus: jboolean,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_window_focus_changed(ctx, has_window_focus);
    })
}

extern "system" fn on_apply_window_insets<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_apply_window_insets(ctx);
    })
}

extern "system" fn on_attached_to_window<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_attached_to_window(ctx);
    })
}

extern "system" fn on_detached_from_window<'local>(
    mut env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
) {
    env.with_env(|env| -> Result<()> {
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
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

extern "system" fn on_window_visibility_changed<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    visibility: jint,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.on_window_visibility_changed(ctx, visibility);
    })
}

extern "system" fn surface_created<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    holder: SurfaceHolder<'local>,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.surface_created(ctx, &holder);
    })
}

extern "system" fn surface_changed<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    holder: SurfaceHolder<'local>,
    format: jint,
    width: jint,
    height: jint,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.surface_changed(ctx, &holder, format, width, height);
    })
}

extern "system" fn surface_destroyed<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    holder: SurfaceHolder<'local>,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.surface_destroyed(ctx, &holder);
    })
}

extern "system" fn do_frame<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    frame_time_nanos: jlong,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.do_frame(ctx, frame_time_nanos);
    })
}

extern "system" fn delayed_callback<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.delayed_callback(ctx);
    })
}

extern "system" fn wake_up<'local>(env: EnvUnowned<'local>, view: View<'local>, peer: jlong) {
    with_peer(env, view, peer, |ctx, peer| {
        peer.wake_up(ctx);
    })
}

extern "system" fn on_configuration_changed<'local>(
    env: EnvUnowned<'local>,
    view: View<'local>,
    peer: jlong,
    new_config: Configuration<'local>,
) {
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

/// Registers the native methods of the `RustView` base class.
///
/// Only the first call in the process has an effect. [`register_view_class`] calls this, so
/// it is only needed when a subclass's `newViewPeer` is bound without `register_view_class`
/// (as an exported `Java_...` symbol, for example). It must run before any other native
/// method of the view is called, which the start of `newViewPeer` guarantees.
pub fn register_view_natives(env: &mut Env<'_>) {
    static REGISTER_BASE_NATIVES: Once = Once::new();
    REGISTER_BASE_NATIVES.call_once(|| {
        // SAFETY: each function matches the signature of the Java method it is bound to.
        unsafe {
            env.register_native_methods(
                jni_str!("org/linebender/android/rustview/RustView"),
                &[
                    NativeMethod::from_raw_parts(
                        jni_str!("onMeasureNative"),
                        jni_str!("(JII)[I"),
                        on_measure as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onLayoutNative"),
                        jni_str!("(JZIIII)V"),
                        on_layout as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onSizeChangedNative"),
                        jni_str!("(JIIII)V"),
                        on_size_changed as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onKeyDownNative"),
                        jni_str!("(JILandroid/view/KeyEvent;)Z"),
                        on_key_down as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onKeyUpNative"),
                        jni_str!("(JILandroid/view/KeyEvent;)Z"),
                        on_key_up as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onTrackballEventNative"),
                        jni_str!("(JLandroid/view/MotionEvent;)Z"),
                        on_trackball_event as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onTouchEventNative"),
                        jni_str!("(JLandroid/view/MotionEvent;)Z"),
                        on_touch_event as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onGenericMotionEventNative"),
                        jni_str!("(JLandroid/view/MotionEvent;)Z"),
                        on_generic_motion_event as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onHoverEventNative"),
                        jni_str!("(JLandroid/view/MotionEvent;)Z"),
                        on_hover_event as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onFocusChangedNative"),
                        jni_str!("(JZILandroid/graphics/Rect;)V"),
                        on_focus_changed as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onWindowFocusChangedNative"),
                        jni_str!("(JZ)V"),
                        on_window_focus_changed as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onApplyWindowInsetsNative"),
                        jni_str!("(J)V"),
                        on_apply_window_insets as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onAttachedToWindowNative"),
                        jni_str!("(J)V"),
                        on_attached_to_window as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onDetachedFromWindowNative"),
                        jni_str!("(J)V"),
                        on_detached_from_window as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onWindowVisibilityChangedNative"),
                        jni_str!("(JI)V"),
                        on_window_visibility_changed as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("surfaceCreatedNative"),
                        jni_str!("(JLandroid/view/SurfaceHolder;)V"),
                        surface_created as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("surfaceChangedNative"),
                        jni_str!("(JLandroid/view/SurfaceHolder;III)V"),
                        surface_changed as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("surfaceDestroyedNative"),
                        jni_str!("(JLandroid/view/SurfaceHolder;)V"),
                        surface_destroyed as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("doFrameNative"),
                        jni_str!("(JJ)V"),
                        do_frame as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("delayedCallbackNative"),
                        jni_str!("(J)V"),
                        delayed_callback as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("wakeUpNative"),
                        jni_str!("(J)V"),
                        wake_up as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onConfigurationChangedNative"),
                        jni_str!("(JLandroid/content/res/Configuration;)V"),
                        on_configuration_changed as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("hasAccessibilityNodeProviderNative"),
                        jni_str!("(J)Z"),
                        has_accessibility_node_provider as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("createAccessibilityNodeInfoNative"),
                        jni_str!("(JI)Landroid/view/accessibility/AccessibilityNodeInfo;"),
                        create_accessibility_node_info as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("accessibilityFindFocusNative"),
                        jni_str!("(JI)Landroid/view/accessibility/AccessibilityNodeInfo;"),
                        accessibility_find_focus as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("performAccessibilityActionNative"),
                        jni_str!("(JIILandroid/os/Bundle;)Z"),
                        perform_accessibility_action as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("onCreateInputConnectionNative"),
                        jni_str!("(JLandroid/view/inputmethod/EditorInfo;)Z"),
                        on_create_input_connection as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("getTextBeforeCursorNative"),
                        jni_str!("(JI)Ljava/lang/String;"),
                        get_text_before_cursor as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("getTextAfterCursorNative"),
                        jni_str!("(JI)Ljava/lang/String;"),
                        get_text_after_cursor as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("getSelectedTextNative"),
                        jni_str!("(J)Ljava/lang/String;"),
                        get_selected_text as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("getCursorCapsModeNative"),
                        jni_str!("(JI)I"),
                        get_cursor_caps_mode as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("deleteSurroundingTextNative"),
                        jni_str!("(JII)Z"),
                        delete_surrounding_text as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("deleteSurroundingTextInCodePointsNative"),
                        jni_str!("(JII)Z"),
                        delete_surrounding_text_in_code_points as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("setComposingTextNative"),
                        jni_str!("(JLjava/lang/String;I)Z"),
                        set_composing_text as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("setComposingRegionNative"),
                        jni_str!("(JII)Z"),
                        set_composing_region as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("finishComposingTextNative"),
                        jni_str!("(J)Z"),
                        finish_composing_text as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("commitTextNative"),
                        jni_str!("(JLjava/lang/String;I)Z"),
                        commit_text as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("setSelectionNative"),
                        jni_str!("(JII)Z"),
                        set_selection as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("performEditorActionNative"),
                        jni_str!("(JI)Z"),
                        perform_editor_action as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("performContextMenuActionNative"),
                        jni_str!("(JI)Z"),
                        perform_context_menu_action as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("beginBatchEditNative"),
                        jni_str!("(J)Z"),
                        begin_batch_edit as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("endBatchEditNative"),
                        jni_str!("(J)Z"),
                        end_batch_edit as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("inputConnectionSendKeyEventNative"),
                        jni_str!("(JLandroid/view/KeyEvent;)Z"),
                        input_connection_send_key_event as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("inputConnectionClearMetaKeyStatesNative"),
                        jni_str!("(JI)Z"),
                        input_connection_clear_meta_key_states as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("inputConnectionReportFullscreenModeNative"),
                        jni_str!("(JZ)Z"),
                        input_connection_report_fullscreen_mode as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("requestCursorUpdatesNative"),
                        jni_str!("(JI)Z"),
                        request_cursor_updates as *mut c_void,
                    ),
                    NativeMethod::from_raw_parts(
                        jni_str!("closeInputConnectionNative"),
                        jni_str!("(J)V"),
                        close_input_connection as *mut c_void,
                    ),
                ],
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
