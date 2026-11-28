#!/usr/bin/env bash
# Run the acceptance checks c1..c7 of the synchronization-fence work
# (docs/sync-fences.md sections 3 to 7), host only.
#
# Usage: scripts/check-fence-acceptance.sh [<base-commit>]
#   <base-commit> (or env FENCE_PLAN_BASE) is the commit before the fence work;
#   c2 compares the existing fake-backend tests against it.
# Prints one line per criterion: "c<N>: pass", "c<N>: FAIL (<command>)" or
# "c2: skipped (no base)". Exit status is 1 if any criterion failed.
# The ignored vkms test (c4) is only looked for, never run; nothing here
# touches kernel modules or device nodes. Nothing here is a hardware result.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
base=${1:-${FENCE_PLAN_BASE:-}}
log=$(mktemp)
trap 'rm -f "$log"' EXIT
failed=0

TARGET=thumbv7em-none-eabihf

# Run each command string; stop at the first failure and report it.
# The last lines of its output go to stderr as the reason.
# Usage: criterion <N> <command>...
criterion() {
    local n=$1 cmd
    shift
    for cmd in "$@"; do
        if ! (eval "$cmd") >"$log" 2>&1; then
            echo "c$n: FAIL ($cmd)"
            tail -n 5 "$log" | sed 's/^/    /' >&2
            failed=1
            return 0
        fi
    done
    echo "c$n: pass"
}

# Section N of docs/sync-fences.md (a "## N." heading up to the next "## ")
# must contain a line with "Status".
section_status() {
    awk -v n="$1" '
        /^## / { insec = ($2 == n".") }
        insec && /Status/ { found = 1; print FNR": "$0 }
        END { exit !found }' docs/sync-fences.md
}

criterion 1 \
    "cargo test -p composition-core readiness" \
    "cargo test -p composition-fake --test readiness" \
    "grep -q 'forbid(unsafe_code)' crates/composition-core/src/lib.rs" \
    "test \"\$(cargo tree -p composition-core -e normal --depth 1 | wc -l)\" -eq 1" \
    "cargo build -p composition-core --target $TARGET"

if [ -z "$base" ]; then
    echo "c2: skipped (no base)"
else
    t=crates/composition-fake/tests
    criterion 2 \
        "cargo test --workspace" \
        "test -z \"\$(git diff --stat $base..HEAD -- $t/engine.rs $t/lifecycle.rs $t/event_order.rs)\""
fi

criterion 3 \
    "cargo test -p composition-drm --test fence_recorded" \
    "grep -q IN_FENCE_FD crates/composition-drm/src/fence.rs" \
    "grep -q OUT_FENCE_PTR crates/composition-drm/src/fence.rs"

criterion 4 \
    "grep -q '#\\[ignore' crates/composition-drm/tests/vkms_fence.rs"

criterion 5 \
    "cargo test -p composition-ffi-staticlib --test fence" \
    "scripts/check-ffi-header.sh" \
    "cargo build -p composition-ffi-staticlib --no-default-features --features panic-handler --target $TARGET --release"

criterion 6 \
    "cargo fmt --all --check" \
    "cargo clippy --workspace --all-targets -- -D warnings"

criterion 7 \
    "grep -n Status docs/sync-fences.md" \
    "section_status 3" \
    "section_status 4" \
    "section_status 5" \
    "section_status 6" \
    "section_status 7" \
    "scripts/check-doc-tags.sh" \
    "scripts/check-no-board-secrets.sh" \
    "scripts/check-doc-links.sh"

exit "$failed"
