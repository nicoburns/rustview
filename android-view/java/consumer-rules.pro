# Used from native code by `RustView` in the android-view crate.
-keepclassmembers class org.linebender.android.rustview.RustView {
    void postFrameCallback();
    void removeFrameCallback();
    boolean postDelayed(long);
    boolean removeDelayedCallbacks();
    android.view.inputmethod.InputMethodManager mInputMethodManager;
    void postWakeUp();
    void removeWakeUpCallbacks();
    static boolean windowInsets(android.view.View, int, int[]);
    static boolean windowInsetsVisible(android.view.View, int);
}

# Called from native code by `ViewConfiguration` in the android-view crate.
-keep class androidx.core.view.ViewConfigurationCompat {
    public static float getScaledHorizontalScrollFactor(android.view.ViewConfiguration, android.content.Context);
    public static float getScaledVerticalScrollFactor(android.view.ViewConfiguration, android.content.Context);
    public static boolean shouldShowMenuShortcutsWhenKeyboardPresent(android.view.ViewConfiguration, android.content.Context);
}
