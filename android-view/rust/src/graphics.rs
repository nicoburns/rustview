use crate::{sdk::android, util::sdk};
use jni::{Env, objects::JObject, sys::jint};

#[repr(transparent)]
pub struct Rect<'local>(pub JObject<'local>);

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
