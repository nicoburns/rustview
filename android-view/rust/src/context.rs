use crate::{sdk::android, util::sdk};
use std::sync::Once;

use jni::{
    Env,
    objects::JObject,
    sys::{jfloat, jint},
};

use crate::util::java_wrapper;

#[repr(transparent)]
pub struct Context<'local>(pub JObject<'local>);

impl<'local> Context<'local> {
    pub fn resources(&self, env: &mut Env<'local>) -> Resources<'local> {
        Resources(
            sdk!(env, &self.0, android::content::Context)
                .get_resources(env)
                .unwrap()
                .into(),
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
    pub fn init_ndk_context(&self, env: &mut Env<'local>) {
        static INIT: Once = Once::new();
        INIT.call_once(|| {
            let app_context: JObject = sdk!(env, &self.0, android::content::Context)
                .get_application_context(env)
                .unwrap()
                .into();
            let app_context = env.new_global_ref(app_context).unwrap();
            let vm = env.get_java_vm().unwrap();
            // SAFETY: the VM pointer is valid for the lifetime of the process, and the global
            // reference to the application context is leaked below, so it is never deleted.
            unsafe {
                ndk_context::initialize_android_context(
                    vm.get_raw().cast(),
                    app_context.as_raw().cast(),
                );
            }
            std::mem::forget(app_context);
        });
    }

    // TODO: more methods?
}

java_wrapper!(pub struct Configuration, "android.content.res.Configuration");

impl<'local> Configuration<'local> {
    /// The target screen density, in dots per inch.
    pub fn density_dpi(&self, env: &mut Env<'local>) -> jint {
        sdk!(env, &self.0, android::content::res::Configuration)
            .density_dpi(env)
            .unwrap()
    }
}

#[repr(transparent)]
pub struct Resources<'local>(pub JObject<'local>);

impl<'local> Resources<'local> {
    pub fn display_metrics(&self, env: &mut Env<'local>) -> DisplayMetrics<'local> {
        DisplayMetrics(
            sdk!(env, &self.0, android::content::res::Resources)
                .get_display_metrics(env)
                .unwrap()
                .into(),
        )
    }
}

#[repr(transparent)]
pub struct DisplayMetrics<'local>(pub JObject<'local>);

impl<'local> DisplayMetrics<'local> {
    pub fn density(&self, env: &mut Env<'local>) -> jfloat {
        sdk!(env, &self.0, android::util::DisplayMetrics)
            .density(env)
            .unwrap()
    }
}
