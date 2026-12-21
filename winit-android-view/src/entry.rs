//! The native side of the Java `WinitView` class.

use std::ffi::{CStr, c_char, c_int, c_void};

use android_view::jni::JNIEnv;
use android_view::jni::sys::jlong;
use android_view::{Context, View, register_view_natives};

use crate::EventLoop;

type Main = unsafe extern "C" fn(c_int, *const *const c_char) -> c_int;

/// `WinitView.newViewPeer`: creates the view's event loop and runs the application's `main`.
///
/// The JVM binds this by its symbol name, so applications need no `JNI_OnLoad`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_org_linebender_android_rustview_WinitView_newViewPeer<'local>(
    mut env: JNIEnv<'local>,
    view: View<'local>,
    context: Context<'local>,
) -> jlong {
    register_view_natives(&mut env);
    let main = find_main().expect(
        "WinitView needs the native library to export `main`: build the application as a binary \
         with `dx`, or use `winit_android_view::android_view_main!` in a `cdylib`",
    );
    EventLoop::with_current(&mut env, &view, &context, || {
        // SAFETY: `main` has the C `main` signature, and does not need arguments.
        unsafe { main(0, std::ptr::null()) };
    })
}

/// Looks up `main` in the library this crate is linked into.
///
/// This is a run-time lookup rather than a link-time reference so that libraries which only
/// create event loops themselves (with [`EventLoop::new`]) do not need a `main`.
fn find_main() -> Option<Main> {
    const NAME: &CStr = c"main";
    // SAFETY: `dladdr` and `dlopen` are given valid pointers, and `dlopen` with `RTLD_NOLOAD`
    // only takes a handle to this, already loaded, library.
    let symbol = unsafe {
        let mut info: libc::Dl_info = std::mem::zeroed();
        let this = find_main as *const c_void;
        let mut symbol = std::ptr::null_mut();
        if libc::dladdr(this, &mut info) != 0 && !info.dli_fname.is_null() {
            let library = libc::dlopen(info.dli_fname, libc::RTLD_NOW | libc::RTLD_NOLOAD);
            if !library.is_null() {
                symbol = libc::dlsym(library, NAME.as_ptr());
            }
        }
        if symbol.is_null() {
            symbol = libc::dlsym(libc::RTLD_DEFAULT, NAME.as_ptr());
        }
        symbol
    };
    // SAFETY: a non-null `main` symbol is a function with the C `main` signature.
    (!symbol.is_null()).then(|| unsafe { std::mem::transmute::<*mut c_void, Main>(symbol) })
}

/// Exports `$main` as the entry point that the Java `WinitView` class calls, for applications
/// built as a `cdylib` (with `cargo ndk`, for example).
///
/// Applications built as a binary (with `dx`, for example) do not need this: their ordinary
/// `fn main()` is the entry point.
///
/// ```ignore
/// fn main() {
///     let event_loop = winit_android_view::EventLoop::current().unwrap();
///     event_loop.run_app(Box::new(MyApp::default())).unwrap();
/// }
///
/// winit_android_view::android_view_main!(main);
/// ```
#[macro_export]
macro_rules! android_view_main {
    ($main:path) => {
        const _: () = {
            #[unsafe(export_name = "main")]
            pub extern "C" fn __winit_android_view_main(
                _: ::core::ffi::c_int,
                _: *const *const ::core::ffi::c_char,
            ) -> ::core::ffi::c_int {
                $main();
                0
            }
        };
    };
}
