use jni::{Env, jni_sig, jni_str, objects::JObject, sys::jint};

use crate::util::impl_reference;

#[repr(transparent)]
pub struct Rect<'local>(pub JObject<'local>);

impl_reference!(Rect, "android.graphics.Rect");

impl<'local> Rect<'local> {
    pub fn left(&self, env: &mut Env<'local>) -> jint {
        env.get_field(&self.0, jni_str!("left"), jni_sig!("I"))
            .unwrap()
            .i()
            .unwrap()
    }

    pub fn top(&self, env: &mut Env<'local>) -> jint {
        env.get_field(&self.0, jni_str!("top"), jni_sig!("I"))
            .unwrap()
            .i()
            .unwrap()
    }

    pub fn right(&self, env: &mut Env<'local>) -> jint {
        env.get_field(&self.0, jni_str!("right"), jni_sig!("I"))
            .unwrap()
            .i()
            .unwrap()
    }

    pub fn bottom(&self, env: &mut Env<'local>) -> jint {
        env.get_field(&self.0, jni_str!("bottom"), jni_sig!("I"))
            .unwrap()
            .i()
            .unwrap()
    }
}
