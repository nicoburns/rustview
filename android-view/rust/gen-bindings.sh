#!/usr/bin/env bash
# Regenerates `src/bindings` with jbindgen (https://github.com/jni-rs/jbindgen).
#
# Only the members listed in `bindings-members.txt` are bound. To call something new, add its DEX
# signature there (and its class below, if it is a new class), then rerun this script.
#
# `RustView` is bound from its Java source to `src/bindings/org`. Everything in it is bound except
# what `rust-view-skip.txt` lists: members that native code doesn't call.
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
rust_view=$(mktemp -d)
trap 'rm -rf "$allowlist" "$type_map" "$rust_view"' EXIT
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
    --pattern android.view.KeyCharacterMap \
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

args=()
while read -r signature; do
    args+=(--skip "$signature")
done < rust-view-skip.txt
# Convert `crate::Type => "java.Type"` to the `crate::Type=>java.Type` that `--type-map` takes.
while read -r mapping; do
    args+=(--type-map "$mapping")
done < <(sed 's/ => "\(.*\)"/=>\1/' "$type_map")

jbindgen java \
    --root crate::bindings \
    --classpath "$ANDROID_HOME/platforms/android-35/android.jar" \
    --pattern org.linebender.android.rustview.RustView \
    --name 'Lorg/linebender/android/rustview/RustView;->mInputMethodManager:Landroid/view/inputmethod/InputMethodManager;=input_method_manager' \
    "${args[@]}" \
    --output-dir "$rust_view" \
    ../java/src/main/java/org/linebender/android/rustview

# Both runs write a root `mod.rs`, so add the second one's only module to the first.
mv "$rust_view/org" src/bindings/org
echo "pub mod org;" >> src/bindings/mod.rs

cargo fmt
