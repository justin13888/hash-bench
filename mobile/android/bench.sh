#!/usr/bin/env bash
# Benchmark an Android device over USB, driven entirely from this machine.
#
#   mobile/android/bench.sh <machine-id> [extra `hash-bench run` args...]
#
# Cross-compiles the release CLI for arm64-v8a with the device's own crypto
# extensions enabled (the cross-compile equivalent of `-C target-cpu=native`),
# pushes it to /data/local/tmp, runs it with the screen kept on, and pulls the
# report into results/<machine-id>/results.json.
#
# Select a device with ANDROID_SERIAL when several are attached.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

[[ $# -ge 1 ]] || die "usage: $0 <machine-id> [extra run args...]"
ID="$1"; shift

command -v adb >/dev/null || die "adb not found (install Android platform-tools)"
adb get-state >/dev/null 2>&1 || die "no Android device (enable USB debugging; set ANDROID_SERIAL if several)"

prop() { adb shell getprop "$1" | tr -d '\r'; }
[[ "$(prop ro.product.cpu.abi)" == "arm64-v8a" ]] || die "only arm64-v8a devices are supported"

DEVICE_MODEL="$(prop ro.product.manufacturer) $(prop ro.product.model)"
SOC="$(prop ro.soc.manufacturer) $(prop ro.soc.model)"
[[ "$SOC" =~ [^[:space:]] ]] || SOC="$(prop ro.board.platform)"
OS_VERSION="Android $(prop ro.build.version.release) (API $(prop ro.build.version.sdk))"

# Map /proc/cpuinfo HWCAPs to Rust target features.
HWCAPS=" $(adb shell grep -m1 '^Features' /proc/cpuinfo | tr -d '\r' | cut -d: -f2) "
FEATURES=()
[[ "$HWCAPS" == *" aes "* && "$HWCAPS" == *" pmull "* ]] && FEATURES+=(+aes)
[[ "$HWCAPS" == *" sha1 "* && "$HWCAPS" == *" sha2 "* ]] && FEATURES+=(+sha2)
[[ "$HWCAPS" == *" sha3 "* && "$HWCAPS" == *" sha512 "* ]] && FEATURES+=(+sha3)
[[ "$HWCAPS" == *" crc32 "* ]] && FEATURES+=(+crc)
DEVICE_RUSTFLAGS=""
if [[ ${#FEATURES[@]} -gt 0 ]]; then
  DEVICE_RUSTFLAGS="-C target-feature=$(IFS=,; echo "${FEATURES[*]}")"
fi

log "Device: $DEVICE_MODEL · $SOC · $OS_VERSION"
log "RUSTFLAGS: ${DEVICE_RUSTFLAGS:-<none>}"

require_clean_tree

if [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
  SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Library/Android/sdk}}"
  ANDROID_NDK_HOME="$(ls -d "$SDK"/ndk/* 2>/dev/null | sort -V | tail -1)"
  [[ -n "$ANDROID_NDK_HOME" ]] || die "Android NDK not found; set ANDROID_NDK_HOME"
  export ANDROID_NDK_HOME
fi
log "Building (NDK $(basename "$ANDROID_NDK_HOME"))"
RUSTFLAGS="$DEVICE_RUSTFLAGS" cargo ndk -t arm64-v8a --platform 26 build --release --bin hash-bench

REMOTE_DIR=/data/local/tmp/hash-bench
REMOTE_OUT="$REMOTE_DIR/results.json"
adb shell "mkdir -p $REMOTE_DIR && rm -f $REMOTE_OUT"
adb push target/aarch64-linux-android/release/hash-bench "$REMOTE_DIR/hash-bench" >/dev/null
adb shell chmod 755 "$REMOTE_DIR/hash-bench"

# Keep the screen on for the whole run; restore the previous setting on exit.
# Screen-off is not cosmetic: vendors cap CPU clocks while the display sleeps
# (measured: a Snapdragon 8 Elite Gen 5 phone ran 2-3x slower). Use `true`
# rather than `usb`, because some phones report a USB data cable as AC power.
ORIG_STAYON="$(adb shell settings get global stay_on_while_plugged_in | tr -d '\r')"
trap 'adb shell settings put global stay_on_while_plugged_in "${ORIG_STAYON:-0}" >/dev/null 2>&1 || true' EXIT
adb shell svc power stayon true
adb shell input keyevent KEYCODE_WAKEUP
awake() { adb shell dumpsys power 2>/dev/null | grep -q "mWakefulness=Awake"; }
sleep 1
awake || die "screen did not wake; unlock the phone and retry"

# adb shell joins its arguments into one device-side command string, so quote.
q() { printf "'%s'" "${1//\'/\'\\\'\'}"; }
CMD="cd $REMOTE_DIR && ./hash-bench run --machine-id $(q "$ID") --output $REMOTE_OUT"
CMD+=" --device-model $(q "$DEVICE_MODEL") --cpu-model $(q "$SOC") --os-version $(q "$OS_VERSION")"
for a in "$@"; do CMD+=" $(q "$a")"; done

log "Running on device (keep it plugged in; screen stays on)"
adb shell "$CMD"
# A screen that slept mid-run means some cells ran at capped clocks.
awake || die "screen went to sleep during the run; results discarded"

mkdir -p "results/$ID"
adb pull "$REMOTE_OUT" "results/$ID/results.json" >/dev/null
log "Saved results/$ID/results.json"
verify_result "results/$ID/results.json"
