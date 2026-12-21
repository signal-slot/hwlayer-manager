#!/bin/bash
# Self-test of scripts/check-liftoff-sweep-page.sh (synthetic pages, host only).
here=$(cd "$(dirname "$0")" && pwd) || exit 2
chk="$here/check-liftoff-sweep-page.sh"
fx="$here/testdata/check-liftoff-sweep-page"
[ -n "${TMPDIR:-}" ] || { echo "TMPDIR not set" >&2; exit 2; }
d=$(mktemp -d "$TMPDIR/sweep-page.XXXXXX") || exit 2
trap 'rm -rf "$d"' EXIT
fail=0
P=liftoff-board-sweep-rpi5-2026-12-16

# expect NAME WANT-EXIT PAGE-ARGS... ; REASON (grep) via $reason
reason=
expect() {
	local name=$1 want=$2
	shift 2
	"$chk" "$@" >"$d/out" 2>&1
	local got=$?
	if [ "$got" -ne "$want" ]; then
		echo "FAIL: $name (exit $got, want $want)"; cat "$d/out"; fail=1
	elif [ -n "$reason" ] && ! grep -q -- "$reason" "$d/out"; then
		echo "FAIL: $name (reason '$reason' missing)"; cat "$d/out"; fail=1
	else
		echo "ok: $name"
	fi
	reason=
}

# mk: fresh copy of the good fixture in $d/rN; page path in $pg
n=0
mk() {
	n=$((n + 1)); root="$d/r$n"; mkdir -p "$root"
	cp -r "$fx/good/docs" "$root/"
	pg="$root/docs/$P.md"
}
sub() { sed "$1" "$pg" >"$pg.x" && mv "$pg.x" "$pg"; }

mk; expect "good page" 0 "$pg"
expect "committed good fixture" 0 "$fx/good/docs/$P.md"
reason="M1/M2/M3"; expect "committed bad-m-claim fixture" 1 "$fx/bad-m-claim/docs/$P.md"
reason="35-frame page"; expect "committed bad-no-link fixture" 1 "$fx/bad-no-link/docs/$P.md"

# default run on the real tree: depends on whether the tree has committed
# sweep pages (same glob as the checker, *-comparison-* excluded).
sweep_pages=0
for f in "$here"/../docs/liftoff-board-sweep-*-????-??-??.md; do
	[ -f "$f" ] || continue
	case $(basename "$f") in *-comparison-*) continue ;; esac
	sweep_pages=$((sweep_pages + 1))
done
if [ "$sweep_pages" -eq 0 ]; then
	reason="no sweep pages"; expect "default run on the tree (no pages)" 0
else
	reason="ok ("; expect "default run on the tree ($sweep_pages page(s))" 0
fi
reason="not found"; expect "missing page" 1 "$d/nothing.md"
expect "unknown option" 2 --bogus

mk; mv "$pg" "$root/docs/notes.md"; reason="file name"; expect "bad file name" 1 "$root/docs/notes.md"

mk; sub 's/^## 2. Class counts/## 2. Counts/'; reason="class"; expect "no class heading" 1 "$pg"
mk; sed '/^|/d' "$pg" >"$pg.x"; mv "$pg.x" "$pg"; reason="no markdown table"; expect "no table" 1 "$pg"
mk; sed '/^| ---/d' "$pg" >"$pg.x"; mv "$pg.x" "$pg"; reason="no markdown table"; expect "no separator row" 1 "$pg"
mk; sub 's/^## 3. Kernel refusals.*/## 3. Notes/'; reason="refus"; expect "no refusals heading" 1 "$pg"
mk; sub 's/libliftoff/the other one/; s/`real`/the first/'; reason="refusals section"; expect "refusals miss planners" 1 "$pg"
mk; sub 's/final request/last word/'; reason="final request"; expect "refusals not final request" 1 "$pg"

mk; sub 's/liftoff-board-rpi5-2026-12-15\.md/liftoff-board-rpi5-2026-12-99.md/g'; reason="35-frame page"; expect "dangling link" 1 "$pg"
mk; cp "$root/docs/liftoff-board-rpi5-2026-12-15.md" "$root/docs/liftoff-board-rpi4-2026-12-15.md"
sub 's/liftoff-board-rpi5-2026-12-15\.md/liftoff-board-rpi4-2026-12-15.md/g'; reason="35-frame page"; expect "link to another board" 1 "$pg"
mk; cp "$root/docs/liftoff-board-rpi5-2026-12-15.md" "$root/docs/liftoff-real-rpi5-2026-12-03.md"
sub 's/liftoff-board-rpi5-2026-12-15\.md/liftoff-real-rpi5-2026-12-03.md/g'; expect "liftoff-*real* link accepted" 0 "$pg"

mk; rm -r "$root/docs/${P}"; reason="raw directory"; expect "no raw dir" 1 "$pg"
mk; rm -r "$root/docs/${P}"; printf '\nrestore: ok\n' >>"$pg"
sub '1a\
\
> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history.'
expect "raw dir removed, with the note" 0 "$pg"
mk; rm -r "$root/docs/${P}"; printf '\nrestore: ok\n' >>"$pg"
sub '1a\
\
> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository.'
reason="raw directory"; expect "raw dir removed, note without raw files" 1 "$pg"
mk; echo "restore: failed, board left in the vendor boot chain" >"$root/docs/$P/session.txt"; expect "restore with reason" 0 "$pg"
mk; echo "restore: failed" >"$root/docs/$P/session.txt"; reason="restore line"; expect "restore without reason" 1 "$pg"
mk; : >"$root/docs/$P/session.txt"; reason="restore"; expect "no restore line" 1 "$pg"
mk; : >"$root/docs/$P/session.txt"; printf '\nrestore: ok\n' >>"$pg"; expect "restore line on the page" 0 "$pg"

mk; sub 's/observed (rpi5, 2026-12-16)/observed (rpi5)/g'; reason="observed tag without a date"; expect "undated observed" 1 "$pg"
mk; sub 's/observed (rpi5, 2026-12-16)/measured/g; s/read from source/guessed/'; reason="claim tags"; expect "no tags" 1 "$pg"
mk; sub 's/observed (rpi5, 2026-12-16)/measured/g'; expect "read from source alone is enough" 0 "$pg"

mk; printf '\nThis run satisfies M3 for the board.\n' >>"$pg"; reason="M1/M2/M3"; expect "M3 claim" 1 "$pg"
mk; printf '\nReference to the board at 192.0.2.7 here.\n' >>"$pg"; reason="private data"; expect "address caught by lint" 1 "$pg"
mk; sub 's/portability evidence/evidence/g'; reason="portability evidence"; expect "lint: phrase missing" 1 "$pg"

# default run finds pages in the tree's docs/: copy the script next to a fake root
mkdir -p "$d/tree/scripts"; cp "$chk" "$here/liftoff-report-lint.sh" "$d/tree/scripts/"; cp -r "$fx/good/docs" "$d/tree/"
cp "$d/tree/docs/$P.md" "$d/tree/docs/liftoff-board-sweep-comparison-2026-12-16.md"
sed -i 's/Class counts/Notes/' "$d/tree/docs/liftoff-board-sweep-comparison-2026-12-16.md"
"$d/tree/scripts/check-liftoff-sweep-page.sh" >"$d/out" 2>&1
if [ $? -eq 0 ] && grep -q '(1 page' "$d/out"; then echo "ok: default run checks pages, skips comparison"; else echo "FAIL: default run in fake tree"; cat "$d/out"; fail=1; fi

[ "$fail" -eq 0 ] && echo "ALL PASS"
exit "$fail"
