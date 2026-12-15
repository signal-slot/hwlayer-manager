#!/usr/bin/env bash
# Exact commands of the iMX95 replay of 2026-12-15 (host). Run from the repository root.
# DRIVER = the fake driver printed by tools/liftoff-crosscheck/build-liftoff.sh.
set -u
D=docs/liftoff-fake-replay-edge-rule-imx95-2026-12-15
XC=tools/liftoff-crosscheck/target/release/liftoff-crosscheck   # cargo build --release (in tools/liftoff-crosscheck)
DRIVER=${DRIVER:?path of the driver printed by build-liftoff.sh}
export PATH=$CONNECTED_DEPS_DIR/meson-venv/bin:$PATH
F=tools/liftoff-crosscheck/frames/board/imx95-m1.xcheck
# control: the committed file, unchanged (profile imx95dpu, edge strict by default)
$XC run $F --driver "$DRIVER" >$D/control/imx95-m1.out 2>$D/control/imx95-m1.err
# edge-accept: copy whose only change is the profile line
sed 's/^profile imx95dpu$/profile imx95dpu edge=accept/' $F >$D/frames-edge-accept/imx95-m1.xcheck
$XC run $D/frames-edge-accept/imx95-m1.xcheck --driver "$DRIVER" >$D/edge-accept/imx95-m1.out 2>$D/edge-accept/imx95-m1.err
# host paths in the outputs were then replaced by <tmp> (build dir) and <repo> (checkout)
