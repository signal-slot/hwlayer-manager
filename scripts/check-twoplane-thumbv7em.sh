#!/bin/sh
# Host check: composition-twoplane builds for the Cortex-M target and has no
# dependency outside the workspace.
#
# Usage: scripts/check-twoplane-thumbv7em.sh
#
# Runs `cargo build -p composition-twoplane --target thumbv7em-none-eabihf`,
# like scripts/check-armv7r-build.sh does for armv7r. Before that, `cargo
# metadata` is read: every normal or build dependency of composition-twoplane
# must be a path dependency inside the workspace root. Nothing is installed.
#
# Output: "THUMBV7EM PASS: ...", "THUMBV7EM FAIL: ..." or
# "THUMBV7EM SKIP: target not installed".
# Exit: 0 pass, 1 fail, 2 skip (target not installed) or bad usage.
set -eu

target=thumbv7em-none-eabihf
pkg=composition-twoplane

if [ $# -ne 0 ]; then
	echo "usage: $0" >&2
	exit 2
fi

root=$(cd "$(dirname "$0")/.." && pwd)

if ! rustup target list --installed | grep -Fx -- "$target" >/dev/null; then
	echo "THUMBV7EM SKIP: target not installed"
	exit 2
fi

cd "$root"

meta=$(cargo metadata --format-version 1 --offline 2>/dev/null) || {
	echo "THUMBV7EM FAIL: cargo metadata failed" >&2
	exit 1
}
res=$(mktemp "${TMPDIR:-/tmp}/twoplane-deps.XXXXXX")
trap 'rm -f "$res"' EXIT
if ! printf '%s' "$meta" | python3 -I -c '
import json, os, sys
m = json.load(sys.stdin)
ws = os.path.realpath(m["workspace_root"])
pkgs = [p for p in m["packages"] if p["name"] == sys.argv[1]
        and p["id"] in m["workspace_members"]]
if not pkgs:
    print("package not in workspace")
    sys.exit(1)
bad = []
for d in pkgs[0]["dependencies"]:
    if d.get("kind") == "dev":
        continue
    path = d.get("path")
    inside = path is not None and (os.path.realpath(path) + os.sep).startswith(ws + os.sep)
    if d.get("source") is not None or not inside:
        bad.append(d["name"])
if bad:
    print("outside the workspace: " + " ".join(sorted(bad)))
    sys.exit(1)
' "$pkg" >"$res" 2>&1; then
	echo "THUMBV7EM FAIL: $pkg dependency check: $(cat "$res")" >&2
	exit 1
fi

echo "== cargo build -p $pkg --target $target"
if ! cargo build -p "$pkg" --target "$target"; then
	echo "THUMBV7EM FAIL: $pkg does not build for $target" >&2
	exit 1
fi
echo "THUMBV7EM PASS: $pkg builds for $target, all dependencies inside the workspace"
