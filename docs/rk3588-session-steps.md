# NanoPC-T6 (RK3588 VOP2): exact steps for the two remaining sessions

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-11-29 on the host. **No board was touched and no hardware result is claimed.** Every statement about what a tool prints or does is **read from source** (the file is named) or **inferred** (reasoned, not run). Nothing here is a measurement.

The sessions are `t6-commit-session` (overlay flip/latch with `pending_probe`, KVM pictures; question Q9 of [`rk3588-backend-design.md`](rk3588-backend-design.md) section 7) and `t6-rotation-session` (`rotation_probe` TEST_ONLY per plane; Q3, rotation and reflection per window class). They follow `rk-hvs-session-checklist.md` (hygiene and tool list) and use the runner described in [`../scripts/rk3588-session-run-README.md`](../scripts/rk3588-session-run-README.md). Related source reads: [`rk3588-vop2-flip-source.md`](rk3588-vop2-flip-source.md), [`rk3588-vop2-scale-transform-source.md`](rk3588-vop2-scale-transform-source.md).

**Portability evidence.** A result from either session never counts toward M1, M2 or M3. A result is written as measured only after a board ran the step, with the tool's own `DATE` line (host UTC), the kernel from `uname -r` and the commit the tools were built at. Until then the status is *not measured*.

## Common setup

### Placeholders

| Placeholder | Meaning |
|---|---|
| `BOARD_SSH` | login for the board, given by the lease (`resource:nanopc-t6`). Exported in the shell, never written to a file, a log or a commit. |
| `BIN_DIR` | host directory holding the cross-built aarch64 examples |
| `OUT` | host directory under `$TMPDIR` for the run output |
| `CARD` | DRM device path on the board. Confirm it with `probe` (its `DRIVER` line); do not assume `card0` (inferred). |
| `PRIMARY_ID`, `OVERLAY_ID`, `ZPOS` | ids and value taken from the step 1.1 output on the day (see "Plane ids"). Never copied from an old doc. |

### Cross-build (read from source: `scripts/cross-aarch64.sh` forwards its arguments to `cargo build --release`; the per-example `--example` form is inferred)

```sh
scripts/cross-aarch64.sh --locked -p composition-drm --example probe
scripts/cross-aarch64.sh --locked -p composition-drm --example props
scripts/cross-aarch64.sh --locked -p composition-drm --example pending_probe
scripts/cross-aarch64.sh --locked -p composition-drm --example plane_commit
# rotation session only; the example may not be merged yet (see session 2):
scripts/cross-aarch64.sh --locked -p composition-drm --example rotation_probe
```

The script prints each executable's path; collect them in `BIN_DIR`. Note `git rev-parse --short HEAD` for the result file.

### Runner (read from source: `scripts/rk3588-session-run.sh` and its README)

```sh
export BOARD_SSH=<login given by the lease>
scripts/rk3588-session-run.sh --bin-dir "$BIN_DIR" --out "$OUT" \
  --step "EXAMPLE ARGS..."      # repeatable, or --steps FILE
```

Per step the runner does `display-guard.sh stop`, the example, `display-guard.sh restore`, and writes `OUT/NN-EXAMPLE.txt` with a host-UTC header, the raw output, `EXAMPLE-EXIT=` and the guard lines. Binaries and the guard state sit in a fresh `/tmp/rk3588-session.*` directory on the board, removed on exit also on error. The last line says whether the display manager is active again; the exit status is non-zero if a step or a restore failed. `BOARD_SUDO` (for example `sudo -n`) is optional. Run `--dry-run` first on the host with the exact steps; it needs no ssh.

Runner limit (read from the script header): it accepts `probe props kms_sweep scale_probe plane_commit pending_probe zpos_probe twoplane mode_test`. `rotation_probe` is not in that list at the time of writing, so session 2 cannot use it until the runner is extended; the fallback is given there.

### Display manager: stop only for the run, show it active again

`scripts/display-guard.sh` (read from source): `stop STATEFILE` stops each active display unit of a fixed candidate list and records it, printing `DISPLAY-GUARD stopped <unit>` or `DISPLAY-GUARD none`; `restore STATEFILE` starts the recorded units, waits up to `--wait N` seconds (default 15), prints `DISPLAY-GUARD restored <unit> active` per unit and exits 0 only if all are active. A missing state file gives `DISPLAY-GUARD no-state-file` and exit 2.

- Through the runner this is automatic per step. Quote the `DISPLAY-GUARD restored <unit> active` lines (or `DISPLAY-GUARD none`) and the runner's last line in the result file.
- Independent check afterwards over ssh: `systemctl is-active display-manager gdm lightdm sddm weston`. Whether a display manager runs on the day is not known now (inferred), so the guard stays in every step that needs DRM master.
- Manual use only if the runner cannot be used: `scripts/display-guard.sh stop /tmp/dg.state` before and `scripts/display-guard.sh restore /tmp/dg.state` after, on the same file, then `rm /tmp/dg.state`.
- Never reboot, load a module, or change DRM, udev, seat or boot configuration; use only the master or kernel-lease source.

### Plane ids (read from source for what each tool prints; the ids come from the board)

`props` prints every plane with its type, `possible_crtcs` mask, `zpos`, `rotation` and decoded `IN_FORMATS` (`props.rs`); `kms_sweep` prints `PLANE` lines (`kms_sweep.rs`). Step 1.1 is `probe` plus `props`, and later ids come from it:

- `PRIMARY_ID`: the Primary plane whose `possible_crtcs` includes the connected output's CRTC.
- `OVERLAY_ID`: an Overlay plane whose `possible_crtcs` includes that same CRTC; prefer one with a mutable `zpos` and an `ARGB8888` entry in `IN_FORMATS`. `ZPOS` is a value its `zpos` range allows.
- No tool prints the window class (Cluster or Esmart) as such; that is Q3. `rotation_probe` and its expect script infer it (session 2).

### Time box and stopping rule (all steps)

- At most 30 minutes of board time from the first ssh to the last `rm` (inferred as enough for the few short steps; plan #461 needs the board next). At the limit, stop and record what ran and what did not.
- Stop, clean up and report if: `probe` shows a driver other than the display driver; `DRM master is unavailable` (exit 2) persists after the guard stopped a unit or reported `none` (the tools never kill other processes); a step hangs; a `DISPLAY-GUARD restore-failed` line or a non-zero runner exit appears (report it; fix nothing by changing configuration).
- Retry a refused or failed step at most once. A refusal (`EBUSY`, `EINVAL`) is an answer, not a failure.
- On the host afterwards: `scripts/check-doc-tags.sh`, `scripts/check-doc-links.sh`, `scripts/check-no-board-secrets.sh` and `scripts/check-no-farm-ids.sh` on every file written. Keep raw `OUT` files and pictures out of git unless they pass the scans; quote lines instead.

### Clean-up on the board

The runner removes its own directory. Afterwards check over ssh that `ls /tmp` shows none of your files (binaries, `*.out`, `dg.state`) and `rm -f` any that remain (manual fallback, inferred). Show the display manager active again as above. Leave the board as found.

---

## Session 1: `t6-commit-session` (Q9, overlay flip and Latched semantics)

Question: nothing was ever committed on this board; what do an overlay commit's flip events, latch counts and a replace-before-flip look like? Background: [`rk3588-vop2-flip-source.md`](rk3588-vop2-flip-source.md) (read from source).

### Step 1.1: read-only state and plane ids

```sh
scripts/rk3588-session-run.sh --bin-dir "$BIN_DIR" --out "$OUT/s1" \
  --step "probe --raw CARD" --step "props CARD"
```

- Expected (read from source): the planes with type, `possible_crtcs`, `zpos`, `IN_FORMATS`; the derived view from `probe`. Nothing is committed.
- Take from it: `PRIMARY_ID`, `OVERLAY_ID`, `ZPOS`, the connected mode `WxH`, and `uname -r` (one ssh call).
- Stopping rule: no connected connector or no Overlay plane for its CRTC: stop; nothing else here applies.

### Step 1.2: flip and latch counts

```sh
scripts/rk3588-session-run.sh --bin-dir "$BIN_DIR" --out "$OUT/s1" \
  --step "pending_probe --device CARD --plane OVERLAY_ID --flips 60"
python3 -I scripts/pending-probe-expect.py "$OUT/s1/NN-pending_probe.txt" --expect-flips 60
```

(`NN` is the step number the runner gave the file.)

- Expected lines (read from `pending_probe.rs`): `FLIP n=1 fb=.. commit=ok seq=.. ts_us=.. vblank_before=.. vblank_after=.. submit_to_event_us=..` per flip; `SUMMARY flips: submitted=60 events=60 missed=0 mean_interval_us=.. seq_gaps=0`; `RESTORE ok`; `VERDICT pending_probe: DONE`. A `mean_interval_us` near one frame period (about 16667 at 60 Hz) is expected (inferred).
- Expected judge lines (read from `pending-probe-expect-README.md`): `PENDING commits=60 flips=60 latched=60 missed=0` and `EXPECT ok`, exit 0.
- Deviations: `missed>0` is a flip with no event within the 1000 ms default (read from source); `seq_gaps>0` is skipped sequence numbers; an errno on the first overlay commit means the plane cannot be committed (try one other Overlay plane, then stop).
- Exit 2 or `VERDICT pending_probe: FAIL` means DRM master or usage: follow the stopping rules.

### Step 1.3: replace before the flip event

```sh
scripts/rk3588-session-run.sh --bin-dir "$BIN_DIR" --out "$OUT/s1" \
  --step "pending_probe --device CARD --plane OVERLAY_ID --replace" \
  --step "pending_probe --device CARD --plane OVERLAY_ID --replace" \
  --step "pending_probe --device CARD --plane OVERLAY_ID --replace" \
  --step "pending_probe --device CARD --plane OVERLAY_ID --replace-blocking" \
  --step "pending_probe --device CARD --plane OVERLAY_ID --cursor-move"
python3 -I scripts/pending-probe-expect.py "$OUT/s1/NN-pending_probe.txt"   # once per --replace file
```

- Expected lines (read from `pending_probe.rs`): `--replace` prints `A commit=ok ...`, `B_TEST_ONLY commit=<ok|errno>`, `B commit=<ok|errno> ...`, `EVENTS arrived=N expected=N ...`, `COUNTS a_events=.. b_events=.. extra_events=..`, `PLANE_FB plane=.. fb=.. shows=A|B` and `VERDICT replace_pending: accepted` or `refused errno=NAME`. `--replace-blocking` ends in `VERDICT replace_pending_blocking: accepted|refused errno=NAME`, with `return_us` on the B line. `--cursor-move` ends in `VERDICT cursor_move_pending: accepted|refused ...`, or `CURSOR plane=none` and `VERDICT cursor_move_pending: skipped ...` when the CRTC has no ARGB8888 cursor plane; a skip is plausible, check the plane types from step 1.1 (inferred).
- The expected answer is not fixed here. [`rk3588-vop2-flip-source.md`](rk3588-vop2-flip-source.md) is the hypothesis: write the result next to it without adjusting either.
- Judge (read from `pending-probe-expect-README.md`): the plain run prints `PENDING replace result=<accepted|ebusy|other errno|unknown>`; `--expect-replace accepted|ebusy` gives `EXPECT ok|fail` against a chosen hypothesis (optional).
- Three `--replace` samples say whether the answer is stable; one run is one sample (inferred).
- Stopping rule: the five steps above, no more. If a commit leaves the output dark, check the `RESTORE` line (`RESTORE ok` or an errno); a non-ok restore is a finding to report, not to fix by configuration.

### Step 1.4: KVM pictures judged by `camera-check.py` with `twoplane-expect.py`

The runner returns only when the example ends, so the picture has to be taken during the hold: run the step in one shell with a long hold and capture in another.

```sh
# shell 1: hold the frame for 20 s
scripts/rk3588-session-run.sh --bin-dir "$BIN_DIR" --out "$OUT/s1" \
  --step "plane_commit --device CARD --hold-ms 20000 --layer plane=PRIMARY_ID,format=XR24,src=WxH,dst=0,0,WxH,pattern=quadrants --layer plane=OVERLAY_ID,format=AR24,src=640x360,dst=100,80,640x360,zpos=ZPOS,pattern=quadrants"
# shell 2, within the hold: one capture from the KVM resource (resource:kvm-nanopc-t6);
# the capture command belongs to that resource and is not given here
# after the step ends:
python3 -I scripts/twoplane-expect.py "$OUT/s1/NN-plane_commit.txt" --out "$OUT/expect" --panel full
python3 scripts/camera-check.py PICTURE "$OUT/expect/expect-commit.json" --panel full --rotation 0
```

`WxH` is the connected mode from step 1.1 (the primary buffer is the whole mode).

- Expected lines (read from `plane_commit.rs`): `LAYER plane=..` per layer, `TEST_ONLY ok`, `COMMIT ok`, `HOLD ms=20000`, `STATE plane=.. fb=.. zpos=..`, `CRTC active=1`, `RESTORE ok`, `VERDICT plane_commit: DONE`, and one `EXPECT phase=commit "<region>" x= y= fx= fy= rgb=#rrggbb` per sampled region. A `COMMIT` errno is itself the answer for that layer set; take no picture then.
- Expected judge lines (read from `camera-check-README.md`): `VERDICT: PASS`, exit 0, with every region inside the tolerance (40 as written by `twoplane-expect.py`). `VERDICT: FAIL` (exit 1) names the failing region: overlay missing, misplaced or in the wrong colour, which is the finding. Exit 2 is an input error.
- Use `pattern=quadrants` at full alpha only: `bars`, or alpha below 65535, makes `twoplane-expect.py` drop the phase (as stated in `rk-hvs-session-checklist.md`, citing `plane_commit.rs`).
- `--panel full --rotation 0` assumes the KVM picture is edge to edge (read from `camera-check-README.md`). If every region fails by one uniform shift, say so before calling it an overlay failure (inferred).
- No picture of the replace case: `pending_probe` prints no `EXPECT` lines and has no hold, and `PLANE_FB ... shows=A|B` names the commit the kernel took as current, not what is scanned out (read from `pending_probe.rs`).
- Stopping rule: one picture with PASS or FAIL; one retake only if the capture fell outside the hold.

### Step 1.5: close the session

Record from each file: `DATE`, `uname -r`, commit, the `SUMMARY`, `EVENTS`, `COUNTS` and `VERDICT` lines and the judge lines verbatim, the `camera-check` verdict, and the `DISPLAY-GUARD` lines. Clean up as above. Write the result into the dated session file the plan names (`docs/rk3588-vop2-session-<date>.md` family), not into this file.

---

## Session 2: `t6-rotation-session` (Q3, rotation and reflection per window class)

Question: do the Cluster and Esmart planes accept the rotation and reflect values the source says they offer? Expectation (read from source, table in [`../scripts/rotation-probe-expect-README.md`](../scripts/rotation-probe-expect-README.md); sources [`rk3588-vop2-scale-transform-source.md`](rk3588-vop2-scale-transform-source.md) section 3 and [`rk3588-vop2-limits-source.md`](rk3588-vop2-limits-source.md)): Cluster accepts all eight probed values, Esmart only `rotate-0` and `reflect-y`.

### Step 2.1: read-only property check (tools exist now)

```sh
scripts/rk3588-session-run.sh --bin-dir "$BIN_DIR" --out "$OUT/s2" \
  --step "probe --raw CARD" --step "props CARD"
```

- Expected (read from `props.rs`): each plane's `rotation` property with its raw value and bits decoded with the standard DRM bit positions (an assumption of the tool, not read from the kernel). This is what the kernel advertises; `rotation_probe` shows what it accepts.
- Take from it: the Primary and Overlay plane ids; planes advertising more than `rotate-0|reflect-y` are Cluster candidates (inferred).

### Step 2.2: `rotation_probe` per plane (PLACEHOLDER: item `rotation-probe-tool`)

When this doc was written the example was still being written (item `rotation-probe-tool`), and `scripts/rotation-probe-expect.py` was merged. The example's flags and output are therefore **not read from source here**: check the merged example's header and `--help`, then replace this block. The expect script's README (read from source) gives the line format planned for the example:

```text
ROT plane=<id> type=<Primary|Overlay|Cursor> value=<name> bits=0x<hex> result=ok
ROT plane=<id> type=<Primary|Overlay|Cursor> value=<name> bits=0x<hex> result=errno=<n>
```

Intended command shape (inferred, to be confirmed against the example; the runner does not know the example yet):

```sh
# build line: see Cross-build
# once the runner accepts rotation_probe:
scripts/rk3588-session-run.sh --bin-dir "$BIN_DIR" --out "$OUT/s2" \
  --step "rotation_probe --device CARD"
# fallback until then, one manual pass bracketed by the guard:
#   copy rotation_probe into a fresh directory under the board's /tmp over ssh
#   scripts/display-guard.sh stop /tmp/dg.state ; run it ; scripts/display-guard.sh restore /tmp/dg.state
#   fetch the output; remove the binary, the output and /tmp/dg.state
python3 -I scripts/rotation-probe-expect.py "$OUT/s2/NN-rotation_probe.txt" --profile rk3588
```

- Expected judge lines (read from `rotation-probe-expect-README.md`): per plane `TABLE plane=.. accepted=.. refused=..` and `VERDICT plane=.. match class=cluster|esmart`, then `VERDICT match`. Exit 0 match; 1 mismatch or incomplete; 2 input error.
- The script infers Cluster for a plane that accepted `rotate-90` and Esmart otherwise. Add `--cluster IDS` or `--esmart IDS` only for ids known from other evidence than this probe; otherwise a Cluster plane that wrongly refuses `rotate-90` would be judged as Esmart (the README says so).
- Reading the result: `mismatch accepted_unexpected=..` or `refused_unexpected=..` is a finding against the source read; `incomplete` means missing `ROT` lines (a run cut short). TEST_ONLY shows what the kernel accepts, not that a picture is right (inferred).
- Stopping rule: one full pass over every plane of the CRTC. A value refused for a reason other than being unsupported is recorded, not retried with other sizes.

### Step 2.3: optional picture of one accepted rotation (only if time remains)

If a Cluster plane accepted `rotate-90`, `plane_commit` can show it once with `rotation=90` in the overlay SPEC (accepted values `0`, `90`, `180`, `270`, `reflect-x`, `reflect-y`, joined by `+`; read from `plane_commit.rs`): use the step 1.4 shape with `rotation=90` added, then `twoplane-expect.py ... --panel full` and `camera-check.py ... --panel full --rotation 0`. Whether `twoplane-expect.py` turns the expected regions for a plane rotation was not read here, so a FAIL is a question to settle on the host before it is called a hardware finding (inferred). Q3 does not need this step; drop it when the time box is near.

### Step 2.4: close the session

As step 1.5, quoting the `rotation-probe-expect.py` lines verbatim. Clean up and show the display manager active again.

## Gaps for the planner

This doc runs nothing and edits nothing else. Found while writing it: the runner's example list lacks `rotation_probe` (and `downscale_probe`); the checklist's build list lacks `pending_probe`, `rotation_probe` and `mode_test`; `rotation_probe`'s flags are unknown until the example lands.
