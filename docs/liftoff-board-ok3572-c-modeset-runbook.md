# Runbook: RK3572 libliftoff leg with `liftoff-modeset on` (Forlinx OK3572-C), prepared 2026-12-15

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This page is the step list for the next OK3572-C session: rerun the libliftoff leg with the new `liftoff-modeset on` frame-file directive. It is **host-only**: written from the repository on 2026-12-15, nothing was run on a board, and no board result is claimed here. The session that follows it makes its own dated page. **Portability evidence only; no M1, M2 or M3 claim is made or prepared by this page.**

"OK3572-C-b" is [`liftoff-board-ok3572-c-2026-12-14.md`](liftoff-board-ok3572-c-2026-12-14.md) (the fixed-harness rerun, not edited here). Its section numbers are cited as "OK3572-C-b §n".

Why: on 2026-12-14 libliftoff was skipped on 35 of 35 frames in both runs (34 `skipped:crtc-inactive`, frame 29 `skipped:unsupported-format`), because stopping weston switched both CRTCs off and `driver_real` skips a frame whose CRTC is off (OK3572-C-b §2, §4). That is lead L-e; L-f is the fallback of finding the board with active CRTCs and no DRM master (OK3572-C-b §6). With `liftoff-modeset on`, `driver_real` tests an inactive CRTC with `CRTC_ID`, a `MODE_ID` blob of the connector's preferred mode, `ACTIVE=1` and `DRM_MODE_ATOMIC_ALLOW_MODESET`, still `TEST_ONLY`; nothing is committed (plan #454 item 1; `tools/liftoff-crosscheck/c/real/PROTOCOL-real.md` once that item has merged).

## Status of what the runbook relies on (read from the repository tip)

| Piece | State on the tip when this was written | Marker |
| --- | --- | --- |
| `liftoff-modeset` directive in `driver_real` and the Rust frame-file reader | no occurrence of `liftoff-modeset` in the tip; the option is plan #454 item `le-modeset-option` | **pending: lead L-e** |
| `scripts/liftoff-frame-variant.sh` (and its README) | not on the tip; it is plan #454 item `frame-variant-script` (commit `35d61d33` on its branch). Its `--modeset` writes the directive | **pending: lead L-e** (steps 5 and 6 give the by-hand form) |
| `scripts/liftoff-board-run.sh`, `scripts/display-guard.sh`, `scripts/redact-board-log.sh`, `scripts/check-no-board-secrets.sh`, `tools/liftoff-crosscheck/build-liftoff-aarch64.sh`, `scripts/liftoff-real-compare.py` | on the tip | read from source |
| Board-side comparison of the modeset leg | no board has run it | not measured |

Step 0 of the session is to check the two pending rows again; if the directive is still absent from the tip, stop: the runs would only repeat OK3572-C-b.

## Steps

### 0. Gate before anything is touched

1. Work from the integration tip. `grep -rn 'liftoff-modeset' tools/liftoff-crosscheck/c/real tools/liftoff-crosscheck/src tools/liftoff-crosscheck/README.md` must hit `driver_real.c`, the Rust reader and `PROTOCOL-real.md`. No hit: stop (pending: lead L-e).
2. The board is leased through the farm (the OK3572-C was busy when this was written). The ssh destination comes from the lease's environment variable into `BOARD_SSH`; it is never written into a file (`CONTRIBUTING.md` "Board access and secrets"; `scripts/liftoff-board-run-README.md` "Usage").
3. All board work is `TEST_ONLY`; nothing is committed to the display; no reboot, no module loading (`scripts/liftoff-board-run-README.md` "What it never does").

### 1. Preflight, read only

Source: OK3572-C-b §3 ("As found") and §9 (`conditions.sh`, display guard lines).

1. Record `uname -r`, `/dev/dri` entries, connector `status` and `enabled` in sysfs, the first mode line of each connected connector, whether `weston` runs (`pidof weston`), `lsmod` and `/tmp` entries, with a read-only script as `conditions-before.txt` (OK3572-C-b §3, §9). Expect the 2026-12-13/14 facts to be checked, not assumed: kernel `6.12.58`, `rockchip` driver on `card0`, two connected connectors (DSI 1024x600, HDMI 1920x1080) (OK3572-C-b §1, §3).
2. Note the CRTC state: weston running means both CRTCs active and DRM master held (the 2026-12-14 state); weston not running with CRTCs active is the 2026-12-13 state (OK3572-C-b §2). Weston's state differs between boots and the reason is unchecked (OK3572-C-b §6, L-f), so record it; do not rely on it. The board's `debugfs` CRTC `enable`/`active` lines, if readable, are the direct evidence (OK3572-C-b §2 row 3).
3. Decide the path from that state:
   - CRTCs active and no DRM master: no stop needed. Still run the modeset leg too, since it answers whether the option changes anything on an active CRTC (**inferred** to be harmless; not measured).
   - Weston running: it must be stopped for the runs (a master-only ioctl; OK3572-C-b §2 row 2, tag **inferred**). Continue with step 2.

### 2. Display guard: stop and, at the end, restore

Source: `scripts/display-guard.sh` and `scripts/display-guard-README.md` ("Without systemd"); OK3572-C-b §3 and §9.

1. The image has no systemd, so the guard uses its SysV list: it detects `init.d/S49weston` and records it. Copy `scripts/display-guard.sh` to its own `W=$(mktemp -d /tmp/lg.XXXXXX)` on the board (OK3572-C-b §9).
2. `sh $W/display-guard.sh detect`, then `sh $W/display-guard.sh stop $W/state`. Expect `DISPLAY-GUARD stopped init.d/S49weston` and `pidof weston` empty (OK3572-C-b §3).
3. Do **not** pass `--display-unit` to `scripts/liftoff-board-run.sh`: the runner's unit handling is systemd-only (`systemctl is-active|stop|start`; `scripts/liftoff-board-run-README.md`), and OK3572-C-b ran without it (OK3572-C-b §1 "Runner options").
4. After the last run: `sh $W/display-guard.sh restore $W/state`. Required: `DISPLAY-GUARD restored init.d/S49weston active` and `pidof weston` non-empty; then `rm -rf $W` and check it is gone. Run the restore on every exit path, including a failed run. The session is not finished until it is confirmed (`docs/imx95-board.md` and `CONTRIBUTING.md` rule, cited by `scripts/display-guard-README.md`).
5. Weston's stop and restart switch the CRTCs off and on again; say so on the page (OK3572-C-b §3).

### 3. Build the fixed harness for aarch64

Source: `tools/liftoff-crosscheck/build-liftoff-aarch64.sh` (host test `build-liftoff-aarch64.test.sh`), OK3572-C-b §1 "Driver build", "Harness build" and §9.

1. Build from the tip that holds the modeset option: `bash tools/liftoff-crosscheck/build-liftoff-aarch64.sh`. Cross mode; static aarch64 `liftoff-real-driver`; libliftoff pinned at `c4226a7`, libdrm `2.4.123` compiled in; the toolchain and sysroot are fetched by the script into the dependency cache (`$CONNECTED_DEPS_DIR`). Copy the result as `BIN/driver_real`.
2. `scripts/cross-aarch64.sh --manifest-path tools/liftoff-crosscheck/Cargo.toml` produces `liftoff-crosscheck` (musl, release, static); copy it to `BIN/`.
3. Record the repository commit both were built from, and `sha256sum` of both binaries (`binaries.sha256.txt` in OK3572-C-b). The OK3572-C-b commit was `244c36078083`; the new page must give its own commit, which has to contain the modeset option.
4. A `driver_real` built before the option is merged prints `skipped:crtc-inactive` for the directive's frames just as before, or rejects the unknown directive; either way the run answers nothing. Check the commit contains the option before copying.

### 4. Frame file: plain, comp and modeset copies

Source: `tools/liftoff-crosscheck/frames/board/ok3572-c-rk3572.xcheck` (35 frames, `origin observed 2026-12-13`, unchanged); OK3572-C-b §1 "Frame files" and §9; `tools/liftoff-crosscheck/README.md` (directive `liftoff-composition-layer on`, line 253 of the tip).

Three copies, the committed file itself never edited:

| Run | File | Directives |
| --- | --- | --- |
| plain | the committed file, unchanged | none |
| comp | `comp/ok3572-c-rk3572-comp.xcheck` | `liftoff-composition-layer on` |
| modeset | `modeset/ok3572-c-rk3572-modeset.xcheck` | `liftoff-modeset on` |

Whether to add a fourth run (comp + modeset, both directives) is optional; it is the one that would make frames 15, 16 and 34 (`combo-6/7/8`, lead L-a) comparable with libliftoff running. It costs one more run of about a minute and the weston stop is already paid, so the recommended set is plain, comp, modeset, comp + modeset (**recommendation**, not a repository rule).

Writing the copies:

1. With the script, once it is on the tip (**pending: lead L-e**; `scripts/liftoff-frame-variant.sh [--comp] [--modeset] IN.xcheck OUT.xcheck`, on its branch commit `35d61d33`). It inserts the directive lines right after the `origin` line and one comment line naming the variant; it refuses an input that already holds the directive.
2. By hand, as OK3572-C-b §9 did for comp: `sed '27a liftoff-composition-layer on' frames/board/ok3572-c-rk3572.xcheck > comp/...`. Line 27 is the position after the `origin` line in this file as of 2026-12-14; re-read the file and put the directive line (`liftoff-modeset on`) after `origin` and before the first `output` line, then `diff` the copy against the original: the only difference must be the added line(s).
3. The 2026-12-14 comp copy is under `docs/liftoff-board-ok3572-c-2026-12-14/comp/`. A new comp copy should equal it apart from comments; a mismatch means the frame file moved and the comparison with OK3572-C-b is weakened (say so on the page).

### 5. `scripts/liftoff-board-run.sh`, one invocation per run

Source: `scripts/liftoff-board-run-README.md` "Usage"; OK3572-C-b §1 "Runner options" and §9.

```sh
BOARD_SSH='<from the lease>' bash scripts/liftoff-board-run.sh \
    --bin-dir BIN --frames <FRAMES.xcheck> \
    --device /dev/dri/card0 --out <OUTDIR> --iterations 100
```

1. `--iterations 100`, as OK3572-C-b, so the timing medians are comparable. Root login, so no `BOARD_SUDO` (OK3572-C-b §1).
2. First `--dry-run` each invocation (validates arguments, runs no ssh).
3. Runs, each with its own `--out`: `plain` (committed file), `comp`, `modeset`, and optionally `comp-modeset`. Order: plain first, so the board's state for a repeat of OK3572-C-b is captured before the new option is exercised.
4. Each run must print `restore: ok` and `run: ok` as its last lines (exit 0). Exit 1: the run failed with restore ok, keep the output and say what failed. Exit 3: restore failed or the copy failed; stop and recover the board's work directory by hand before anything else (`scripts/liftoff-board-run-README.md` "What it does").
5. Read `liftoff.out` first: count `accept`, `reject`, `skipped:crtc-inactive`, `skipped:unsupported-format`. In the modeset run the 34 `crtc-inactive` skips should be gone if the option works on this driver (**expected, not measured**). If they remain, the directive did not take effect; say so and do not try a commit-based workaround.
6. Hold to `TEST_ONLY` throughout; a run that would need a real modeset commit is out of scope (OK3572-C-b §2 last row).

### 6. After the runs

1. Restore weston (step 2.4); read-only `conditions-after.txt`, same script as step 1; confirm `lsmod`, `/tmp` and `/dev/dri` match "before" and no `liftoff-board.*` or guard directory is left.
2. Compare each new `result.txt` with OK3572-C-b: `python3 -I scripts/liftoff-real-compare.py --old-label '2026-12-14 plain' --new-label '<date> modeset' docs/liftoff-board-ok3572-c-2026-12-14/plain/result.txt modeset/result.txt > compare-modeset.md` (same form as OK3572-C-b §9; see `scripts/liftoff-real-compare-README.md`). Whether the compare tool understands the new directive's lines is item `compare-modeset-support` of plan #454; if it complains, report the exact message and fall back to reading `result.txt` classes by hand. **pending: lead L-e**
3. The host fake replay of the same file (with and without `edge=accept`) is not needed again: OK3572-C-b §4 already has it and the harness side did not change.

### 7. Redaction and the secrets check

Source: `scripts/redact-board-log.sh`, `scripts/check-no-board-secrets.sh` and its README, `scripts/liftoff-board-run-README.md` ("Usage": `BOARD_SSH` words become `<board>`).

1. The runner already redacts what it fetches. Pass every other captured file (conditions, dmesg excerpts, guard output, debugfs state) through `scripts/redact-board-log.sh` before it goes into the repository (OK3572-C-b §9, last line: "no change" is the result to record).
2. Write the destination as `<board>` everywhere; no IP, host name, MAC, serial, UART path, user name or credentials in any file or commit message.
3. `bash scripts/check-no-board-secrets.sh -- <page> <result directory>` must print clean for the new page and every file added with it; also run it against the branch base before the commit.
4. Commit message: no board data either (`scripts/check-commit-msg-secrets.sh`).

### 8. The new page: what it must report against OK3572-C-b

Name `docs/liftoff-board-ok3572-c-<date>.md` (date of the session; if OK3572-C-b's name pattern is kept, a `-b`-style suffix only when the date repeats). It must carry the claims the other board pages carry: dated, "portability evidence only", no M1/M2/M3 claim, one device, one kernel, one boot. Run `scripts/liftoff-report-lint.sh` on it if present on the tip (README: `scripts/liftoff-report-lint-README.md`).

Report these figures, each next to the OK3572-C-b value and each tagged `observed (ok3572-c, <date>)`:

1. **Setup, as in OK3572-C-b §1:** kernel, DRM driver and blend enum, libliftoff pin, build commit (the new one, containing the option), frame-file origin and whether it is unchanged, runner options, the `real` header (`scaling=` per plane, `device-outputs: 94,141`, `device-planes: 59,106,149,167,184,203,77,124`), CPU governor, uptime (a changed uptime means a new boot).
2. **Board state and why:** weston running or not, CRTC state before and after the guard stop (OK3572-C-b §2 and §3), verdict lines `restore: ok` / `run: ok` for every run, guard `restored ... active`.
3. **The class table of OK3572-C-b §4**, now with a column per run (plain, comp, modeset, optional comp+modeset): counts of `same-split`, `liftoff-more-planes`, `not-compared(liftoff-skipped)`. OK3572-C-b: plain 0 / 0 / 35, comp 0 / 0 / 35; 2026-12-13 reference: 30 / 4 (frames 15, 16, 25, 34) / 1 (frame 29). Say how many frames libliftoff answered (`accept` / `reject`) rather than skipped.
4. **Compare counts** from `liftoff-real-compare.py` against the 2026-12-13 page and against OK3572-C-b (`same`, `changed`, `only-old`, `only-new`; OK3572-C-b: `same` 1, `changed` 34).
5. **The three gap rows of OK3572-C-b §5:** L-c (do the 13 cursor refusals of 2026-12-13 recur now that libliftoff runs? OK3572-C-b left this **not measured**), L-a (frames 15, 16, 34: libliftoff's split with the composition layer, `comp=` fields), L-b (frames 25 and 26: kernel answer against the replay's `placed=2/2 planes=59,77` with `edge=accept`).
6. **Frame 29** (`skipped:unsupported-format`): unchanged or not.
7. **Rust planners:** whether every `advise` and engine field (leaving out timings) still equals 2026-12-13, as OK3572-C-b §4 found, and `*_stable=1` counts.
8. **Timings (OK3572-C-b §7):** medians over 100 iterations for `advise` and `Engine::plan+validate` by layer count, p99 maximum (OK3572-C-b: 144.8 µs, frame 34), and now libliftoff `apply` and `test` times, which OK3572-C-b could not give. State the CPU and governor conditions; no speed advantage is claimed and no figure is compared with another board without saying so.
9. **What did not change** the leads: L-d (Cluster AFBC decoder sharing) stays open unless the run shows otherwise.
10. **Method block** in the form of OK3572-C-b §9 (commands with `<board>`), and a limits section in the form of OK3572-C-b §10.

### 9. Not part of this session

No commit to the display, no real modeset, no reboot, no module loading. No edit of the 2026-12-14 pages; no edit of the scripts from the board session (fixes go to the plan). The AFBC composition buffer and the `edge=accept` decision are other roadmap items.

## Limits of this runbook

Written from the repository only. The directive's exact spelling and its reader come from the plan item; step 0 re-checks them. The `sed` line number is from the 2026-12-14 run and must be re-read. Everything marked "expected" or "recommendation" is not measured.
