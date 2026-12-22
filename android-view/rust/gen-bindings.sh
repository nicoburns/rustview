#!/bin/sh
# Regenerates `src/bindings` with jbindgen (https://github.com/jni-rs/jbindgen).
#
# Only the members listed in `bindings-members.txt` are bound. To call something new, add its DEX
# signature there (and its class below, if it is a new class), then rerun this script.
#
# Requires `jbindgen` 0.2.0 on the PATH and `ANDROID_HOME` pointing at an SDK with API 35 installed.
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

# jbindgen writes classes in a random order, so sort them to make the output reproducible.
find src/bindings -name '*.rs' -exec perl -0777 -i -pe '
    s{((?:^bind_java_type! \{\n.*?^\}\n\n)+)}{join "", sort { ($a =~ /pub (\w+) =>/)[0] cmp ($b =~ /pub (\w+) =>/)[0] } $1 =~ /^bind_java_type! \{\n.*?^\}\n\n/gms}gmse;
    s{((?:^    if \w+API::is_available\(\) \{\n.*?^    \}\n)+)}{join "", sort { $a cmp $b } $1 =~ /^    if .*?^    \}\n/gms}gmse;
' {} +
