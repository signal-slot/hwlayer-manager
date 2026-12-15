#!/usr/bin/env bash
# Exact commands of the STM32MP257F-DK replay of 2026-12-15 (host). Run from the repository root.
# DRIVER = the fake driver printed by tools/liftoff-crosscheck/build-liftoff.sh.
# The raw .out files have the driver path replaced by <fake driver: build-liftoff.sh output> (sed on the "driver:" line).
set -u
D=docs/liftoff-fake-replay-edge-rule-stm32mp257-2026-12-15
XC=tools/liftoff-crosscheck/target/release/liftoff-crosscheck   # cargo build --release --manifest-path tools/liftoff-crosscheck/Cargo.toml
DRIVER=${DRIVER:?path of the driver printed by build-liftoff.sh}
export PATH=$CONNECTED_DEPS_DIR/meson-venv/bin:$PATH
(cd tools/liftoff-crosscheck && bash build-liftoff.sh)   # libliftoff c4226a7, libdrm 2.4.124 fake
F=tools/liftoff-crosscheck/frames/board/stm32mp257f-dk.xcheck
$XC run $F --driver "$DRIVER" >$D/control/stm32mp257f-dk.out 2>$D/control/stm32mp257f-dk.err
sed 's/^profile generic$/profile generic edge=accept/' $F >$D/frames-edge-accept/stm32mp257f-dk.xcheck
$XC run $D/frames-edge-accept/stm32mp257f-dk.xcheck --driver "$DRIVER" >$D/edge-accept/stm32mp257f-dk.out 2>$D/edge-accept/stm32mp257f-dk.err
