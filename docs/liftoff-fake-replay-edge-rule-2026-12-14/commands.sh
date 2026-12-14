#!/usr/bin/env bash
# Exact commands of the replay of 2026-12-14 (host). Run from the repository root.
# DRIVER = the fake driver printed by tools/liftoff-crosscheck/build-liftoff.sh.
set -u
D=docs/liftoff-fake-replay-edge-rule-2026-12-14
XC=tools/liftoff-crosscheck/target/release/liftoff-crosscheck   # cargo build --release (in tools/liftoff-crosscheck)
DRIVER=${DRIVER:?path of the driver printed by build-liftoff.sh}
export PATH=$CONNECTED_DEPS_DIR/meson-venv/bin:$PATH
cd tools/liftoff-crosscheck && bash build-liftoff.sh && cd ../..   # libliftoff c4226a7, libdrm 2.4.124 fake
for f in ok3572-c-rk3572 nanopc-t6-rk3588 rpi4-bcm2711 rpi5-bcm2712; do
  F=tools/liftoff-crosscheck/frames/board/$f.xcheck
  # control: the frame file as committed (profile generic, edge strict by default)
  $XC run $F --driver "$DRIVER" >$D/control/$f.out 2>$D/control/$f.err
  # edge rule: copy with the profile line changed to "profile generic edge=accept"; nothing else edited
  sed 's/^profile generic$/profile generic edge=accept/' $F >$D/frames-edge-accept/$f.xcheck
  $XC run $D/frames-edge-accept/$f.xcheck --driver "$DRIVER" >$D/edge-accept/$f.out 2>$D/edge-accept/$f.err
done
for c in tools/liftoff-crosscheck/calibration/*.xcheck; do
  n=$(basename $c .xcheck)
  $XC run $c --driver "$DRIVER" >$D/calibration/$n.out 2>$D/calibration/$n.err
done
