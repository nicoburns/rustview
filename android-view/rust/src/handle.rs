use jni::{JNIEnv, JavaVM, objects::GlobalRef};
use std::sync::Arc;

use crate::view::View;

/// An owned handle to a `RustView`, which can wake the view up from any thread.
///
/// Unlike [`View`], which is a local reference that is only valid for the
/// duration of a single callback, a `ViewHandle` holds a JNI global reference
/// and a reference to the Java VM. It is therefore `'static`, cheap to clone,
/// and can be sent to other threads.
///
/// It deliberately gives no access to the view itself: nearly all `View`
/// methods may only be called on the UI thread, so they are only available
/// through the [`View`] passed to [`ViewPeer`] callbacks.
///
/// [`ViewPeer`]: crate::ViewPeer
#[derive(Clone)]
pub struct ViewHandle {
    vm: Arc<JavaVM>,
    view: GlobalRef,
}

impl ViewHandle {
    pub(crate) fn new<'local>(env: &mut JNIEnv<'local>, view: &View<'local>) -> Self {
        Self {
            vm: Arc::new(env.get_java_vm().unwrap()),
            view: env.new_global_ref(&view.0).unwrap(),
        }
    }

    /// Schedules a call to [`ViewPeer::wake_up`] on the UI thread.
    ///
    /// This can be called from any thread; a thread that is not yet attached
    /// to the Java VM is attached permanently (until it exits). Calls made
    /// before the callback has run are coalesced into a single callback.
    ///
    /// [`ViewPeer::wake_up`]: crate::ViewPeer::wake_up
    pub fn wake_up(&self) {
        let mut env = self.vm.attach_current_thread_permanently().unwrap();
        env.with_local_frame(16, |env| -> jni::errors::Result<()> {
            let view = View(env.new_local_ref(self.view.as_obj())?);
            view.post_wake_up(env);
            Ok(())
        })
        .unwrap()
    }
}

impl std::fmt::Debug for ViewHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ViewHandle").finish_non_exhaustive()
    }
}
