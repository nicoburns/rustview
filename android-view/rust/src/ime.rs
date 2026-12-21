use jni::{
    Env,
    errors::Result,
    jni_sig, jni_str,
    objects::{JObject, JString},
    sys::{jboolean, jint, jlong},
};
use std::borrow::Cow;

use crate::{binder::*, callback_ctx::*, events::KeyEvent, util::impl_reference, view::*};

pub const INPUT_TYPE_MASK_CLASS: u32 = 0x0000000f;
pub const INPUT_TYPE_MASK_VARIATION: u32 = 0x00000ff0;
pub const INPUT_TYPE_MASK_FLAGS: u32 = 0x00fff000;
pub const INPUT_TYPE_NULL: u32 = 0x00000000;
pub const INPUT_TYPE_CLASS_TEXT: u32 = 0x00000001;
pub const INPUT_TYPE_TEXT_FLAG_CAP_CHARACTERS: u32 = 0x00001000;
pub const INPUT_TYPE_TEXT_FLAG_CAP_WORDS: u32 = 0x00002000;
pub const INPUT_TYPE_TEXT_FLAG_CAP_SENTENCES: u32 = 0x00004000;
pub const INPUT_TYPE_TEXT_FLAG_AUTO_CORRECT: u32 = 0x00008000;
pub const INPUT_TYPE_TEXT_FLAG_AUTO_COMPLETE: u32 = 0x00010000;
pub const INPUT_TYPE_TEXT_FLAG_MULTI_LINE: u32 = 0x00020000;
pub const INPUT_TYPE_TEXT_FLAG_IME_MULTI_LINE: u32 = 0x00040000;
pub const INPUT_TYPE_TEXT_FLAG_NO_SUGGESTIONS: u32 = 0x00080000;
pub const INPUT_TYPE_TEXT_FLAG_ENABLE_TEXT_CONVERSION_SUGGESTIONS: u32 = 0x00100000;
pub const INPUT_TYPE_TEXT_VARIATION_NORMAL: u32 = 0x00000000;
pub const INPUT_TYPE_TEXT_VARIATION_URI: u32 = 0x00000010;
pub const INPUT_TYPE_TEXT_VARIATION_EMAIL_ADDRESS: u32 = 0x00000020;
pub const INPUT_TYPE_TEXT_VARIATION_EMAIL_SUBJECT: u32 = 0x00000030;
pub const INPUT_TYPE_TEXT_VARIATION_SHORT_MESSAGE: u32 = 0x00000040;
pub const INPUT_TYPE_TEXT_VARIATION_LONG_MESSAGE: u32 = 0x00000050;
pub const INPUT_TYPE_TEXT_VARIATION_PERSON_NAME: u32 = 0x00000060;
pub const INPUT_TYPE_TEXT_VARIATION_POSTAL_ADDRESS: u32 = 0x00000070;
pub const INPUT_TYPE_TEXT_VARIATION_PASSWORD: u32 = 0x00000080;
pub const INPUT_TYPE_TEXT_VARIATION_VISIBLE_PASSWORD: u32 = 0x00000090;
pub const INPUT_TYPE_TEXT_VARIATION_WEB_EDIT_TEXT: u32 = 0x000000a0;
pub const INPUT_TYPE_TEXT_VARIATION_FILTER: u32 = 0x000000b0;
pub const INPUT_TYPE_TEXT_VARIATION_PHONETIC: u32 = 0x000000c0;
pub const INPUT_TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS: u32 = 0x000000d0;
pub const INPUT_TYPE_TEXT_VARIATION_WEB_PASSWORD: u32 = 0x000000e0;
pub const INPUT_TYPE_CLASS_NUMBER: u32 = 0x00000002;
pub const INPUT_TYPE_NUMBER_FLAG_SIGNED: u32 = 0x00001000;
pub const INPUT_TYPE_NUMBER_FLAG_DECIMAL: u32 = 0x00002000;
pub const INPUT_TYPE_NUMBER_VARIATION_NORMAL: u32 = 0x00000000;
pub const INPUT_TYPE_NUMBER_VARIATION_PASSWORD: u32 = 0x00000010;
pub const INPUT_TYPE_CLASS_PHONE: u32 = 0x00000003;
pub const INPUT_TYPE_CLASS_DATETIME: u32 = 0x00000004;
pub const INPUT_TYPE_DATETIME_VARIATION_NORMAL: u32 = 0x00000000;
pub const INPUT_TYPE_DATETIME_VARIATION_DATE: u32 = 0x00000010;
pub const INPUT_TYPE_DATETIME_VARIATION_TIME: u32 = 0x00000020;

pub const IME_FLAG_NO_PERSONALIZED_LEARNING: u32 = 0x1000000;
pub const IME_FLAG_NO_FULLSCREEN: u32 = 0x2000000;
pub const IME_FLAG_NAVIGATE_PREVIOUS: u32 = 0x4000000;
pub const IME_FLAG_NAVIGATE_NEXT: u32 = 0x8000000;
pub const IME_FLAG_NO_EXTRACT_UI: u32 = 0x10000000;
pub const IME_FLAG_NO_ACCESSORY_ACTION: u32 = 0x20000000;
pub const IME_FLAG_NO_ENTER_ACTION: u32 = 0x40000000;
pub const IME_FLAG_FORCE_ASCII: u32 = 0x80000000;

pub const CAP_MODE_CHARACTERS: u32 = INPUT_TYPE_TEXT_FLAG_CAP_CHARACTERS;
pub const CAP_MODE_WORDS: u32 = INPUT_TYPE_TEXT_FLAG_CAP_WORDS;
pub const CAP_MODE_SENTENCES: u32 = INPUT_TYPE_TEXT_FLAG_CAP_SENTENCES;

#[repr(transparent)]
pub struct InputMethodManager<'local>(pub JObject<'local>);

impl<'local> InputMethodManager<'local> {
    pub fn show_soft_input(&self, env: &mut Env<'local>, view: &View<'local>, flags: jint) -> bool {
        env.call_method(
            &self.0,
            jni_str!("showSoftInput"),
            jni_sig!("(Landroid/view/View;I)Z"),
            &[(&view.0).into(), flags.into()],
        )
        .unwrap()
        .z()
        .unwrap()
    }

    pub fn hide_soft_input_from_window(
        &self,
        env: &mut Env<'local>,
        window_token: &IBinder<'local>,
        flags: jint,
    ) -> bool {
        env.call_method(
            &self.0,
            jni_str!("hideSoftInputFromWindow"),
            jni_sig!("(Landroid/os/IBinder;I)Z"),
            &[(&window_token.0).into(), flags.into()],
        )
        .unwrap()
        .z()
        .unwrap()
    }

    pub fn restart_input(&self, env: &mut Env<'local>, view: &View<'local>) {
        env.call_method(
            &self.0,
            jni_str!("restartInput"),
            jni_sig!("(Landroid/view/View;)V"),
            &[(&view.0).into()],
        )
        .unwrap()
        .v()
        .unwrap();
    }

    pub fn update_selection(
        &self,
        env: &mut Env<'local>,
        view: &View<'local>,
        sel_start: jint,
        sel_end: jint,
        candidates_start: jint,
        candidates_end: jint,
    ) {
        env.call_method(
            &self.0,
            jni_str!("updateSelection"),
            jni_sig!("(Landroid/view/View;IIII)V"),
            &[
                (&view.0).into(),
                sel_start.into(),
                sel_end.into(),
                candidates_start.into(),
                candidates_end.into(),
            ],
        )
        .unwrap()
        .v()
        .unwrap();
    }
}

#[repr(transparent)]
pub struct EditorInfo<'local>(pub JObject<'local>);

impl_reference!(EditorInfo, "android.view.inputmethod.EditorInfo");

impl<'local> EditorInfo<'local> {
    pub fn set_input_type(&self, env: &mut Env<'local>, value: u32) {
        env.set_field(
            &self.0,
            jni_str!("inputType"),
            jni_sig!("I"),
            (value as jint).into(),
        )
        .unwrap();
    }

    pub fn set_ime_options(&self, env: &mut Env<'local>, value: u32) {
        env.set_field(
            &self.0,
            jni_str!("imeOptions"),
            jni_sig!("I"),
            (value as jint).into(),
        )
        .unwrap();
    }

    pub fn set_initial_sel_start(&self, env: &mut Env<'local>, value: jint) {
        env.set_field(
            &self.0,
            jni_str!("initialSelStart"),
            jni_sig!("I"),
            value.into(),
        )
        .unwrap();
    }

    pub fn set_initial_sel_end(&self, env: &mut Env<'local>, value: jint) {
        env.set_field(
            &self.0,
            jni_str!("initialSelEnd"),
            jni_sig!("I"),
            value.into(),
        )
        .unwrap();
    }

    pub fn set_initial_caps_mode(&self, env: &mut Env<'local>, value: u32) {
        env.set_field(
            &self.0,
            jni_str!("initialCapsMode"),
            jni_sig!("I"),
            (value as jint).into(),
        )
        .unwrap();
    }
}

#[allow(unused_variables)]
pub trait InputConnection {
    fn on_create_input_connection<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        out_attrs: &EditorInfo<'local>,
    );

    fn text_before_cursor<'slf>(
        &'slf mut self,
        ctx: &mut CallbackCtx,
        n: jint,
    ) -> Option<Cow<'slf, str>>;
    // TODO: styled version

    fn text_after_cursor<'slf>(
        &'slf mut self,
        ctx: &mut CallbackCtx,
        n: jint,
    ) -> Option<Cow<'slf, str>>;
    // TODO: styled version

    fn selected_text<'slf>(&'slf mut self, ctx: &mut CallbackCtx) -> Option<Cow<'slf, str>>;
    // TODO: styled version

    fn cursor_caps_mode(&mut self, ctx: &mut CallbackCtx, req_modes: u32) -> u32;

    // TODO: Do we need to bind getExtractedText? Gio's InputConnection
    // just returns null.

    fn delete_surrounding_text(
        &mut self,
        ctx: &mut CallbackCtx,
        before_length: jint,
        after_length: jint,
    ) -> bool;

    fn delete_surrounding_text_in_code_points(
        &mut self,
        ctx: &mut CallbackCtx,
        before_length: jint,
        after_length: jint,
    ) -> bool;

    fn set_composing_text(
        &mut self,
        ctx: &mut CallbackCtx,
        text: &str,
        new_cursor_position: jint,
    ) -> bool;
    // TODO: styled version

    fn set_composing_region(&mut self, ctx: &mut CallbackCtx, start: jint, end: jint) -> bool;

    fn finish_composing_text(&mut self, ctx: &mut CallbackCtx) -> bool;

    fn commit_text(
        &mut self,
        ctx: &mut CallbackCtx,
        text: &str,
        new_cursor_position: jint,
    ) -> bool {
        self.set_composing_text(ctx, text, new_cursor_position) && self.finish_composing_text(ctx)
    }
    // TODO: styled version

    // TODO: Do we need to bind commitCompletion or commitCoorrection?
    // Gio's InputConnection just returns false for both.

    fn set_selection(&mut self, ctx: &mut CallbackCtx, start: jint, end: jint) -> bool;

    fn perform_editor_action(&mut self, ctx: &mut CallbackCtx, editor_action: jint) -> bool;

    fn perform_context_menu_action(&mut self, ctx: &mut CallbackCtx, id: jint) -> bool {
        false
    }

    fn begin_batch_edit(&mut self, ctx: &mut CallbackCtx) -> bool;

    fn end_batch_edit(&mut self, ctx: &mut CallbackCtx) -> bool;

    fn send_key_event<'local>(
        &mut self,
        ctx: &mut CallbackCtx<'_, 'local>,
        event: &KeyEvent<'local>,
    ) -> bool;

    fn clear_meta_key_states(&mut self, ctx: &mut CallbackCtx, states: jint) -> bool {
        false
    }

    fn report_fullscreen_mode(&mut self, ctx: &mut CallbackCtx, enabled: bool) -> bool {
        false
    }

    // TODO: Do we need to bind performPrivateCommand? Gio's InputConnection
    // just returns false.

    fn request_cursor_updates(&mut self, ctx: &mut CallbackCtx, cursor_update_mode: jint) -> bool;

    fn close_connection(&mut self, ctx: &mut CallbackCtx) {}

    // TODO: Do we need to bind commitContent? Gio's InputConnection
    // just returns false.
}

fn with_input_connection<'local, F, T: Default>(
    env: &mut Env<'local>,
    view: View<'local>,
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

pub(crate) fn on_create_input_connection_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    out_attrs: EditorInfo<'local>,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.on_create_input_connection(ctx, &out_attrs);
        true
    })
}

pub(crate) fn get_text_before_cursor_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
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

pub(crate) fn get_text_after_cursor_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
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

pub(crate) fn get_selected_text_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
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

pub(crate) fn get_cursor_caps_mode_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    req_modes: jint,
) -> Result<jint> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.cursor_caps_mode(ctx, req_modes as u32) as jint
    })
}

pub(crate) fn delete_surrounding_text_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    before_length: jint,
    after_length: jint,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.delete_surrounding_text(ctx, before_length, after_length)
    })
}

pub(crate) fn delete_surrounding_text_in_code_points_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    before_length: jint,
    after_length: jint,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.delete_surrounding_text_in_code_points(ctx, before_length, after_length)
    })
}

pub(crate) fn set_composing_text_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    text: JString<'local>,
    new_cursor_position: jint,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        let text = text.try_to_string(ctx.env).unwrap();
        ic.set_composing_text(ctx, &text, new_cursor_position)
    })
}

pub(crate) fn set_composing_region_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    start: jint,
    end: jint,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.set_composing_region(ctx, start, end)
    })
}

pub(crate) fn finish_composing_text_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| ic.finish_composing_text(ctx))
}

pub(crate) fn commit_text_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    text: JString<'local>,
    new_cursor_position: jint,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        let text = text.try_to_string(ctx.env).unwrap();
        ic.commit_text(ctx, &text, new_cursor_position)
    })
}

pub(crate) fn set_selection_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    start: jint,
    end: jint,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| ic.set_selection(ctx, start, end))
}

pub(crate) fn perform_editor_action_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    editor_action: jint,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.perform_editor_action(ctx, editor_action)
    })
}

pub(crate) fn perform_context_menu_action_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    id: jint,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.perform_context_menu_action(ctx, id)
    })
}

pub(crate) fn begin_batch_edit_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| ic.begin_batch_edit(ctx))
}

pub(crate) fn end_batch_edit_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| ic.end_batch_edit(ctx))
}

pub(crate) fn input_connection_send_key_event_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    event: KeyEvent<'local>,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| ic.send_key_event(ctx, &event))
}

pub(crate) fn input_connection_clear_meta_key_states_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    states: jint,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.clear_meta_key_states(ctx, states)
    })
}

pub(crate) fn input_connection_report_fullscreen_mode_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    enabled: jboolean,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.report_fullscreen_mode(ctx, enabled)
    })
}

pub(crate) fn request_cursor_updates_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
    cursor_update_mode: jint,
) -> Result<jboolean> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.request_cursor_updates(ctx, cursor_update_mode)
    })
}

pub(crate) fn close_input_connection_native<'local>(
    env: &mut Env<'local>,
    view: View<'local>,
    peer: jlong,
) -> Result<()> {
    with_input_connection(env, view, peer, |ctx, ic| {
        ic.close_connection(ctx);
    })
}

pub fn caps_mode(env: &mut Env, text: &str, off: usize, req_modes: u32) -> u32 {
    let text = env.new_string(text).unwrap();
    env.call_static_method(
        jni_str!("android/text/TextUtils"),
        jni_str!("getCapsMode"),
        jni_sig!("(Ljava/lang/CharSequence;II)I"),
        &[
            (&text).into(),
            (off as jint).into(),
            (req_modes as jint).into(),
        ],
    )
    .unwrap()
    .i()
    .unwrap() as u32
}
