#!/bin/sh
# Host test for scripts/imx95-observe-summary.py: synthetic fixture, expected
# output, and the exit codes (0 ok, 1 unparsable, 2 usage).
here=$(cd "$(dirname "$0")" && pwd)
py="$here/imx95-observe-summary.py"
fx="$here/testdata/imx95-observe-summary"
tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
fail=0
check() { echo "FAIL: $*" >&2; fail=1; }

python3 -I "$py" "$fx/input.txt" >"$tmp/out" || check "fixture exit code"
diff -u "$fx/expected.md" "$tmp/out" || check "output differs from expected.md"
python3 -I "$py" <"$fx/input.txt" | cmp -s - "$fx/expected.md" || check "stdin mode differs"

echo "garbage" | python3 -I "$py" >/dev/null 2>&1
[ $? -eq 1 ] || check "unparsable input should exit 1"
python3 -I "$py" "$tmp/missing" >/dev/null 2>&1
[ $? -eq 1 ] || check "missing file should exit 1"
# Error paths: exit status and key text, pinned to current behaviour.
# (1) nonexistent snapshot path: exit 1, stderr says the file cannot be read
python3 -I "$py" "$tmp/does-not-exist" >"$tmp/o1" 2>"$tmp/e1"; rc=$?
[ $rc -eq 1 ] || check "nonexistent path: exit $rc, want 1"
grep -q "cannot read input" "$tmp/e1" || check "nonexistent path: stderr lacks 'cannot read input'"
[ ! -s "$tmp/o1" ] || check "nonexistent path: stdout should be empty"
# (2) empty snapshot file: exit 1, not a snapshot
: >"$tmp/empty"
python3 -I "$py" "$tmp/empty" >"$tmp/o2" 2>"$tmp/e2"; rc=$?
[ $rc -eq 1 ] || check "empty file: exit $rc, want 1"
grep -q "not an imx95-observe.sh snapshot" "$tmp/e2" || check "empty file: stderr lacks 'not an imx95-observe.sh snapshot'"
[ ! -s "$tmp/o2" ] || check "empty file: stdout should be empty"
# (3a) every section header present but all bodies empty: not an observation,
# exit 1 with the same message as a snapshot without sections.
python3 -I "$py" "$fx/empty-sections.txt" >"$tmp/o3" 2>"$tmp/e3"; rc=$?
[ $rc -eq 1 ] || check "all sections empty: exit $rc, want 1"
grep -q "not an imx95-observe.sh snapshot" "$tmp/e3" || check "all sections empty: stderr lacks 'not an imx95-observe.sh snapshot'"
[ ! -s "$tmp/o3" ] || check "all sections empty: stdout should be empty"
# (3a') some sections hold data, others are empty: still accepted, empty ones
# are shown as 'none' / 'not observed'.
python3 -I "$py" "$fx/partly-empty.txt" >"$tmp/o3b" 2>"$tmp/e3b"; rc=$?
[ $rc -eq 0 ] || check "partly empty: exit $rc, want 0"
grep -qx "none" "$tmp/o3b" || check "partly empty: no 'none' table"
grep -qx "not observed" "$tmp/o3b" || check "partly empty: no 'not observed'"
grep -qF "| remoteproc0 | imx-rproc | offline | example-m7.elf |" "$tmp/o3b" || check "partly empty: remoteproc row missing"
[ ! -s "$tmp/e3b" ] || check "partly empty: stderr should be empty"
# (3b) truncated mid-section, before the device tree section: exit 1
python3 -I "$py" "$fx/truncated.txt" >"$tmp/o4" 2>"$tmp/e4"; rc=$?
[ $rc -eq 1 ] || check "truncated snapshot: exit $rc, want 1"
grep -q "not an imx95-observe.sh snapshot" "$tmp/e4" || check "truncated snapshot: stderr lacks 'not an imx95-observe.sh snapshot'"
[ ! -s "$tmp/o4" ] || check "truncated snapshot: stdout should be empty"

python3 -I "$py" --bogus>/dev/null 2>&1
[ $? -eq 2 ] || check "bad option should exit 2"
python3 -I "$py" a b >/dev/null 2>&1
[ $? -eq 2 ] || check "two arguments should exit 2"

# --- error paths (synthetic fixtures: err-*.txt) ---
# run FILE ARGS...: sets rc, out (stdout) and err (stderr) from the script.
run() { python3 -I "$py" "$@" >"$tmp/o" 2>"$tmp/e"; rc=$?; }
has() { grep -qF -- "$2" "$1" || check "$3: missing line '$2'"; }

# 1. missing snapshot directory (path does not exist), and a directory given as file
run "$tmp/no-such-dir/snapshot.txt"
[ $rc -eq 1 ] || check "missing directory: exit $rc, want 1"
has "$tmp/e" "cannot read input" "missing directory"
[ -s "$tmp/o" ] && check "missing directory: stdout should be empty"
run "$fx"
[ $rc -eq 1 ] || check "directory as input: exit $rc, want 1"
has "$tmp/e" "cannot read input" "directory as input"

# 2. truncated / malformed snapshots
run "$fx/err-truncated.txt"   # cut mid-record, device tree section missing
[ $rc -eq 1 ] || check "truncated (no device tree): exit $rc, want 1"
has "$tmp/e" "not an imx95-observe.sh snapshot" "truncated"
run "$fx/err-bad-header.txt"
[ $rc -eq 1 ] || check "bad header: exit $rc, want 1"
has "$tmp/e" "not an imx95-observe.sh snapshot" "bad header"
run /dev/null
[ $rc -eq 1 ] || check "empty input: exit $rc, want 1"
run "$fx/err-truncated-record.txt"   # last record cut: tolerated, missing keys shown as '-'
[ $rc -eq 0 ] || check "truncated record: exit $rc, want 0"
has "$tmp/o" "| remoteproc0 | imx-rproc | - | - |" "truncated record"

# 3. no remoteproc entries
run "$fx/err-no-remoteproc.txt"
[ $rc -eq 0 ] || check "no remoteproc entries: exit $rc, want 0"
has "$tmp/o" "## remoteproc" "no remoteproc"
awk '/^## remoteproc/{f=1;next} f&&NF{print;exit}' "$tmp/o" | grep -qx none \
    || check "no remoteproc: first line under '## remoteproc' should be 'none'"
has "$tmp/o" "| /soc/display-controller@0 | example,dpu | okay |" "no remoteproc"

# 4. unreadable or absent debugfs sections: reported, not a crash
for f in err-unreadable err-no-debugfs; do
    run "$fx/$f.txt"
    [ $rc -eq 0 ] || check "$f: exit $rc, want 0"
    [ "$(grep -cx 'not readable' "$tmp/o")" -eq 2 ] || check "$f: want two 'not readable' lines (clk, genpd)"
    has "$tmp/o" "| remoteproc0 | imx-rproc | offline | example-m7.elf |" "$f"
    grep -q Traceback "$tmp/e" && check "$f: traceback on stderr"
done

[ $fail -eq 0 ] && echo "imx95-observe-summary.test.sh: ok"
exit $fail
