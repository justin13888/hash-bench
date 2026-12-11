#!/usr/bin/env bash
# Benchmark an iPhone/iPad over USB, driven entirely from this Mac.
#
#   HASH_BENCH_TEAM_ID=<team> mobile/ios/bench.sh <machine-id> --cpu-model "Apple A19 Pro" [extra run args...]
#
# Builds the Rust CLI as a static library, wraps it in a minimal Release-signed
# app (XcodeGen + automatic signing), installs it with devicectl, launches it
# with the benchmark arguments while streaming its console, then copies
# Documents/results.json back to results/<machine-id>/results.json.
#
# Environment:
#   HASH_BENCH_TEAM_ID    Apple development team ID (required)
#   HASH_BENCH_BUNDLE_ID  bundle id (default: net.hashbench.runner.<team>)
#   HASH_BENCH_DEVICE     devicectl device identifier (default: the single
#                         connected physical iOS device)
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

[[ $# -ge 1 ]] || die "usage: $0 <machine-id> --cpu-model <SoC> [extra run args...]"
ID="$1"; shift
[[ " $* " == *" --cpu-model "* ]] || die "pass --cpu-model (e.g. \"Apple A19 Pro\"); iOS does not expose the SoC name"
TEAM="${HASH_BENCH_TEAM_ID:?set HASH_BENCH_TEAM_ID to your Apple development team ID}"
BUNDLE="${HASH_BENCH_BUNDLE_ID:-net.hashbench.runner.$(tr '[:upper:]' '[:lower:]' <<<"$TEAM")}"
command -v xcodegen >/dev/null || die "xcodegen not found (run \`mise install\`)"

# ── pick the device ──────────────────────────────────────────────────────────
DEVICES_JSON="$(mktemp)"; trap 'rm -f "$DEVICES_JSON"' EXIT
xcrun devicectl list devices --json-output "$DEVICES_JSON" >/dev/null
DEVICE_INFO="$(python3 -I - "$DEVICES_JSON" "${HASH_BENCH_DEVICE:-}" <<'PY'
import json, sys
devices = json.load(open(sys.argv[1]))["result"]["devices"]
want = sys.argv[2]
def ok(d):
    hp = d.get("hardwareProperties", {})
    return hp.get("platform") == "iOS" and hp.get("reality") == "physical" \
        and d.get("connectionProperties", {}).get("tunnelState") != "unavailable"
cands = [d for d in devices if ok(d) and (not want or want in (d["identifier"], d.get("hardwareProperties", {}).get("udid")))]
if len(cands) != 1:
    sys.exit(f"expected exactly one connected iOS device, found {len(cands)} (unlock it, trust this Mac, enable Developer Mode; or set HASH_BENCH_DEVICE)")
d = cands[0]; hp = d["hardwareProperties"]; dp = d.get("deviceProperties", {})
print(d["identifier"]); print(hp.get("udid", "")); print(hp.get("marketingName", hp.get("productType", "")))
print(f"iOS {dp.get('osVersionNumber', '?')} ({dp.get('osBuildUpdate', '?')})")
PY
)" || die "device selection failed"
{ read -r DEVICE; read -r UDID; read -r DEVICE_MODEL; read -r OS_VERSION; } <<<"$DEVICE_INFO"
log "Device: $DEVICE_MODEL · $OS_VERSION ($DEVICE)"

require_clean_tree

# ── build ────────────────────────────────────────────────────────────────────
log "Building Rust static library (aarch64-apple-ios, release)"
# Match the app's deployment target (project.yml) for C code built by cc.
IPHONEOS_DEPLOYMENT_TARGET=17.0 cargo build --release --target aarch64-apple-ios -p hash-bench-ios-ffi

log "Building app (Release, team $TEAM, bundle $BUNDLE)"
xcodegen generate --quiet --spec mobile/ios/project.yml --project mobile/ios
DERIVED="$ROOT/target/ios-derived"
xcodebuild -quiet \
  -project mobile/ios/HashBench.xcodeproj -scheme HashBench \
  -configuration Release -destination "id=$UDID" \
  -derivedDataPath "$DERIVED" -allowProvisioningUpdates \
  DEVELOPMENT_TEAM="$TEAM" PRODUCT_BUNDLE_IDENTIFIER="$BUNDLE" \
  build
APP="$DERIVED/Build/Products/Release-iphoneos/HashBench.app"
[[ -d "$APP" ]] || die "app not found at $APP"

# ── install, run, collect ────────────────────────────────────────────────────
log "Installing"
xcrun devicectl device install app --device "$DEVICE" "$APP" >/dev/null

log "Running on device (keep it unlocked with the app in the foreground)"
# `--` keeps devicectl from parsing the benchmark's own flags.
xcrun devicectl device process launch --device "$DEVICE" --console --terminate-existing \
  -- "$BUNDLE" run --machine-id "$ID" \
  --device-model "$DEVICE_MODEL" --os-version "$OS_VERSION" "$@"

mkdir -p "results/$ID"
xcrun devicectl device copy from --device "$DEVICE" \
  --domain-type appDataContainer --domain-identifier "$BUNDLE" \
  --source Documents/results.json --destination "results/$ID/results.json" >/dev/null
log "Saved results/$ID/results.json"
verify_result "results/$ID/results.json"
