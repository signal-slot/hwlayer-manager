#!/bin/sh
# Check that rows A1-A6 agree between board-scenarios.sh, scenario-report.py
# and docs/board-scenarios.md.
# Usage: check-scenario-rows.sh [BOARD_SCENARIOS_SH [SCENARIO_REPORT_PY [BOARD_SCENARIOS_MD]]]
#   defaults: the files next to this script and in ../docs.
# Row ids are `A` followed by digits. They are read from:
#   board-scenarios.sh      the `rows=` default, the `default LIST` of the
#                           --rows usage text, and the `for r in A1 ...` loop
#   scenario-report.py      the `ROWS = [...]` list
#   board-scenarios.md      table lines starting `| A<n> |`
# Prints one line per source, then the difference; exit 0 when all sets are
# equal, 1 when they differ or a source yields no rows, 2 on usage error.
set -u
here=$(cd "$(dirname "$0")" && pwd)
[ $# -le 3 ] || {
    echo "usage: check-scenario-rows.sh [SH [PY [MD]]]" >&2
    exit 2
}
sh_f=${1:-$here/board-scenarios.sh}
py_f=${2:-$here/scenario-report.py}
md_f=${3:-$here/../docs/board-scenarios.md}
for f in "$sh_f" "$py_f" "$md_f"; do
    [ -f "$f" ] || {
        echo "check-scenario-rows: $f: not a file" >&2
        exit 2
    }
done

# Reads text on stdin, prints the sorted unique row ids in it, space separated.
ids() {
    grep -oE '(^|[^[:alnum:]_])A[0-9]+' | grep -oE 'A[0-9]+' | sort -u | tr '\n' ' ' | sed 's/ $//'
}

s_rows=$(grep -E '^[[:space:]]*rows=' "$sh_f" | head -n 1 | sed 's/^[^=]*=//' | tr ',' ' ' | ids)
s_use=$(grep -E 'comma-separated rows to run, default' "$sh_f" | head -n 1 | sed 's/.*default//' | tr ',' ' ' | ids)
s_for=$(grep -E '^[[:space:]]*for r in A[0-9]' "$sh_f" | head -n 1 | sed 's/^.* in //;s/;.*//' | ids)
p_rows=$(grep -E '^ROWS[[:space:]]*=' "$py_f" | head -n 1 | sed 's/^[^=]*=//' | tr ',' ' ' | ids)
m_rows=$(grep -E '^\|[[:space:]]*A[0-9]+[[:space:]]*\|' "$md_f" | sed 's/^|[[:space:]]*//;s/[[:space:]]*|.*//' | ids)

fail=0
printf 'board-scenarios.sh rows=    : %s\n' "$s_rows"
printf 'board-scenarios.sh usage    : %s\n' "$s_use"
printf 'board-scenarios.sh for loop : %s\n' "$s_for"
printf 'scenario-report.py ROWS     : %s\n' "$p_rows"
printf 'board-scenarios.md table    : %s\n' "$m_rows"

for v in "$s_rows" "$s_use" "$s_for" "$p_rows" "$m_rows"; do
    [ -n "$v" ] || {
        echo "FAIL: a source yielded no rows (empty line above)" >&2
        fail=1
        break
    }
done

# Compare every source against the docs table (the definition).
cmp_one() { # NAME SET
    [ "$2" = "$m_rows" ] && return 0
    fail=1
    for r in $m_rows; do
        case " $2 " in *" $r "*) ;; *) echo "FAIL: $1 is missing row $r (in board-scenarios.md)" >&2 ;; esac
    done
    for r in $2; do
        case " $m_rows " in *" $r "*) ;; *) echo "FAIL: $1 has extra row $r (not in board-scenarios.md)" >&2 ;; esac
    done
}
cmp_one "board-scenarios.sh rows=" "$s_rows"
cmp_one "board-scenarios.sh usage text" "$s_use"
cmp_one "board-scenarios.sh for loop" "$s_for"
cmp_one "scenario-report.py ROWS" "$p_rows"

[ "$fail" -eq 0 ] && echo "ok: rows agree: $m_rows"
exit "$fail"
