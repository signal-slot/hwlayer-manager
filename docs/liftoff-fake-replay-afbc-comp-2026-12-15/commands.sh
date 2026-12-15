#!/usr/bin/env bash
# Exact commands of the fake replay of 2026-12-15 (host). Run from the repository root.
# DRIVER = the fake driver printed by tools/liftoff-crosscheck/build-liftoff.sh.
set -u
D=docs/liftoff-fake-replay-afbc-comp-2026-12-15
XC=tools/liftoff-crosscheck/target/release/liftoff-crosscheck   # cargo build --release (in tools/liftoff-crosscheck)
DRIVER=${DRIVER:?path of the driver printed by build-liftoff.sh}
export PATH=$CONNECTED_DEPS_DIR/meson-venv/bin:$PATH
(cd tools/liftoff-crosscheck && bash build-liftoff.sh)   # libliftoff c4226a7, libdrm 2.4.124 headers, fake libdrm
F=tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
# variants: directive lines inserted right after the origin line, nothing else edited
ins() { awk -v d="$1" '{print} /^origin([ \t]|$)/ && !x {n=split(d,a,";"); for(i=1;i<=n;i++) print a[i]; x=1}' "$F"; }
cp $F $D/frames/plain.xcheck
ins 'liftoff-composition-layer on' >$D/frames/comp.xcheck
ins 'liftoff-composition-layer on;liftoff-composition-modifier 0x0800000000000041' >$D/frames/comp-afbc.xcheck
for v in plain comp comp-afbc; do
  $XC run $D/frames/$v.xcheck --driver "$DRIVER" >$D/$v/run.out 2>$D/$v/run.err
  echo "exit $?" >>$D/$v/run.err
done
# The Rust `run` summary drops the driver's comp= field, so the driver is also run directly
# (the way c/selftest.sh does): the fake model's --accept-all responder.
mkdir -p $D/driver-accept-all
for v in plain comp comp-afbc; do
  "$DRIVER" --accept-all $D/frames/$v.xcheck >$D/driver-accept-all/$v.out 2>$D/driver-accept-all/$v.err
done
