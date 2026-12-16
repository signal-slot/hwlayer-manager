#!/bin/bash
# liftoff-board-sweep.sh: run liftoff-board-run.sh once per generated sweep
# chunk file. See scripts/liftoff-board-sweep-README.md.
#
# Usage: BOARD_SSH='<ssh target and options>' \
#        liftoff-board-sweep.sh --sweep-dir DIR --out DIR [RUN OPTIONS...]
#
# --sweep-dir DIR  output directory of "liftoff-crosscheck sweep" for one
#                  topology (holds <topology>.<origin>.<family>.<chunk>.xcheck)
# --out DIR        result root; each chunk goes to DIR/<chunk-basename>/
# every other option is passed to liftoff-board-run.sh unchanged
# (--bin-dir, --device, --iterations, --display-unit, --dry-run, ...).
# LIFTOFF_BOARD_RUN overrides the runner (default: the sibling script).

set -u

here=$(cd "$(dirname "$0")" && pwd)
runner=${LIFTOFF_BOARD_RUN:-$here/liftoff-board-run.sh}

die() { echo "liftoff-board-sweep: $*" >&2; exit 2; }

sweep_dir=
out_dir=
dry=0
pass=()
while [ $# -gt 0 ]; do
	case $1 in
	--sweep-dir) [ $# -ge 2 ] || die "--sweep-dir needs a directory"; sweep_dir=$2; shift 2 ;;
	--out) [ $# -ge 2 ] || die "--out needs a path"; out_dir=$2; shift 2 ;;
	--frames) die "--frames is set per chunk by this script" ;;
	-h | --help) sed -n '2,13p' "$0"; exit 0 ;;
	--dry-run) dry=1; pass+=("$1"); shift ;;
	*) pass+=("$1"); shift ;;
	esac
done

[ -n "$sweep_dir" ] && [ -d "$sweep_dir" ] || die "--sweep-dir must be a directory"
[ -n "$out_dir" ] || die "--out is required"
[ -f "$runner" ] || die "runner not found: $runner"

# Chunk files of this directory only (never findings/ or other subdirectories).
chunks=()
while IFS= read -r f; do
	chunks+=("$f")
done < <(find "$sweep_dir" -maxdepth 1 -type f -name '*.xcheck' | LC_ALL=C sort)
[ ${#chunks[@]} -gt 0 ] || die "no .xcheck files in $sweep_dir"

all_restore=1
all_run=1
verdicts=()
for f in "${chunks[@]}"; do
	name=$(basename "$f" .xcheck)
	echo "== chunk $name"
	log=$(bash "$runner" "${pass[@]}" --frames "$f" --out "$out_dir/$name" 2>&1)
	rc=$?
	printf '%s\n' "$log"
	r=$(printf '%s\n' "$log" | grep -E '^restore: (ok|FAILED)$' | tail -n 1)
	u=$(printf '%s\n' "$log" | grep -E '^run: (ok|FAILED)$' | tail -n 1)
	if [ $dry -eq 1 ]; then
		# the runner prints placeholders "ok|FAILED"; nothing was run
		if [ $rc -eq 0 ]; then
			verdicts+=("chunk $name: dry-run")
			continue
		fi
		verdicts+=("chunk $name: dry-run FAILED (exit $rc)")
		all_restore=0
		all_run=0
		break
	fi
	r=${r#restore: }
	u=${u#run: }
	if [ "$u" != ok ]; then all_run=0; u=FAILED; fi
	if [ "$r" != ok ]; then
		all_restore=0
		all_run=0   # the sweep is incomplete
		r=FAILED
		verdicts+=("chunk $name: restore: $r run: $u exit: $rc")
		echo "liftoff-board-sweep: restore not ok after $name, stopping" >&2
		break
	fi
	verdicts+=("chunk $name: restore: $r run: $u exit: $rc")
done

echo "== verdicts"
printf '%s\n' "${verdicts[@]}"
if [ $all_restore -eq 1 ]; then echo "restore: ok"; else echo "restore: FAILED"; fi
if [ $all_run -eq 1 ]; then echo "run: ok"; else echo "run: FAILED"; fi
[ $all_restore -eq 1 ] || exit 3
[ $all_run -eq 1 ] || exit 1
exit 0
