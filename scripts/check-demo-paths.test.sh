#!/bin/sh
# Self-test for check-demo-paths.sh. Run: sh scripts/check-demo-paths.test.sh
# Builds a throwaway tree under $TMPDIR with inline fixture docs.

here=$(cd "$(dirname "$0")" && pwd)
script=$here/check-demo-paths.sh
root=$(mktemp -d "${TMPDIR:-.}/cdp-test.XXXXXX") || exit 2
trap 'rm -rf "$root"' EXIT HUP INT TERM
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }

mkdir -p "$root/scripts" "$root/crates/foo/examples" "$root/docs"
cat > "$root/Cargo.toml" <<'T'
[workspace]
members = ["crates/foo"]
T
printf '[package]\nname = "foo-crate"\n' > "$root/crates/foo/Cargo.toml"
: > "$root/crates/foo/examples/demo.rs"
: > "$root/scripts/run.sh"
: > "$root/docs/other.md"

run() { DEMO_ROOT=$root sh "$script" "$1" 2>&1; }

cat > "$root/pass.md" <<'T'
Use `scripts/run.sh` and see `docs/other.md#anchor`.

```sh
scripts/run.sh
cargo run -p foo-crate --example demo
scp x board:/tmp/drm-harness; /usr/bin/true /tmp/dlm.toml
```
Board only: `/tmp/lease-dlm` and `/usr/lib/x`. Not paths: `docs/<name>.md`, `target/release/x`.
T
out=$(run "$root/pass.md"); rc=$?
if [ $rc -eq 0 ] && [ -z "$out" ]; then ok passing; else bad "passing doc (rc=$rc): $out"; fi

cat > "$root/miss-script.md" <<'T'
Run `scripts/nope.sh`.
T
out=$(run "$root/miss-script.md"); rc=$?
if [ $rc -eq 1 ] && echo "$out" | grep -q 'missing path: scripts/nope.sh'; then ok missing-script; else bad "missing script (rc=$rc): $out"; fi

cat > "$root/miss-example.md" <<'T'
```sh
cargo run -p foo-crate --example ghost
cargo build -p nocrate
```
T
out=$(run "$root/miss-example.md"); rc=$?
if [ $rc -eq 1 ] && echo "$out" | grep -q 'missing example: ghost' &&
    echo "$out" | grep -q 'missing crate: nocrate' && ! echo "$out" | grep -q 'foo-crate'; then
    ok missing-example
else bad "missing example (rc=$rc): $out"; fi

cat > "$root/board.md" <<'T'
```sh
ssh b 'DLM_RUNTIME_PATH=/tmp/lease-dlm /tmp/drm-lease-manager /dev/dri/card0; mkdir -p /tmp/lease-dlm'
```
`/usr/share/foo/scripts/x.sh`
T
out=$(run "$root/board.md"); rc=$?
if [ $rc -eq 0 ] && [ -z "$out" ]; then ok board-paths-ignored; else bad "board paths (rc=$rc): $out"; fi

run "$root/none.md" >/dev/null
if [ $? -eq 2 ]; then ok no-such-file; else bad no-such-file; fi
exit $fail
