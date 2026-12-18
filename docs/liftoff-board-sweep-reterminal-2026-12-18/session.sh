#!/bin/bash
# Record of the host-side session of docs/liftoff-board-sweep-reterminal-2026-12-18.md (run on
# 2026-12-18 UTC). It is not a repository tool and is kept as the exact record of what ran.
# BOARD_SSH is the ssh destination of the lease (<user>@<host>); it is never written to a file.
# $TMPDIR is the task's scratch directory outside the repository; no generated frame file is committed.
# Same procedure as docs/liftoff-board-sweep-reterminal-2026-12-16/session.sh except: --timeout-ns
# 1000000000 (was 50000000), board-side driver_real bound 780 s (was 400 s), host per-chunk bound
# 900 s (was 600 s), start deadlines T0+70 / T0+145 min (were T0+45 / T0+90 min), and sweep's
# fake driver replaced by /bin/false for the generation step (only the chunk files are needed).
set -eu
repo=$(git rev-parse --show-toplevel)
X=$repo/tools/liftoff-crosscheck

# 1. Builds (host)
bash $X/build-liftoff.sh                                   # fake driver: $TMPDIR/liftoff-crosscheck-build/liftoff-xcheck-driver
bash $X/build-liftoff-aarch64.sh                           # driver_real: $TMPDIR/liftoff-real-build-aarch64/liftoff-real-driver
scripts/cross-aarch64.sh --manifest-path $X/Cargo.toml     # liftoff-crosscheck, aarch64-unknown-linux-musl
(cd $X && CARGO_TARGET_DIR=$TMPDIR/xc-host cargo build --release)

# 2. Generate (host). sweep writes every chunk file before the comparison starts (the comparison
#    then stops at the first frame: "driver exited with status 1"). The 22 files were checked with
#    sha256sum -c against docs/liftoff-sweep-baseline-bcm-2026-12-16.md section 3.3: 22 of 22 OK.
(cd $X && $TMPDIR/xc-host/release/liftoff-crosscheck sweep topologies/bcm2711-reterminal.xcheck \
	--driver /bin/false --out $TMPDIR/sweep --frame-budget-ms 1000) || true
S=$TMPDIR/sweep/bcm2711-reterminal
mkdir -p $TMPDIR/frames-plain $TMPDIR/frames-comp
for f in $S/*.xcheck; do
	cp $f $TMPDIR/frames-plain/                            # plain: unchanged copies
	# comp: one line `liftoff-composition-layer on` right after the `origin` line, before the first frame
	awk 'BEGIN{d=0} {print} !d && /^origin /{print "liftoff-composition-layer on"; d=1}' $f > $TMPDIR/frames-comp/$(basename $f)
done

# 3. Board-side bound: the two binaries handed to the runner (--bin-dir $TMPDIR/bin) are
#    self-extracting sh stand-ins (5 header lines, then the static binary); each unpacks the binary
#    next to itself and runs
#    `exec timeout -k 10 780 "$here/driver_real.bin" "$@"` (driver_real) or
#    `exec timeout -k 10 150 "$here/liftoff-crosscheck.bin" "$@"` (liftoff-crosscheck).
#    The runner is unchanged; it passes --timeout-ns 1000000000 to driver_real.
# 4. Host-side bound: LIFTOFF_BOARD_RUN=$TMPDIR/run-bounded.sh, which
#    - starts no chunk once the pass's start deadline (epoch seconds in $CAP_FILE) has passed
#      (it then prints NOT-RUN, `restore: ok` and `run: FAILED`, having touched nothing);
#    - otherwise runs `timeout -k 20 900 bash scripts/liftoff-board-run.sh "$@"` and prints
#      `HOST-WALL seconds=<n> runner-exit=<rc>` (and HOST-TIMEOUT on exit 124/137).
#    Deadlines: plain pass T0+70 min, comp pass T0+145 min (T0 = start of the plain pass);
#    with a 15 min chunk the whole run stays under 160 min, and both passes ended at T0+22 min.
T0=$(date +%s)
for p in plain comp; do
	if [ $p = plain ]; then echo $((T0 + 70*60)) > $TMPDIR/cap; else echo $((T0 + 145*60)) > $TMPDIR/cap; fi
	CAP_FILE=$TMPDIR/cap REPO=$repo LIFTOFF_BOARD_RUN=$TMPDIR/run-bounded.sh BOARD_SSH="<user>@<host>" BOARD_SUDO="sudo -n" \
	bash scripts/liftoff-board-sweep.sh --sweep-dir $TMPDIR/frames-$p --out $TMPDIR/out-$p \
		--bin-dir $TMPDIR/bin --device /dev/dri/card0 --iterations 10 --timeout-ns 1000000000 \
		> $TMPDIR/sweep-$p.stdout 2> $TMPDIR/sweep-$p.stderr
	echo $? > $TMPDIR/sweep-$p.exit
done
# run-<pass>/ = $TMPDIR/out-<pass>/ plus sweep-stdout.txt, sweep-stderr.txt, sweep-exit.txt;
# every file passed through scripts/redact-board-log.sh (no change) and
# scripts/check-no-board-secrets.sh -- <files> (clean).

# 5. Host fake-model prediction, one `run` per chunk file (4 in parallel, zperm one at a time afterwards)
for f in $S/*.xcheck; do
	(cd $X && $TMPDIR/xc-host/release/liftoff-crosscheck run $f --driver $TMPDIR/liftoff-crosscheck-build/liftoff-xcheck-driver \
		--frame-budget-ms 1000 > $TMPDIR/pred/$(basename $f .xcheck).txt)
done

# 6. Tables
R=docs/liftoff-board-sweep-reterminal-2026-12-18
for p in plain comp; do
	python3 -I scripts/liftoff-real-table.py --summary --board "reterminal, 2026-12-18" $R/run-$p/*/result.txt > $R/real-table-summary-$p.md
	for m in full structural; do
		python3 -I scripts/liftoff-sweep-vs-fake.py --model $m --max-rows 40 --predicted $TMPDIR/pred/*.txt \
			--board $R/run-$p/*/result.txt > $R/vs-fake-$m-$p.md
	done
done
python3 -I $R/timeouts.py > $R/timeouts.md
