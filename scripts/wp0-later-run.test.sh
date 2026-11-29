#!/bin/bash
# Host test for wp0-later-run.sh: dry-run and runs against a fake harness.
set -u
here=$(cd "$(dirname "$0")" && pwd)
run=$here/wp0-later-run.sh
work=$(mktemp -d "${TMPDIR:-/tmp}/wp0-run-test.XXXXXX") || exit 1
export WP0_OUT_ROOT=$work
trap 'rm -rf "$work"' EXIT
fail=0
ok() { echo "ok   $*"; }
bad() { echo "FAIL $*"; fail=1; }
has() { if grep -q -e "$2" <<<"$1"; then ok "$3"; else bad "$3"; fi; }

if bash -n "$run"; then ok "bash -n"; else bad "bash -n"; fi
if bash -n "$0"; then ok "bash -n test"; else bad "bash -n test"; fi
if command -v shellcheck > /dev/null 2>&1; then
	if shellcheck -s sh "$run"; then ok "shellcheck"; else bad "shellcheck"; fi
fi

cat > "$work/harness" <<'STUB'
#!/bin/sh
for last; do :; done
echo "args: $*"
case $last in
topology) echo "connector fake-1 connected" ;;
producer-crash) echo "VERDICT producer-crash $FAKE_CRASH stale buffer held" ;;
*) echo "VERDICT $last PASS fine" ;;
esac
STUB
chmod +x "$work/harness"
export FAKE_CRASH=PASS

# dry run: nothing created, three markers, external producers
out=$("$run" --dry-run --connector HDMI-A-1 --seconds 5 "$work/harness" "$work/dry" 2>&1)
rc=$?
if [ $rc -eq 0 ]; then ok "dry-run exit 0"; else bad "dry-run exit $rc"; fi
for s in video-ui priority-hold producer-crash; do
	has "$out" "PICTURE NOW: $s" "dry-run marker $s"
done
has "$out" '--producers external producer-crash' "dry-run external producers"
has "$out" '--source master' "dry-run master source"
has "$out" '--connector HDMI-A-1' "dry-run connector"
if [ ! -e "$work/dry" ]; then ok "dry-run creates nothing"; else bad "dry-run created dir"; fi

# refusals
"$run" "$work/harness" /var/x > /dev/null 2>&1
if [ $? -eq 2 ]; then ok "refuses OUTDIR outside /tmp"; else bad "outdir"; fi
"$run" --seconds x "$work/harness" "$work/o" > /dev/null 2>&1
if [ $? -eq 2 ]; then ok "refuses bad --seconds"; else bad "seconds"; fi
"$run" "$work/nonexistent" "$work/o" > /dev/null 2>&1
if [ $? -eq 2 ]; then ok "refuses missing harness"; else bad "harness"; fi

# real run against the stub
o=$work/run1
out=$("$run" --hold 0 --seconds 3 --device /dev/dri/card1 "$work/harness" "$o" 2>&1)
rc=$?
if [ $rc -eq 0 ]; then ok "run exit 0"; else bad "run exit $rc"; fi
for s in video-ui priority-hold producer-crash; do
	has "$out" "PICTURE NOW: $s" "marker $s"
	if grep -q "^VERDICT $s PASS" "$o/$s.log"; then ok "log $s"; else bad "log $s"; fi
	if grep -q "^$s: " "$o/commands.txt"; then ok "command line $s"; else bad "command $s"; fi
done
if grep -q -e '--producers external' "$o/commands.txt"; then ok "external in commands"; else bad "external"; fi
if grep -q -e '--device /dev/dri/card1' "$o/commands.txt"; then ok "device passed"; else bad "device"; fi
if grep -q '^KERNEL ' "$o/session.txt" && grep -q 'UTC' "$o/session.txt"; then ok "session.txt"; else bad "session.txt"; fi
if [ -s "$o/topology.log" ]; then ok "topology recorded"; else bad "topology"; fi
has "$(sed -n '/--- VERDICT/,$p' "$o/summary.txt")" 'VERDICT producer-crash PASS' "summary verdicts"

# a FAIL verdict gives exit 1
FAKE_CRASH=FAIL "$run" --hold 0 "$work/harness" "$work/run2" > "$work/run2.txt" 2>&1
rc=$?
if [ $rc -eq 1 ] && grep -q 'VERDICT producer-crash FAIL' "$work/run2.txt"; then ok "FAIL verdict exits 1"; else bad "FAIL verdict (rc=$rc)"; fi

# no addresses in the outputs
if grep -rEq '[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+' "$o"; then bad "address in outputs"; else ok "no address in outputs"; fi

if [ $fail -eq 0 ]; then echo "PASS wp0-later-run.test.sh"; else echo FAILED; exit 1; fi
