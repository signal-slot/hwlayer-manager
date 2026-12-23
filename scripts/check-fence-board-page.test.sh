#!/bin/sh
# Self-test of check-fence-board-page.sh. Run: sh scripts/check-fence-board-page.test.sh
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-fence-board-page.sh
work=$(mktemp -d "${TMPDIR:-.}/cfbp-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0

# mkpage file [source] [skip-scenario] [hold-status]
mkpage() {
    src=${2:-sw_sync}
    {
        echo '# In-fence run, test board'
        echo 'Run observed 2026-12-11; portability evidence only.'
        echo "FENCE-SOURCE $src"
        echo 'A software timeline is not a producer.'
        for s in hold signal error badfd timeout; do
            [ "$s" = "$3" ] && continue
            if [ "$s" = hold ] && [ -n "$4" ]; then
                echo "VERDICT fence-hold $4 frame held"
            else
                echo "VERDICT fence-$s PASS ok"
            fi
        done
    } >"$1"
}
run() { out=$(sh "$chk" "$@" 2>&1); rc=$?; }
check() {
    if [ "$rc" -ne "$2" ] || { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -e "$3"; }; then
        echo "FAIL $1 (rc=$rc): $out"; fails=$((fails + 1))
    else
        echo "ok   $1"
    fi
}
P=$work/in-fence-b1-2026-12-11.md

mkpage "$P"; run "$P"; check "good page" 0 '^ok$'
mkpage "$P" tester; run "$P"; check "good, non-sw_sync" 0 '^ok$'

mkpage "$P" sw_sync badfd; run "$P"; check "missing verdict" 1 'no VERDICT fence-badfd'
mkpage "$P"; echo 'VERDICT fence-hold PASS again' >>"$P"
run "$P"; check "duplicate verdict" 1 'duplicate VERDICT fence-hold'
mkpage "$P"; echo 'VERDICT fence-error PASS' >>"$P"; sed -i '/fence-error PASS ok/d' "$P"
run "$P"; check "empty reason" 1 'empty reason'
mkpage "$P"; sed -i 's/fence-signal PASS/fence-signal MAYBE/' "$P"
run "$P"; check "bad status" 1 'no PASS, FAIL or BLOCKED'
mkpage "$P"; sed -i '/FENCE-SOURCE/d' "$P"
run "$P"; check "no FENCE-SOURCE" 1 'no FENCE-SOURCE'
mkpage "$P"; sed -i 's/portability evidence only/evidence/' "$P"
run "$P"; check "no portability phrase" 1 'portability evidence only'
mkpage "$P"; sed -i 's/observed 2026-12-11/observed 2026-12-10/' "$P"
run "$P"; check "wrong date" 1 'does not appear as "observed 2026-12-11"'
mkpage "$P"; echo 'M2 reached on this board.' >>"$P"
run "$P"; check "milestone claim" 1 'milestone claimed as reached'
mkpage "$P"; sed -i '/not a producer/d' "$P"
run "$P"; check "sw_sync PASS without sentence" 1 'not a producer'
mkpage "$P" sw_sync "" BLOCKED; sed -i '/not a producer/d' "$P"
sed -i 's/fence-signal PASS/fence-signal FAIL/' "$P"
run "$P"; check "sw_sync no PASS needs no sentence" 0 '^ok$'
mkpage "$P" vgem; sed -i '/not a producer/d' "$P"
run "$P"; check "vgem PASS without sentence" 1 'FENCE-SOURCE vgem but no sentence "not a producer"'
mkpage "$P" vgem; run "$P"; check "vgem PASS with sentence" 0 '^ok$'
mkpage "$P" vgem "" BLOCKED; sed -i '/not a producer/d' "$P"
sed -i 's/fence-signal PASS/fence-signal FAIL/' "$P"
run "$P"; check "vgem no PASS needs no sentence" 0 '^ok$'
mkpage "$P" pvr-sw; sed -i '/not a producer/d' "$P"
run "$P"; check "pvr-sw PASS without sentence" 1 'FENCE-SOURCE pvr-sw but no sentence "not a producer"'
mkpage "$P" pvr-sw; run "$P"; check "pvr-sw PASS with sentence" 0 '^ok$'
mkpage "$P" pvr-sw "" BLOCKED; sed -i '/not a producer/d' "$P"
sed -i 's/fence-signal PASS/fence-signal FAIL/' "$P"
run "$P"; check "pvr-sw no PASS needs no sentence" 0 '^ok$'
mkpage "$P" galcore; sed -i '/not a producer/d' "$P"
run "$P"; check "galcore PASS without sentence" 1 'FENCE-SOURCE galcore but no sentence "not a producer"'
mkpage "$P" galcore; run "$P"; check "galcore PASS with sentence" 0 '^ok$'
mkpage "$P" galcore "" BLOCKED; sed -i '/not a producer/d' "$P"
sed -i 's/fence-signal PASS/fence-signal FAIL/' "$P"
run "$P"; check "galcore no PASS needs no sentence" 0 '^ok$'
mkpage "$P" "none"; sed -i '/not a producer/d' "$P"
run "$P"; check "none PASS needs no sentence" 0 '^ok$'

mkpage "$work/in-fence-b1-2026-12-11.md"
mkpage "$work/other.md"
run "$work/other.md"; check "bad file name" 1 'file name does not match'
run --bad; check "usage error" 2 ''
run "$work/missing.md"; check "unreadable" 2 ''
# default mode runs on a private tree so repository pages do not matter
mkdir -p "$work/tree/scripts" "$work/tree/docs/fences"
cp "$chk" "$work/tree/scripts/"
dchk=$work/tree/scripts/check-fence-board-page.sh
out=$(sh "$dchk" 2>&1); rc=$?; check "default, no pages" 0 'nothing to check'
mkpage "$work/tree/docs/fences/in-fence-b1-2026-12-11.md"
out=$(sh "$dchk" 2>&1); rc=$?; check "default, in-fence page" 0 '^ok$'

# ---- out-fence pages (fixtures under scripts/testdata/check-fence-board-page/) ----
fx=$here/testdata/check-fence-board-page
O=$work/out-fence-b1-2026-12-11.md
mkout() { cp "$fx/good/out-fence-b1-2026-12-11.md" "$O"; }
mkout; run "$O"; check "out good page" 0 '^ok$'
run "$fx/good/out-fence-b1-2026-12-11.md"; check "out good fixture" 0 '^ok$'
mkout; echo 'VERDICT out-fence-timing FAIL second series' >>"$O"
run "$O"; check "out several timing verdicts ok" 0 '^ok$'
mkout; sed -i '/out-fence-timing PASS/d' "$O"
run "$O"; check "out missing timing verdict" 1 'no VERDICT out-fence-timing'
mkout; sed -i 's/out-fence-timing PASS .*/out-fence-timing PASS/' "$O"
run "$O"; check "out empty reason" 1 'empty reason'
mkout; sed -i 's/out-fence-timing PASS/out-fence-timing MAYBE/' "$O"
run "$O"; check "out bad status" 1 'no PASS, FAIL or BLOCKED'
mkout; echo 'VERDICT out-fence-timing PASS' >>"$O"
run "$O"; check "out malformed second verdict" 1 'empty reason'
mkout; sed -i 's/portability evidence only/evidence/' "$O"
run "$O"; check "out no portability phrase" 1 'portability evidence only'
mkout; sed -i 's/observed 2026-12-11/observed 2026-12-10/' "$O"
run "$O"; check "out wrong date" 1 'does not appear as "observed 2026-12-11"'
mkout; echo 'M3 passed on this board.' >>"$O"
run "$O"; check "out milestone claim" 1 'milestone claimed as reached'
for k in no-verdict bad-status no-portability wrong-date milestone; do
    run "$fx/bad/out-fence-$k-2026-12-11.md"; check "out fixture bad/$k" 1 ''
done
mkout; run "$P" "$O"; check "in and out together" 0 '^ok$'
mkout; sed -i '/out-fence-timing PASS/d' "$O"; run "$P" "$O"; check "in ok, out fails" 1 'no VERDICT out-fence-timing'

# ---- implicit-sync pages ----
I=$work/implicit-sync-b1-2026-12-11.md
mkimp() { cp "$fx/good/implicit-sync-b1-2026-12-11.md" "$I"; }
mkimp; run "$I"; check "implicit good page" 0 '^ok$'
run "$fx/good/implicit-sync-tester-2026-12-11.md"; check "implicit good, non-sw_sync" 0 '^ok$'
mkimp; sed -i '/implicit-hold/d' "$I"
run "$I"; check "implicit missing hold" 1 'no VERDICT implicit-hold'
mkimp; sed -i '/implicit-override/d' "$I"
run "$I"; check "implicit missing override" 1 'no VERDICT implicit-override'
mkimp; echo 'VERDICT implicit-hold FAIL again' >>"$I"
run "$I"; check "implicit duplicate" 1 'duplicate VERDICT implicit-hold'
mkimp; sed -i 's/implicit-override PASS .*/implicit-override PASS/' "$I"
run "$I"; check "implicit empty reason" 1 'empty reason'
mkimp; sed -i 's/implicit-hold PASS/implicit-hold MAYBE/' "$I"
run "$I"; check "implicit bad status" 1 'no PASS, FAIL or BLOCKED'
mkimp; echo 'VERDICT implicit-other PASS x' >>"$I"
run "$I"; check "implicit unknown scenario" 1 'unknown scenario'
mkimp; sed -i '/FENCE-SOURCE/d' "$I"
run "$I"; check "implicit no FENCE-SOURCE" 1 'no FENCE-SOURCE'
mkimp; sed -i 's/portability evidence only/evidence/' "$I"
run "$I"; check "implicit no portability phrase" 1 'portability evidence only'
mkimp; sed -i 's/observed 2026-12-11/observed 2026-12-10/' "$I"
run "$I"; check "implicit wrong date" 1 'does not appear as "observed 2026-12-11"'
mkimp; echo 'M1 met.' >>"$I"
run "$I"; check "implicit milestone claim" 1 'milestone claimed as reached'
mkimp; sed -i '/not a producer/d' "$I"
run "$I"; check "implicit sw_sync PASS without sentence" 1 'not a producer'
mkimp; sed -i '/not a producer/d;s/implicit-hold PASS/implicit-hold BLOCKED/;s/implicit-override PASS/implicit-override FAIL/' "$I"
run "$I"; check "implicit sw_sync no PASS needs no sentence" 0 '^ok$'
mkimp; sed -i 's/FENCE-SOURCE .*/FENCE-SOURCE vgem/;/not a producer/d' "$I"
run "$I"; check "implicit vgem PASS without sentence" 1 'FENCE-SOURCE vgem but no sentence'
mkimp; sed -i 's/FENCE-SOURCE .*/FENCE-SOURCE vgem/' "$I"
run "$I"; check "implicit vgem PASS with sentence" 0 '^ok$'
for k in no-source no-sentence bad-status no-portability wrong-date milestone; do
    run "$fx/bad/implicit-sync-$k-2026-12-11.md"; check "implicit fixture bad/$k" 1 ''
done

# release-producer rule set
R=$work/release-producer-b1-2026-12-11.md
mkrel() {
    {
        echo '# Release-fence producer run on b1, observed 2026-12-11'
        echo 'Short result (observed 2026-12-11): `RELEASE_PRODUCER_VERDICT PASS`. This is portability evidence only.'
        echo 'VERDICT out-fence-timing PASS 600 frames'
        echo '```'
        echo 'RELEASE_PRODUCER_VERDICT PASS 10 fences sent and received'
        echo '```'
    } >"$R"
}
mkrel; run "$R"; check "release good page" 0 '^ok$'
run "$here/../docs/fences/release-producer-rpi4-2026-12-12.md" "$here/../docs/fences/release-producer-stm32mp257f-dk-2026-12-12.md"; check "release merged pages" 0 '^ok$'
mkrel; sed -i '/^RELEASE_PRODUCER_VERDICT/d' "$R"
run "$R"; check "release (a) no verdict line" 1 'no RELEASE_PRODUCER_VERDICT'
mkrel; sed -i 's/^RELEASE_PRODUCER_VERDICT PASS .*/RELEASE_PRODUCER_VERDICT PASS/' "$R"
run "$R"; check "release (a) empty reason" 1 'no RELEASE_PRODUCER_VERDICT'
mkrel; sed -i 's/^RELEASE_PRODUCER_VERDICT PASS/RELEASE_PRODUCER_VERDICT MAYBE/' "$R"
run "$R"; check "release (a) bad status" 1 'no RELEASE_PRODUCER_VERDICT'
mkrel; echo 'RELEASE_PRODUCER_VERDICT FAIL again' >>"$R"
run "$R"; check "release (a) duplicate verdict" 1 'duplicate RELEASE_PRODUCER_VERDICT'
mkrel; sed -i 's/portability evidence only/evidence/' "$R"
run "$R"; check "release (b) no portability phrase" 1 'portability evidence only'
mkrel; sed -i 's/observed 2026-12-11/observed 2026-12-10/' "$R"
run "$R"; check "release (c) wrong date" 1 'does not appear as "observed 2026-12-11"'
mkrel; echo 'M2 reached.' >>"$R"
run "$R"; check "release (d) milestone claim" 1 'milestone claimed as reached'
mkrel; echo 'M3 passed. claims-ok' >>"$R"
run "$R"; check "release (d) no claims-ok opt-out" 1 'milestone claimed as reached'

# default mode on the private tree with all three kinds
mkdir -p "$work/tree/docs/fences"
mkpage "$work/tree/docs/fences/in-fence-b1-2026-12-11.md"; mkout; mkimp
cp "$O" "$I" "$work/tree/docs/fences/"
out=$(sh "$dchk" 2>&1); rc=$?; check "default checks all three kinds" 0 '^ok$'
sed -i '/implicit-hold/d' "$work/tree/docs/fences/implicit-sync-b1-2026-12-11.md"
out=$(sh "$dchk" 2>&1); rc=$?; check "default flags bad implicit page" 1 'no VERDICT implicit-hold'
sed -i '/out-fence-timing/d' "$work/tree/docs/fences/out-fence-b1-2026-12-11.md"
out=$(sh "$dchk" 2>&1); rc=$?; check "default flags bad out-fence page" 1 'no VERDICT out-fence-timing'
mkrel; cp "$R" "$work/tree/docs/fences/"; sed -i '/^RELEASE_PRODUCER_VERDICT/d' "$work/tree/docs/fences/release-producer-b1-2026-12-11.md"
out=$(sh "$dchk" 2>&1); rc=$?; check "default flags bad release-producer page" 1 'no RELEASE_PRODUCER_VERDICT'

# ---- in-fence-screen pages ----
SG=$fx/good/in-fence-screen-b1-2026-12-11.md
S=$work/in-fence-screen-b1-2026-12-11.md
mksc() { cp "$SG" "$S"; }
run "$SG"; check "screen good fixture" 0 '^ok$'
mksc; sed -i '/^SCREEN-SIGNALLED/d' "$S"
run "$S"; check "screen (a) missing SCREEN-SIGNALLED" 1 'no SCREEN-SIGNALLED'
mksc; sed -i '/^SCREEN-HELD/d' "$S"
run "$S"; check "screen (a) missing SCREEN-HELD" 1 'no SCREEN-HELD'
mksc; sed -i 's/^SCREEN-HELD FRAME-A.*/SCREEN-HELD NO-PICTURE observed 2026-12-11 KVM showed no picture/;/held.jpg/d' "$S"
run "$S"; check "screen NO-PICTURE needs no jpg" 0 '^ok$'
mksc; sed -i 's/^SCREEN-HELD FRAME-A.*/SCREEN-HELD NOT-MEASURED not measured/;/held.jpg/d' "$S"
run "$S"; check "screen NOT-MEASURED needs no jpg" 0 '^ok$'
for k in no-signalled duplicate-held malformed no-tag no-log no-jpg empty-reason bad-f4; do
    run "$fx/bad/in-fence-screen-$k-b1-2026-12-11.md"; check "screen fixture bad/$k" 1 ''
done
run "$fx/bad/in-fence-screen-duplicate-held-b1-2026-12-11.md"; check "screen (a) duplicate" 1 'duplicate SCREEN-HELD'
run "$fx/bad/in-fence-screen-malformed-b1-2026-12-11.md"; check "screen (a) malformed" 1 'has no FRAME-A'
run "$fx/bad/in-fence-screen-empty-reason-b1-2026-12-11.md"; check "screen (a) empty reason" 1 'empty reason'
run "$fx/bad/in-fence-screen-bad-f4-b1-2026-12-11.md"; check "screen (a) bad F4 form" 1 'SCREEN-F4-x has no FRAME-A'
run "$fx/bad/in-fence-screen-no-tag-b1-2026-12-11.md"; check "screen (b) no observed tag" 1 'neither "observed 2026-12-11"'
run "$fx/bad/in-fence-screen-no-log-b1-2026-12-11.md"; check "screen (c) no harness log" 1 'harness log'
run "$fx/bad/in-fence-screen-no-jpg-b1-2026-12-11.md"; check "screen (d) no jpg" 1 'no reference to a .jpg'
mksc; sed -i 's/held.jpg/held.png/' "$S"
run "$S"; check "screen (d) png is not jpg" 1 'no reference to a .jpg'
mksc; sed -i '/^VERDICT fence-hold/d' "$S"
run "$S"; check "screen page also gets in-fence rules" 1 'no VERDICT fence-hold'
mkpage "$P"; run "$P"; check "plain in-fence page unaffected by screen rules" 0 '^ok$'

# ---- panthor source and PANTHOR-PROBE lines ----
mkpan() {
    mkpage "$P" tester
    sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE panthor reason=opened/;/not a producer/d' "$P"
    {
        echo 'PANTHOR-PROBE hold PASS wait job held 500 ms'
        echo 'PANTHOR-PROBE gpu-release PASS GPU job release ended the wait'
        echo 'PANTHOR-PROBE cpu-release PASS CPU write release ended the wait'
        echo 'PANTHOR-PROBE destroy-status PASS status -125 after GROUP_DESTROY'
        echo 'PANTHOR-PROBE timeout-hold BLOCKED hold limit 4000 ms, job timeout 5000 ms'
    } >>"$P"
}
mkpan; run "$P"; check "panthor good page" 0 '^ok$'
mkpan; sed -i '/PANTHOR-PROBE/d' "$P"
run "$P"; check "panthor opened, no probe lines" 0 '^ok$'
mkpan; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE panthor reason=opened margin=100/' "$P"
run "$P"; check "panthor opened with extra field" 0 '^ok$'
mkpan; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE panthor/' "$P"
run "$P"; check "panthor without reason=opened" 1 'needs reason=opened'
for r in panthor-not-present panthor-permission-denied panthor-no-syncobj panthor-group-unusable \
    panthor-lookup-failed-io panthor-open-failed-busy panthor-setup-failed-dev-query \
    panthor-setup-failed-vm-create panthor-setup-failed-bo-create panthor-setup-failed-vm-bind \
    panthor-setup-failed-mmap panthor-setup-failed-group-create; do
    mkpage "$P" tester BLOCKED; sed -i "s/^FENCE-SOURCE .*/FENCE-SOURCE none reason=$r/;s/PASS ok/BLOCKED $r/" "$P"
    sed -i 's/fence-hold BLOCKED frame held/fence-hold BLOCKED no source/' "$P"
    run "$P"; check "panthor reason $r" 0 '^ok$'
done
mkpage "$P" tester; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE none reason=panthor-bogus/' "$P"
run "$P"; check "panthor unknown reason" 1 'unknown panthor reason'
mkpage "$P" tester; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE none reason=panthor-setup-failed-frob/' "$P"
run "$P"; check "panthor unknown setup step" 1 'unknown panthor reason'
mkpage "$P" tester; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE none reason=panthor-not-present/' "$P"
run "$P"; check "panthor none with PASS verdicts" 1 'PASS although FENCE-SOURCE none reason=panthor'
mkpan; sed -i 's/PANTHOR-PROBE hold PASS/PANTHOR-PROBE hold MAYBE/' "$P"
run "$P"; check "probe bad status" 1 'PANTHOR-PROBE hold has no PASS'
mkpan; sed -i 's/PANTHOR-PROBE hold PASS.*/PANTHOR-PROBE hold PASS/' "$P"
run "$P"; check "probe empty details" 1 'PANTHOR-PROBE hold has an empty reason'
mkpan; echo 'PANTHOR-PROBE frob PASS x' >>"$P"
run "$P"; check "probe unknown check" 1 'unknown check in PANTHOR-PROBE'
mkpan; echo 'PANTHOR-PROBE hold FAIL again' >>"$P"
run "$P"; check "probe duplicate" 1 'duplicate PANTHOR-PROBE hold'
mkpan; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE tester/' "$P"
run "$P"; check "probe without panthor source" 1 'no panthor FENCE-SOURCE line'
mkpan; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE none reason=panthor-not-present/;s/PASS/BLOCKED/' "$P"
run "$P"; check "probe BLOCKED with panthor none source" 0 '^ok$'
mkpan; sed -i 's/timeout-hold BLOCKED/timeout-hold PASS/' "$P"
run "$P"; check "hold-limit reason as PASS (probe)" 1 'hold-limit reason with PASS'
mkpan; sed -i 's/fence-timeout PASS ok/fence-timeout PASS hold limit 4000 ms/' "$P"
run "$P"; check "hold-limit reason as PASS (verdict)" 1 'hold-limit reason with PASS'
mkpan; sed -i 's/fence-timeout PASS ok/fence-timeout BLOCKED hold 5000 ms over hold limit 4000 ms/' "$P"
run "$P"; check "hold-limit reason BLOCKED accepted" 0 '^ok$'
mkpan; sed -i 's/fence-timeout PASS ok/fence-timeout BLOCKED hold over hold limit 5000 ms/' "$P"
run "$P"; check "hold-limit reason without 4000" 1 'does not name the 4000 ms limit'
mkpage "$P" sw_sync; sed -i 's/fence-timeout PASS ok/fence-timeout BLOCKED hold limit 3000 ms/' "$P"
run "$P"; check "hold-limit rule is panthor only" 0 '^ok$'
mkpage "$P" sw_sync; echo 'PANTHOR-PROBE hold PASS x' >>"$P"
run "$P"; check "probe line on a sw_sync page" 1 'no panthor FENCE-SOURCE line'
# implicit-sync page
mkimp; sed -i 's/FENCE-SOURCE .*/FENCE-SOURCE panthor reason=opened/;/not a producer/d' "$I"
run "$I"; check "implicit panthor needs no producer sentence" 0 '^ok$'
mkimp; sed -i 's/FENCE-SOURCE .*/FENCE-SOURCE none reason=panthor-no-syncobj/' "$I"
run "$I"; check "implicit panthor none with PASS" 1 'PASS although FENCE-SOURCE none reason=panthor'
mkimp; sed -i 's/FENCE-SOURCE .*/FENCE-SOURCE panthor reason=opened/;s/implicit-hold PASS.*/implicit-hold BLOCKED hold limit 4000 ms/' "$I"
run "$I"; check "implicit hold-limit BLOCKED" 0 '^ok$'
mkimp; sed -i 's/FENCE-SOURCE .*/FENCE-SOURCE panthor reason=opened/;s/implicit-hold PASS.*/implicit-hold PASS hold limit 4000 ms/' "$I"
run "$I"; check "implicit hold-limit PASS" 1 'hold-limit reason with PASS'

# ---- v3d-producer-run pages: in-fence rules plus v3d source and V3D-PROBE lines ----
V=$work/v3d-producer-run-rpi5-2026-12-11.md
mkv3d() {
    mkpage "$V" tester
    sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE v3d reason=opened/;/not a producer/d' "$V"
    {
        echo 'V3D-SOURCE gen=71 block_bytes=4096 segments=100 segment_us=120.0 runout_ms=12000 release_ms=0.120'
        echo 'V3D-PROBE ident PASS gen=71 csd=1 cpu_queue=1 multisync=1 reset_counter=0'
        echo 'V3D-PROBE hold PASS held_ms=3000 status=0'
        echo 'V3D-PROBE cpu-release PASS signal_ms=0.120 status=1'
        echo 'V3D-PROBE runout BLOCKED reason=v3d-not-tried'
    } >>"$V"
}
mkv3d; run "$V"; check "v3d good page" 0 '^ok$'
mkpage "$V" tester; sed -i '/^VERDICT fence-hold/d' "$V"; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE v3d reason=opened/' "$V"
run "$V"; check "v3d page gets in-fence rules" 1 'no VERDICT fence-hold'
mkv3d; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE v3d/' "$V"
run "$V"; check "v3d without reason=opened" 1 'needs reason=opened'
for r in v3d-not-tried v3d-not-present v3d-permission-denied v3d-no-syncobj v3d-lookup-failed-io \
    v3d-open-failed-busy v3d-unknown-gen-60 v3d-setup-failed-get-param v3d-setup-failed-bo-create \
    v3d-setup-failed-bo-offset v3d-setup-failed-mmap v3d-setup-failed-syncobj \
    v3d-calibration-failed-submit v3d-calibration-failed-export v3d-calibration-failed-timeout \
    v3d-calibration-failed-status v3d-calibration-failed-too-fast v3d-self-test-failed-hold \
    v3d-self-test-failed-release v3d-self-test-failed-status; do
    mkv3d; sed -i "s/^FENCE-SOURCE .*/FENCE-SOURCE none reason=$r/;s/PASS/BLOCKED/" "$V"
    run "$V"; check "v3d reason $r" 0 '^ok$'
done
mkv3d; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE none reason=v3d-bogus/' "$V"
run "$V"; check "v3d unknown reason" 1 'unknown v3d reason'
mkv3d; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE none reason=v3d-self-test-failed-frob/' "$V"
run "$V"; check "v3d unknown self-test step" 1 'unknown v3d reason'
mkv3d; sed -i 's/^FENCE-SOURCE .*/FENCE-SOURCE none reason=v3d-not-present/' "$V"
run "$V"; check "v3d none with PASS" 1 'PASS although FENCE-SOURCE none reason=v3d'
mkv3d; sed -i 's/V3D-PROBE hold PASS/V3D-PROBE hold MAYBE/' "$V"
run "$V"; check "v3d probe bad status" 1 'V3D-PROBE hold has no PASS'
mkv3d; echo 'V3D-PROBE frob PASS x' >>"$V"
run "$V"; check "v3d probe unknown check" 1 'unknown check in V3D-PROBE'
mkv3d; echo 'V3D-PROBE hold FAIL again' >>"$V"
run "$V"; check "v3d probe duplicate" 1 'duplicate V3D-PROBE hold'
mkv3d; echo 'V3D-PROBE after-stall PASS' >>"$V"
run "$V"; check "v3d probe empty details" 1 'V3D-PROBE after-stall has an empty reason'
mkpage "$V" sw_sync; echo 'V3D-PROBE hold PASS x' >>"$V"
run "$V"; check "v3d probe on a sw_sync page" 1 'no v3d FENCE-SOURCE line'
mkv3d; sed -i 's/fence-timeout PASS ok/fence-timeout BLOCKED fence source v3d cannot hold 12000 ms (holds up to 10000 ms), hold limit/' "$V"
run "$V"; check "v3d hold-limit BLOCKED naming 10000" 0 '^ok$'
mkv3d; sed -i 's/fence-timeout PASS ok/fence-timeout BLOCKED hold limit 4000 ms/' "$V"
run "$V"; check "v3d hold-limit not naming 10000" 1 'does not name the 10000 ms limit'
mkv3d; sed -i 's/fence-timeout PASS ok/fence-timeout PASS hold limit 10000 ms/' "$V"
run "$V"; check "v3d hold-limit as PASS" 1 'hold-limit reason with PASS'
mkv3d; sed -i 's/fence-hold PASS ok/fence-hold FAIL x/' "$V"
run "$V"; check "v3d FAIL verdict accepted" 0 '^ok$'
mkv3d; sed -i 's/observed 2026-12-11/observed 2026-12-10/' "$V"
run "$V"; check "v3d needs the observed date" 1 'does not appear as "observed 2026-12-11"'
# the panthor rules do not leak into v3d pages and the other way round
mkpan; run "$P"; check "panthor page still ok" 0 '^ok$'

# non-in-fence (cpu-release separation) pages
mkcpu() {
    {
        echo '# cpu-release separation, test board'
        echo 'This is portability evidence only. It makes no claim toward a milestone.'
        echo '| Kernel | `6.18.65-test`, aarch64 | observed 2026-12-20 |'
        echo 'A conclusion is inferred; the driver was read from source (not measured here).'
        echo 'PANTHOR-PROBE cpu-release PASS CPU write ended the wait'
        echo '## End state (ssh check, 2026-12-20)'
        echo 'Read over ssh: the board was left as found.'
    } >"$1"
}
C=$work/panthor-cpu-release-separation-b1-2026-12-20.md
mkcpu "$C"; run "$C"; check "cpu-release good page" 0 '^ok$'
mkcpu "$C"; run --cpu-release "$C"; check "cpu-release explicit mode" 0 '^ok$'
mkcpu "$C"; sed -i '/End state/d;/over ssh/d' "$C"
run "$C"; check "cpu-release missing end state" 1 'no end-state line mentioning ssh'
mkcpu "$C"; echo 'M2 reached on this board.' >>"$C"
run "$C"; check "cpu-release milestone claim" 1 'milestone claimed as reached'
mkcpu "$C"; sed -i '/Kernel/d' "$C"
run "$C"; check "cpu-release no kernel line" 1 'no kernel/environment line'
mkcpu "$C"; sed -i 's/observed 2026-12-20/observed 2026-12-19/' "$C"
run "$C"; check "cpu-release wrong date" 1 'does not appear as "observed 2026-12-20"'
mkcpu "$C"; sed -i 's/inferred/x/;s/read from source/x/;s/not measured/x/' "$C"
run "$C"; check "cpu-release no other tag" 1 'no claim tag'
mkcpu "$C"; echo 'PANTHOR-PROBE frob PASS x' >>"$C"
run "$C"; check "cpu-release unknown probe check" 1 'unknown check in PANTHOR-PROBE'
mkcpu "$C"; echo 'PANTHOR-PROBE hold MAYBE x' >>"$C"
run "$C"; check "cpu-release bad probe status" 1 'PANTHOR-PROBE hold has no PASS'
mkcpu "$C"; echo 'PANTHOR-PROBE hold PASS' >>"$C"
run "$C"; check "cpu-release empty probe reason" 1 'PANTHOR-PROBE hold has an empty reason'
run --cpu-release; check "cpu-release mode without page" 2 'usage'
for f in "$here"/../docs/fences/panthor-cpu-release-separation-*-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md; do
    [ -f "$f" ] || continue
    run "$f"; check "repo page ${f##*/}" 0 '^ok$'
done

# readiness-latch pages
mkrl() {
    {
        echo '# readiness-latch, test board'
        echo 'Run observed 2026-12-24; portability evidence only.'
        echo "FENCE-SOURCE ${2:-panthor} reason=opened"
        echo 'A software timeline is not a producer.'
        for s in below-latch above-latch above-hold; do
            echo "VERDICT readiness-latch-$s PASS ok"
        done
    } >"$1"
}
RL=$work/readiness-latch-b1-2026-12-24.md
mkrl "$RL"; run "$RL"; check "readiness-latch good page" 0 '^ok$'
mkrl "$RL" kbase-kcpu; sed -i '/not a producer/d' "$RL"
run "$RL"; check "readiness-latch kbase-kcpu PASS needs no sentence" 0 '^ok$'
mkrl "$RL"; sed -i '/above-hold/d' "$RL"
run "$RL"; check "readiness-latch missing above-hold" 1 'readiness-latch-b1-2026-12-24.md:1: no VERDICT readiness-latch-above-hold'
mkrl "$RL"; echo 'VERDICT readiness-latch-below-latch FAIL again' >>"$RL"
run "$RL"; check "readiness-latch duplicate" 1 'duplicate VERDICT readiness-latch-below-latch'
mkrl "$RL"; sed -i 's/above-latch PASS/above-latch MAYBE/' "$RL"
run "$RL"; check "readiness-latch bad status" 1 'no PASS, FAIL or BLOCKED'
mkrl "$RL"; sed -i 's/above-latch PASS ok/above-latch PASS/' "$RL"
run "$RL"; check "readiness-latch empty reason" 1 'empty reason'
mkrl "$RL"; echo 'VERDICT readiness-latch-bogus PASS x' >>"$RL"
run "$RL"; check "readiness-latch unknown case" 1 'unknown case'
mkrl "$RL"; sed -i '/FENCE-SOURCE/d' "$RL"
run "$RL"; check "readiness-latch no FENCE-SOURCE" 1 'no FENCE-SOURCE'
mkrl "$RL"; sed -i 's/portability evidence only/evidence/' "$RL"
run "$RL"; check "readiness-latch no portability phrase" 1 'portability evidence only'
mkrl "$RL"; sed -i 's/observed 2026-12-24/observed 2026-12-23/' "$RL"
run "$RL"; check "readiness-latch wrong date" 1 'does not appear as "observed 2026-12-24"'
mkrl "$RL"; echo 'M3 reached on this board.' >>"$RL"
run "$RL"; check "readiness-latch milestone claim" 1 'milestone claimed as reached'
mkrl "$RL" sw_sync; sed -i '/not a producer/d' "$RL"
run "$RL"; check "readiness-latch sw_sync PASS without sentence" 1 'not a producer'
mkrl "$RL" galcore; sed -i '/not a producer/d;s/ PASS / BLOCKED /' "$RL"
run "$RL"; check "readiness-latch harness source without PASS ok" 0 '^ok$'
# default set picks up the page (run in a copy of the tree layout)
mkdir -p "$work/tree/scripts" "$work/tree/docs/fences"
cp "$chk" "$work/tree/scripts/"
mkrl "$work/tree/docs/fences/readiness-latch-b1-2026-12-24.md"
sed -i '/above-hold/d' "$work/tree/docs/fences/readiness-latch-b1-2026-12-24.md"
run_tree() { out=$(sh "$work/tree/scripts/check-fence-board-page.sh" 2>&1); rc=$?; }
run_tree; check "readiness-latch in default set" 1 'readiness-latch-b1-2026-12-24.md:1: no VERDICT readiness-latch-above-hold'

[ "$fails" -eq 0 ] && echo "all passed" || { echo "$fails failed"; exit 1; }
