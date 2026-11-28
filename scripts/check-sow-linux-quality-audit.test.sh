#!/bin/sh
# Self-test for check-sow-linux-quality-audit.sh.
# Run: sh scripts/check-sow-linux-quality-audit.test.sh
# Fixtures: scripts/testdata/sow-linux-quality-audit/ (valid.md, parts/).
# Failing documents are derived from valid.md with sed under a mktemp
# directory inside $TMPDIR.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-sow-linux-quality-audit.sh
fx=$here/testdata/sow-linux-quality-audit
work=$(mktemp -d "${TMPDIR:-.}/sowlq-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fail=0

check() { # NAME WANT_RC PATTERN ARGS...
    name=$1 want=$2 pat=$3
    shift 3
    got=$(sh "$script" "$@" 2>&1)
    rc=$?
    if [ "$rc" != "$want" ]; then
        echo "FAIL $name: exit $rc, want $want"; printf '%s\n' "$got"; fail=1
    elif [ -n "$pat" ] && ! printf '%s\n' "$got" | grep -Fq -- "$pat"; then
        echo "FAIL $name: output lacks '$pat'"; printf '%s\n' "$got"; fail=1
    else
        echo "ok   $name"
    fi
}
mut() { # NAME SED-SCRIPT: derive $work/NAME.md from valid.md
    sed "$2" "$fx/valid.md" > "$work/$1.md"
}
row1='/^| 4.1-1 /'

check valid 0 "" "$fx/valid.md"

# 1. row IDs
mut missing '/^| 10-CI /d'
check missing-id 1 "missing row ID 10-CI" "$work/missing.md"
{ cat "$fx/valid.md"; echo '| 10-CI | again | `SoW.md` | met on host | inferred | n/a |'; } > "$work/dup.md"
check duplicate-id 1 "duplicate row ID 10-CI" "$work/dup.md"
{ cat "$fx/valid.md"; echo '| 4.1-9 | extra | `SoW.md` | met on host | inferred | n/a |'; } > "$work/unk.md"
check unknown-id 1 "unknown row ID 4.1-9" "$work/unk.md"

# 2. header and cells
mut hdr 's/^| ID | Requirement/| ID | Requirements/'
check bad-header 1 "not under the required table header" "$work/hdr.md"
mut cells "$row1"'s/ | n\/a |$/ |/'
check bad-cells 1 "has 5 cells, want 6" "$work/cells.md"

# 3. status, 4. tag
mut status "$row1"'s/met on host/done/'
check bad-status 1 "status not one of" "$work/status.md"
mut tag "$row1"'s/read from source/observed/'
check bad-tag 1 "tag does not begin with" "$work/tag.md"
mut tagdate "$row1"'s/read from source/observed 2026-1-1/'
check bad-tag-date 1 "tag does not begin with" "$work/tagdate.md"

# 5. met on board
mut bnopath "$row1"'s/| met on host | read from source |/| met on board | observed 2026-11-28 |/'
check board-no-docs-path 1 "needs a backticked docs/ path" "$work/bnopath.md"
mut bnotag "$row1"'s/`SoW.md` | met on host | read from source/`docs\/ci.md` | met on board | inferred/'
check board-no-observed 1 "met on board needs Tag observed YYYY-MM-DD" "$work/bnotag.md"

# 6. gap
mut gap "$row1"'s/met on host/partial/;'"$row1"'s/n\/a/later/'
check partial-no-gap 1 "partial needs Gap covered by" "$work/gap.md"
mut gapnm "$row1"'s/met on host/not met/;'"$row1"'s/n\/a/later/'
check notmet-no-gap 1 "not met needs Gap covered by" "$work/gapnm.md"

# 7. paths
mut nopath "$row1"'s/`SoW.md`/`docs\/no-such-file.md`/'
check path-missing 1 "path does not exist: docs/no-such-file.md" "$work/nopath.md"
mut nofn "$row1"'s/`SoW.md`/`crates\/composition-core\/src\/planner.rs::no_such_fn_xyz`/'
check fn-missing 1 "fn no_such_fn_xyz not found" "$work/nofn.md"
mut abs "$row1"'s/`SoW.md`/`\/etc\/hostname`/'
check path-absolute 1 "not repo-relative" "$work/abs.md"

# 8. heading (full-document mode only)
mut nohead '/^## Proposed edits/,$d'
check no-heading 1 "missing heading ## Proposed edits (not made)" "$work/nohead.md"

# parts mode
mkdir "$work/parts"
sed '/^## Proposed edits/,$d' "$fx/valid.md" > "$work/parts/all.md"
check parts-valid 0 "" --parts "$work/parts"
check parts-fixture-missing 1 "missing row ID 10-CI" --parts "$fx/parts"
got=$(sh "$script" --parts "$fx/parts" 2>&1)
case $got in
    *"missing heading"*) echo "FAIL parts-no-heading-check: heading reported"; fail=1 ;;
    *) echo "ok   parts-no-heading-check" ;;
esac
cp "$fx/parts/a.md" "$work/parts/dup.md"
check parts-duplicate 1 "duplicate row ID 4.1-1" --parts "$work/parts"
check parts-names-file 1 "dup.md:" --parts "$work/parts"

# usage errors
check usage-bad-option 2 "usage:" --bogus
check usage-help 2 "usage:" -h
check usage-parts-no-dir 2 "usage:" --parts
check usage-parts-not-dir 2 "not a directory" --parts "$work/nonexistent"
mkdir "$work/empty"
check usage-parts-empty 2 "no *.md files" --parts "$work/empty"
check usage-not-a-file 2 "not a file" "$work/nonexistent.md"
check usage-two-files 2 "usage:" "$fx/valid.md" "$fx/valid.md"

[ "$fail" = 0 ] && echo "all ok"
exit "$fail"
