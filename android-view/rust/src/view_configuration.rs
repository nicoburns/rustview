//! A simple representation of Android `ViewConfiguration`.

use jni::{Env, errors::Error, jni_sig, jni_str, objects::JObject, strings::JNIStr, sys::jint};

use crate::util::sdk_int;

/// A representation of Android `ViewConfiguration`.
///
/// This is a plain struct, and only contains non-deprecated values
/// available on API level 33 and below. On devices which are too old to
/// provide a value, the closest equivalent is used.
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct ViewConfiguration {
    /// Milliseconds between the first tap's up event and the
    /// subsequent tap's down event to detect a double tap.
    pub double_tap_timeout: i32,
    /// Milliseconds for a press to become a long press.
    pub long_press_timeout: i32,
    /// Milliseconds between a tap's up event and a subsequent
    /// tap's down event such that the subsequent tap is counted
    /// part of the same multi-tap sequence.
    pub multi_press_timeout: i32,
    /// Maximum pixels between a tap and a subsequent tap
    /// such that the subsequent tap can be counted as part of
    /// the same multi-tap sequence.
    pub scaled_double_tap_slop: i32,
    /// Scaling factor for the horizontal scroll axis value during
    /// `MotionAction::Scroll` for the number of pixels to scroll.
    pub scaled_horizontal_scroll_factor: f32,
    /// Maximum velocity, in pixels per second, to initiate a fling.
    pub scaled_maximum_fling_velocity: i32,
    /// Minimum velocity, in pixels per second, to initiate a fling.
    pub scaled_minimum_fling_velocity: i32,
    /// Minimum distance in pixels between touches before a gesture
    /// can be interpreted as scaling.
    pub scaled_minimum_scaling_span: i32,
    /// Pixels a touch can travel before a touch can be interpreted
    /// as a paging gesture.
    pub scaled_paging_touch_slop: i32,
    /// Perpendicular size of the scroll bar in pixels.
    pub scaled_scroll_bar_size: i32,
    /// Scaling factor for the vertical scroll axis value during
    /// `MotionAction::Scroll` for the number of pixels to scroll.
    pub scaled_vertical_scroll_factor: f32,
    /// Millisecond duration of the fade for inactive scrollbars.
    pub scroll_bar_fade_duration: i32,
    /// Milliseconds before inactive scrollbars begin to fade out.
    pub scroll_default_delay: i32,
    /// Friction factor for fling scrolls.
    pub scroll_friction: f32,
    /// Milliseconds to wait before deciding if a stationary touch
    /// is for a tap or for a tap.
    pub tap_timeout: i32,
    /// `true` when menus should display keyboard shortcut hints.
    pub should_show_menu_shortcuts_when_keyboard_present: bool,
}

impl ViewConfiguration {
    pub fn new<'local>(view: &JObject<'local>, env: &mut Env<'local>) -> Self {
        Self::try_new(view, env).unwrap_or_default()
    }

    fn try_new<'local>(view: &JObject<'local>, env: &mut Env<'local>) -> Result<Self, Error> {
        const CL: &JNIStr = jni_str!("android/view/ViewConfiguration");
        // Only used from native code, so methods called on this must be listed in
        // `consumer-rules.pro` to stop R8 from removing them.
        const COMPAT_CL: &JNIStr = jni_str!("androidx/core/view/ViewConfigurationCompat");

        let context = env
            .call_method(
                view,
                jni_str!("getContext"),
                jni_sig!("()Landroid/content/Context;"),
                &[],
            )?
            .l()?;

        let vc = env
            .call_static_method(
                CL,
                jni_str!("get"),
                jni_sig!("(Landroid/content/Context;)Landroid/view/ViewConfiguration;"),
                &[(&context).into()],
            )?
            .l()?;

        let sdk_int = sdk_int(env);

        let multi_press_timeout = if sdk_int >= 31 {
            env.call_static_method(CL, jni_str!("getMultiPressTimeout"), jni_sig!("()I"), &[])?
                .i()?
        } else {
            // `ViewConfiguration.DEFAULT_MULTI_PRESS_TIMEOUT`
            300
        };

        let scaled_minimum_scaling_span = if sdk_int >= 29 {
            env.call_method(
                &vc,
                jni_str!("getScaledMinimumScalingSpan"),
                jni_sig!("()I"),
                &[],
            )?
            .i()?
        } else {
            platform_dimension_pixel_size(env, &context, "config_minScalingSpan")?
        };

        Ok(Self {
            double_tap_timeout: env
                .call_static_method(CL, jni_str!("getDoubleTapTimeout"), jni_sig!("()I"), &[])?
                .i()?,
            long_press_timeout: env
                .call_static_method(CL, jni_str!("getLongPressTimeout"), jni_sig!("()I"), &[])?
                .i()?,
            multi_press_timeout,
            scaled_double_tap_slop: env
                .call_method(
                    &vc,
                    jni_str!("getScaledDoubleTapSlop"),
                    jni_sig!("()I"),
                    &[],
                )?
                .i()?,
            scaled_horizontal_scroll_factor: env
                .call_static_method(
                    COMPAT_CL,
                    jni_str!("getScaledHorizontalScrollFactor"),
                    jni_sig!("(Landroid/view/ViewConfiguration;Landroid/content/Context;)F"),
                    &[(&vc).into(), (&context).into()],
                )?
                .f()?,
            scaled_maximum_fling_velocity: env
                .call_method(
                    &vc,
                    jni_str!("getScaledMaximumFlingVelocity"),
                    jni_sig!("()I"),
                    &[],
                )?
                .i()?,
            scaled_minimum_fling_velocity: env
                .call_method(
                    &vc,
                    jni_str!("getScaledMinimumFlingVelocity"),
                    jni_sig!("()I"),
                    &[],
                )?
                .i()?,
            scaled_minimum_scaling_span,
            scaled_paging_touch_slop: env
                .call_method(
                    &vc,
                    jni_str!("getScaledPagingTouchSlop"),
                    jni_sig!("()I"),
                    &[],
                )?
                .i()?,
            scaled_scroll_bar_size: env
                .call_method(
                    &vc,
                    jni_str!("getScaledScrollBarSize"),
                    jni_sig!("()I"),
                    &[],
                )?
                .i()?,
            scaled_vertical_scroll_factor: env
                .call_static_method(
                    COMPAT_CL,
                    jni_str!("getScaledVerticalScrollFactor"),
                    jni_sig!("(Landroid/view/ViewConfiguration;Landroid/content/Context;)F"),
                    &[(&vc).into(), (&context).into()],
                )?
                .f()?,
            scroll_bar_fade_duration: env
                .call_static_method(
                    CL,
                    jni_str!("getScrollBarFadeDuration"),
                    jni_sig!("()I"),
                    &[],
                )?
                .i()?,
            scroll_default_delay: env
                .call_static_method(CL, jni_str!("getScrollDefaultDelay"), jni_sig!("()I"), &[])?
                .i()?,
            scroll_friction: env
                .call_static_method(CL, jni_str!("getScrollFriction"), jni_sig!("()F"), &[])?
                .f()?,
            tap_timeout: env
                .call_static_method(CL, jni_str!("getTapTimeout"), jni_sig!("()I"), &[])?
                .i()?,
            should_show_menu_shortcuts_when_keyboard_present: env
                .call_static_method(
                    COMPAT_CL,
                    jni_str!("shouldShowMenuShortcutsWhenKeyboardPresent"),
                    jni_sig!("(Landroid/view/ViewConfiguration;Landroid/content/Context;)Z"),
                    &[(&vc).into(), (&context).into()],
                )?
                .z()?,
        })
    }
}

/// Looks up a dimension by name in the platform's private resources, returning 0 if the
/// platform doesn't define it.
fn platform_dimension_pixel_size<'local>(
    env: &mut Env<'local>,
    context: &JObject<'local>,
    name: &str,
) -> Result<jint, Error> {
    let resources = env
        .call_method(
            context,
            jni_str!("getResources"),
            jni_sig!("()Landroid/content/res/Resources;"),
            &[],
        )?
        .l()?;
    let name = env.new_string(name)?;
    let def_type = env.new_string("dimen")?;
    let def_package = env.new_string("android")?;
    let id = env
        .call_method(
            &resources,
            jni_str!("getIdentifier"),
            jni_sig!("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I"),
            &[(&name).into(), (&def_type).into(), (&def_package).into()],
        )?
        .i()?;
    if id == 0 {
        return Ok(0);
    }
    env.call_method(
        &resources,
        jni_str!("getDimensionPixelSize"),
        jni_sig!("(I)I"),
        &[id.into()],
    )?
    .i()
}
