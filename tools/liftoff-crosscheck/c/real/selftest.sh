#!/usr/bin/env bash
# Self-test of the real-device driver (driver_real.c, PROTOCOL-real.md) that
# never opens a DRM device: builds it with `build-liftoff-aarch64.sh --host`
# (arguments are passed on), then checks argument handling, --dry-run output
# lines word for word, the skip reasons that need no device, the
# composition-layer opt-in (lines with it on, off and absent), the modeset
# opt-in (same lines with it on, off and absent; refusals), and that a
# non-DRM node (/dev/null) is refused before any frame line.
#
# Set LIFTOFF_REAL_DRIVER to a built host driver to skip the build.
# Needs $TMPDIR (not /tmp), a C compiler and libdrm headers. Not run in CI.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
build="$here/../../build-liftoff-aarch64.sh"

[ -n "${TMPDIR:-}" ] || {
	echo "TMPDIR must be set" >&2
	exit 2
}
scratch="$(mktemp -d "$TMPDIR/liftoff-real-selftest.XXXXXX")"
trap 'rm -rf "$scratch"' EXIT

fails=0
check() {
	local name="$1" expected="$2" actual="$3"
	if [ "$expected" == "$actual" ]; then
		echo "PASS $name"
	else
		echo "FAIL $name"
		echo "  expected:"
		printf '    %s\n' "$expected"
		echo "  actual:"
		printf '    %s\n' "$actual"
		fails=$((fails + 1))
	fi
}

# 1. Build (host mode).
if [ -n "${LIFTOFF_REAL_DRIVER:-}" ]; then
	driver="$LIFTOFF_REAL_DRIVER"
else
	driver="$(bash "$build" --host "$@" | tail -n1)"
fi
[ -x "$driver" ] || {
	echo "FAIL build: no driver binary ('$driver')"
	exit 1
}
echo "driver: $driver"

# 2. Input: plane/output records are accepted and ignored; frames cover NV12,
#    an empty frame, a missing buffer, a tiled modifier and an unknown format.
input="$scratch/frames.xcheck"
cat >"$input" <<'EOF'
xcheck 1
origin synthetic 2026-11-29 self-test frames of the real-device driver, imitates no device
profile generic
output 40 1920 1080 60000
plane 31 kind=primary outputs=0x1 zpos=fixed:0 alpha=0 blend=- transforms=- scaling=none max_source=none full_output=0
  format XR24 0x0
buffer 100 1920 1080 XR24 0x0
buffer 101 640 480 AR24 0x0
buffer 102 1280 720 NV12 0x0
buffer 103 256 256 AR24 0x0100000000000001
buffer 104 64 64 Y210 0x0
frame two-layer output=40
  layer buffer=100 src=0,0,1920,1080 dst=0,0,1920,1080 z=0 alpha=65535 blend=opaque transform=normal
  layer buffer=101 src=0,0,640,480 dst=100,100,640,480 z=1 blend=premul
end
frame video output=40
  layer buffer=100 src=0,0,1920,1080 dst=0,0,1920,1080 z=0
  layer buffer=102 src=0,0,1280,720 dst=0,0,1920,1080 z=1 transform=rot180+flip_h
  layer buffer=101 src=0,0,640,480 dst=0,0,640,480 z=1 blend=coverage alpha=32768
end
frame empty output=40
end
frame missing output=40
  layer buffer=999 src=0,0,1,1 dst=0,0,1,1 z=0
end
frame tiled output=40
  layer buffer=103 src=0,0,256,256 dst=0,0,256,256 z=0
end
frame odd-format output=99
  layer buffer=104 src=0,0,64,64 dst=0,0,64,64 z=0
end
EOF

expected="frame 0 two-layer liftoff verdict=skipped:dry-run placed=0/2 planes=0:-,1:- composed=- apply_ns=0 test_ns=0
frame 1 video liftoff verdict=skipped:dry-run placed=0/3 planes=0:-,1:-,2:- composed=- apply_ns=0 test_ns=0
frame 2 empty liftoff verdict=skipped:dry-run placed=0/0 planes=- composed=- apply_ns=0 test_ns=0
frame 3 missing liftoff verdict=skipped:unknown-buffer placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0
frame 4 tiled liftoff verdict=skipped:unsupported-modifier placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0
frame 5 odd-format liftoff verdict=skipped:unsupported-format placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0
done frames=6"
rc=0
out="$("$driver" --dry-run "$input" 2>"$scratch/err")" || rc=$?
check "--dry-run exit status" 0 "$rc"
check "--dry-run lines" "$expected" "$out"

# 3. Every frame line matches the grammar of PROTOCOL-real.md.
re='^frame [0-9]+ [^ ]+ liftoff verdict=(accept|reject:E[A-Z0-9]+|skipped:[a-z0-9-]+(-E[A-Z0-9]+)?) placed=[0-9]+/[0-9]+ planes=(-|[0-9]+:([0-9]+|-)(,[0-9]+:([0-9]+|-))*) composed=(-|[0-9]+(,[0-9]+)*) apply_ns=[0-9]+ test_ns=[0-9]+$'
# The same with the composition-layer opt-in on.
re_comp="${re%\$} comp=([0-9]+|-)\$"
bad=""
while IFS= read -r line; do
	case "$line" in
	"done "*) [[ "$line" =~ ^done\ frames=[0-9]+$ ]] || bad="$line" ;;
	*) [[ "$line" =~ $re ]] || bad="$line" ;;
	esac
done <<<"$out"
check "line grammar" "" "$bad"

# 3b. Composition-layer opt-in (PROTOCOL-real.md), ../testdata/composition.xcheck:
#     with "on" every frame line ends with comp=, with "off" or without the
#     line the lines are those of the plain format. Without a device no frame
#     runs, so where the composition layer goes is checked in ../selftest.sh
#     (fake driver) only.
comp_input="$here/../testdata/composition.xcheck"
comp_off="frame 0 fits liftoff verdict=skipped:dry-run placed=0/2 planes=0:-,1:- composed=- apply_ns=0 test_ns=0
frame 1 beyond-planes liftoff verdict=skipped:dry-run placed=0/3 planes=0:-,1:-,2:- composed=- apply_ns=0 test_ns=0
done frames=2"
comp_on="frame 0 fits liftoff verdict=skipped:dry-run placed=0/2 planes=0:-,1:- composed=- apply_ns=0 test_ns=0 comp=-
frame 1 beyond-planes liftoff verdict=skipped:dry-run placed=0/3 planes=0:-,1:-,2:- composed=- apply_ns=0 test_ns=0 comp=-
done frames=2"
rc=0
out="$("$driver" --dry-run "$comp_input" 2>"$scratch/err")" || rc=$?
check "composition layer on: --dry-run lines" "0 $comp_on" "$rc $out"
bad=""
while IFS= read -r line; do
	case "$line" in
	"done "*) ;;
	*) [[ "$line" =~ $re_comp ]] || bad="$line" ;;
	esac
done <<<"$out"
check "composition layer on: line grammar" "" "$bad"
sed 's/^liftoff-composition-layer on$/liftoff-composition-layer off/' "$comp_input" >"$scratch/comp-off.xcheck"
out="$("$driver" --dry-run "$scratch/comp-off.xcheck" 2>"$scratch/err")" || true
check "composition layer off: --dry-run lines" "$comp_off" "$out"
grep -v '^liftoff-composition-layer' "$comp_input" >"$scratch/comp-absent.xcheck"
out="$("$driver" --dry-run "$scratch/comp-absent.xcheck" 2>"$scratch/err")" || true
check "composition layer absent: --dry-run lines" "$comp_off" "$out"
# A skip that needs no device keeps comp= too.
sed 's/buffer=102 /buffer=999 /' "$comp_input" >"$scratch/comp-missing.xcheck"
out="$("$driver" --dry-run "$scratch/comp-missing.xcheck" 2>"$scratch/err")" || true
check "composition layer on: unknown-buffer line" \
	"frame 1 beyond-planes liftoff verdict=skipped:unknown-buffer placed=0/3 planes=0:-,1:-,2:- composed=- apply_ns=0 test_ns=0 comp=-" \
	"$(grep '^frame 1 ' <<<"$out")"

# 3c. Modeset opt-in (PROTOCOL-real.md), ../testdata/modeset.xcheck: the
#     frame lines are the same with "on", "off" and without the line (the
#     opt-in adds no field). Without a device no CRTC is looked at, so the
#     TEST_ONLY modeset itself and skipped:no-mode need a device; the fake
#     driver (../selftest.sh) cannot model them either: fake_drm has no CRTC
#     mode state, connectors or encoders.
ms_input="$here/../testdata/modeset.xcheck"
ms_lines="frame 0 two-layer liftoff verdict=skipped:dry-run placed=0/2 planes=0:-,1:- composed=- apply_ns=0 test_ns=0
frame 1 primary-only liftoff verdict=skipped:dry-run placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0
done frames=2"
rc=0
out="$("$driver" --dry-run "$ms_input" 2>"$scratch/err")" || rc=$?
check "modeset on: --dry-run lines" "0 $ms_lines" "$rc $out"
bad=""
while IFS= read -r line; do
	case "$line" in
	"done "*) ;;
	*) [[ "$line" =~ $re ]] || bad="$line" ;;
	esac
done <<<"$out"
check "modeset on: line grammar" "" "$bad"
sed 's/^liftoff-modeset on$/liftoff-modeset off/' "$ms_input" >"$scratch/ms-off.xcheck"
out="$("$driver" --dry-run "$scratch/ms-off.xcheck" 2>"$scratch/err")" || true
check "modeset off: --dry-run lines" "$ms_lines" "$out"
grep -v '^liftoff-modeset' "$ms_input" >"$scratch/ms-absent.xcheck"
out="$("$driver" --dry-run "$scratch/ms-absent.xcheck" 2>"$scratch/err")" || true
check "modeset absent: --dry-run lines" "$ms_lines" "$out"
# A skip that needs no device is unchanged by the opt-in.
sed 's/buffer=101 /buffer=999 /' "$ms_input" >"$scratch/ms-missing.xcheck"
out="$("$driver" --dry-run "$scratch/ms-missing.xcheck" 2>"$scratch/err")" || true
check "modeset on: unknown-buffer line" \
	"frame 0 two-layer liftoff verdict=skipped:unknown-buffer placed=0/2 planes=0:-,1:- composed=- apply_ns=0 test_ns=0" \
	"$(grep '^frame 0 ' <<<"$out")"
# With both opt-ins on, the line ends with comp= only.
sed 's/^liftoff-modeset on$/&\nliftoff-composition-layer on/' "$ms_input" >"$scratch/ms-comp.xcheck"
out="$("$driver" --dry-run "$scratch/ms-comp.xcheck" 2>"$scratch/err")" || true
check "modeset and composition layer on: --dry-run lines" \
	"$(sed '/^frame/s/$/ comp=-/' <<<"$ms_lines")" "$out"
# The new skip reasons fit the grammar.
for reason in no-mode modeset-property modeset-blob-EINVAL; do
	line="frame 0 f liftoff verdict=skipped:$reason placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0"
	[[ "$line" =~ $re ]] && r=ok || r=bad
	check "grammar: skipped:$reason" ok "$r"
done

# 4. Argument handling: exit 2 and a usage line, nothing on stdout.
usage_case() { # NAME args...
	local name="$1" rc=0 o
	shift
	o="$("$driver" "$@" 2>"$scratch/err")" || rc=$?
	check "usage: $name" "2 usage" "$rc $(grep -o '^usage' "$scratch/err" | head -n1)$o"
}
usage_case "no arguments"
usage_case "no file" --dry-run
usage_case "no device and no --dry-run" "$input"
usage_case "--device and --dry-run" --device /dev/null --dry-run "$input"
usage_case "two devices" --device /dev/null --device /dev/null "$input"
usage_case "bad --register" --dry-run --register some "$input"
usage_case "bad --timeout-ns" --dry-run --timeout-ns 0 "$input"
usage_case "unknown option" --dry-run --commit "$input"
usage_case "two files" --dry-run "$input" "$input"

# 5. Fatal errors: exit 1, no frame or done line.
fatal_case() { # NAME STDERR-PATTERN args...
	local name="$1" pat="$2" rc=0 o
	shift 2
	o="$("$driver" "$@" 2>"$scratch/err")" || rc=$?
	if [ "$rc" -eq 1 ] && [ -z "$o" ] && grep -q -- "$pat" "$scratch/err"; then
		check "fatal: $name" ok ok
	else
		check "fatal: $name" "rc=1, no stdout, stderr ~ $pat" "rc=$rc stdout=$o stderr=$(cat "$scratch/err")"
	fi
}
fatal_case "missing file" "No such file" --dry-run "$scratch/none.xcheck"
fatal_case "missing device node" "No such file" --device "$scratch/no-such-card" "$input"
# /dev/null is not a DRM device: refused at drmGetVersion, before master.
fatal_case "non-DRM node" "not a DRM device" --device /dev/null "$input"
printf 'xcheck 2\n' >"$scratch/v2.xcheck"
fatal_case "wrong header" "first line must be 'xcheck 1'" --dry-run "$scratch/v2.xcheck"
printf 'xcheck 1\norigin synthetic x\nframe f output=1\n  layer buffer=1 z=0\nend\n' >"$scratch/bad.xcheck"
fatal_case "layer without src/dst" "layer needs" --dry-run "$scratch/bad.xcheck"
sed 's/^liftoff-composition-layer on$/liftoff-composition-layer yes/' "$comp_input" >"$scratch/bad-comp.xcheck"
fatal_case "composition layer: bad value" "needs on or off" --dry-run "$scratch/bad-comp.xcheck"
sed 's/^liftoff-composition-layer on$/&\n&/' "$comp_input" >"$scratch/bad-comp.xcheck"
fatal_case "composition layer: twice" "second liftoff-composition-layer" --dry-run "$scratch/bad-comp.xcheck"
sed '/^liftoff-composition-layer/d; $a liftoff-composition-layer on' "$comp_input" >"$scratch/bad-comp.xcheck"
fatal_case "composition layer: after a frame" "after a frame" --dry-run "$scratch/bad-comp.xcheck"
sed 's/^liftoff-modeset on$/liftoff-modeset yes/' "$ms_input" >"$scratch/bad-ms.xcheck"
fatal_case "modeset: bad value" "liftoff-modeset needs on or off" --dry-run "$scratch/bad-ms.xcheck"
sed 's/^liftoff-modeset on$/liftoff-modeset/' "$ms_input" >"$scratch/bad-ms.xcheck"
fatal_case "modeset: no value" "liftoff-modeset needs on or off" --dry-run "$scratch/bad-ms.xcheck"
sed 's/^liftoff-modeset on$/liftoff-modeset on off/' "$ms_input" >"$scratch/bad-ms.xcheck"
fatal_case "modeset: two values" "liftoff-modeset needs on or off" --dry-run "$scratch/bad-ms.xcheck"
sed 's/^liftoff-modeset on$/&\nliftoff-modeset off/' "$ms_input" >"$scratch/bad-ms.xcheck"
fatal_case "modeset: twice" "second liftoff-modeset" --dry-run "$scratch/bad-ms.xcheck"
sed '/^liftoff-modeset/d; $a liftoff-modeset on' "$ms_input" >"$scratch/bad-ms.xcheck"
fatal_case "modeset: after a frame" "liftoff-modeset after a frame" --dry-run "$scratch/bad-ms.xcheck"
sed '/^liftoff-modeset/d; s/^frame primary-only output=40$/&\nliftoff-modeset on/' "$ms_input" >"$scratch/bad-ms.xcheck"
fatal_case "modeset: inside a frame" "liftoff-modeset after a frame" --dry-run "$scratch/bad-ms.xcheck"

if [ "$fails" -ne 0 ]; then
	echo "selftest: $fails check(s) failed"
	exit 1
fi
echo "selftest: all checks passed"
