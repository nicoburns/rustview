use std::ffi::{CStr, c_char, c_int};
use std::sync::OnceLock;

/// The API level of the device (`Build.VERSION.SDK_INT`).
///
/// Methods newer than our `minSdk` must be guarded by this: looking up a missing method
/// leaves a pending Java exception, so the error can't simply be ignored.
pub(crate) fn sdk_int() -> i32 {
    unsafe extern "C" {
        fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
    }
    static SDK_INT: OnceLock<i32> = OnceLock::new();
    *SDK_INT.get_or_init(|| {
        // `PROP_VALUE_MAX`
        let mut value = [0; 92];
        // SAFETY: `value` is `PROP_VALUE_MAX` bytes, and is always nul-terminated on return.
        let value = unsafe {
            __system_property_get(c"ro.build.version.sdk".as_ptr(), value.as_mut_ptr());
            CStr::from_ptr(value.as_ptr())
        };
        value.to_str().unwrap().parse().unwrap()
    })
}

/// Whether the device has at least the given version of an SDK, where SDK 0 is the Android
/// platform and `major` its API level. Used by the generated bindings in [`crate::sdk`].
pub(crate) fn sdk_at_least(sdk: u32, major: u32, _minor: u32) -> bool {
    sdk == 0 && sdk_int() >= major as i32
}

/// Borrows a `JObject` as one of the generated bindings in [`crate::sdk`].
macro_rules! sdk {
    ($env:expr, $obj:expr, $ty:ty) => {
        $env.as_cast::<$ty>($obj).unwrap()
    };
}
pub(crate) use sdk;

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
