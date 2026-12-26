#!/bin/bash
# run-scenario.sh [--dry-run] A1|..|A6 --out DIR [--harness FILE] [--scenarios FILE]
# One scenario on the STM32MP257F-DK through stm32mp257-session-run.sh, with
# the picture hooks of its .steps file and, for A5, the dmesg reads.
# Environment (nothing is stored in any file): BOARD_SSH (required unless
# --dry-run), BOARD_SUDO, PICTURE_CAPTURE, PICTURE_DIR (default OUT/pictures),
# PICTURE_EXPECT_DIR; see README.md. No board is touched by --dry-run.
set -u
here=$(cd "$(dirname "$0")" && pwd)
scripts=$(cd "$here/.." && pwd)
die() { echo "run-scenario: $*" >&2; exit 2; }
dry=0 row= out= harness=${HARNESS_BIN:-} bscen=$scripts/board-scenarios.sh
while [ $# -gt 0 ]; do
	case $1 in
	--dry-run) dry=1 ;;
	--out) out=${2:-}; shift ;;
	--harness) harness=${2:-}; shift ;;
	--scenarios) bscen=${2:-}; shift ;;
	A[1-6]) row=$1 ;;
	*) die "unknown argument '$1'" ;;
	esac
	shift
done
[ -n "$row" ] || die "scenario A1..A6 required"
[ -n "$out" ] || die "--out is required"
steps=$(ls "$here"/"$(echo "$row" | tr A a)"-*.steps 2>/dev/null | head -n1)
[ -f "$steps" ] || die "no step file for $row"
markers=$(sed -n 's/^# PICTURE-HOOK //p' "$steps")
[ "$dry" = 1 ] || { [ -n "$harness" ] && [ -f "$harness" ] || die "--harness FILE (or HARNESS_BIN) required"; }
run="$scripts/stm32mp257-session-run.sh"
if [ "$dry" = 1 ]; then
	echo "DRY-RUN $row: $steps"
	[ "$row" = A5 ] && echo "  dmesg-a5.sh before $out"
	echo "  $run --out $out/$row --bin <harness> --bin <board-scenarios.sh> --cmds $steps"
	while IFS= read -r m; do [ -n "$m" ] && echo "  picture-still.sh at: $m"; done <<<"$markers"
	[ "$row" = A5 ] && echo "  dmesg-a5.sh after $out"
	echo "  recovery: if weston does not take DRM master back, see README.md (Recovery)"
	exit 0
fi
export PICTURE_DIR=${PICTURE_DIR:-$out/pictures}
mkdir -p "$out" || exit 2
[ "$row" = A5 ] && { "$here/dmesg-a5.sh" before "$out" || die "dmesg before failed"; }
"$run" --out "$out/$row" --bin "$harness" --bin "$bscen" --cmds "$steps" &
pid=$!
t0=$SECONDS
hrc=0
if [ -n "${PICTURE_CAPTURE:-}" ]; then
	while IFS= read -r m; do
		[ -n "$m" ] || continue
		at=; mrow=; lab=still
		for kv in $m; do case $kv in AT=*) at=${kv#AT=} ;; ROW=*) mrow=${kv#ROW=} ;; LABEL=*) lab=${kv#LABEL=} ;; esac; done
		while [ $((SECONDS - t0)) -lt "$at" ]; do sleep 1; done
		"$here/picture-still.sh" "$mrow" "$lab" || hrc=1
	done <<<"$markers"
else
	echo "PICTURE-HOOK: PICTURE_CAPTURE not set; take the stills by hand at these offsets:"
	echo "$markers"
fi
wait "$pid"; rc=$?
[ "$row" = A5 ] && { "$here/dmesg-a5.sh" after "$out" || rc=1; }
grep -q 'RESTORE: OK' "$out/$row/session.txt" 2>/dev/null || echo "RESTORE not OK: follow the Recovery note in README.md" >&2
[ "$hrc" = 0 ] || echo "a picture hook failed (see pictures.log lines above)" >&2
exit "$rc"
