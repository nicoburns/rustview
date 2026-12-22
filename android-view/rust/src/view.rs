use jni::{
    Env, EnvUnowned, NativeMethod,
    descriptors::Desc,
    errors::Result,
    jni_str,
    objects::JClass,
    refs::LoaderContext,
    sys::{jint, jlong},
};
use ndk::event::Keycode;
use send_wrapper::SendWrapper;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    ffi::c_void,
    rc::Rc,
    sync::{
        Mutex,
        atomic::{AtomicI64, Ordering},
    },
};

use crate::{
    Rect, accessibility::*, bindings::android::view::SurfaceView, callback_ctx::*, context::*,
    events::*, handle::*, ime::*,
    rust_view_bindings::org::linebender::android::rustview::RustViewAPI, surface::*,
    view_configuration::*,
};
pub use crate::{
    bindings::android::view::View, rust_view_bindings::org::linebender::android::rustview::RustView,
};

impl<'local> RustView<'local> {
    /// This view as an Android [`View`], to call the methods it inherits.
    pub fn as_view(&self) -> &View<'local> {
        AsRef::<SurfaceView>::as_ref(self).as_ref()
    }

    /// Creates an owned handle to this view which can be stored, and used
    /// to wake the view up outside of [`ViewPeer`] callbacks and from other
    /// threads.
    pub fn handle(&self, env: &mut Env<'local>) -> ViewHandle {
        ViewHandle::new(env, self)
    }
}

impl<'local> AsRef<View<'local>> for RustView<'local> {
    fn as_ref(&self) -> &View<'local> {
        self.as_view()
    }
}

impl<'local> View<'local> {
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

    /// Called on the UI thread some time after [`RustView::post_wake_up`] or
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
pub(crate) static PEER_MAP: Mutex<BTreeMap<jlong, SendWrapper<Rc<RefCell<Box<dyn ViewPeer>>>>>> =
    Mutex::new(BTreeMap::new());

pub(crate) fn with_peer<'local, F, T: Default>(
    env: &mut Env<'local>,
    view: RustView<'local>,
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
    // Loading the binding registers the methods that `native.rs` implements.
    RustViewAPI::get(env, &LoaderContext::None).unwrap();
}

pub fn register_view_class<'local, 'other_local>(
    env: &mut Env<'local>,
    class: impl Desc<'local, JClass<'other_local>>,
    new_peer: for<'a> extern "system" fn(EnvUnowned<'a>, RustView<'a>, Context<'a>) -> jlong,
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
