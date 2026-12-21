use std::sync::Once;

use jni::{JNIEnv, objects::JObject, sys::{jfloat, jint}};

#[repr(transparent)]
pub struct Context<'local>(pub JObject<'local>);

impl<'local> Context<'local> {
    pub fn resources(&self, env: &mut JNIEnv<'local>) -> Resources<'local> {
        Resources(
            env.call_method(
                &self.0,
                "getResources",
                "()Landroid/content/res/Resources;",
                &[],
            )
            .unwrap()
            .l()
            .unwrap(),
        )
    }

    /// Initializes the process-wide Android context of the [`ndk-context`] crate with the
    /// Java VM and this context's application context.
    ///
    /// Crates that need to call into Java without being handed a `JNIEnv` find the VM and a
    /// `Context` through `ndk-context`. It is normally initialized by whatever glue hosts
    /// the application's native code (`android-activity`, for example); call this when
    /// nothing else in the process does.
    ///
    /// Only the first call has an effect, so this can be called for every view. It must not
    /// be combined with other code that initializes `ndk-context`, which would panic.
    ///
    /// [`ndk-context`]: https://docs.rs/ndk-context
    pub fn init_ndk_context(&self, env: &mut JNIEnv<'local>) {
        static INIT: Once = Once::new();
        INIT.call_once(|| {
            let app_context = env
                .call_method(
                    &self.0,
                    "getApplicationContext",
                    "()Landroid/content/Context;",
                    &[],
                )
                .unwrap()
                .l()
                .unwrap();
            let app_context = env.new_global_ref(app_context).unwrap();
            let vm = env.get_java_vm().unwrap();
            // SAFETY: the VM pointer is valid for the lifetime of the process, and the global
            // reference to the application context is leaked below, so it is never deleted.
            unsafe {
                ndk_context::initialize_android_context(
                    vm.get_java_vm_pointer().cast(),
                    app_context.as_obj().as_raw().cast(),
                );
            }
            std::mem::forget(app_context);
        });
    }

    // TODO: more methods?
}

#[repr(transparent)]
pub struct Configuration<'local>(pub JObject<'local>);

impl<'local> Configuration<'local> {
    /// The target screen density, in dots per inch.
    pub fn density_dpi(&self, env: &mut JNIEnv<'local>) -> jint {
        env.get_field(&self.0, "densityDpi", "I")
            .unwrap()
            .i()
            .unwrap()
    }
}

#[repr(transparent)]
pub struct Resources<'local>(pub JObject<'local>);

impl<'local> Resources<'local> {
    pub fn display_metrics(&self, env: &mut JNIEnv<'local>) -> DisplayMetrics<'local> {
        DisplayMetrics(
            env.call_method(
                &self.0,
                "getDisplayMetrics",
                "()Landroid/util/DisplayMetrics;",
                &[],
            )
            .unwrap()
            .l()
            .unwrap(),
        )
    }
}

#[repr(transparent)]
pub struct DisplayMetrics<'local>(pub JObject<'local>);

impl<'local> DisplayMetrics<'local> {
    pub fn density(&self, env: &mut JNIEnv<'local>) -> jfloat {
        env.get_field(&self.0, "density", "F").unwrap().f().unwrap()
    }

    /// The physical pixels per inch of the screen in the X dimension.
    pub fn xdpi(&self, env: &mut JNIEnv<'local>) -> jfloat {
        env.get_field(&self.0, "xdpi", "F").unwrap().f().unwrap()
    }
}
