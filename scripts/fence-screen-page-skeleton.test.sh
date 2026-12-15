#!/bin/sh
# Test for fence-screen-page-skeleton.py. Usage: sh scripts/fence-screen-page-skeleton.test.sh
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
gen="$here/fence-screen-page-skeleton.py"
fx="$here/testdata/fence-screen-skeleton"
N=in-fence-screen-ok3572-c-2026-12-13
# The page and its raw directory sit inside the work tree so that
# check-doc-links.sh accepts the files and resolves the links.
tmp=$(mktemp -d "$root/.fsps-test.XXXXXX") || exit 2
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*"; fail=1; }

# mk NAME FIXTURE [extra generator args]: page at $tmp/NAME/in-fence-...md
mk() {
    n=$1; f=$2; shift 2
    mkdir -p "$tmp/$n"
    cp -R "$fx/$f/$N" "$tmp/$n/$N"
    python3 -I "$gen" --board ok3572-c --date 2026-12-13 --raw-dir "$tmp/$n/$N" "$@" \
        -o "$tmp/$n/$N.md" || { bad "$n: generator failed"; return 1; }
}
lints() { # NAME
    n=$1; p="$tmp/$n/$N.md"
    if (cd "$root" && sh scripts/check-fence-board-page.sh "$p") >"$tmp/o" 2>&1; then ok "$n: check-fence-board-page"
    else bad "$n: check-fence-board-page"; sed 's/^/     /' "$tmp/o"; fi
    if (cd "$root" && sh scripts/check-doc-links.sh "$p") >"$tmp/o" 2>&1; then ok "$n: check-doc-links"
    else bad "$n: check-doc-links"; sed 's/^/     /' "$tmp/o"; fi
    for c in check-no-board-secrets.sh check-no-farm-ids.sh; do
        if (cd "$root" && sh scripts/$c "$p") >"$tmp/o" 2>&1; then ok "$n: $c"
        else bad "$n: $c"; sed 's/^/     /' "$tmp/o"; fi
    done
}
has() { grep -q -- "$2" "$tmp/$1/$N.md" && ok "$1: $3" || bad "$1: $3 (missing: $2)"; }
count() { c=$(grep -c -- "$2" "$tmp/$1/$N.md"); [ "$c" = "$3" ] && ok "$1: $4" || bad "$1: $4 (got $c)"; }

mk full full && {
    lints full
    has full '^SCREEN-HELD FRAME-A .* (observed 2026-12-13)$' "held frame-a"
    has full '^SCREEN-SIGNALLED FRAME-B .* (observed 2026-12-13)$' "signalled frame-b"
    has full 'not a producer' "not a producer"
    has full 'portability evidence only' "portability phrase"
    has full 'harness log' "harness log phrase"
    count full '^VERDICT fence-' 5 "five VERDICT lines"
    has full '(in-fence-screen-ok3572-c-2026-12-13/fence-hold-end.jpg)' "jpeg link"
}

mk nostills nostills && {
    lints nostills
    has nostills '^SCREEN-HELD NOT-MEASURED .* (not measured)$' "no stills: held not measured"
    has nostills '^SCREEN-SIGNALLED NOT-MEASURED .* (not measured)$' "no stills: signalled not measured"
}

# no picture: stills judged no-picture
mk nopic full && {
    printf 'fence-hold-start.jpg no-picture\nfence-hold-end.jpg no-picture\nfence-hold-signalled.jpg no-picture\n' \
        >"$tmp/nopic/$N/frame-judge.txt"
    python3 -I "$gen" --board ok3572-c --date 2026-12-13 --raw-dir "$tmp/nopic/$N" -o "$tmp/nopic/$N.md"
    has nopic '^SCREEN-HELD NO-PICTURE ' "held no-picture"
    has nopic '^SCREEN-SIGNALLED NO-PICTURE ' "signalled no-picture"
    lints nopic
}

# frame B during the hold, and a missing judge line
mk bad full && {
    printf 'fence-hold-start.jpg frame-a\nfence-hold-end.jpg frame-b\n' >"$tmp/bad/$N/frame-judge.txt"
    python3 -I "$gen" --board ok3572-c --date 2026-12-13 --raw-dir "$tmp/bad/$N" -o "$tmp/bad/$N.md"
    has bad '^SCREEN-HELD FRAME-B ' "frame-b during hold reported"
    has bad '^SCREEN-SIGNALLED UNKNOWN ' "unjudged still is unknown"
}

# missing, duplicate and risky VERDICT lines
mk odd full && {
    grep -v 'VERDICT fence-error' "$fx/full/$N/run-output.txt" >"$tmp/odd/$N/run-output.txt"
    echo 'VERDICT fence-hold PASS second one on host 192.0.2.1' >>"$tmp/odd/$N/run-output.txt"
    python3 -I "$gen" --board ok3572-c --date 2026-12-13 --raw-dir "$tmp/odd/$N" -o "$tmp/odd/$N.md"
    has odd '^VERDICT fence-error BLOCKED not in run output$' "missing verdict becomes BLOCKED"
    count odd '^VERDICT fence-hold ' 1 "one hold verdict"
    count odd '192\.0\.2' 0 "address not copied"
}

# vgem source: the wording follows the FENCE-SOURCE line, not sw_sync
mk vgem full && {
    sed 's/^FENCE-SOURCE sw_sync/FENCE-SOURCE vgem/' "$fx/full/$N/run-output.txt" >"$tmp/vgem/$N/run-output.txt"
    python3 -I "$gen" --board ok3572-c --date 2026-12-13 --raw-dir "$tmp/vgem/$N" -o "$tmp/vgem/$N.md"
    has vgem '^FENCE-SOURCE vgem reason=opened$' "vgem source line"
    has vgem 'a `vgem` fence (a vgem BO fence exported as a sync_file with `DMA_BUF_IOCTL_EXPORT_SYNC_FILE`) was held' "vgem intro"
    has vgem 'not a producer' "vgem: not a producer"
    count vgem 'sw_sync' 0 "vgem page does not name sw_sync"
    has vgem '^SCREEN-HELD FRAME-A ' "vgem: held frame-a"
}

# source none: no fence was held
mk nosrc full && {
    sed 's/^FENCE-SOURCE sw_sync.*/FENCE-SOURCE none reason=no source/' "$fx/full/$N/run-output.txt" >"$tmp/nosrc/$N/run-output.txt"
    python3 -I "$gen" --board ok3572-c --date 2026-12-13 --raw-dir "$tmp/nosrc/$N" -o "$tmp/nosrc/$N.md"
    has nosrc 'no fence source was available, so no fence was held' "none intro"
    count nosrc 'sw_sync' 0 "none page does not name sw_sync"
}

# panthor source: real producer wording, probe section, hold-limit BLOCKED
mk panthor full && {
    sed 's/^FENCE-SOURCE sw_sync/FENCE-SOURCE panthor/; s/^VERDICT fence-timeout .*/VERDICT fence-timeout BLOCKED hold limit 4000 ms of the panthor source (--hold-ms 5000)/' \
        "$fx/full/$N/run-output.txt" >"$tmp/panthor/$N/run-output.txt"
    ip=$(printf '%d.%d.%d.%d' 192 0 2 1) # built at run time: no literal address in the tree
    cat >>"$tmp/panthor/$N/run-output.txt" <<EOP
PANTHOR-PROBE hold PASS wait job pending for 3000 ms
PANTHOR-PROBE gpu-release PASS released by a GPU job
PANTHOR-PROBE destroy-status FAIL status 0 after GROUP_DESTROY at $ip
EOP
    python3 -I "$gen" --board ok3572-c --date 2026-12-13 --raw-dir "$tmp/panthor/$N" -o "$tmp/panthor/$N.md"
    lints panthor
    has panthor '^FENCE-SOURCE panthor reason=opened$' "panthor source line"
    has panthor 'a `panthor` fence (a GPU wait job' "panthor intro"
    count panthor 'not a producer' 0 "panthor is a producer"
    count panthor 'sw_sync' 0 "panthor page does not name sw_sync"
    has panthor '^VERDICT fence-timeout BLOCKED hold limit 4000 ms' "hold-limit BLOCKED copied"
    has panthor '^## Panthor probe$' "probe section"
    has panthor '^PANTHOR-PROBE hold PASS ' "probe hold"
    has panthor '^PANTHOR-PROBE gpu-release PASS ' "probe gpu-release"
    count panthor '^PANTHOR-PROBE' 2 "risky probe line withheld"
    has panthor '`cpu-release`, `destroy-status`, `timeout-hold`' "missing probes listed"
}

# panthor BLOCKED reason: none line, no panthor source opened
mk pnone full && {
    sed 's/^FENCE-SOURCE sw_sync.*/FENCE-SOURCE none reason=panthor-setup-failed-group-create/' "$fx/full/$N/run-output.txt" >"$tmp/pnone/$N/run-output.txt"
    python3 -I "$gen" --board ok3572-c --date 2026-12-13 --raw-dir "$tmp/pnone/$N" -o "$tmp/pnone/$N.md"
    has pnone '^FENCE-SOURCE none reason=panthor-setup-failed-group-create$' "panthor-none line"
    has pnone 'no panthor fence source could be opened' "panthor-none intro"
    count pnone 'Panthor probe' 0 "no probe section without probe lines"
}

# the fixtures hold no EXIF
if grep -l 'Exif' "$fx"/*/"$N"/*.jpg >/dev/null 2>&1; then bad "fixture JPEG with EXIF"; else ok "fixtures: no EXIF"; fi

# bad arguments
python3 -I "$gen" --board ok3572-c --date 2026-02-30 --raw-dir "$fx/full/$N" >/dev/null 2>&1 && bad "bad date accepted" || ok "bad date rejected"
python3 -I "$gen" --board 'Bad Board' --date 2026-12-13 --raw-dir "$fx/full/$N" >/dev/null 2>&1 && bad "bad board accepted" || ok "bad board rejected"
python3 -I "$gen" --board ok3572-c --date 2026-12-14 --raw-dir "$fx/full/$N" >/dev/null 2>&1 && bad "dir/date mismatch accepted" || ok "dir/date mismatch rejected"

[ $fail -eq 0 ] && echo "all passed" || echo "FAILED"
exit $fail
