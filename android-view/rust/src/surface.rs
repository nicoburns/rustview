use jni::{Env, jni_sig, jni_str, objects::JObject};

use crate::util::impl_reference;
use ndk::native_window::NativeWindow;

#[repr(transparent)]
pub struct Surface<'local>(pub JObject<'local>);

impl<'local> Surface<'local> {
    pub fn to_native_window(&self, env: &mut Env<'local>) -> NativeWindow {
        unsafe { NativeWindow::from_surface(env.get_raw().cast(), self.0.as_raw().cast()) }.unwrap()
    }
}

#[repr(transparent)]
pub struct SurfaceHolder<'local>(pub JObject<'local>);

impl_reference!(SurfaceHolder, "android.view.SurfaceHolder");

impl<'local> SurfaceHolder<'local> {
    pub fn surface(&self, env: &mut Env<'local>) -> Surface<'local> {
        Surface(
            env.call_method(
                &self.0,
                jni_str!("getSurface"),
                jni_sig!("()Landroid/view/Surface;"),
                &[],
            )
            .unwrap()
            .l()
            .unwrap(),
        )
    }
}
