#!/bin/bash
# Tests for check-capabilities-afbc-cursor.sh with fixtures made under $TMPDIR.
set -u
here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-capabilities-afbc-cursor.sh
t=$(mktemp -d "${TMPDIR:-/tmp}/cca.XXXXXX") || exit 2
trap 'rm -rf "$t"' EXIT
fails=0
expect() { # name want_rc pattern file
    local out rc
    out=$(bash "$script" "$4" 2>&1); rc=$?
    if [ "$rc" -ne "$2" ] || ! printf '%s\n' "$out" | grep -qE -- "$3"; then
        echo "FAIL $1 (rc=$rc): $out"; fails=$((fails + 1))
    else echo "pass $1"; fi
}
mk() { # dir: pages and good file
    mkdir -p "$1"
    : > "$1/rk3588-vop2-afbc-cursor-2026-12-15.md"
    : > "$1/rk3572-vop2-afbc-cursor-2026-12-15.md"
    cat > "$1/platform-capabilities.md" <<'E'
# Platform capabilities
## Other board
| real AFBC scanout | nothing | not measured |
## Rockchip RK3588 (VOP2, NanoPC-T6)
### RK3588, observed
| Real AFBC scanout | 32x8 shown | observed (NanoPC-T6, 2026-12-15) | [page](rk3588-vop2-afbc-cursor-2026-12-15.md) |
| Two Clusters, AFBC | accepted | read from source | docs/rk3588-vop2-afbc-cursor-2026-12-15.md |
| 5-plane request | refused | not measured: no fifth buffer | docs/rk3588-vop2-afbc-cursor-2026-12-15.md |
## Rockchip RK3572 (VOP2, OK3572-C)
| Real AFBC scanout | shown | inferred | docs/rk3572-vop2-afbc-cursor-2026-12-15.md |
| Two Clusters AFBC | quirk warning absent | observed (OK3572-C, 2026-12-15) | docs/rk3572-vop2-afbc-cursor-2026-12-15.md |
| 5-plane request | ok | observed (OK3572-C, 2026-12-15) | docs/rk3572-vop2-afbc-cursor-2026-12-15.md |
| Cursor position | ok | observed (OK3572-C, 2026-12-15) | docs/rk3572-vop2-afbc-cursor-2026-12-15.md |
| Cursor scaling | refused | not measured, plane refuses commit | docs/rk3572-vop2-afbc-cursor-2026-12-15.md |
E
}
mk "$t/good"
expect good 0 '^PASS$' "$t/good/platform-capabilities.md"

mk "$t/nopage"; rm "$t/nopage/rk3588-vop2-afbc-cursor-2026-12-15.md"
expect missing-page 1 'FAIL RK3588: .*cited page does not exist' "$t/nopage/platform-capabilities.md"

mk "$t/notag"; sed -i 's/| inferred |/| fine |/' "$t/notag/platform-capabilities.md"
expect no-tag 1 'FAIL RK3572: row for real AFBC scanout: no tag' "$t/notag/platform-capabilities.md"

mk "$t/noreason"; sed -i 's/not measured: no fifth buffer/not measured/' "$t/noreason/platform-capabilities.md"
expect no-reason 1 'FAIL RK3588: row for 5-plane request: .*not measured|no tag' "$t/noreason/platform-capabilities.md"

mk "$t/noquirk"; sed -i 's/quirk warning absent/fine/' "$t/noquirk/platform-capabilities.md"
expect no-quirk 1 'FAIL RK3572: .*quirk warning was present or absent' "$t/noquirk/platform-capabilities.md"

mk "$t/nocursor"; sed -i '/Cursor scaling/d' "$t/nocursor/platform-capabilities.md"
expect no-cursor-row 1 'FAIL RK3572: no row for cursor scaling' "$t/nocursor/platform-capabilities.md"

mk "$t/wrongplat"; sed -i '0,/rk3588-vop2/s//rk3572-vop2/' "$t/wrongplat/platform-capabilities.md"
expect wrong-platform-page 1 'FAIL RK3588: .*no citation' "$t/wrongplat/platform-capabilities.md"

mk "$t/nosec"; sed -i '/^## Rockchip RK3572/,$d' "$t/nosec/platform-capabilities.md"
expect no-section 1 'FAIL RK3572: no section heading' "$t/nosec/platform-capabilities.md"

expect missing-file 2 'file not found' "$t/none.md"
[ "$fails" -eq 0 ] && echo "all passed"
exit $((fails != 0))
