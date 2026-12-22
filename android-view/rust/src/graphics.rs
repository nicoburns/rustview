use crate::{sdk::android, util::sdk};
use jni::{Env, sys::jint};

use crate::util::java_wrapper;

java_wrapper!(pub struct Rect, "android.graphics.Rect");

impl<'local> Rect<'local> {
    pub fn left(&self, env: &mut Env<'local>) -> jint {
        sdk!(env, &self.0, android::graphics::Rect)
            .left(env)
            .unwrap()
    }

    pub fn top(&self, env: &mut Env<'local>) -> jint {
        sdk!(env, &self.0, android::graphics::Rect)
            .top(env)
            .unwrap()
    }

    pub fn right(&self, env: &mut Env<'local>) -> jint {
        sdk!(env, &self.0, android::graphics::Rect)
            .right(env)
            .unwrap()
    }

    pub fn bottom(&self, env: &mut Env<'local>) -> jint {
        sdk!(env, &self.0, android::graphics::Rect)
            .bottom(env)
            .unwrap()
    }
}
