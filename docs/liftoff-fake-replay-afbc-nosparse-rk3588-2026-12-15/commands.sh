#!/usr/bin/env bash
# Exact commands of the non-SPARSE fake replay of 2026-12-15 (host). Run from the repository root.
set -u
D=docs/liftoff-fake-replay-afbc-nosparse-rk3588-2026-12-15
XC=tools/liftoff-crosscheck/target/release/liftoff-crosscheck   # cargo build --release (in tools/liftoff-crosscheck)
export PATH=$CONNECTED_DEPS_DIR/meson-venv/bin:$PATH             # meson from pip (venv), ninja from the image
bash scripts/prepare-libdrm.sh                                    # libdrm 2.4.124 into $CONNECTED_DEPS_DIR
export PKG_CONFIG_PATH=$CONNECTED_DEPS_DIR/libdrm-2.4.124/lib/pkgconfig
DRIVER=$(cd tools/liftoff-crosscheck && bash build-liftoff.sh | tail -1)   # fake driver
bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh --host     # real driver, host build (only for --composition-layout)
REAL=$TMPDIR/liftoff-real-build-host/liftoff-real-driver
F=tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck
mkdir -p $D/frames $D/comp-nosparse $D/driver-accept-all $D/layout
scripts/liftoff-frame-variant.sh --comp --comp-modifier 0x0800000000000001 $F $D/frames/comp-nosparse.xcheck
$XC run $D/frames/comp-nosparse.xcheck --driver "$DRIVER" >$D/comp-nosparse/run.out 2>$D/comp-nosparse/run.err
echo "exit $?" >>$D/comp-nosparse/run.err
"$DRIVER" --accept-all $D/frames/comp-nosparse.xcheck >$D/driver-accept-all/comp-nosparse.out 2>$D/driver-accept-all/comp-nosparse.err
# layout arithmetic for the board's first mode 1920x1080
for m in 0x0800000000000041 0x0800000000000001; do
  echo "--composition-layout 1920x1080 $m"; "$REAL" --composition-layout 1920x1080 $m; echo "exit $?"
done >$D/layout/layout-1920x1080.out
# comparison with the 0x...41 replay (docs/liftoff-fake-replay-afbc-comp-2026-12-15/)
diff $D/driver-accept-all/comp-nosparse.out docs/liftoff-fake-replay-afbc-comp-2026-12-15/driver-accept-all/comp-afbc.out && echo identical
