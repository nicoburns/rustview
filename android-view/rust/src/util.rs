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

/// Define a wrapper around a `JObject` that implements `Reference`, so that it can be used in the
/// signature of a `native_method!`.
///
/// This defines the struct itself to guarantee that it is `#[repr(transparent)]`, which
/// `Reference` requires for soundness.
macro_rules! java_wrapper {
    ($(#[$attr:meta])* $vis:vis struct $name:ident, $class:literal) => {
        $(#[$attr])*
        #[repr(transparent)]
        $vis struct $name<'local>(pub jni::objects::JObject<'local>);

        impl Default for $name<'_> {
            fn default() -> Self {
                Self(jni::objects::JObject::null())
            }
        }

        impl<'local> AsRef<jni::objects::JObject<'local>> for $name<'local> {
            fn as_ref(&self) -> &jni::objects::JObject<'local> {
                &self.0
            }
        }

        impl<'local> From<$name<'local>> for jni::objects::JObject<'local> {
            fn from(value: $name<'local>) -> Self {
                value.0
            }
        }

        // SAFETY: `Kind` and `GlobalKind` are the struct defined above, which is a transparent
        // wrapper around `JObject`. It can't implement `Drop`, as the `From` impl above moves
        // out of its field.
        unsafe impl jni::refs::Reference for $name<'_> {
            type Kind<'local> = $name<'local>;
            type GlobalKind = $name<'static>;

            fn as_raw(&self) -> jni::sys::jobject {
                self.0.as_raw()
            }

            fn class_name() -> std::borrow::Cow<'static, jni::strings::JNIStr> {
                std::borrow::Cow::Borrowed(jni::jni_str!($class))
            }

            fn lookup_class<'caller>(
                env: &jni::Env<'_>,
                loader_context: &jni::refs::LoaderContext,
            ) -> jni::errors::Result<
                impl std::ops::Deref<Target = jni::objects::Global<jni::objects::JClass<'static>>>
                + 'caller,
            > {
                static CLASS: std::sync::OnceLock<
                    jni::objects::Global<jni::objects::JClass<'static>>,
                > = std::sync::OnceLock::new();
                if CLASS.get().is_none() {
                    // Don't hold a lock while loading the class, as that can run Java code.
                    let class = env.with_local_frame(4, |env| {
                        let class = loader_context.load_class_for_type::<Self>(env, false)?;
                        env.new_global_ref(&class)
                    })?;
                    let _ = CLASS.set(class);
                }
                Ok(CLASS.get().unwrap())
            }
        }
    };
}
pub(crate) use java_wrapper;
