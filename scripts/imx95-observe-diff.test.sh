#!/bin/sh
# Host test for imx95-observe-diff.sh, using scripts/testdata/imx95-observe-diff/.
here=$(cd "$(dirname "$0")" && pwd)
S="$here/imx95-observe-diff.sh"
D="$here/testdata/imx95-observe-diff"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/obsdifftest.XXXXXX") || exit 1
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
fail=0

ck() { # name expected-rc args...
    name=$1; want=$2; shift 2
    sh "$S" "$@" >"$tmp/out" 2>"$tmp/err"
    got=$?
    if [ "$got" != "$want" ]; then
        echo "FAIL $name: exit $got, want $want"; fail=1; return 1
    fi
    return 0
}
has() { # name file pattern
    if ! grep -q -- "$3" "$2"; then echo "FAIL $1: missing '$3'"; fail=1; fi
}
hasnot() {
    if grep -q -- "$3" "$2"; then echo "FAIL $1: unexpected '$3'"; fail=1; fi
}

# identical input
if ck identical 0 "$D/before.txt" "$D/before.txt"; then
    for s in remoteproc devicetree scmi weston; do has identical "$tmp/out" "^OBSDIFF: same $s\$"; done
    hasnot identical "$tmp/out" "changed"
fi

# timestamps and dmesg times are ignored
if ck timestamps 0 "$D/before.txt" "$D/after-timestamps.txt"; then
    hasnot timestamps "$tmp/out" "changed"
fi

# remoteproc state change
if ck rproc 1 "$D/before.txt" "$D/after-rproc-running.txt"; then
    has rproc "$tmp/out" "^OBSDIFF: changed remoteproc\$"
    has rproc "$tmp/out" "^-  state: offline"
    has rproc "$tmp/out" "^+  state: running"
    has rproc "$tmp/out" "^OBSDIFF: same weston\$"
    has rproc "$tmp/out" "^OBSDIFF: same devicetree\$"
fi

# weston change
if ck weston 1 "$D/before.txt" "$D/after-weston-inactive.txt"; then
    has weston "$tmp/out" "^OBSDIFF: changed weston\$"
    has weston "$tmp/out" "^+inactive"
    has weston "$tmp/out" "^OBSDIFF: same remoteproc\$"
fi

# the other snapshot layout (headers of the committed observed-*.txt)
if ck docs-same 0 "$D/docs-style-before.txt" "$D/docs-style-before.txt"; then
    has docs-same "$tmp/out" "^OBSDIFF: same remoteproc\$"
fi
if ck docs-run 1 "$D/docs-style-before.txt" "$D/docs-style-after-running.txt"; then
    has docs-run "$tmp/out" "^OBSDIFF: changed remoteproc\$"
    has docs-run "$tmp/out" "^+  state: running"
    has docs-run "$tmp/out" "^OBSDIFF: same weston\$"
    has docs-run "$tmp/out" "^OBSDIFF: same scmi\$"
fi

# usage and unreadable input
if ck noargs 2; then has noargs "$tmp/err" "usage"; fi
ck onearg 2 "$D/before.txt"
ck threeargs 2 "$D/before.txt" "$D/before.txt" "$D/before.txt"
if ck missing 2 "$D/before.txt" "$D/does-not-exist.txt"; then has missing "$tmp/err" "cannot read"; fi
ck dir 2 "$D" "$D/before.txt"

# fixtures carry no address, host name, user or tty path
if grep -rEn '([0-9]{1,3}\.){3}[0-9]{1,3}|/dev/tty|@[A-Za-z0-9_-]+\.[a-z]' "$D" >"$tmp/leak"; then
    echo "FAIL fixtures: sensitive-looking strings:"; cat "$tmp/leak"; fail=1
fi

if [ "$fail" = 0 ]; then echo "imx95-observe-diff.test.sh: all passed"; fi
exit $fail
