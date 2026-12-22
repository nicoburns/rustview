use crate::{sdk::android, util::sdk};
use jni::{Env, objects::JObject};

use crate::util::java_wrapper;
use ndk::native_window::NativeWindow;

#[repr(transparent)]
pub struct Surface<'local>(pub JObject<'local>);

impl<'local> Surface<'local> {
    pub fn to_native_window(&self, env: &mut Env<'local>) -> NativeWindow {
        unsafe { NativeWindow::from_surface(env.get_raw().cast(), self.0.as_raw().cast()) }.unwrap()
    }
}

java_wrapper!(pub struct SurfaceHolder, "android.view.SurfaceHolder");

impl<'local> SurfaceHolder<'local> {
    pub fn surface(&self, env: &mut Env<'local>) -> Surface<'local> {
        Surface(
            sdk!(env, &self.0, android::view::SurfaceHolder)
                .get_surface(env)
                .unwrap()
                .into(),
        )
    }
}
