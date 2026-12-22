use jni::sys::jint;

pub use crate::bindings::android::view::accessibility::AccessibilityNodeInfo;
use crate::{Bundle, callback_ctx::*};

#[allow(unused_variables)]
pub trait AccessibilityNodeProvider {
    fn create_accessibility_node_info<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        virtual_view_id: jint,
    ) -> AccessibilityNodeInfo<'local>;

    fn find_focus<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        focus_type: jint,
    ) -> AccessibilityNodeInfo<'local>;

    fn perform_action<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        virtual_view_id: jint,
        action: jint,
        arguments: &Bundle<'local>,
    ) -> bool;
}
