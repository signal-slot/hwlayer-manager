#!/bin/sh
# Check i.MX RT1170 pages. Three shapes, chosen by the file name:
#   rt1170-board-session-YYYY-MM-DD.md  (board facts of a session)
#   rt1170-blend-bench-YYYY-MM-DD.md    (a blend-bench run)
#   rt1170-<name>.md, names listed below (a results page)
# Usage: sh scripts/check-rt1170-pages.sh <page.md>...
# Output: 'ok' or one 'fail <file>:<line>: <reason>' line per problem.
# Exit 0 ok, 1 fail, 2 usage error. See check-rt1170-pages-README.md.
# It does not check the figures themselves.

usage() { echo "usage: check-rt1170-pages.sh <page.md>..." >&2; exit 2; }
[ $# -ge 1 ] || usage
for f in "$@"; do
    case $f in -*) usage ;; esac
    [ -f "$f" ] && [ -r "$f" ] || { echo "check-rt1170-pages.sh: cannot read $f" >&2; exit 2; }
done

here=.
case $0 in */*) here=${0%/*} ;; esac
status=0
nl='
'
cr=$(printf '\r')
date_re='[0-9]{4}-[0-9]{2}-[0-9]{2}'
tag_re="observed $date_re|not measured"
mem_re='(^|[^A-Za-z0-9_])(SDRAM|OCRAM[12]?|DTCM)($|[^A-Za-z0-9_])'

fail() { # file line reason
    printf 'fail %s:%s: %s\n' "$1" "$2" "$3"
    status=1
}

trim() { # sets t to $1 without surrounding blanks
    t=$1
    while :; do
        case $t in
        ' '* | '	'*) t=${t#?} ;;
        *' ' | *'	' | *"$cr") t=${t%?} ;;
        *) return ;;
        esac
    done
}

drop() { # sets t to $1 with every occurrence of the string $2 removed
    t=$1
    while :; do
        case $t in
        *"$2"*) t=${t%%"$2"*}${t#*"$2"} ;;
        *) return ;;
        esac
    done
}

privacy() { # file
    for kind in ip local tsnet tty; do
        case $kind in
        ip) what="IPv4 address" re='(^|[^0-9.])([0-9]{1,3}\.){3}[0-9]{1,3}($|[^0-9])' ;;
        local) what="host name *.local" re='[A-Za-z0-9_-]\.local($|[^A-Za-z0-9_-])' ;;
        # The suffix is split here so that no file holds it.
        tsnet) what="tailnet host name" re='[A-Za-z0-9_-]\.t''s\.net($|[^A-Za-z0-9_-])' ;;
        tty) what="/dev/tty path" re='/dev/tty' ;;
        esac
        while IFS= read -r hit; do
            [ -z "$hit" ] || fail "$1" "${hit%%:*}" "$what found"
        done <<EOF
$(grep -anE -e "$re" "$1")
EOF
    done
}

statements() { # page
    # paragraphs joined into one line each, so a sentence may wrap
    paras=
    while IFS= read -r line || [ -n "$line" ]; do
        trim "$line"
        line=$t
        while :; do
            case $line in '>'*) trim "${line#>}"; line=$t ;; *) break ;; esac
        done
        drop "$line" '*'
        if [ -z "$t" ]; then
            paras=$paras$nl
        else
            paras="$paras $t"
        fi
    done <"$1"
    printf '%s\n' "$paras" |
        grep -Eiq '(portability|timing)( +(and|or|/) +(portability|timing))? +evidence +only' ||
        fail "$1" 1 "page does not say it is portability or timing evidence only"
    printf '%s\n' "$paras" |
        grep -Eiq 'never +counts? +towards? +M1( +to +| +through +| *- *| *– *|, +M2,? +(or|and) +)M3' ||
        fail "$1" 1 "page does not say it never counts toward M1 to M3"
    printf '%s\n' "$paras" |
        grep -Eiq "M3-06 +third +target[^.]{0,80}owner('|’)?s +(decision|choice)" ||
        fail "$1" 1 "page does not say the M3-06 third target stays the owner's decision"
}

fact() { # page name regex
    grep -Ei -e "$3" "$1" | grep -Eiq "$tag_re" ||
        fail "$1" 1 "no line naming the $2 tagged 'observed <YYYY-MM-DD>' or 'not measured'"
}

board_page() { # page
    fact "$1" "board" '(^|[^A-Za-z])board($|[^A-Za-z])|MIMXRT1170'
    fact "$1" "board revision" 'revision|(^|[^A-Za-z])rev($|[^A-Za-z])'
    fact "$1" "panel" '(^|[^A-Za-z])panel($|[^A-Za-z])'
    fact "$1" "flash path" '(^|[^A-Za-z])flash(ed|ing)?($|[^A-Za-z])'
    fact "$1" "console" '(^|[^A-Za-z])console($|[^A-Za-z])'
}

# Walk the tables of a page. Mode 'map' collects into $keys the names of the
# name-to-memory tables; mode 'cases' checks the rows of the tables whose first
# header cell is 'case' and counts them in $rows.
tables() { # page mode
    no=0
    state=none
    while IFS= read -r line || [ -n "$line" ]; do
        no=$((no + 1))
        trim "$line"
        case $t in
        '|'*) ;;
        *) state=none; continue ;;
        esac
        row=$t
        case $state in
        none)
            state=sep
            table_row "$1" "$2" header
            ;;
        sep)
            state=body
            case $row in *[!\|:\ -]*) table_row "$1" "$2" body ;; esac
            ;;
        body) table_row "$1" "$2" body ;;
        esac
    done <"$1"
}

table_row() { # page mode header|body  (uses $row, $no)
    page=$1 mode=$2 part=$3
    set -f
    oldifs=$IFS
    IFS='|'
    # shellcheck disable=SC2086
    set -- $row
    IFS=$oldifs
    set +f
    [ $# -gt 0 ] && shift # the empty field before the first '|'
    drop "${1-}" '`'
    drop "$t" '**'
    trim "$t"
    first=$t
    if [ "$part" = header ]; then
        is_map=0 is_case=0
        case $first in [Cc][Aa][Ss][Ee]) is_case=1 ;; esac
        if printf '%s\n' "$row" | grep -Eiq '\|[^|]*(case|name|suffix)' &&
            printf '%s\n' "$row" | grep -Eiq '\|[^|]*mem'; then
            is_map=1
        fi
        return
    fi
    if [ "$mode" = map ]; then
        [ "$is_map" -eq 1 ] || return 0
        printf '%s\n' "$row" | grep -Eq "$mem_re" || return 0
        case $row in
        *'`'*)
            rest=$row
            while :; do
                case $rest in *'`'*'`'*) ;; *) break ;; esac
                rest=${rest#*\`}
                add_key "${rest%%\`*}"
                rest=${rest#*\`}
            done
            ;;
        *) add_key "$first" ;;
        esac
        return 0
    fi
    [ "$is_case" -eq 1 ] || return 0
    rows=$((rows + 1))
    [ $# -gt 0 ] && shift # the case name does not count as naming the memory
    for cell in "$@"; do
        printf '%s\n' "$cell" | grep -Eq "$mem_re" && return 0
    done
    set -f
    for key in $keys; do
        # shellcheck disable=SC2254
        case $key in
        .*) case $first in *$key) set +f; return 0 ;; esac ;;
        *) case $first in $key) set +f; return 0 ;; esac ;;
        esac
    done
    set +f
    fail "$page" "$no" "case row '$first' names no memory (SDRAM, OCRAM or DTCM) and no name-to-memory table covers it"
}

add_key() { # name, '<...>' placeholder pattern or .suffix
    k=$1
    while :; do
        case $k in
        *'<'*'>'*) head=${k%%<*}; tail=${k#*<}; k="$head*${tail#*>}" ;;
        *) break ;;
        esac
    done
    case $k in
    '' | *' '*) return ;;
    *[!*]*) keys="$keys $k" ;;
    esac
}

link_hits() { # page: one '<line>:<link>' line per link or reference definition
    grep -noE '\]\([^)]*\)' "$1"
    grep -nE '^[[:space:]]*\[[^]]+\]:' "$1"
}

link_target() { # '<line>:<link>': sets $at and $target
    at=${1%%:*}
    target=${1#*:}
    case $target in
    ']('*) target=${target#??}; target=${target%)} ;;
    *) target=${target#*]:} ;;
    esac
    trim "$target"
    target=${t%% *}
    target=${target%%#*}
    target=${target#<}
    target=${target%>}
}

logs() { # page: check every linked rt1170-blend-bench/bench-*.log
    pdir=.
    case $1 in */*) pdir=${1%/*} ;; esac
    seen=$nl
    while IFS= read -r hit; do
        [ -n "$hit" ] || continue
        link_target "$hit"
        case ${target##*/} in bench-*.log) ;; *) continue ;; esac
        case ${target%/*} in rt1170-blend-bench | */rt1170-blend-bench) ;; *) continue ;; esac
        log=$pdir/$target
        case $seen in *"$nl$log$nl"*) continue ;; esac
        seen=$seen$log$nl
        if [ ! -f "$log" ] || [ ! -r "$log" ]; then
            fail "$1" "$at" "linked log $target cannot be read"
            continue
        fi
        privacy "$log"
        if out=$(python3 -I "$here/precompose-bench-summary.py" "$log" 2>&1); then
            case $out in
            *'Verdict: OK'*)
                printf '%s\n' "$out" | grep -q '^|.*| blend |' ||
                    fail "$1" "$at" "linked log $target has no path=blend case"
                ;;
            *) fail "$1" "$at" "linked log $target: the summary has no 'Verdict: OK'" ;;
            esac
        else
            fail "$1" "$at" "linked log $target is not accepted by precompose-bench-summary.py: $out"
        fi
    done <<EOF
$(link_hits "$1")
EOF
}

bench_page() { # page
    grep -Fq 'PRECOMPOSE-BENCH v1' "$1" || fail "$1" 1 "no 'PRECOMPOSE-BENCH v1' header"
    grep -Ei '(core|m7|cpu)[ -]?(clock|frequency)' "$1" |
        grep -Eiq '[0-9] ?([kmg]?hz)($|[^a-z])' ||
        fail "$1" 1 "no line naming the core clock with a value and unit"
    keys=
    rows=0
    tables "$1" map
    tables "$1" cases
    [ "$rows" -gt 0 ] || fail "$1" 1 "no summary table (header starting '| case |') with a case row"
    logs "$1"
}

valid_date() { # YYYY-MM-DD
    case $1 in
    ????-0[1-9]-0[1-9] | ????-0[1-9]-1[0-9] | ????-0[1-9]-2[0-8]) ;;
    ????-1[0-2]-0[1-9] | ????-1[0-2]-1[0-9] | ????-1[0-2]-2[0-8]) ;;
    ????-0[13-9]-29 | ????-0[13-9]-30 | ????-1[0-2]-29 | ????-1[0-2]-30) ;;
    ????-0[13578]-31 | ????-1[02]-31) ;;
    ??0[48]-02-29 | ??[2468][048]-02-29 | ??[13579][26]-02-29) ;;
    0[48]00-02-29 | [2468][048]00-02-29 | [13579][26]00-02-29) ;;
    *) return 1 ;;
    esac
}

observed() { # page: at least one 'observed <date>' tag with a date that exists
    while IFS= read -r hit; do
        hit=${hit#*[Dd] }
        valid_date "${hit%"${hit#??????????}"}" && return
    done <<EOF
$(grep -aoiE "(^|[^A-Za-z])observed $date_re(\$|[^0-9])" "$1")
EOF
    fail "$1" 1 "no 'observed <YYYY-MM-DD>' tag with a valid date"
}

to_fill() { # page
    while IFS= read -r hit; do
        [ -z "$hit" ] || fail "$1" "${hit%%:*}" "'TO FILL' line left over"
    done <<EOF
$(grep -anF 'TO FILL' "$1")
EOF
}

raw_logs() { # page: at least one linked <page name>/*.log exists; scan each one
    pdir=.
    case $1 in */*) pdir=${1%/*} ;; esac
    stem=${1##*/}
    stem=${stem%.md}
    seen=$nl
    found=0
    while IFS= read -r hit; do
        [ -n "$hit" ] || continue
        link_target "$hit"
        target=${target#./}
        case $target in "$stem"/*.log) ;; *) continue ;; esac
        case ${target#"$stem"/} in */*) continue ;; esac
        log=$pdir/$target
        case $seen in *"$nl$log$nl"*) continue ;; esac
        seen=$seen$log$nl
        [ -f "$log" ] && [ -r "$log" ] || continue
        found=1
        privacy "$log"
    done <<EOF
$(link_hits "$1")
EOF
    [ "$found" -eq 1 ] ||
        fail "$1" 1 "no link to a raw log that exists in $stem/ ($stem/<name>.log)"
}

results_page() { # page
    observed "$1"
    to_fill "$1"
    raw_logs "$1"
}

for f in "$@"; do
    base=${f##*/}
    shape=
    case $base in
    rt1170-board-session-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        shape=board
        fdate=${base#rt1170-board-session-}
        ;;
    rt1170-blend-bench-[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].md)
        shape=bench
        fdate=${base#rt1170-blend-bench-}
        ;;
    rt1170-blend-bench-runs.md | rt1170-probes.md | rt1170-sync-bench.md | \
        rt1170-engine-producer-bench.md | rt1170-latch-probe.md | \
        rt1170-tcm-bench.md | rt1170-lcdifv2-latch-probe.md | \
        rt1170-elcdif-underflow.md | rt1170-event-delay.md | \
        rt1170-scanout-bench.md | rt1170-copy-bench.md)
        shape=results
        ;;
    *)
        fail "$f" 1 "file name is neither rt1170-board-session-<YYYY-MM-DD>.md nor rt1170-blend-bench-<YYYY-MM-DD>.md"
        ;;
    esac
    privacy "$f"
    [ -n "$shape" ] || continue
    if [ "$shape" != results ]; then
        fdate=${fdate%.md}
        title=$(grep -n -m1 '^# ' "$f")
        if [ -z "$title" ]; then
            fail "$f" 1 "no title line ('# ...')"
        else
            printf '%s\n' "${title#*:}" | grep -Eq "(^|[^0-9])$fdate([^0-9]|\$)" ||
                fail "$f" "${title%%:*}" "title has no date equal to the file name date $fdate"
        fi
    fi
    statements "$f"
    "${shape}_page" "$f"
done

[ "$status" -eq 0 ] || exit 1
echo ok
