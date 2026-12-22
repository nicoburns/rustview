#!/bin/sh
# Regenerates `src/sdk` with jbindgen (https://github.com/jni-rs/jbindgen).
#
# Only the members listed in `sdk-members.txt` are bound. To call something new, add its DEX
# signature there (and its class below, if it is a new class), then rerun this script.
#
# Requires `jbindgen` on the PATH and `ANDROID_HOME` pointing at an SDK with API 35 installed.
set -eu
cd "$(dirname "$0")"

allowlist=$(mktemp)
trap 'rm -f "$allowlist"' EXIT
# jbindgen's member filter takes the format of Android's `hiddenapi-flags.csv`.
sed 's/$/,public-api/' sdk-members.txt > "$allowlist"

rm -rf src/sdk
jbindgen android \
    --api-level 35 \
    --root crate::sdk \
    --api-check crate::util::sdk_at_least \
    --hiddenapi-flags "$allowlist" \
    --output-dir src/sdk \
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
