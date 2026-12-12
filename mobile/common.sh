# Shared helpers for the mobile drivers. Sourced, not executed.

ROOT="$(git -C "$(dirname "${BASH_SOURCE[0]}")" rev-parse --show-toplevel)"
cd "$ROOT"

log() { printf '\033[1;34m==>\033[0m %s\n' "$*" >&2; }
die() { printf '\033[1;31merror:\033[0m %s\n' "$*" >&2; exit 1; }

# Fail fast (before a long cross-build) if this checkout cannot produce a
# publishable report. The on-device binary enforces the same rule.
require_clean_tree() {
  local info
  info="$(cargo run --quiet -- build-info)" || die "failed to build host binary"
  if ! grep -q '"git_dirty": false' <<<"$info" || grep -q '"git_commit": "unknown"' <<<"$info"; then
    die "build inputs have uncommitted changes; commit first (reports from dirty trees are rejected by verify)"
  fi
}

# Verify a pulled report against HEAD.
verify_result() {
  cargo run --quiet -- verify --file "$1"
}
