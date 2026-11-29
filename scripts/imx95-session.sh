#!/usr/bin/env bash
# Host-side helper for short sessions on the Verdin iMX95 board.
# See scripts/imx95-session-README.md.
#
#   IMX95_SSH=<ssh destination> scripts/imx95-session.sh [--dry-run] [--ssh DEST] [--out DIR] <subcommand>
#
#   deploy                          cross-build probe + drm-harness, scp to /tmp on the board
#   display-owner stop [--then CMD...]   stop the compositor (record whether it was active)
#   display-owner start             restore it only if it was active, wait until active
#   display-owner status
#   run <name> -- <cmd...>          run a command on the board, save header/stdout/stderr
#   cleanup                         remove only the files this script put in /tmp
#
# The ssh destination comes only from $IMX95_SSH or --ssh (never written to a
# file, never printed: it is replaced by <board> in all output).
# The script writes only under /tmp on the board, never installs packages,
# never touches the U-Boot environment or the eMMC boot partitions.
# Every subcommand except --dry-run records the board state first (weston,
# remoteproc, U-Boot env checksum) and checks it again on every exit path,
# printing 'post-run check' lines. A weston that was active and is not any
# more is started again. Plain 'display-owner stop' keeps it stopped on request.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)

# Files on the board (all under /tmp).
MANIFEST=/tmp/imx95-session.files      # paths this script put in /tmp
WSTATE=/tmp/imx95-session.display      # unit and prior state of the display owner
DEPLOY_TARGETS=(probe drm-harness)

dry=0
out=./board-logs

usage() {
    sed -n '2,22p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//' >&2
    exit "${1:-2}"
}
die() { echo "imx95-session: $*" >&2; exit 1; }
log() { echo "imx95-session: $*" >&2; }

# Single-quote one word for the board's shell.
sq() { printf "'%s'" "${1//\'/\'\\\'\'}"; }

ssh_opts=(-o BatchMode=yes -o ConnectTimeout=10)
# shellcheck disable=SC2206
[ -n "${IMX95_SSH_OPTS:-}" ] && ssh_opts+=(${IMX95_SSH_OPTS})

dest() {
    if [ "$dry" = 1 ]; then printf '<IMX95_SSH>'
    elif [ -n "${IMX95_SSH:-}" ]; then printf '%s' "$IMX95_SSH"
    else die "IMX95_SSH is not set (ssh destination of the board, from the lease)"; fi
}

# scrub: replace the destination (and its host part) by <board> on stdin.
scrub() {
    local l d=${IMX95_SSH:-} h=${IMX95_SSH#*@}
    while IFS= read -r l || [ -n "$l" ]; do
        if [ -n "$d" ]; then l=${l//"$d"/<board>}; fi
        if [ -n "$h" ]; then l=${l//"$h"/<board>}; fi
        printf '%s\n' "$l"
    done
}

# sshq <command>: ssh whose stderr never shows the destination.
sshq() {
    local ef rc=0
    ef=$(mktemp "${TMPDIR:-/tmp}/imx95-session-err.XXXXXX") || return 1
    ssh "${ssh_opts[@]}" "$(dest)" "$1" 2>"$ef" || rc=$?
    scrub <"$ef" >&2
    rm -f "$ef"
    return $rc
}

# remote <shell script text>: run on the board (stdout passed through).
remote() {
    # dest dies inside $(...), which only ends that subshell: check here, in
    # the main shell, so ssh is never started with an empty destination.
    [ "$dry" = 1 ] || [ -n "${IMX95_SSH:-}" ] || dest
    if [ "$dry" = 1 ]; then
        echo "DRY ssh <opts> $(dest) $(sq "$1")"
    else
        sshq "$1"
    fi
}

# --- board state before and after ------------------------------------------

session_open=0      # 1 once the pre-run state is recorded
keep_stopped=0      # 1: plain 'display-owner stop' leaves weston stopped on request
pre=""

# Remote read-only snapshot as key=value lines.
snapshot_script() {
    cat <<EOS
unit=$(sq "${IMX95_DISPLAY_UNIT:-}")
if [ -z "\$unit" ]; then
  if systemctl cat weston.service >/dev/null 2>&1; then unit=weston.service
  else unit=\$(systemctl list-unit-files --type=service --no-legend 2>/dev/null | awk '{print \$1}' | grep -i '^weston' | head -n1); fi
fi
w=none
if [ -n "\$unit" ]; then w=\$(systemctl is-active "\$unit" 2>/dev/null || true); fi
echo "weston_unit=\$unit"
echo "weston=\$w"
rp=
for d in /sys/class/remoteproc/*; do
  [ -r "\$d/state" ] || continue
  rp="\$rp\$(basename "\$d"):\$(cat "\$d/state") "
done
rp=\${rp% }
echo "remoteproc=\${rp:-none}"
if command -v fw_printenv >/dev/null 2>&1 && e=\$(fw_printenv 2>/dev/null); then
  echo "uboot_env=\$(printf '%s\n' "\$e" | cksum | cut -d' ' -f1)"
else echo uboot_env=unreadable; fi
EOS
}

# Remote fragment: start the unit again and wait until it is active.
restore_script() {
    cat <<EOS
unit=$(sq "$1")
systemctl start "\$unit" || true
i=0
while [ \$i -lt 30 ]; do
  if systemctl is-active --quiet "\$unit"; then rm -f $WSTATE; exit 0; fi
  i=\$((i+1)); sleep 1
done
exit 1
EOS
}

kv() { printf '%s\n' "$1" | sed -n "s/^$2=//p" | head -n1; }

# Record the state before anything is changed; arm the post-run check.
begin_session() {
    [ "$dry" = 1 ] && return 0
    [ -n "${IMX95_SSH:-}" ] || dest
    pre=$(sshq "$(snapshot_script)") || die "cannot record the board state; nothing was changed"
    session_open=1
    log "pre-run state: weston=$(kv "$pre" weston) remoteproc=$(kv "$pre" remoteproc) uboot_env=$(kv "$pre" uboot_env)"
    trap finish_session EXIT
    trap 'exit 130' HUP INT TERM
}

# Runs on every exit path: restore weston if needed, print the post-run lines.
finish_session() {
    local rc=$?
    trap - EXIT HUP INT TERM
    [ "$session_open" = 1 ] || exit "$rc"
    local post w_pre w_now unit rp_pre rp_now e_pre e_now
    w_pre=$(kv "$pre" weston); rp_pre=$(kv "$pre" remoteproc); e_pre=$(kv "$pre" uboot_env)
    unit=$(kv "$pre" weston_unit)
    if ! post=$(sshq "$(snapshot_script)" 2>/dev/null); then
        log "post-run check: board not reachable, state NOT verified (weston, remoteproc, uboot env)"
        [ "$rc" -ne 0 ] || rc=1
        exit "$rc"
    fi
    w_now=$(kv "$post" weston)
    if [ "$w_pre" = active ] && [ "$w_now" != active ] && [ "$keep_stopped" = 0 ]; then
        log "weston was active before the session and is '$w_now': starting it again"
        sshq "$(restore_script "$unit")" 2>/dev/null || true
        post=$(sshq "$(snapshot_script)" 2>/dev/null) || true
        w_now=$(kv "$post" weston)
        if [ "$w_now" = active ]; then log "weston restored"; else log "ERROR: weston NOT restored"; fi
    fi
    rp_now=$(kv "$post" remoteproc); e_now=$(kv "$post" uboot_env)
    log "post-run check: systemctl is-active weston: $w_now (before: $w_pre)"
    log "post-run check: remoteproc state: $rp_now (before: $rp_pre)"
    if [ "$e_pre" = unreadable ] || [ "$e_now" = unreadable ]; then
        log "post-run check: uboot env: not readable (before: $e_pre, now: $e_now)"
    elif [ "$e_pre" = "$e_now" ]; then log "post-run check: uboot env: unchanged"
    else log "post-run check: uboot env: CHANGED"; rc=1; fi
    if [ "$w_pre" = active ] && [ "$w_now" != active ] && [ "$keep_stopped" = 0 ]; then rc=1; fi
    if [ "$rp_pre" != "$rp_now" ]; then log "post-run check: remoteproc state CHANGED"; rc=1; fi
    exit "$rc"
}

# --- display owner ---------------------------------------------------------

# Remote shell fragment: find the unit (override with $IMX95_DISPLAY_UNIT).
# Prefers weston.service, then any weston*.service known to systemd.
unit_sh() {
    cat <<EOS
unit=$(sq "${IMX95_DISPLAY_UNIT:-}")
if [ -z "\$unit" ]; then
  if systemctl cat weston.service >/dev/null 2>&1; then unit=weston.service
  else unit=\$(systemctl list-unit-files --type=service --no-legend 2>/dev/null | awk '{print \$1}' | grep -i '^weston' | head -n1); fi
fi
[ -n "\$unit" ] || { echo 'no weston systemd unit found' >&2; exit 3; }
EOS
}

display_stop() {
    # An existing state file means an earlier stop is still pending: keep its
    # record, do not overwrite "was active" with the now-inactive state.
    remote "set -eu
$(unit_sh)
if [ -f $WSTATE ]; then
  echo 'display owner already stopped by an earlier invocation; keeping its record'
else
  was=\$(systemctl is-active \"\$unit\" || true)
  printf 'unit=%s\nwas=%s\n' \"\$unit\" \"\$was\" > $WSTATE
fi
. $WSTATE
echo \"unit=\$unit was=\$was\"
if systemctl is-active --quiet \"\$unit\"; then systemctl stop \"\$unit\"; fi
echo \"after stop: \$(systemctl is-active \"\$unit\" || true)\"
if command -v fuser >/dev/null 2>&1; then fuser -v /dev/dri/card* 2>&1 || true; fi"
}

display_start() {
    remote "set -eu
if [ ! -f $WSTATE ]; then echo 'no stop recorded (nothing to restore)'; exit 0; fi
. $WSTATE
if [ \"\$was\" != active ]; then
  echo \"\$unit was \$was before the session: not starting it\"
  rm -f $WSTATE; exit 0
fi
systemctl start \"\$unit\" || true
i=0
while [ \$i -lt 30 ]; do
  if systemctl is-active --quiet \"\$unit\"; then
    echo \"\$unit is active again\"; rm -f $WSTATE; exit 0
  fi
  i=\$((i+1)); sleep 1
done
echo \"\$unit NOT active after 30 s: \$(systemctl is-active \"\$unit\" || true)\" >&2
systemctl status \"\$unit\" --no-pager 2>&1 | tail -n 15 >&2 || true
exit 1"
}

display_status() {
    remote "set -eu
$(unit_sh)
echo \"unit=\$unit active=\$(systemctl is-active \"\$unit\" || true)\"
if [ -f $WSTATE ]; then echo 'recorded stop pending:'; cat $WSTATE; else echo 'no stop recorded'; fi"
}

cmd_display_owner() {
    local sub=${1:-}
    [ $# -gt 0 ] && shift
    case $sub in
    stop)
        if [ "${1:-}" = --then ]; then
            shift
            [ $# -gt 0 ] || die "--then needs a command"
            # The session's exit trap restores weston after stop was called.
            begin_session
            display_stop
            if [ "$dry" = 1 ]; then echo "DRY local: $*"; else "$@"; fi
        else
            [ $# -eq 0 ] || usage
            keep_stopped=1
            begin_session
            display_stop
            log "display stays stopped; run 'display-owner start' when done"
        fi ;;
    start)  begin_session; display_start ;;
    status) begin_session; display_status ;;
    *) usage ;;
    esac
}

# --- deploy / run / cleanup -------------------------------------------------

cmd_deploy() {
    begin_session
    local f p i=0
    local paths=()
    # The manifest entry goes in before the copy, so a copy that fails half
    # way still leaves a file that cleanup knows about.
    if [ "$dry" = 1 ]; then
        echo "DRY $root/scripts/cross-aarch64.sh -p composition-drm --example probe"
        echo "DRY $root/scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness"
        for f in "${DEPLOY_TARGETS[@]}"; do
            remote "grep -qxF /tmp/$f $MANIFEST 2>/dev/null || echo /tmp/$f >> $MANIFEST"
            echo "DRY scp <opts> <built $f> $(dest):/tmp/$f"
            remote "chmod 755 /tmp/$f"
        done
        return 0
    fi
    # Build first, so a build failure leaves the board untouched.
    p=$("$root/scripts/cross-aarch64.sh" -p composition-drm --example probe)
    paths+=("$(printf '%s\n' "$p" | grep '/probe$' | tail -n1)")
    p=$("$root/scripts/cross-aarch64.sh" -p composition-drm-harness --bin drm-harness)
    paths+=("$(printf '%s\n' "$p" | grep '/drm-harness$' | tail -n1)")
    for p in "${paths[@]}"; do [ -x "$p" ] || die "build output missing: '$p'"; done
    for f in "${DEPLOY_TARGETS[@]}"; do
        remote "grep -qxF /tmp/$f $MANIFEST 2>/dev/null || echo /tmp/$f >> $MANIFEST"
        scp "${ssh_opts[@]}" "${paths[$i]}" "$(dest):/tmp/$f" 2> >(scrub >&2)
        remote "chmod 755 /tmp/$f"
        i=$((i + 1))
    done
    log "deployed: ${DEPLOY_TARGETS[*]} (in /tmp on the board)"
}

cmd_run() {
    local name=${1:-}
    [ $# -gt 0 ] && shift
    [ "${1:-}" = -- ] || usage
    shift
    [ -n "$name" ] && [ $# -gt 0 ] || usage
    [[ $name =~ ^[A-Za-z0-9._-]+$ ]] || die "bad run name: $name"
    # Coarse guard for the board rules; not a sandbox.
    case " $* " in
    *fw_setenv*|*saveenv*|*mmcblk0boot*|*update_uboot*|*" dpkg "*|*" rpm "*|*"pip3 install"*|*" opkg "*|*" dnf "*|*" apt "*|*apt-get*|*"pip install"*)
        die "refused: command touches U-Boot env, boot partitions or installs packages" ;;
    esac
    begin_session
    local cmd="" w
    for w in "$@"; do cmd+="$(sq "$w") "; done
    local hdr='echo "date_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"; echo "uname_r=$(uname -r)"
[ -r /etc/os-release ] && . /etc/os-release; echo "os_ID=${ID:-}"; echo "os_VERSION_ID=${VERSION_ID:-}"; echo "os_PRETTY_NAME=${PRETTY_NAME:-}"; echo "os_BUILD_ID=${BUILD_ID:-}"'
    if [ "$dry" = 1 ]; then
        echo "DRY mkdir -p $out"
        remote "$hdr"
        echo "DRY > $out/$name.header (+ command line, exit status)"
        echo "DRY ssh <opts> $(dest) $(sq "$cmd") > $out/$name.stdout 2> $out/$name.stderr"
        return 0
    fi
    mkdir -p "$out"
    {
        remote "$hdr"
        echo "command=$*"
    } > "$out/$name.header"
    local rc=0
    ssh "${ssh_opts[@]}" "$(dest)" "$cmd" > "$out/$name.stdout" 2> "$out/$name.stderr" || rc=$?
    scrub <"$out/$name.stderr" >"$out/$name.stderr.tmp" && mv "$out/$name.stderr.tmp" "$out/$name.stderr"
    echo "exit_status=$rc" >> "$out/$name.header"
    echo "end_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)" >> "$out/$name.header"
    log "run $name: exit $rc, saved in $out/$name.{header,stdout,stderr}"
    return "$rc"
}

cmd_cleanup() {
    begin_session
    # Only paths this script recorded, and only directly under /tmp.
    remote "set -eu
if [ -f $MANIFEST ]; then
  while IFS= read -r f; do
    case \$f in
      /tmp/*/*|*..*) echo \"skip \$f\" >&2 ;;
      /tmp/?*) rm -f \"\$f\" && echo \"removed \$f\" ;;
    esac
  done < $MANIFEST
  rm -f $MANIFEST
else echo 'nothing recorded'; fi
if [ -f $WSTATE ]; then echo 'NOTE: display owner stop still pending; run display-owner start' >&2; fi"
}

# --- main ---------------------------------------------------------------------

while [ $# -gt 0 ]; do
    case $1 in
    --dry-run) dry=1; shift ;;
    --ssh) [ $# -ge 2 ] || usage; IMX95_SSH=$2; shift 2 ;;
    --out) [ $# -ge 2 ] || usage; out=$2; shift 2 ;;
    -h|--help) usage 0 ;;
    *) break ;;
    esac
done
[ $# -gt 0 ] || usage
sub=$1; shift
case $sub in
deploy)        [ $# -eq 0 ] || usage; cmd_deploy ;;
display-owner) cmd_display_owner "$@" ;;
run)           cmd_run "$@" ;;
cleanup)       [ $# -eq 0 ] || usage; cmd_cleanup ;;
*)             usage ;;
esac
