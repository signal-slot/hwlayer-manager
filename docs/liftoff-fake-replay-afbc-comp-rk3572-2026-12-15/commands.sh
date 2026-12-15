#!/usr/bin/env bash
# Exact commands of the RK3572 fake replay of 2026-12-15 (host). Run from the repository root.
# DRIVER = the fake driver printed by tools/liftoff-crosscheck/build-liftoff.sh.
set -u
D=docs/liftoff-fake-replay-afbc-comp-rk3572-2026-12-15
XC=tools/liftoff-crosscheck/target/release/liftoff-crosscheck   # cargo build --release (in tools/liftoff-crosscheck)
DRIVER=${DRIVER:?path of the driver printed by build-liftoff.sh}
export PATH=$CONNECTED_DEPS_DIR/meson-venv/bin:$PATH
eval "$(bash scripts/prepare-libdrm.sh 2>/dev/null | grep '^export ')"   # libdrm 2.4.124 into $CONNECTED_DEPS_DIR
(cd tools/liftoff-crosscheck && bash build-liftoff.sh)                    # libliftoff c4226a7, fake libdrm
F=tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck
M=0x0800000000000022   # the AFBC modifier plane 149 and 167 list in the file (probe 2026-12-13)
mkdir -p $D/frames $D/frames-nomodeset $D/driver-accept-all $D/driver-reject
cp $F $D/frames/plain.xcheck
scripts/liftoff-frame-variant.sh --comp --modeset $F $D/frames/comp-linear-modeset.xcheck
scripts/liftoff-frame-variant.sh --comp --comp-modifier $M --modeset $F $D/frames/comp-afbc-modeset.xcheck
scripts/liftoff-frame-variant.sh --comp --comp-modifier 0x0800000000000041 --modeset $F $D/frames/comp-afbc41-modeset.xcheck
# Rust crosscheck run (parses the modeset line; the driver is fed by the Rust side)
for v in plain comp-linear-modeset comp-afbc-modeset comp-afbc41-modeset; do
  mkdir -p $D/$v
  $XC run $D/frames/$v.xcheck --driver "$DRIVER" >$D/$v/run.out 2>$D/$v/run.err; echo "exit $?" >>$D/$v/run.err
done
# The fake driver does not take liftoff-modeset (c/PROTOCOL.md): given the modeset copies it exits 1, no stdout.
for v in comp-linear-modeset comp-afbc-modeset comp-afbc41-modeset; do
  "$DRIVER" --accept-all $D/frames/$v.xcheck >/dev/null 2>$D/driver-reject/$v.err
done
# Driver replay on copies with only the liftoff-modeset line removed
"$DRIVER" --accept-all $D/frames/plain.xcheck >$D/driver-accept-all/plain.out 2>$D/driver-accept-all/plain.err
for v in comp-linear comp-afbc comp-afbc41; do
  grep -v '^liftoff-modeset ' $D/frames/$v-modeset.xcheck | sed 's/; liftoff-modeset on//' >$D/frames-nomodeset/$v.xcheck
  "$DRIVER" --accept-all $D/frames-nomodeset/$v.xcheck >$D/driver-accept-all/$v.out 2>$D/driver-accept-all/$v.err
done
python3 -I $D/make-table.py $D >$D/table.md
# the driver path was replaced by <driver> in run.* and the stderr files afterwards (sed)
