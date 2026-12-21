use jni::{
    Env,
    errors::Result,
    objects::JObject,
    sys::{jboolean, jint, jlong},
};

use crate::{bundle::*, callback_ctx::*, util::impl_reference, view::*};

#[repr(transparent)]
pub struct AccessibilityNodeInfo<'local>(pub JObject<'local>);

impl_reference!(
    AccessibilityNodeInfo,
    "android.view.accessibility.AccessibilityNodeInfo"
);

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

fn with_accessibility_node_provider<'local, F, T: Default>(
    env: &mut Env<'local>,
    view: View<'local>,
    id: jlong,
    f: F,
) -> Result<T>
where
    F: FnOnce(&mut CallbackCtx<'_, 'local>, &mut dyn AccessibilityNodeProvider) -> T,
{
    with_peer(env, view, id, |ctx, peer| {
        let Some(anp) = peer.as_accessibility_node_provider() else {
            return T::default();
        };
        f(ctx, anp)
    })
}

pub(crate) fn has_accessibility_node_provider_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
) -> Result<jboolean> {
    with_accessibility_node_provider(env, view, peer, |_ctx, _anp| true)
}

pub(crate) fn create_accessibility_node_info_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    virtual_view_id: jint,
) -> Result<AccessibilityNodeInfo<'local>> {
    with_accessibility_node_provider(env, view, peer, |ctx, anp| {
        anp.create_accessibility_node_info(ctx, virtual_view_id)
    })
}

pub(crate) fn accessibility_find_focus_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    focus_type: jint,
) -> Result<AccessibilityNodeInfo<'local>> {
    with_accessibility_node_provider(env, view, peer, |ctx, anp| anp.find_focus(ctx, focus_type))
}

pub(crate) fn perform_accessibility_action_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    virtual_view_id: jint,
    action: jint,
    arguments: Bundle<'local>,
) -> Result<jboolean> {
    with_accessibility_node_provider(env, view, peer, |ctx, anp| {
        anp.perform_action(ctx, virtual_view_id, action, &arguments)
    })
}
