# Called from native code by `View` in the android-view crate.
-keepclassmembers class org.linebender.android.rustview.RustView {
    void postFrameCallback();
    void removeFrameCallback();
    boolean postDelayed(long);
    boolean removeDelayedCallbacks();
    void postWakeUp();
    void removeWakeUpCallbacks();
}
