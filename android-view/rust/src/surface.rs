use jni::Env;

pub use crate::bindings::android::view::{Surface, SurfaceHolder};
use ndk::native_window::NativeWindow;

impl<'local> Surface<'local> {
    pub fn to_native_window(&self, env: &mut Env<'local>) -> NativeWindow {
        unsafe { NativeWindow::from_surface(env.get_raw().cast(), self.as_raw().cast()) }.unwrap()
    }
}
