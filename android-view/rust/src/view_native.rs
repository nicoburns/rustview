use jni::{
    Env,
    errors::Result,
    objects::{JIntArray, JString},
    sys::{jboolean, jint, jlong},
};
use ndk::event::Keycode;
use num_enum::FromPrimitive;

use crate::{
    AccessibilityNodeInfo, AccessibilityNodeProvider, Bundle, CallbackCtx, Configuration,
    EditorInfo, InputConnection, KeyEvent, MotionEvent, Rect, RustView, SurfaceHolder,
    bindings::org::linebender::android::rustview::{RustViewAPI, RustViewNativeInterface},
    view::{PEER_MAP, with_peer},
};

fn with_accessibility_node_provider<'local, F, T: Default>(
    env: &mut Env<'local>,
    view: RustView<'local>,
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

fn with_input_connection<'local, F, T: Default>(
    env: &mut Env<'local>,
    view: RustView<'local>,
    id: jlong,
    f: F,
) -> Result<T>
where
    F: FnOnce(&mut CallbackCtx<'_, 'local>, &mut dyn InputConnection) -> T,
{
    with_peer(env, view, id, |ctx, peer| {
        let Some(ic) = peer.as_input_connection() else {
            return T::default();
        };
        f(ctx, ic)
    })
}

/// Defines native methods whose bodies run inside `$with`, with the peer (or the part of it that
/// `$with` looks up) and its [`CallbackCtx`] bound to the given names.
macro_rules! callbacks {
    ($with:ident, |$ctx:ident, $peer:ident| $(
        fn $name:ident($($arg:ident: $ty:ty),* $(,)?) $(-> $ret:ty)? $body:block
    )*) => {
        $(
            fn $name<'local>(
                env: &mut Env<'local>,
                view: RustView<'local>,
                peer: jlong,
                $($arg: $ty,)*
            ) -> Result<callbacks!(@ret $($ret)?)> {
                $with(env, view, peer, |$ctx, $peer| $body)
            }
        )*
    };
    (@ret) => { () };
    (@ret $ret:ty) => { $ret };
}

impl RustViewNativeInterface for RustViewAPI {
    type Error = jni::errors::Error;

    callbacks! { with_peer, |ctx, peer|
        fn on_measure_native(width_spec: jint, height_spec: jint) -> JIntArray<'local> {
            if let Some((width, height)) = peer.on_measure(ctx, width_spec, height_spec) {
                let result = JIntArray::new(ctx.env, 2).unwrap();
                result.set_region(ctx.env, 0, &[width, height]).unwrap();
                result
            } else {
                JIntArray::null()
            }
        }

        fn on_layout_native(changed: jboolean, left: jint, top: jint, right: jint, bottom: jint) {
            peer.on_layout(ctx, changed, left, top, right, bottom);
        }

        fn on_size_changed_native(w: jint, h: jint, oldw: jint, oldh: jint) {
            peer.on_size_changed(ctx, w, h, oldw, oldh);
        }

        fn on_key_down_native(key_code: jint, event: KeyEvent<'local>) -> jboolean {
            peer.on_key_down(ctx, Keycode::from_primitive(key_code), &event)
        }

        fn on_key_up_native(key_code: jint, event: KeyEvent<'local>) -> jboolean {
            peer.on_key_up(ctx, Keycode::from_primitive(key_code), &event)
        }

        fn on_trackball_event_native(event: MotionEvent<'local>) -> jboolean {
            peer.on_trackball_event(ctx, &event)
        }

        fn on_touch_event_native(event: MotionEvent<'local>) -> jboolean {
            peer.on_touch_event(ctx, &event)
        }

        fn on_generic_motion_event_native(event: MotionEvent<'local>) -> jboolean {
            peer.on_generic_motion_event(ctx, &event)
        }

        fn on_hover_event_native(event: MotionEvent<'local>) -> jboolean {
            peer.on_hover_event(ctx, &event)
        }

        fn on_focus_changed_native(
            gain_focus: jboolean,
            direction: jint,
            previously_focused_rect: Rect<'local>,
        ) {
            peer.on_focus_changed(
                ctx,
                gain_focus,
                direction,
                (!previously_focused_rect.is_null()).then_some(&previously_focused_rect),
            );
        }

        fn on_window_focus_changed_native(has_window_focus: jboolean) {
            peer.on_window_focus_changed(ctx, has_window_focus);
        }

        fn on_attached_to_window_native() {
            peer.on_attached_to_window(ctx);
        }

        fn on_apply_window_insets_native() {
            peer.on_apply_window_insets(ctx);
        }

        fn on_window_visibility_changed_native(visibility: jint) {
            peer.on_window_visibility_changed(ctx, visibility);
        }

        fn surface_created_native(holder: SurfaceHolder<'local>) {
            peer.surface_created(ctx, &holder);
        }

        fn surface_changed_native(
            holder: SurfaceHolder<'local>,
            format: jint,
            width: jint,
            height: jint,
        ) {
            peer.surface_changed(ctx, &holder, format, width, height);
        }

        fn surface_destroyed_native(holder: SurfaceHolder<'local>) {
            peer.surface_destroyed(ctx, &holder);
        }

        fn do_frame_native(frame_time_nanos: jlong) {
            peer.do_frame(ctx, frame_time_nanos);
        }

        fn delayed_callback_native() {
            peer.delayed_callback(ctx);
        }

        fn wake_up_native() {
            peer.wake_up(ctx);
        }

        fn on_configuration_changed_native(new_config: Configuration<'local>) {
            peer.on_configuration_changed(ctx, &new_config);
        }
    }

    fn on_detached_from_window_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<()> {
        // The lock must be released before unwrapping, as a panic would poison it.
        let peer = PEER_MAP.lock().unwrap().remove(&peer);
        let peer = peer.unwrap();
        let mut peer = peer.borrow_mut();
        let mut ctx = CallbackCtx::new(env, view);
        peer.on_detached_from_window(&mut ctx);
        drop(peer);
        ctx.view.remove_frame_callback(ctx.env).unwrap();
        ctx.view.remove_delayed_callbacks(ctx.env).unwrap();
        ctx.view.remove_wake_up_callbacks(ctx.env).unwrap();
        ctx.finish();
        Ok(())
    }

    callbacks! { with_accessibility_node_provider, |ctx, anp|
        fn has_accessibility_node_provider_native() -> jboolean {
            true
        }

        fn create_accessibility_node_info_native(
            virtual_view_id: jint,
        ) -> AccessibilityNodeInfo<'local> {
            anp.create_accessibility_node_info(ctx, virtual_view_id)
        }

        fn accessibility_find_focus_native(focus_type: jint) -> AccessibilityNodeInfo<'local> {
            anp.find_focus(ctx, focus_type)
        }

        fn perform_accessibility_action_native(
            virtual_view_id: jint,
            action: jint,
            arguments: Bundle<'local>,
        ) -> jboolean {
            anp.perform_action(ctx, virtual_view_id, action, &arguments)
        }
    }

    callbacks! { with_input_connection, |ctx, ic|
        fn on_create_input_connection_native(out_attrs: EditorInfo<'local>) -> jboolean {
            ic.on_create_input_connection(ctx, &out_attrs);
            true
        }

        fn get_text_before_cursor_native(n: jint) -> JString<'local> {
            if let Some(result) = ic.text_before_cursor(ctx, n) {
                ctx.env.new_string(result).unwrap()
            } else {
                JString::null()
            }
        }

        fn get_text_after_cursor_native(n: jint) -> JString<'local> {
            if let Some(result) = ic.text_after_cursor(ctx, n) {
                ctx.env.new_string(result).unwrap()
            } else {
                JString::null()
            }
        }

        fn get_selected_text_native() -> JString<'local> {
            if let Some(result) = ic.selected_text(ctx) {
                ctx.env.new_string(result).unwrap()
            } else {
                JString::null()
            }
        }

        fn get_cursor_caps_mode_native(req_modes: jint) -> jint {
            ic.cursor_caps_mode(ctx, req_modes as u32) as jint
        }

        fn delete_surrounding_text_native(before_length: jint, after_length: jint) -> jboolean {
            ic.delete_surrounding_text(ctx, before_length, after_length)
        }

        fn delete_surrounding_text_in_code_points_native(
            before_length: jint,
            after_length: jint,
        ) -> jboolean {
            ic.delete_surrounding_text_in_code_points(ctx, before_length, after_length)
        }

        fn set_composing_text_native(text: JString<'local>, new_cursor_position: jint) -> jboolean {
            let text = text.try_to_string(ctx.env).unwrap();
            ic.set_composing_text(ctx, &text, new_cursor_position)
        }

        fn set_composing_region_native(start: jint, end: jint) -> jboolean {
            ic.set_composing_region(ctx, start, end)
        }

        fn finish_composing_text_native() -> jboolean {
            ic.finish_composing_text(ctx)
        }

        fn commit_text_native(text: JString<'local>, new_cursor_position: jint) -> jboolean {
            let text = text.try_to_string(ctx.env).unwrap();
            ic.commit_text(ctx, &text, new_cursor_position)
        }

        fn set_selection_native(start: jint, end: jint) -> jboolean {
            ic.set_selection(ctx, start, end)
        }

        fn perform_editor_action_native(editor_action: jint) -> jboolean {
            ic.perform_editor_action(ctx, editor_action)
        }

        fn perform_context_menu_action_native(id: jint) -> jboolean {
            ic.perform_context_menu_action(ctx, id)
        }

        fn begin_batch_edit_native() -> jboolean {
            ic.begin_batch_edit(ctx)
        }

        fn end_batch_edit_native() -> jboolean {
            ic.end_batch_edit(ctx)
        }

        fn input_connection_send_key_event_native(event: KeyEvent<'local>) -> jboolean {
            ic.send_key_event(ctx, &event)
        }

        fn input_connection_clear_meta_key_states_native(states: jint) -> jboolean {
            ic.clear_meta_key_states(ctx, states)
        }

        fn input_connection_report_fullscreen_mode_native(enabled: jboolean) -> jboolean {
            ic.report_fullscreen_mode(ctx, enabled)
        }

        fn request_cursor_updates_native(cursor_update_mode: jint) -> jboolean {
            ic.request_cursor_updates(ctx, cursor_update_mode)
        }

        fn close_input_connection_native() {
            ic.close_connection(ctx);
        }
    }
}
