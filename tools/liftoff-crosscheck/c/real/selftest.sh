#!/usr/bin/env bash
# Self-test of the real-device driver (driver_real.c, PROTOCOL-real.md) that
# never opens a DRM device: builds it with `build-liftoff-aarch64.sh --host`
# (arguments are passed on), then checks argument handling, --dry-run output
# lines word for word, the skip reasons that need no device, the
# composition-layer opt-in (lines with it on, off and absent), the modeset
# opt-in (same lines with it on, off and absent; refusals), the composition
# modifier (lines, header line, refusals, the AFBC layout arithmetic, compared
# with afbc_probe's when cargo is found), the apply-repeat opt-in (lines with
# it and without it, alone and with the other opt-ins; refusals; the
# statistics through --apply-stats), and that a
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
#     TEST_ONLY modeset itself, the connector choice, skipped:no-mode and
#     skipped:modeset-no-free-connector need a device; the fake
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
for reason in no-mode modeset-no-free-connector modeset-property modeset-blob-EINVAL; do
	line="frame 0 f liftoff verdict=skipped:$reason placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0"
	[[ "$line" =~ $re ]] && r=ok || r=bad
	check "grammar: skipped:$reason" ok "$r"
done

# 3d. Composition modifier (PROTOCOL-real.md, "Composition modifier"),
#     ../testdata/composition.xcheck plus "liftoff-composition-modifier <hex>":
#     the frame lines are those of the composition layer on (dry run makes no
#     buffer), and stderr has one "composition-modifier:" header line. It is
#     independent of liftoff-modeset.
cm_afbc=0x0800000000000041
with_mod() { # MODIFIER-LINE OUT: the composition input with the line after the on line
	sed "s/^liftoff-composition-layer on\$/&\n$1/" "$comp_input" >"$2"
}
with_mod "liftoff-composition-modifier $cm_afbc" "$scratch/cm-afbc.xcheck"
rc=0
out="$("$driver" --dry-run "$scratch/cm-afbc.xcheck" 2>"$scratch/err")" || rc=$?
check "composition modifier AFBC: --dry-run lines" "0 $comp_on" "$rc $out"
check "composition modifier AFBC: header line" "composition-modifier: $cm_afbc" \
	"$(grep '^composition-modifier:' "$scratch/err")"
with_mod "liftoff-composition-modifier 0x0" "$scratch/cm-linear.xcheck"
rc=0
out="$("$driver" --dry-run "$scratch/cm-linear.xcheck" 2>"$scratch/err")" || rc=$?
check "composition modifier 0x0: --dry-run lines" "0 $comp_on" "$rc $out"
check "composition modifier 0x0: header line" "composition-modifier: linear" \
	"$(grep '^composition-modifier:' "$scratch/err")"
# Without the directive: no header line (stderr as before).
"$driver" --dry-run "$comp_input" >/dev/null 2>"$scratch/err"
check "composition modifier absent: no header line" "" "$(grep '^composition-modifier:' "$scratch/err" || true)"
# Before the composition-layer line, and with liftoff-modeset on/off.
{ sed -n '1,/^liftoff-composition-layer on$/{/^liftoff-composition-layer on$/!p}' "$comp_input"
  echo "liftoff-composition-modifier 0x0800000000000002"
  echo "liftoff-modeset on"
  sed -n '/^liftoff-composition-layer on$/,$p' "$comp_input"; } >"$scratch/cm-ms.xcheck"
rc=0
out="$("$driver" --dry-run "$scratch/cm-ms.xcheck" 2>"$scratch/err")" || rc=$?
check "composition modifier with modeset on: --dry-run lines" "0 $comp_on" "$rc $out"
sed 's/^liftoff-modeset on$/liftoff-modeset off/' "$scratch/cm-ms.xcheck" >"$scratch/cm-ms-off.xcheck"
rc=0
out="$("$driver" --dry-run "$scratch/cm-ms-off.xcheck" 2>"$scratch/err")" || rc=$?
check "composition modifier with modeset off: --dry-run lines" "0 $comp_on" "$rc $out"
# The modeset opt-in alone is unchanged by the new directive's reader.
rc=0
out="$("$driver" --dry-run "$ms_input" 2>"$scratch/err")" || rc=$?
check "modeset on without composition modifier: --dry-run lines" "0 $ms_lines" "$rc $out"
# The new skip reason fits the grammar.
line="frame 0 f liftoff verdict=skipped:comp-layout placed=0/1 planes=0:- composed=- apply_ns=0 test_ns=0 comp=-"
[[ "$line" =~ $re_comp ]] && r=ok || r=bad
check "grammar: skipped:comp-layout" ok "$r"

# 3e. AFBC layout arithmetic (--composition-layout, no device): the rows of
#     the design page's table (docs/liftoff-afbc-composition-buffer-design.md
#     section 6.2), an odd size, and the generic ADDFB2 size check.
layout_case() { # SIZE MODIFIER EXPECTED
	local rc=0 o
	o="$("$driver" --composition-layout "$1" "$2" 2>"$scratch/err")" || rc=$?
	check "layout $1 $2" "0 $3" "$rc $o"
	if [ "$rc" -eq 0 ]; then
		local w="${1%x*}" h="${1#*x}" size pitch
		size="$(sed 's/.* afbc_size=\([0-9]*\) .*/\1/' <<<"$o")"
		pitch="$(sed 's/.* pitch=\([0-9]*\) .*/\1/' <<<"$o")"
		[ $(((h - 1) * pitch + w * 4)) -le "$size" ] && r=ok || r=bad
		check "layout $1 $2: (H-1)*pitch+W*4 <= afbc_size" ok "$r"
	fi
}
layout_case 1920x1080 0x0800000000000041 "aligned=1920x1088 n=8160 afbc_size=8486400 pitch=7680 dumb=1920x1105"
layout_case 1920x1080 0x0800000000000001 "aligned=1920x1088 n=8160 afbc_size=8486400 pitch=7680 dumb=1920x1105"
layout_case 1920x1080 0x0800000000000002 "aligned=1920x1080 n=8100 afbc_size=8424000 pitch=7680 dumb=1920x1097"
layout_case 1366x768 0x0800000000000001 "aligned=1376x768 n=4128 afbc_size=4293120 pitch=5504 dumb=1376x780"
for bad in "1920x1080 0x0" "1920x1080 0x0800000000000101" "0x1080 0x0800000000000001"; do
	rc=0
	"$driver" --composition-layout $bad >"$scratch/out" 2>"$scratch/err" || rc=$?
	check "layout refused: $bad" "1 " "$rc $(cat "$scratch/out")"
done
# The same sizes from the Rust AFBC encoder's layout (crates/composition-drm,
# afbc_probe layout): kernel_min_size must equal afbc_size, so the two
# implementations of the kernel's size rule cannot drift apart.
if command -v cargo >/dev/null 2>&1; then
	for c in "1920 1080 0x0800000000000041" "1920 1080 0x0800000000000002" "1366 768 0x0800000000000001"; do
		read -r w h m <<<"$c"
		rust="$(cargo run -q --manifest-path "$here/../../../../Cargo.toml" -p composition-drm \
			--example afbc_probe -- layout "$w" "$h" "$m" 2>"$scratch/err" |
			sed -n 's/.* kernel_min_size=\([0-9]*\) dumb=\([0-9x]*\).*/\1 \2/p')" || rust=""
		c_out="$("$driver" --composition-layout "${w}x$h" "$m" |
			sed 's/.* afbc_size=\([0-9]*\) .* dumb=\([0-9x]*\)$/\1 \2/')"
		check "layout ${w}x$h $m: same as afbc_probe" "$c_out" "$rust"
	done
else
	echo "NOTE cargo not found: afbc_probe layout comparison skipped"
fi

# 3f. Apply-repeat opt-in (PROTOCOL-real.md, "Apply-repeat opt-in"): the
#     input of section 2 with "liftoff-apply-repeat <N>" after origin. Every
#     frame line, skipped ones included, ends with apply_n=0 (no frame is
#     applied without a device); without the line the lines are those of
#     section 2 (checked there). The repeats themselves (fresh libliftoff
#     objects per repeat, no reuse of a previous allocation) need a device;
#     the statistics are checked through --apply-stats below.
with_rep() { # DIRECTIVE-LINE(S) IN OUT: IN with the line(s) after origin
	sed "s/^origin .*/&\n$1/" "$2" >"$3"
}
rep_expected="$(sed '/^frame/s/$/ apply_n=0/' <<<"$expected")"
re_rep="${re%\$}( comp=([0-9]+|-))?( apply_n=0| apply_n=[1-9][0-9]* apply_med_ns=[0-9]+ apply_min_ns=[0-9]+ apply_max_ns=[0-9]+ apply_p10_ns=[0-9]+ apply_p90_ns=[0-9]+)?\$"
for v in 1 3 1000; do
	with_rep "liftoff-apply-repeat $v" "$input" "$scratch/rep.xcheck"
	rc=0
	out="$("$driver" --dry-run "$scratch/rep.xcheck" 2>"$scratch/err")" || rc=$?
	check "apply repeat $v: --dry-run lines" "0 $rep_expected" "$rc $out"
done
bad=""
while IFS= read -r line; do
	case "$line" in
	"done "*) ;;
	*) [[ "$line" =~ $re_rep ]] || bad="$line" ;;
	esac
done <<<"$out"
check "apply repeat: line grammar" "" "$bad"
check "apply repeat: stderr as without it" "" "$(cat "$scratch/err")"
# A comment after the count, as for the other directives.
with_rep "liftoff-apply-repeat 7   # repeats" "$input" "$scratch/rep.xcheck"
out="$("$driver" --dry-run "$scratch/rep.xcheck" 2>"$scratch/err")" || true
check "apply repeat with a comment: --dry-run lines" "$rep_expected" "$out"
# With the composition layer on, apply_n= follows comp=.
with_rep "liftoff-apply-repeat 10" "$comp_input" "$scratch/rep-comp.xcheck"
out="$("$driver" --dry-run "$scratch/rep-comp.xcheck" 2>"$scratch/err")" || true
check "apply repeat and composition layer on: --dry-run lines" \
	"$(sed '/^frame/s/$/ apply_n=0/' <<<"$comp_on")" "$out"
# With the modeset opt-in on, and with every opt-in at once.
with_rep "liftoff-apply-repeat 10" "$ms_input" "$scratch/rep-ms.xcheck"
out="$("$driver" --dry-run "$scratch/rep-ms.xcheck" 2>"$scratch/err")" || true
check "apply repeat and modeset on: --dry-run lines" \
	"$(sed '/^frame/s/$/ apply_n=0/' <<<"$ms_lines")" "$out"
with_rep "liftoff-apply-repeat 2" "$scratch/cm-ms.xcheck" "$scratch/rep-all.xcheck"
rc=0
out="$("$driver" --dry-run "$scratch/rep-all.xcheck" 2>"$scratch/err")" || rc=$?
check "apply repeat with every opt-in on: --dry-run lines" \
	"0 $(sed '/^frame/s/$/ apply_n=0/' <<<"$comp_on")" "$rc $out"
# Lines a device run prints fit the grammar; a field out of order does not.
l0="frame 0 f liftoff verdict=accept placed=1/1 planes=0:31 composed=- apply_ns=9 test_ns=2"
st=" apply_n=5 apply_med_ns=7 apply_min_ns=6 apply_max_ns=9 apply_p10_ns=6 apply_p90_ns=9"
for line in "$l0$st" "$l0 comp=-$st" "$l0 comp=32 apply_n=0" "$l0 apply_n=0"; do
	[[ "$line" =~ $re_rep ]] && r=ok || r=bad
	check "grammar with apply_n: ${line#"$l0"}" ok "$r"
done
for line in "$l0$st comp=-" "$l0 apply_n=5" "$l0 apply_n=0 apply_med_ns=1" "$l0 apply_n=05${st#* apply_n=5}"; do
	[[ "$line" =~ $re_rep ]] && r=bad || r=ok
	check "grammar refuses: ${line#"$l0"}" ok "$r"
done

# 3g. Apply-repeat statistics (--apply-stats, no device): the median (odd
#     count: the middle value; even count: the floor of the mean of the two
#     middle values) and nearest-rank percentiles (rank ceil(p*N/100)),
#     whatever the input order.
stats_case() { # EXPECTED VALUES...
	local want="$1" rc=0 o
	shift
	o="$("$driver" --apply-stats "$@" 2>"$scratch/err")" || rc=$?
	check "apply stats: ${*:1:6}$([ $# -gt 6 ] && echo " ... ($# values)")" "0 $want" "$rc $o"
}
stats_case "apply_n=1 apply_med_ns=7 apply_min_ns=7 apply_max_ns=7 apply_p10_ns=7 apply_p90_ns=7" 7
stats_case "apply_n=2 apply_med_ns=2 apply_min_ns=1 apply_max_ns=4 apply_p10_ns=1 apply_p90_ns=4" 4 1
stats_case "apply_n=2 apply_med_ns=5 apply_min_ns=5 apply_max_ns=6 apply_p10_ns=5 apply_p90_ns=6" 6 5
stats_case "apply_n=3 apply_med_ns=3 apply_min_ns=1 apply_max_ns=9 apply_p10_ns=1 apply_p90_ns=9" 3 9 1
stats_case "apply_n=4 apply_med_ns=2 apply_min_ns=1 apply_max_ns=5 apply_p10_ns=1 apply_p90_ns=5" 5 1 3 2
stats_case "apply_n=5 apply_med_ns=0 apply_min_ns=0 apply_max_ns=0 apply_p10_ns=0 apply_p90_ns=0" 0 0 0 0 0
stats_case "apply_n=10 apply_med_ns=5 apply_min_ns=1 apply_max_ns=10 apply_p10_ns=1 apply_p90_ns=9" $(seq 10 -1 1)
stats_case "apply_n=11 apply_med_ns=6 apply_min_ns=1 apply_max_ns=11 apply_p10_ns=2 apply_p90_ns=10" $(seq 1 11)
stats_case "apply_n=20 apply_med_ns=10 apply_min_ns=1 apply_max_ns=20 apply_p10_ns=2 apply_p90_ns=18" $(seq 1 20)
stats_case "apply_n=100 apply_med_ns=50 apply_min_ns=1 apply_max_ns=100 apply_p10_ns=10 apply_p90_ns=90" $(seq 100 -1 1)
stats_case "apply_n=1000 apply_med_ns=500 apply_min_ns=1 apply_max_ns=1000 apply_p10_ns=100 apply_p90_ns=900" $(seq 1 1000)
stats_case "apply_n=3 apply_med_ns=4611686018427387904 apply_min_ns=1 apply_max_ns=9223372036854775807 apply_p10_ns=1 apply_p90_ns=9223372036854775807" \
	9223372036854775807 4611686018427387904 1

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
usage_case "--composition-layout without modifier" --composition-layout 1920x1080
usage_case "--composition-layout bad size" --composition-layout 1920 0x0800000000000001
usage_case "--composition-layout bad modifier" --composition-layout 1920x1080 41
usage_case "--apply-stats without values" --apply-stats
usage_case "--apply-stats negative value" --apply-stats 3 -1
usage_case "--apply-stats signed value" --apply-stats +3
usage_case "--apply-stats not a number" --apply-stats 3 x
usage_case "--apply-stats empty value" --apply-stats 3 ""
usage_case "--apply-stats value out of range" --apply-stats 9223372036854775808
# shellcheck disable=SC2046
usage_case "--apply-stats 1001 values" --apply-stats $(seq 1 1001)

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

bad_cm() { # NAME STDERR-PATTERN FILE
	fatal_case "composition modifier: $1" "$2" --dry-run "$3"
}
for v in 0x0800000000000101 0x0800000000000003 0x00ffffffffffffff 0x0b00000000000001; do
	with_mod "liftoff-composition-modifier $v" "$scratch/bad-cm.xcheck"
	bad_cm "$v" "unsupported composition modifier" "$scratch/bad-cm.xcheck"
done
for v in 41 0x 0x08000000000000041 0X41 0x0g -0x1; do
	with_mod "liftoff-composition-modifier $v" "$scratch/bad-cm.xcheck"
	bad_cm "spelling '$v'" "needs 0x and 1-16 hex digits" "$scratch/bad-cm.xcheck"
done
with_mod "liftoff-composition-modifier" "$scratch/bad-cm.xcheck"
bad_cm "no value" "needs 0x and 1-16 hex digits" "$scratch/bad-cm.xcheck"
with_mod "liftoff-composition-modifier 0x0 0x0" "$scratch/bad-cm.xcheck"
bad_cm "two values" "needs 0x and 1-16 hex digits" "$scratch/bad-cm.xcheck"
with_mod "liftoff-composition-modifier $cm_afbc\nliftoff-composition-modifier $cm_afbc" "$scratch/bad-cm.xcheck"
bad_cm "twice" "second liftoff-composition-modifier" "$scratch/bad-cm.xcheck"
sed "\$a liftoff-composition-modifier $cm_afbc" "$comp_input" >"$scratch/bad-cm.xcheck"
bad_cm "after a frame" "liftoff-composition-modifier after a frame" "$scratch/bad-cm.xcheck"
sed "s/^frame beyond-planes .*/&\nliftoff-composition-modifier $cm_afbc/" "$comp_input" >"$scratch/bad-cm.xcheck"
bad_cm "inside a frame" "liftoff-composition-modifier after a frame" "$scratch/bad-cm.xcheck"
sed "s/^liftoff-composition-layer on\$/liftoff-composition-layer off\nliftoff-composition-modifier $cm_afbc/" \
	"$comp_input" >"$scratch/bad-cm.xcheck"
bad_cm "composition layer off" "without liftoff-composition-layer on" "$scratch/bad-cm.xcheck"
sed "s/^liftoff-composition-layer on\$/liftoff-composition-modifier 0x0/" "$comp_input" >"$scratch/bad-cm.xcheck"
bad_cm "composition layer absent" "without liftoff-composition-layer on" "$scratch/bad-cm.xcheck"
sed "s/^liftoff-modeset on\$/&\nliftoff-composition-modifier $cm_afbc/" "$ms_input" >"$scratch/bad-cm.xcheck"
bad_cm "modeset on, composition layer absent" "without liftoff-composition-layer on" "$scratch/bad-cm.xcheck"
bad_rep() { # NAME STDERR-PATTERN DIRECTIVE-LINE(S)
	with_rep "$3" "$input" "$scratch/bad-rep.xcheck"
	fatal_case "apply repeat: $1" "$2" --dry-run "$scratch/bad-rep.xcheck"
}
for v in 0 1001 01 +3 -1 3x 0x10 1e3 10000; do
	bad_rep "value '$v'" "liftoff-apply-repeat needs a count from 1 to 1000" "liftoff-apply-repeat $v"
done
bad_rep "no value" "liftoff-apply-repeat needs a count from 1 to 1000" "liftoff-apply-repeat"
bad_rep "two values" "liftoff-apply-repeat needs a count from 1 to 1000" "liftoff-apply-repeat 3 4"
bad_rep "twice" "second liftoff-apply-repeat" "liftoff-apply-repeat 3\nliftoff-apply-repeat 3"
sed '$a liftoff-apply-repeat 3' "$input" >"$scratch/bad-rep.xcheck"
fatal_case "apply repeat: after a frame" "liftoff-apply-repeat after a frame" --dry-run "$scratch/bad-rep.xcheck"
sed 's/^frame video output=40$/&\nliftoff-apply-repeat 3/' "$input" >"$scratch/bad-rep.xcheck"
fatal_case "apply repeat: inside a frame" "liftoff-apply-repeat after a frame" --dry-run "$scratch/bad-rep.xcheck"
sed 's/^frame video output=40$/liftoff-apply-repeat 3\n&/' "$input" >"$scratch/bad-rep.xcheck"
fatal_case "apply repeat: between frames" "liftoff-apply-repeat after a frame" --dry-run "$scratch/bad-rep.xcheck"

if [ "$fails" -ne 0 ]; then
	echo "selftest: $fails check(s) failed"
	exit 1
fi
echo "selftest: all checks passed"
