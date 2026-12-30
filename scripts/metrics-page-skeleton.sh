#!/bin/sh
# metrics-page-skeleton.sh - print a dated skeleton of an observed board-metrics page.
# Usage: metrics-page-skeleton.sh --soc SLUG --date YYYY-MM-DD --board NAME
#          [--drm-info FILE] [--metrics FILE] [--variant plane-alpha|yuv-top] [--runs N] [--guarded]
# See scripts/metrics-page-skeleton-README.md. Prints markdown to stdout.
# Exit: 0 ok, 2 usage error.
set -eu

usage() {
    echo "usage: $0 --soc SLUG --date YYYY-MM-DD --board NAME [--drm-info FILE] [--metrics FILE] [--variant plane-alpha|yuv-top] [--runs N] [--guarded]" >&2
    exit 2
}

soc= date= board= info= metrics= variant= runs=3 guarded=0
while [ $# -gt 0 ]; do
    if [ "$1" = --guarded ]; then guarded=1; shift; continue; fi
    [ $# -ge 2 ] || usage
    case $1 in
    --soc) soc=$2 ;;
    --date) date=$2 ;;
    --board) board=$2 ;;
    --drm-info) info=$2 ;;
    --metrics) metrics=$2 ;;
    --variant) variant=$2 ;;
    --runs) runs=$2 ;;
    *) usage ;;
    esac
    shift 2
done
[ -n "$soc" ] && [ -n "$date" ] || usage
case $date in
[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]) ;;
*) echo "bad --date: $date" >&2; exit 2 ;;
esac
case $soc in *[!a-z0-9._-]*) echo "bad --soc (use a slug)" >&2; exit 2 ;; esac
case $runs in ''|*[!0-9]*|0) echo "bad --runs" >&2; exit 2 ;; esac
case $variant in ''|plane-alpha|yuv-top) ;; *) echo "unknown --variant: $variant" >&2; exit 2 ;; esac
[ -z "$info" ] || [ -r "$info" ] || { echo "cannot read $info" >&2; exit 2; }
[ -z "$metrics" ] || [ -r "$metrics" ] || { echo "cannot read $metrics" >&2; exit 2; }
[ -n "$board" ] || board=TODO

# Drop any value that looks like an address, host name, serial or UART path.
scrub='[0-9]+[.][0-9]+[.][0-9]+[.][0-9]+|/dev/tty|/dev/serial|[0-9a-fA-F][0-9a-fA-F][:-][0-9a-fA-F][0-9a-fA-F][:-][0-9a-fA-F][0-9a-fA-F][:-][0-9a-fA-F][0-9a-fA-F][:-][0-9a-fA-F][0-9a-fA-F][:-][0-9a-fA-F][0-9a-fA-F]|[A-Za-z0-9_.-]+@[A-Za-z]|[Ss]erial|[A-Za-z]+-[a-z0-9]+-[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]'
board=$(printf '%s\n' "$board" | awk -v re="$scrub" '{ print ($0 ~ re) ? "TODO" : $0 }')

field() { # key -> value of the first key=value line, or TODO
    v=
    if [ -n "$info" ]; then
        v=$(awk -v k="$1" -v re="$scrub" '
            { i = index($0, "="); if (i && substr($0, 1, i-1) == k) {
                val = substr($0, i+1); if (val != "" && val !~ re) { print val; exit } } }' "$info")
    fi
    printf '%s' "${v:-TODO}"
}

tag="[observed $date]"

cat <<EOT
# Board metrics: $board ($soc), $date

> **Non-milestone figures.** These figures sit outside the milestones and say
> nothing about M1, M2 or M3. They are a first board-side look at SoW §10
> performance metrics on one idle board and prove no milestone criterion.

## Setup

- Board: $board $tag
- Kernel: $(field kernel) $tag
- DRM driver: $(field driver) $tag
- Mode: $(field mode) $tag
- Refresh (Hz): $(field refresh_hz) $tag

## Commands

TODO: the cross-build command, the m2scene command (--profile generic, at
least 300 frames) and the sampler command, as run. No addresses or UART paths.

## Per-run figures

At least 3 runs of at least 300 frames each. $tag

| Run | Metric | Name | Value | Unit | Tag |
|-----|--------|------|-------|------|-----|
EOT

if [ -n "$metrics" ]; then
    awk -v d="$date" -v re="$scrub" '
    function kv(s, key,   p, r, q) {
        p = index(s, " " key "=")
        if (!p) return ""
        r = substr(s, p + length(key) + 2)
        if (substr(r, 1, 1) == "\"") { r = substr(r, 2); q = index(r, "\""); return substr(r, 1, q - 1) }
        q = index(r, " "); return q ? substr(r, 1, q - 1) : r
    }
    /^RUN / { n++; x = kv($0, "date"); if (x != "") rd[n] = x; next }
    /^METRIC / {
        if ($0 ~ re) next
        if (!n) n = 1
        dt = (n in rd) ? rd[n] : d
        printf "| %d | %s | %s | %s | %s | [observed %s] |\n", n, kv($0, "id"), kv($0, "name"), kv($0, "value"), kv($0, "unit"), dt
    }' "$metrics"
else
    i=1
    while [ "$i" -le "$runs" ]; do
        echo "| $i | TODO | TODO | TODO | TODO | TODO |"
        i=$((i + 1))
    done
fi

cat <<EOT

## Median and spread

TODO: per metric, the median and the spread (min and max) over the runs. $tag

## Variant

EOT
if [ "$variant" = plane-alpha ]; then
    cat <<EOT
VARIANT: plane-alpha. The board refused the default scene (TODO: the refusal
reason, for example plan.no_plane reasons=0x10) and the runs above were
repeated with the documented --plane-alpha option. These runs are a variant
and are not comparable with default-scene runs. $tag
EOT
elif [ "$variant" = yuv-top ]; then
    cat <<EOT
VARIANT: yuv-top. The board refused the default scene (TODO: the refusal
reason, for example plan.no_plane with FORMAT 0x2 in reasons) and the runs
above were repeated with --top-format (TODO: NV12 or YUYV). These runs are a
variant, are never mixed with scene figures and are not like-for-like with
boards that ran the RGB scene. $tag
EOT
else
    echo "none"
fi

if [ "$guarded" = 1 ]; then
    cat <<EOT

## Display guard

This session ran under the display guard (\`scripts/display-guard.sh\`): the
display units below were stopped for the runs and restored afterwards. A
failed restore is a finding, not a footnote: record it here, with the
console or reset recovery that brought the board back. Every row stays
\`not measured\` until it is filled from the logs or from ssh.

Units stopped (from the \`DISPLAY-GUARD stopped <unit>\` lines): TODO, not measured.

Restore log: [\`$soc-metrics-$date/restore.log\`]($soc-metrics-$date/restore.log)

| Unit | Restore result | Tag |
|------|----------------|-----|
| TODO (one row per stopped unit) | TODO (\`DISPLAY-GUARD restored <unit> active\` or \`restore-failed\`) | not measured |
| Weston active again, confirmed over ssh (systemctl is-active) | TODO | not measured |

Restore failure and recovery (console or reset): TODO, not measured (write
\`none\` once the restore log shows every unit active again).
EOT
fi

cat <<EOT

## Not measured

- End-to-end latency: not measured by this session (TODO: or state how).
- Bandwidth: not available (no instrument on the farm).
- Power: not available (no instrument on the farm).
- TODO: anything else not measured.

## Raw logs

Raw logs are in \`docs/observed/$soc-metrics-$date/\`.
EOT
