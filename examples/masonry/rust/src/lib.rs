// Copyright 2024 the Xilem Authors
// SPDX-License-Identifier: Apache-2.0

#![deny(unsafe_op_in_unsafe_fn)]

use android_view::{
    jni::{
        self, EnvUnowned, JavaVM,
        errors::ThrowRuntimeExAndDefault,
        jni_str,
        sys::{JNI_VERSION_1_6, JavaVM as RawJavaVM, jint, jlong},
    },
    *,
};
use masonry::{
    core::{ErasedAction, NewWidget, PropertySet, Widget, WidgetId, WidgetTag},
    layout::Length,
    properties::{Padding, types::CrossAxisAlignment},
    theme::default_property_set,
    widgets::{Button, ButtonPress, Flex, Label, Portal, TextAction, TextArea, TextInput},
};
use masonry_android::{AppDriver, DriverCtx};
use std::{ffi::c_void, sync::Arc};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

const TEXT_INPUT_TAG: WidgetTag<TextInput> = WidgetTag::named("text-input");
const LIST_TAG: WidgetTag<Flex> = WidgetTag::named("list");
const WIDGET_SPACING: Length = Length::const_px(5.0);

struct Driver {
    next_task: String,
}

impl AppDriver for Driver {
    fn on_action(&mut self, ctx: &mut DriverCtx<'_>, _widget_id: WidgetId, action: ErasedAction) {
        if action.is::<ButtonPress>() {
            let render_root = ctx.render_root();
            render_root.edit_widget_with_tag(TEXT_INPUT_TAG, |mut text_input| {
                let mut text_area = TextInput::text_mut(&mut text_input);
                TextArea::reset_text(&mut text_area, "");
            });
            render_root.edit_widget_with_tag(LIST_TAG, |mut list| {
                Flex::add_fixed(&mut list, Label::new(self.next_task.clone()).prepare());
            });
        } else if action.is::<TextAction>() {
            let action = action.downcast::<TextAction>().unwrap();
            match *action {
                TextAction::Changed(new_text) => {
                    self.next_task = new_text.clone();
                }
                TextAction::Entered(_) | TextAction::Cancelled => {}
            }
        }
    }
}

fn make_widget_tree() -> impl Widget {
    let text_input = NewWidget::new(TextInput::new("")).with_tag(TEXT_INPUT_TAG);
    let button = NewWidget::new(Button::with_text("Add task"));
    let list = Flex::column().cross_axis_alignment(CrossAxisAlignment::Start);

    Flex::column()
        .with_fixed(
            NewWidget::new(Flex::row().with(text_input, 1.0).with_fixed(button))
                .with_props(PropertySet::new().with(Padding::all(WIDGET_SPACING))),
        )
        .with_fixed_spacer(WIDGET_SPACING)
        .with(
            NewWidget::new(Portal::new(NewWidget::new(list).with_tag(LIST_TAG))),
            1.0,
        )
}

extern "system" fn new_view_peer<'local>(
    mut env: EnvUnowned<'local>,
    _view: RustView<'local>,
    context: Context<'local>,
) -> jlong {
    env.with_env(|env| -> jni::errors::Result<jlong> {
        Ok(masonry_android::new_view_peer(
            env,
            &context,
            NewWidget::new(make_widget_tree()).erased(),
            Driver {
                next_task: String::new(),
            },
            Arc::new(default_property_set()),
        ))
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

/// Symbol run at JNI load time.
///
/// # Safety
/// There is no alternative, interacting with JNI is always unsafe at some level.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn JNI_OnLoad(vm: *mut RawJavaVM, _: *mut c_void) -> jint {
    // This will try to create a "log" logger, and error because one was already created above
    // We therefore ignore the error
    // Ideally, we'd only ignore the SetLoggerError, but the only way that's possible is to inspect
    // `Debug/Display` on the TryInitError, which is awful.
    let _ = tracing_subscriber::registry()
        .with(tracing_android_trace::AndroidTraceLayer::new())
        .try_init();

    let vm = unsafe { JavaVM::from_raw(vm) };
    vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        register_view_class(
            env,
            jni_str!(jni = jni, "org/linebender/android/masonrydemo/DemoView"),
            new_view_peer,
        );
        Ok(())
    })
    .unwrap();
    JNI_VERSION_1_6
}
