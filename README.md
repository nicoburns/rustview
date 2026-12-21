# WIP: Implement an Android view in Rust

This will be a library that can be reused to implement an Android view in Rust. Things that will distinguish it from `android-activity`:

* No C++ code.
* Meant to be usable for both pure-Rust Android applications and embedding Rust widgets in existing applications.
* Event handlers and other view callbacks run directly on the UI thread; there is no sending events to a separate Rust event loop thread.
* This crate intends to stick as close as possible to the Android framework. This will be especially important for text input support.

## Building and running the demos

### Common setup

```bash
export ANDROID_NDK_HOME="path/to/ndk"
export ANDROID_HOME="path/to/sdk"

rustup target add aarch64-linux-android
cargo install cargo-ndk
```

### Simple editor demo

```bash
cargo ndk -t arm64-v8a -o examples/vello_editor/java/src/main/jniLibs/ build -rp android-view-demo
./gradlew build
./gradlew installDebug
adb shell am start -n org.linebender.android.viewdemo/.DemoActivity
# To view logs:
adb shell run-as org.linebender.android.viewdemo logcat -v color
```

### Masonry demo

```bash
cargo ndk -t arm64-v8a -o examples/masonry/java/src/main/jniLibs/ build -rp android-view-masonry-demo
./gradlew build
./gradlew installDebug
adb shell am start -n org.linebender.android.masonrydemo/.DemoActivity
# To view logs:
adb shell run-as org.linebender.android.masonrydemo logcat -v color
```

## Open questions

* Do we need to be able to handle the view being reattached to a window after it has been detached? If not, then `onDetachedFromWindow` is the logical place to sever the connection between Java and native.

## winit backend

`winit-android-view` is a `winit-core` backend that drives a winit `ApplicationHandler` from a `RustView`, on Android's UI thread. Applications put a `WinitView` in their activity and write an ordinary `main`; they need no JNI code. To build and run its demo on an x86_64 emulator:

```bash
cargo ndk -t x86_64 -o examples/winit_demo/java/src/main/jniLibs/ build -rp android-view-winit-demo
./gradlew :winit_demo:assembleDebug
adb install -r examples/winit_demo/java/build/outputs/apk/debug/winit_demo-debug.apk
adb shell am start -n org.linebender.android.winitdemo/.DemoActivity
adb logcat -s winit-demo
```

### Blitz browser

`examples/blitz_browser` packages the [Blitz](https://github.com/DioxusLabs/blitz) browser, running on `winit-android-view`. It needs a Blitz checkout with the `android-view` feature (by default in `../blitz`, or pass `-PblitzDir=`):

```bash
(cd ../blitz && cargo ndk -t x86_64 -o "$OLDPWD/examples/blitz_browser/java/src/main/jniLibs/" build -rp browser --lib --no-default-features --features android-view,cpu-softbuffer,cookies)
./gradlew :blitz_browser:assembleDebug
adb install -r examples/blitz_browser/java/build/outputs/apk/debug/blitz_browser-debug.apk
adb shell am start -n org.linebender.android.blitzbrowser/.BrowserActivity
```

The browser can also be packaged by `dx` (which fetches `RustView` from JitPack), from `apps/browser/android-view` in the Blitz checkout: `dx build --android --renderer native --features cpu-softbuffer`.
