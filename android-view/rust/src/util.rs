use jni::{Env, jni_sig, jni_str, sys::jint};
use std::sync::OnceLock;

/// The API level of the device (`Build.VERSION.SDK_INT`).
///
/// Methods newer than our `minSdk` must be guarded by this: looking up a missing method
/// leaves a pending Java exception, so the error can't simply be ignored.
pub(crate) fn sdk_int(env: &mut Env<'_>) -> jint {
    static SDK_INT: OnceLock<jint> = OnceLock::new();
    *SDK_INT.get_or_init(|| {
        env.get_static_field(
            jni_str!("android/os/Build$VERSION"),
            jni_str!("SDK_INT"),
            jni_sig!("I"),
        )
        .unwrap()
        .i()
        .unwrap()
    })
}
