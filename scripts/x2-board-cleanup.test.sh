#!/bin/sh
# Test for x2-board-cleanup.sh. Runs locally in a scratch directory that
# stands in for /tmp (X2_CLEANUP_ROOT). Needs only sh and coreutils.
here=$(cd "$(dirname "$0")" && pwd)
S=$here/x2-board-cleanup.sh
runS() { sh "$S" "$@"; }  # independent of the exec bit
base=$(mktemp -d "${TMPDIR:-/tmp}/x2cleanup.XXXXXX") || exit 1
trap 'rm -rf "$base"' EXIT
fail=0
ok() { echo "ok   $1"; }
ng() { echo "FAIL $1"; fail=1; }

R=$base/fake-tmp
mkdir -p "$R/dir" "$base/outside"
touch "$R/a" "$R/dir/b" "$base/outside/secret"
ln -s "$base/outside" "$R/esc"
ln -s "$base/outside/secret" "$R/filelink"
export X2_CLEANUP_ROOT=$R

refuse() { # name args...
    n=$1; shift
    out=$(runS "$@" 2>&1); st=$?
    if [ "$st" -eq 1 ]; then ok "$n"; else ng "$n (exit $st: $out)"; fi
}

refuse outside-root /etc/passwd
refuse root-itself "$R"
refuse root-slash "$R/"
refuse dotdot "$R/../outside/secret"
refuse dotdot-inner "$R/dir/../a"
refuse dot "$R/./a"
refuse double-slash "$R//a"
refuse glob "$R/*"
refuse glob-q "$R/a?"
refuse space "$R/a b"
refuse dollar "$R/"'$HOME'
refuse symlink-dir-escape "$R/esc/secret"
refuse directory "$R/dir"
refuse prefix-trick "$R"x/a
[ -e "$base/outside/secret" ] && ok secret-intact || ng secret-intact

# one bad path means nothing is removed
runS "$R/a" /etc/passwd >/dev/null 2>&1; st=$?
if [ "$st" -eq 1 ] && [ -e "$R/a" ]; then ok all-or-nothing; else ng all-or-nothing; fi

# dry run
out=$(runS --dry-run "$R/a" "$R/nope"); st=$?
if [ "$st" -eq 0 ] && [ -e "$R/a" ] && echo "$out" | grep -q "WOULD-REMOVE $R/a" \
   && echo "$out" | grep -q "MISSING $R/nope"; then ok dry-run; else ng "dry-run ($out)"; fi

# accept: removes, reports missing
out=$(runS "$R/a" "$R/dir/b" "$R/nope"); st=$?
if [ "$st" -eq 0 ] && [ ! -e "$R/a" ] && [ ! -e "$R/dir/b" ] \
   && echo "$out" | grep -q "REMOVED $R/a" && echo "$out" | grep -q "MISSING $R/nope" \
   && echo "$out" | grep -q "removed 2, missing 1"; then ok remove; else ng "remove ($out)"; fi

# second run: all missing, still 0
runS "$R/a" >/dev/null 2>&1; [ $? -eq 0 ] && ok idempotent || ng idempotent

# symlink as final component is unlinked, target kept
runS "$R/filelink" >/dev/null 2>&1; st=$?
if [ "$st" -eq 0 ] && [ ! -L "$R/filelink" ] && [ -e "$base/outside/secret" ]; then
    ok final-symlink-unlinked; else ng final-symlink-unlinked; fi

# manifest
touch "$R/m1" "$R/m2"
printf '# comment\n\n%s\n%s\n' "$R/m1" "$R/m2" > "$base/man"
runS -f "$base/man" >/dev/null 2>&1; st=$?
if [ "$st" -eq 0 ] && [ ! -e "$R/m1" ] && [ ! -e "$R/m2" ]; then ok manifest; else ng manifest; fi
touch "$R/m3"
printf '%s\n/etc/passwd\n' "$R/m3" > "$base/man2"
runS -f "$base/man2" >/dev/null 2>&1; st=$?
if [ "$st" -eq 1 ] && [ -e "$R/m3" ]; then ok manifest-refuse; else ng manifest-refuse; fi

# usage
runS >/dev/null 2>&1; [ $? -eq 2 ] && ok no-args || ng no-args
X2_SSH=true runS "$R/m3" >/dev/null 2>&1; [ $? -eq 2 ] && ok override-with-ssh-refused || ng override-with-ssh-refused

# default root is /tmp: a path elsewhere is refused without the override
( unset X2_CLEANUP_ROOT; runS "$R/m3" >/dev/null 2>&1; [ $? -eq 1 ] ) && ok default-root-tmp || ng default-root-tmp
( unset X2_CLEANUP_ROOT; runS /tmp >/dev/null 2>&1; [ $? -eq 1 ] ) && ok tmp-itself || ng tmp-itself

# yakogl keeps /tmp/yakogl-kexec on the shared X2: a manifest of deployed
# binaries must leave a sibling alone (stand-in under the fake root).
mkdir -p "$R/yakogl-kexec"; touch "$R/yakogl-kexec/kernel" "$R/dep1" "$R/dep2"
printf '%s\n%s\n' "$R/dep1" "$R/dep2" > "$base/depman"
runS -f "$base/depman" >/dev/null 2>&1; st=$?
if [ "$st" -eq 0 ] && [ ! -e "$R/dep1" ] && [ ! -e "$R/dep2" ] && [ -e "$R/yakogl-kexec/kernel" ]; then
    ok manifest-keeps-yakogl; else ng manifest-keeps-yakogl; fi
for a in "$R/yakogl-kexec" "$R/yakogl-*" "$R/*" "$R/yakogl-kexec/"; do
    touch "$R/dep3"
    runS "$R/dep3" "$a" >/dev/null 2>&1; st=$?
    if [ "$st" -eq 1 ] && [ -e "$R/yakogl-kexec/kernel" ] && [ -e "$R/dep3" ]; then
        ok "refuse-yakogl-sibling $a"; else ng "refuse-yakogl-sibling $a"; fi
done

# '/tmp' and '/tmp/' themselves and globs, with the real root, over a fake
# ssh that records use: refused lexically, so the board is never contacted.
cat > "$base/fakessh2" <<'EOS'
#!/bin/sh
echo used >> "$FAKESSH_LOG2"
exec "$@"
EOS
chmod +x "$base/fakessh2"
for a in /tmp /tmp/ '/tmp/*' '/tmp/yakogl-*' /tmp/yakogl-kexec/ /tmp/../tmp; do
    rm -f "$base/log2"
    out=$(unset X2_CLEANUP_ROOT; FAKESSH_LOG2=$base/log2 X2_SSH="$base/fakessh2" runS "$a" 2>&1); st=$?
    if [ "$st" -eq 1 ] && [ ! -e "$base/log2" ]; then ok "ssh-refuse $a"; else ng "ssh-refuse $a (exit $st: $out)"; fi
done
# a manifest naming /tmp is refused as a whole
printf '%s\n/tmp\n' "$R/dep1" > "$base/man3"; touch "$R/dep1"
( unset X2_CLEANUP_ROOT; runS -f "$base/man3" >/dev/null 2>&1; [ $? -eq 1 ] ) && [ -e "$R/dep1" ] \
    && ok manifest-tmp-refused || ng manifest-tmp-refused

# X2_SSH prefix is used (a stand-in that just runs the command). The real
# /tmp is needed here, so use a uniquely named directory and remove it.
cat > "$base/fakessh" <<'EOS'
#!/bin/sh
echo used >> "$FAKESSH_LOG"
exec "$@"
EOS
chmod +x "$base/fakessh"
unset X2_CLEANUP_ROOT
t=$(mktemp -d /tmp/x2cleanup-test.XXXXXX)
touch "$t/f"
FAKESSH_LOG=$base/log X2_SSH="$base/fakessh" runS "$t/f" >/dev/null 2>&1; st=$?
if [ "$st" -eq 0 ] && [ ! -e "$t/f" ] && [ -s "$base/log" ]; then ok x2-ssh-prefix; else ng x2-ssh-prefix; fi
rm -rf "$t"

[ "$fail" -eq 0 ] && echo "all passed"
exit "$fail"
