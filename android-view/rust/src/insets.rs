use jni::sys::jint;

/// The sources of window insets (`WindowInsetsCompat.Type`), which can be combined
/// with `|`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct InsetsType(u32);

impl InsetsType {
    pub const STATUS_BARS: Self = Self(1);
    pub const NAVIGATION_BARS: Self = Self(1 << 1);
    pub const CAPTION_BAR: Self = Self(1 << 2);
    /// The input method's window: the soft keyboard.
    pub const IME: Self = Self(1 << 3);
    pub const SYSTEM_GESTURES: Self = Self(1 << 4);
    pub const MANDATORY_SYSTEM_GESTURES: Self = Self(1 << 5);
    pub const TAPPABLE_ELEMENT: Self = Self(1 << 6);
    pub const DISPLAY_CUTOUT: Self = Self(1 << 7);
    /// The status bars, navigation bars and caption bar (`WindowInsets.Type.systemBars()`).
    pub const SYSTEM_BARS: Self =
        Self(Self::STATUS_BARS.0 | Self::NAVIGATION_BARS.0 | Self::CAPTION_BAR.0);

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub(crate) const fn bits(self) -> jint {
        self.0 as jint
    }
}

impl std::ops::BitOr for InsetsType {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Distances in pixels from the edges of the window's root view, from
/// [`View::window_insets`](crate::View::window_insets).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Insets {
    pub left: jint,
    pub top: jint,
    pub right: jint,
    pub bottom: jint,
}
