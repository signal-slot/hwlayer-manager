#!/bin/sh
# Check that a board metrics page has its left-as-found evidence.
# Usage: sh scripts/check-metrics-restore.sh PAGE.md [PAGE.md ...]
# One OK or FAIL line per page. Exit 0 if no FAIL, 1 otherwise, 2 on usage.
# It reads recorded files only; it does not prove the state of a board.
# See check-metrics-restore-README.md.

if [ $# -eq 0 ]; then
    echo "usage: $0 PAGE.md [PAGE.md ...]" >&2
    exit 2
fi

# restore_problems LOG: one line per failed restore or unit not active.
restore_problems() {
    LC_ALL=C awk '
        /DISPLAY-GUARD restore-failed|DISPLAY-GUARD no-state-file|restore FAILED|FAILED: display not restored/ { print; next }
        /^is-active / && $NF != "active" { print }
        /^DISPLAY-GUARD stopped / { down[$3] = 1 }
        /^DISPLAY-GUARD restored .* active$/ { delete down[$3] }
        END { for (u in down) print u " stopped and not shown restored" }
    ' "$1"
}

# add VAR TEXT: append TEXT to the list in VAR, separated by "; ".
add() {
    eval "$1=\${$1:+\"\$$1; \"}\$2"
}

status=0
for page in "$@"; do
    name=${page##*/}
    case $page in
    *.md) ;;
    *)
        echo "FAIL $name: not a page path (no .md)"
        status=1
        continue
        ;;
    esac
    if [ ! -f "$page" ] || [ ! -r "$page" ]; then
        echo "FAIL $name: no readable page"
        status=1
        continue
    fi
    dir=${page%.md}
    bad=
    note=

    for f in before.txt after.txt; do
        if [ ! -f "$dir/$f" ]; then
            add bad "$f missing"
        elif ! LC_ALL=C grep -q '[^[:space:]]' "$dir/$f"; then
            add bad "$f empty or unreadable"
        fi
    done

    # Only the exit status line, the echoed diff command and blank lines
    # count as "no difference printed"; anything else is for a reader.
    cmp=$dir/compare.txt
    if [ ! -f "$cmp" ]; then
        add bad "compare.txt missing"
    elif [ ! -r "$cmp" ]; then
        add bad "compare.txt unreadable"
    elif LC_ALL=C grep -v -x -e 'compare-exit=0' \
        -e '\$ diff before\.txt after\.txt' -e '[[:space:]]*' "$cmp" >/dev/null; then
        add note "compare.txt shows a difference or other output: a reader must judge it"
    else
        add note "compare.txt prints no difference"
    fi

    for log in "$dir/restore.log" "$dir/runs/restore.log"; do
        [ -f "$log" ] || continue
        rel=${log#"$dir"/}
        if [ ! -r "$log" ]; then
            add bad "$rel unreadable"
            continue
        fi
        problems=$(restore_problems "$log" | awk '{ printf "%s%s", sep, $0; sep = ", " }')
        if [ -n "$problems" ]; then
            add bad "$rel: $problems"
        elif grep -q '^is-active ' "$log"; then
            add note "$rel shows no failed restore and its systemctl lines say active"
        else
            add note "$rel shows no failed restore; it has no systemctl lines, so unit state is not shown"
        fi
    done

    kind=
    grep -q '^Session: not run (' "$page" && kind=" (not-run page)"
    if [ -n "$bad" ]; then
        echo "FAIL $name$kind: $bad${note:+; $note}"
        status=1
    else
        echo "OK $name$kind: before.txt and after.txt present; $note"
    fi
done
exit $status
