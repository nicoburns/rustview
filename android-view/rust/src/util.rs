use jni::{
    JNIEnv,
    sys::{JNI_FALSE, JNI_TRUE, jboolean, jint},
};
use std::sync::OnceLock;

pub(crate) fn as_jboolean(flag: bool) -> jboolean {
    if flag { JNI_TRUE } else { JNI_FALSE }
}

/// The API level of the device (`Build.VERSION.SDK_INT`).
///
/// Methods newer than our `minSdk` must be guarded by this: looking up a missing method
/// leaves a pending Java exception, so the error can't simply be ignored.
pub(crate) fn sdk_int(env: &mut JNIEnv<'_>) -> jint {
    static SDK_INT: OnceLock<jint> = OnceLock::new();
    *SDK_INT.get_or_init(|| {
        env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
            .unwrap()
            .i()
            .unwrap()
    })
}
