//! A simple representation of Android `ViewConfiguration`.

use jni::{Env, errors::Error, jni_sig, jni_str, objects::JObject, strings::JNIStr, sys::jint};

use crate::sdk::android::{self, view::ViewConfiguration as SdkViewConfiguration};
use crate::util::{sdk, sdk_int};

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
        // Only used from native code, so methods called on this must be listed in
        // `consumer-rules.pro` to stop R8 from removing them.
        const COMPAT_CL: &JNIStr = jni_str!("androidx/core/view/ViewConfigurationCompat");

        let context = sdk!(env, view, android::view::View).get_context(env)?;
        let vc = SdkViewConfiguration::get(env, &context)?;
        let (vc_obj, context_obj): (&JObject, &JObject) = (vc.as_ref(), context.as_ref());

        let sdk_int = sdk_int();

        let multi_press_timeout = if sdk_int >= 31 {
            SdkViewConfiguration::get_multi_press_timeout(env)?
        } else {
            // `ViewConfiguration.DEFAULT_MULTI_PRESS_TIMEOUT`
            300
        };

        let scaled_minimum_scaling_span = if sdk_int >= 29 {
            vc.get_scaled_minimum_scaling_span(env)?
        } else {
            platform_dimension_pixel_size(env, &context, "config_minScalingSpan")?
        };

        Ok(Self {
            double_tap_timeout: SdkViewConfiguration::get_double_tap_timeout(env)?,
            long_press_timeout: SdkViewConfiguration::get_long_press_timeout(env)?,
            multi_press_timeout,
            scaled_double_tap_slop: vc.get_scaled_double_tap_slop(env)?,
            scaled_horizontal_scroll_factor: env
                .call_static_method(
                    COMPAT_CL,
                    jni_str!("getScaledHorizontalScrollFactor"),
                    jni_sig!("(Landroid/view/ViewConfiguration;Landroid/content/Context;)F"),
                    &[vc_obj.into(), context_obj.into()],
                )?
                .f()?,
            scaled_maximum_fling_velocity: vc.get_scaled_maximum_fling_velocity(env)?,
            scaled_minimum_fling_velocity: vc.get_scaled_minimum_fling_velocity(env)?,
            scaled_minimum_scaling_span,
            scaled_paging_touch_slop: vc.get_scaled_paging_touch_slop(env)?,
            scaled_scroll_bar_size: vc.get_scaled_scroll_bar_size(env)?,
            scaled_vertical_scroll_factor: env
                .call_static_method(
                    COMPAT_CL,
                    jni_str!("getScaledVerticalScrollFactor"),
                    jni_sig!("(Landroid/view/ViewConfiguration;Landroid/content/Context;)F"),
                    &[vc_obj.into(), context_obj.into()],
                )?
                .f()?,
            scroll_bar_fade_duration: SdkViewConfiguration::get_scroll_bar_fade_duration(env)?,
            scroll_default_delay: SdkViewConfiguration::get_scroll_default_delay(env)?,
            scroll_friction: SdkViewConfiguration::get_scroll_friction(env)?,
            tap_timeout: SdkViewConfiguration::get_tap_timeout(env)?,
            should_show_menu_shortcuts_when_keyboard_present: env
                .call_static_method(
                    COMPAT_CL,
                    jni_str!("shouldShowMenuShortcutsWhenKeyboardPresent"),
                    jni_sig!("(Landroid/view/ViewConfiguration;Landroid/content/Context;)Z"),
                    &[vc_obj.into(), context_obj.into()],
                )?
                .z()?,
        })
    }
}

/// Looks up a dimension by name in the platform's private resources, returning 0 if the
/// platform doesn't define it.
fn platform_dimension_pixel_size<'local>(
    env: &mut Env<'local>,
    context: &android::content::Context<'local>,
    name: &str,
) -> Result<jint, Error> {
    let resources = context.get_resources(env)?;
    let name = env.new_string(name)?;
    let def_type = env.new_string("dimen")?;
    let def_package = env.new_string("android")?;
    let id = resources.get_identifier(env, &name, &def_type, &def_package)?;
    if id == 0 {
        return Ok(0);
    }
    resources.get_dimension_pixel_size(env, id)
}
