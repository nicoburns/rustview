#!/bin/sh
# Regenerates `src/bindings` with jbindgen (https://github.com/jni-rs/jbindgen).
#
# Only the members listed in `bindings-members.txt` are bound. To call something new, add its DEX
# signature there (and its class below, if it is a new class), then rerun this script.
#
# Requires `ANDROID_HOME` pointing at an SDK with API 35 installed, and `jbindgen` on the PATH. We use
# a fork until a release has its fix for generating classes in a random order:
#
#     cargo install jbindgen --git https://github.com/DioxusLabs/jbindgen \
#         --rev 0d762b649a8d77d4d6a1452528f8a3e7453dc90a
set -eu
cd "$(dirname "$0")"

allowlist=$(mktemp)
trap 'rm -f "$allowlist"' EXIT
# jbindgen's member filter takes the format of Android's `hiddenapi-flags.csv`.
sed 's/$/,public-api/' bindings-members.txt > "$allowlist"

rm -rf src/bindings
jbindgen android \
    --api-level 35 \
    --root crate::bindings \
    --api-check crate::util::sdk_at_least \
    --hiddenapi-flags "$allowlist" \
    --output-dir src/bindings \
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
    --pattern android.view.View \
    --pattern android.view.ViewConfiguration \
    --pattern android.view.accessibility.AccessibilityNodeInfo \
    --pattern android.view.inputmethod.EditorInfo \
    --pattern android.view.inputmethod.InputMethodManager

cargo fmt
