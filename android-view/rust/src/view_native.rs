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

impl RustViewNativeInterface for RustViewAPI {
    type Error = jni::errors::Error;

    fn on_measure_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        width_spec: jint,
        height_spec: jint,
    ) -> Result<JIntArray<'local>> {
        with_peer(env, view, peer, |ctx, peer| {
            if let Some((width, height)) = peer.on_measure(ctx, width_spec, height_spec) {
                let result = JIntArray::new(ctx.env, 2).unwrap();
                result.set_region(ctx.env, 0, &[width, height]).unwrap();
                result
            } else {
                JIntArray::null()
            }
        })
    }

    fn on_layout_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        changed: jboolean,
        left: jint,
        top: jint,
        right: jint,
        bottom: jint,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_layout(ctx, changed, left, top, right, bottom);
        })
    }

    fn on_size_changed_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        w: jint,
        h: jint,
        oldw: jint,
        oldh: jint,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_size_changed(ctx, w, h, oldw, oldh);
        })
    }

    fn on_key_down_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        key_code: jint,
        event: KeyEvent<'local>,
    ) -> Result<jboolean> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_key_down(ctx, Keycode::from_primitive(key_code), &event)
        })
    }

    fn on_key_up_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        key_code: jint,
        event: KeyEvent<'local>,
    ) -> Result<jboolean> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_key_up(ctx, Keycode::from_primitive(key_code), &event)
        })
    }

    fn on_trackball_event_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        event: MotionEvent<'local>,
    ) -> Result<jboolean> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_trackball_event(ctx, &event)
        })
    }

    fn on_touch_event_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        event: MotionEvent<'local>,
    ) -> Result<jboolean> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_touch_event(ctx, &event)
        })
    }

    fn on_generic_motion_event_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        event: MotionEvent<'local>,
    ) -> Result<jboolean> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_generic_motion_event(ctx, &event)
        })
    }

    fn on_hover_event_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        event: MotionEvent<'local>,
    ) -> Result<jboolean> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_hover_event(ctx, &event)
        })
    }

    fn on_focus_changed_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        gain_focus: jboolean,
        direction: jint,
        previously_focused_rect: Rect<'local>,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_focus_changed(
                ctx,
                gain_focus,
                direction,
                (!previously_focused_rect.is_null()).then_some(&previously_focused_rect),
            );
        })
    }

    fn on_window_focus_changed_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        has_window_focus: jboolean,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_window_focus_changed(ctx, has_window_focus);
        })
    }

    fn on_attached_to_window_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_attached_to_window(ctx);
        })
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

    fn on_apply_window_insets_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_apply_window_insets(ctx);
        })
    }

    fn on_window_visibility_changed_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        visibility: jint,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_window_visibility_changed(ctx, visibility);
        })
    }

    fn surface_created_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        holder: SurfaceHolder<'local>,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.surface_created(ctx, &holder);
        })
    }

    fn surface_changed_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        holder: SurfaceHolder<'local>,
        format: jint,
        width: jint,
        height: jint,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.surface_changed(ctx, &holder, format, width, height);
        })
    }

    fn surface_destroyed_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        holder: SurfaceHolder<'local>,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.surface_destroyed(ctx, &holder);
        })
    }

    fn do_frame_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        frame_time_nanos: jlong,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.do_frame(ctx, frame_time_nanos);
        })
    }

    fn delayed_callback_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.delayed_callback(ctx);
        })
    }

    fn wake_up_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.wake_up(ctx);
        })
    }

    fn on_configuration_changed_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        new_config: Configuration<'local>,
    ) -> Result<()> {
        with_peer(env, view, peer, |ctx, peer| {
            peer.on_configuration_changed(ctx, &new_config);
        })
    }

    fn has_accessibility_node_provider_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<jboolean> {
        with_accessibility_node_provider(env, view, peer, |_ctx, _anp| true)
    }

    fn create_accessibility_node_info_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        virtual_view_id: jint,
    ) -> Result<AccessibilityNodeInfo<'local>> {
        with_accessibility_node_provider(env, view, peer, |ctx, anp| {
            anp.create_accessibility_node_info(ctx, virtual_view_id)
        })
    }

    fn accessibility_find_focus_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        focus_type: jint,
    ) -> Result<AccessibilityNodeInfo<'local>> {
        with_accessibility_node_provider(env, view, peer, |ctx, anp| {
            anp.find_focus(ctx, focus_type)
        })
    }

    fn perform_accessibility_action_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        virtual_view_id: jint,
        action: jint,
        arguments: Bundle<'local>,
    ) -> Result<jboolean> {
        with_accessibility_node_provider(env, view, peer, |ctx, anp| {
            anp.perform_action(ctx, virtual_view_id, action, &arguments)
        })
    }

    fn on_create_input_connection_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        out_attrs: EditorInfo<'local>,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.on_create_input_connection(ctx, &out_attrs);
            true
        })
    }

    fn get_text_before_cursor_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        n: jint,
    ) -> Result<JString<'local>> {
        with_input_connection(env, view, peer, |ctx, ic| {
            if let Some(result) = ic.text_before_cursor(ctx, n) {
                ctx.env.new_string(result).unwrap()
            } else {
                JString::null()
            }
        })
    }

    fn get_text_after_cursor_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        n: jint,
    ) -> Result<JString<'local>> {
        with_input_connection(env, view, peer, |ctx, ic| {
            if let Some(result) = ic.text_after_cursor(ctx, n) {
                ctx.env.new_string(result).unwrap()
            } else {
                JString::null()
            }
        })
    }

    fn get_selected_text_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<JString<'local>> {
        with_input_connection(env, view, peer, |ctx, ic| {
            if let Some(result) = ic.selected_text(ctx) {
                ctx.env.new_string(result).unwrap()
            } else {
                JString::null()
            }
        })
    }

    fn get_cursor_caps_mode_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        req_modes: jint,
    ) -> Result<jint> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.cursor_caps_mode(ctx, req_modes as u32) as jint
        })
    }

    fn delete_surrounding_text_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        before_length: jint,
        after_length: jint,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.delete_surrounding_text(ctx, before_length, after_length)
        })
    }

    fn delete_surrounding_text_in_code_points_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        before_length: jint,
        after_length: jint,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.delete_surrounding_text_in_code_points(ctx, before_length, after_length)
        })
    }

    fn set_composing_text_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        text: JString<'local>,
        new_cursor_position: jint,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            let text = text.try_to_string(ctx.env).unwrap();
            ic.set_composing_text(ctx, &text, new_cursor_position)
        })
    }

    fn set_composing_region_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        start: jint,
        end: jint,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.set_composing_region(ctx, start, end)
        })
    }

    fn finish_composing_text_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| ic.finish_composing_text(ctx))
    }

    fn commit_text_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        text: JString<'local>,
        new_cursor_position: jint,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            let text = text.try_to_string(ctx.env).unwrap();
            ic.commit_text(ctx, &text, new_cursor_position)
        })
    }

    fn set_selection_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        start: jint,
        end: jint,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| ic.set_selection(ctx, start, end))
    }

    fn perform_editor_action_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        editor_action: jint,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.perform_editor_action(ctx, editor_action)
        })
    }

    fn perform_context_menu_action_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        id: jint,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.perform_context_menu_action(ctx, id)
        })
    }

    fn begin_batch_edit_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| ic.begin_batch_edit(ctx))
    }

    fn end_batch_edit_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| ic.end_batch_edit(ctx))
    }

    fn input_connection_send_key_event_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        event: KeyEvent<'local>,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| ic.send_key_event(ctx, &event))
    }

    fn input_connection_clear_meta_key_states_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        states: jint,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.clear_meta_key_states(ctx, states)
        })
    }

    fn input_connection_report_fullscreen_mode_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        enabled: jboolean,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.report_fullscreen_mode(ctx, enabled)
        })
    }

    fn request_cursor_updates_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
        cursor_update_mode: jint,
    ) -> Result<jboolean> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.request_cursor_updates(ctx, cursor_update_mode)
        })
    }

    fn close_input_connection_native<'local>(
        env: &mut Env<'local>,
        view: RustView<'local>,
        peer: jlong,
    ) -> Result<()> {
        with_input_connection(env, view, peer, |ctx, ic| {
            ic.close_connection(ctx);
        })
    }
}
