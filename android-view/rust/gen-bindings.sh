#!/bin/sh
# Regenerates `src/bindings` with jbindgen (https://github.com/jni-rs/jbindgen).
#
# Only the members listed in `bindings-members.txt` are bound. To call something new, add its DEX
# signature there (and its class below, if it is a new class), then rerun this script.
#
# `RustView` is bound from its Java source to `src/rust_view_bindings.rs`. Everything in it is bound
# except what `rust-view-skip.txt` lists: members that native code doesn't call.
#
# Requires `ANDROID_HOME` pointing at an SDK with API 35 installed, and `jbindgen` on the PATH. We use
# a fork until a release has its fix for generating classes in a random order:
#
#     cargo install jbindgen --git https://github.com/DioxusLabs/jbindgen \
#         --rev 0d762b649a8d77d4d6a1452528f8a3e7453dc90a
set -eu
cd "$(dirname "$0")"

allowlist=$(mktemp)
type_map=$(mktemp)
trap 'rm -f "$allowlist" "$type_map"' EXIT
# jbindgen's member filter takes the format of Android's `hiddenapi-flags.csv`.
sed 's/$/,public-api/' bindings-members.txt > "$allowlist"

rm -rf src/bindings
jbindgen android \
    --api-level 35 \
    --root crate::bindings \
    --api-check crate::util::sdk_at_least \
    --hiddenapi-flags "$allowlist" \
    --output-dir src/bindings \
    --output-type-map "$type_map" \
    --pattern android.content.Context \
    --pattern android.content.res.Configuration \
    --pattern android.content.res.Resources \
    --pattern android.graphics.Rect \
    --pattern android.os.Bundle \
    --pattern android.os.IBinder \
    --pattern 'android.os.Build$VERSION' \
    --pattern android.text.TextUtils \
    --pattern android.util.DisplayMetrics \
    --pattern android.view.KeyEvent \
    --pattern android.view.MotionEvent \
    --pattern android.view.Surface \
    --pattern android.view.SurfaceHolder \
    --pattern android.view.SurfaceView \
    --pattern android.view.View \
    --pattern android.view.ViewConfiguration \
    --pattern android.view.accessibility.AccessibilityNodeInfo \
    --pattern android.view.inputmethod.EditorInfo \
    --pattern android.view.inputmethod.InputMethodManager

set --
while read -r signature; do
    set -- "$@" --skip "$signature"
done < rust-view-skip.txt
# The type map is written as `crate::Type => "java.Type"`, but read as `crate::Type=>java.Type`.
while read -r rust_type _ java_type; do
    java_type=${java_type#\"}
    set -- "$@" --type-map "$rust_type=>${java_type%\"}"
done < "$type_map"

jbindgen java \
    --root crate::rust_view_bindings \
    --classpath "$ANDROID_HOME/platforms/android-35/android.jar" \
    --pattern org.linebender.android.rustview.RustView \
    --name 'Lorg/linebender/android/rustview/RustView;->mInputMethodManager:Landroid/view/inputmethod/InputMethodManager;=input_method_manager' \
    "$@" \
    --output src/rust_view_bindings.rs \
    ../java/src/main/java/org/linebender/android/rustview

cargo fmt
