#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Self-test of check-kill-recovery-page.sh. Run: sh scripts/check-kill-recovery-page.test.sh
here=$(cd "$(dirname "$0")" && pwd)
chk=$here/check-kill-recovery-page.sh
work=$(mktemp -d "${TMPDIR:-.}/ckrp-test.XXXXXX") || exit 2
trap 'rm -rf "$work"' EXIT HUP INT TERM
fails=0

# mkpage FILE [verdict line] [extra line]; also makes the evidence directory
mkpage() {
    stem=${1##*/}; stem=${stem%.md}
    mkdir -p "${1%.md}"; echo "raw output" >"${1%.md}/run.txt"
    {
        echo '# Q7 kill-recovery, test board'
        echo 'Run observed 2026-12-24; portability evidence only. Not M1, M2 or M3 evidence.'
        echo "Evidence: [$stem/]($stem/)"
        echo
        echo '| File | What |'
        echo '| --- | --- |'
        echo '| `run.txt` | the run |'
        echo
        echo '| Step | Result | Tag |'
        echo '| --- | --- | --- |'
        echo '| kill during hold | process gone | observed 2026-12-24 |'
        echo '| KVM still | old frame | not measured |'
        echo
        echo "${2-KILL-RECOVERY recovered reboot=no}"
        [ -n "$3" ] && echo "$3"
    } >"$1"
}
run() { out=$(sh "$chk" "$@" 2>&1); rc=$?; }
check() {
    if [ "$rc" -ne "$2" ] || { [ -n "$3" ] && ! printf '%s\n' "$out" | grep -q -e "$3"; }; then
        echo "FAIL $1 (rc=$rc): $out"; fails=$((fails + 1))
    else
        echo "ok   $1"
    fi
}
P=$work/kill-recovery-b1-2026-12-24.md

mkpage "$P"; run "$P"; check "good page" 0 '^ok$'
mkpage "$P" 'KILL-RECOVERY BLOCKED reason=no hold possible'; run "$P"; check "BLOCKED with reason" 0 '^ok$'
mkpage "$P" 'KILL-RECOVERY HARNESS-CHANGE-NEEDED harness exits on SIGKILL'; run "$P"; check "harness change" 0 '^ok$'
mkpage "$P" 'KILL-RECOVERY stuck reboot=no' 'Recovered by: galcore-release --signal-id'; run "$P"; check "stuck with recovery" 0 '^ok$'
mkpage "$P" 'KILL-RECOVERY recovered reboot=no' 'Not M1, M2 or M3.'; run "$P"; check "not M1 mention" 0 '^ok$'
mkpage "$P"; run "$P" "$P"; check "same page twice" 0 '^ok$'

# (1) name and evidence directory
Q=$work/kill-recovery-b1-24-12-2026.md; mkpage "$Q"; run "$Q"; check "bad name" 1 'name is not'
Q=$work/kill-recovery-b1-2026-13-01.md; mkpage "$Q"; run "$Q"; check "bad month" 1 'name is not'
mkpage "$P"; rm -rf "${P%.md}"; run "$P"; check "no evidence dir" 1 'evidence directory .* does not exist'
mkpage "$P"; grep -v 'Evidence:' "$P" >"$P.t"; mv "$P.t" "$P"; run "$P"; check "evidence dir not linked" 1 'does not link'

# (2) milestones
mkpage "$P" 'KILL-RECOVERY recovered reboot=no' 'M2 PASS on this board.'; run "$P"; check "M2 PASS claim" 1 'milestone claimed'
mkpage "$P" 'KILL-RECOVERY recovered reboot=no' 'M1 reached.'; run "$P"; check "M1 reached claim" 1 'milestone claimed'
mkpage "$P"; sed 's/portability evidence only/portability notes/' "$P" >"$P.t"; mv "$P.t" "$P"; run "$P"; check "no portability phrase" 1 'portability evidence only'

# (3) tags
mkpage "$P"; sed 's/| not measured |/| fine |/' "$P" >"$P.t"; mv "$P.t" "$P"; run "$P"; check "untagged row" 1 'result row has no tag'
mkpage "$P"; sed 's/| not measured |/| read from source |/' "$P" >"$P.t"; mv "$P.t" "$P"; run "$P"; check "read from source tag" 0 '^ok$'
mkpage "$P"; sed 's/| not measured |/| observed 2026-12-24 to 2026-12-25 |/' "$P" >"$P.t"; mv "$P.t" "$P"; run "$P"; check "date range tag" 0 '^ok$'
mkpage "$P"; sed 's/observed 2026-12-24 |/observed |/' "$P" >"$P.t"; mv "$P.t" "$P"; run "$P"; check "observed without date" 1 'result row has no tag'

mkpage "$P"; sed 's/^| Step | Result | Tag |/### Checks (observed 2026-12-24)\n\n| Step | Result |/; s/^| --- | --- | --- |/| --- | --- |/; s/| process gone | observed 2026-12-24 |/| process gone |/; s/| old frame | not measured |/| old frame |/' "$P" >"$P.t"; mv "$P.t" "$P"; run "$P"; check "heading tag covers table" 0 '^ok$'

# (4) verdict
mkpage "$P" 'no verdict here'; run "$P"; check "no verdict line" 1 'no line starting'
mkpage "$P" 'KILL-RECOVERY maybe'; run "$P"; check "unknown first word is no verdict" 1 'no line starting'
mkpage "$P" 'KILL-RECOVERY BLOCKED'; run "$P"; check "BLOCKED without reason" 1 'has no reason'
mkpage "$P" 'KILL-RECOVERY stuck reboot=no'; run "$P"; check "stuck without Recovered by" 1 'Recovered by'
mkpage "$P" 'KILL-RECOVERY recovered reboot=no' 'KILL-RECOVERY stuck reboot=no'; run "$P"; check "conflicting verdicts" 1 'conflicting'

# board-shaped data lines in a code block
data='```
KILL-RECOVERY b1 stuck=yes (frame A kept) observed 2026-12-24
KILL-RECOVERY b1 reboot_needed=no observed 2026-12-24
```'
mkpage "$P" "$data" 'KILL-RECOVERY recovered reboot=no'; run "$P"; check "data lines plus verdict" 0 '^ok$'
mkpage "$P" "$data"; run "$P"; check "data lines only" 1 'no line starting'

# (5) secrets (fixture strings are built here so this file stays clean)
oct=40; w=w; at=@
mkpage "$P" 'KILL-RECOVERY recovered reboot=no' "ssh root${at}10.20.30.$oct"; run "$P"; check "address in page" 1 'ipv4'
mkpage "$P"; echo "pass${w}ord=hunter22" >"${P%.md}/run.txt"; run "$P"; check "secret in evidence" 1 'secret'

# usage
run; check "no argument" 2 'usage'
run -x "$P"; check "option" 2 'usage'
run "$work/missing.md"; check "missing file" 2 'cannot read'
# one bad page among good ones fails the run
mkpage "$P"; Q=$work/kill-recovery-b2-2026-12-24.md; mkpage "$Q" 'nothing'; run "$P" "$Q"; check "mixed pages" 1 'b2-2026-12-24.md:1'

[ "$fails" -eq 0 ] || { echo "$fails failure(s)"; exit 1; }
echo "all passed"
