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
