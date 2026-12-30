#!/bin/sh
# Turns a captured console log of tests/board/rt1170_blend_bench into the
# PRECOMPOSE-BENCH v1 lines of scripts/precompose-bench-summary-README.md.
#
# Usage: extract.sh CONSOLE_LOG UTC_DATE > bench.log
#   CONSOLE_LOG  the board's console output as captured (CR LF line ends,
#                Zephyr log prefixes, boot banner and other lines allowed)
#   UTC_DATE     the host's `date -u +%Y-%m-%dT%H:%M:%SZ` at capture time; it
#                replaces the app's placeholder date=@DATE@ (the MCU has no
#                wall clock)
#
# Keeps only the PRECOMPOSE-BENCH, BENCH and BENCH-END lines, with carriage
# returns and anything before the line's keyword (a Zephyr log prefix such
# as "[00:00:01.000,000] <inf> app: ", or serial noise) removed. The result
# goes to stdout; feed it to `python3 -I scripts/precompose-bench-summary.py`.
#
# Exit: 0 lines written; 1 the log is incomplete (no PRECOMPOSE-BENCH
# header, no BENCH-END, no "BENCH-DONE status=ok"); 2 usage or read error.
set -u
# Serial noise need not be valid UTF-8, and in a UTF-8 locale `.*` of sed does
# not match such bytes: the line would be lost.
export LC_ALL=C
# A capture across a power cycle can hold NUL bytes. grep then takes the input
# for binary and prints "binary file matches" instead of the lines, so every
# grep on log data has -a.

if [ $# -ne 2 ]; then
    echo "usage: extract.sh CONSOLE_LOG UTC_DATE" >&2
    exit 2
fi
log=$1
date=$2

case $date in
    [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9]Z) ;;
    *)
        echo "extract.sh: UTC_DATE must be YYYY-MM-DDTHH:MM:SSZ (date -u +%Y-%m-%dT%H:%M:%SZ), got: $date" >&2
        exit 2
        ;;
esac
if [ ! -r "$log" ] || [ ! -f "$log" ]; then
    echo "extract.sh: cannot read $log" >&2
    exit 2
fi

clean() {
    tr -d '\r' < "$log"
}

if ! clean | grep -a -q 'BENCH-DONE status=ok'; then
    if clean | grep -a -q 'BENCH-DONE status='; then
        echo "extract.sh: the app reported a failure:" >&2
        clean | grep -a -E 'BENCH-ERROR|BENCH-DONE|CASE-CHECK case=[^ ]* fail' >&2
    else
        echo "extract.sh: no BENCH-DONE line: the run did not finish or the capture was cut" >&2
    fi
    exit 1
fi

out=$(clean | sed -n \
    -e 's/^.*\(PRECOMPOSE-BENCH v1 .*\)$/\1/p' \
    -e 's/^.*\(BENCH case=.*\)$/\1/p' \
    -e 's/^.*\(BENCH-END cases=[0-9][0-9]*\).*$/\1/p' |
    sed -e 's/[[:space:]]*$//' -e "s/ date=@DATE@ / date=$date /")

if ! printf '%s\n' "$out" | grep -a -q '^PRECOMPOSE-BENCH v1 '; then
    echo "extract.sh: no PRECOMPOSE-BENCH v1 header in $log" >&2
    exit 1
fi
if ! printf '%s\n' "$out" | grep -a -q '^BENCH-END cases='; then
    echo "extract.sh: no BENCH-END line in $log" >&2
    exit 1
fi
printf '%s\n' "$out"
