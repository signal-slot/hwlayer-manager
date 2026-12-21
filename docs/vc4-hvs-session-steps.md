# vc4 HVS board sessions still to run: exact steps

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-11-29. **No board was touched while writing this and no hardware result is claimed.** It is a step list for four sessions: on the RPi5 (BCM2712 HVS6) `rpi5-hvs6-pending-basic-session` and `rpi5-hvs6-session`, on the reTerminal CM4 (BCM2711 HVS5) `cm4-hvs5-pending-session` and `cm4-hvs5-session`. The questions are those of §7 of `docs/hvs-backend-design.md`.

Tags: every statement of what a tool, script or the runner does or prints is **read from source** in the file named. Statements about what a result will mean, and the stopping rules, are **inferred**. A result becomes observed only in the session file that quotes it with its date, host UTC and kernel; this document records none.

## Sources used (read from source)

- `scripts/vc4-hvs-session-run.sh` and `scripts/vc4-hvs-session-run-README.md`: the one-pass runner.
- `docs/rk-hvs-session-checklist.md`: the earlier command checklist (hygiene rules, tool tables).
- Doc comments of `crates/composition-drm/examples/{pending_probe,scale_probe,mode_test,props,kms_sweep}.rs`.
- `scripts/{pending-probe,scale-probe,plane-count,mode-test,in-formats}-expect.py` and their READMEs.
- `scripts/display-guard.sh`.

## Status of `downscale_probe` (read from source)

At the time of writing `crates/composition-drm/examples/downscale_probe.rs` is not in the tree (item `downscale-probe-tool`, in review), and `scripts/downscale-probe-expect.py` is not either (item `downscale-probe-expect`). Steps that need them are marked **PLACEHOLDER** with the item that supplies the missing piece. Before using one, check that the file exists and read its `--help` / doc comment; its flags below are not known. The runner already lists `downscale_probe` as an optional binary to copy (`scripts/vc4-hvs-session-run.sh`).

## Common rules for all four sessions

Placeholders: `BOARD_SSH` is the ssh target and options taken from the device lease; `BOARD_SUDO` is `sudo -n` only when the login is not root. `BIN` is a host directory with the cross-built binaries, `OUT` a host directory for the captured files, `N` the display card number. None of these values is written into any file or commit.

### Build (inferred from the documented recipe)

The documented aarch64 recipe is `scripts/cross-aarch64.sh`, which forwards its arguments to `cargo build --release` (`scripts/cross-aarch64-README.md`). One `--example` line per tool is the same form applied (inferred, not documented one by one). Both boards are aarch64 (`docs/rk-hvs-session-checklist.md`), so one build serves all four sessions. Each call prints the executable path; copy the results into `BIN`:

```sh
scripts/cross-aarch64.sh --locked -p composition-drm --example probe
scripts/cross-aarch64.sh --locked -p composition-drm --example props
scripts/cross-aarch64.sh --locked -p composition-drm --example scale_probe
scripts/cross-aarch64.sh --locked -p composition-drm --example pending_probe
scripts/cross-aarch64.sh --locked -p composition-drm --example mode_test
scripts/cross-aarch64.sh --locked -p composition-drm --example downscale_probe   # PLACEHOLDER: only once item downscale-probe-tool has merged
```

### Runner (read from source: `scripts/vc4-hvs-session-run-README.md`)

```sh
BOARD_SSH='<from the lease>' [BOARD_SUDO='sudo -n'] \
scripts/vc4-hvs-session-run.sh --bin-dir BIN --out OUT --step 'NAME:BINARY ARGS...' [--step ...]
```

- Validate first with `--dry-run` (needs no `BOARD_SSH`, runs no ssh, creates nothing). Read its printed command list before the real run.
- A step command may use only letters, digits and `_ . / = , : + -` and space. Steps run in the order given, one after another, in a `mktemp -d /tmp/hvs-session.XXXXXX` directory on the board.
- The runner runs `display-guard.sh stop` once before the first step and `restore`, `detect`, `rm -rf` of its work directory and a check that it is gone after the last. This also happens when it is interrupted. Because of that, steps in the runner **do not** each stop the display manager; one stop covers the whole run.
- Files per step: `OUT/NN-NAME.stdout`, `.stderr`, `.exit`, `.header` (host UTC `DATE`, `KERNEL`, step, command) and `OUT/summary.txt`.
- Exit 0: all steps exited 0 and guard and cleanup succeeded. 1: a step exited non-zero (the run continues). 2: usage error. 3: guard restore, cleanup or copy failed.
- Not covered by the runner: a host name printed by a tool itself. Run `scripts/check-no-board-secrets.sh` and `scripts/check-no-farm-ids.sh` over `OUT` before anything is copied into a doc.

### Display manager, clean-up, time box

1. **Display manager.** It is stopped only by the runner's `display-guard.sh stop` (it stops the display units it finds active, records them and prints `DISPLAY-GUARD stopped <unit>` or `DISPLAY-GUARD none`). After the steps it prints `DISPLAY-GUARD restored <unit> active` per unit and the runner prints `DISPLAY-MANAGER: active again`. **Show it active again:** the session is finished only when `summary.txt` has that line (or `DISPLAY-GUARD none` for a board with no display manager). Anything else (`restore-failed`, `NOT confirmed active`, exit 3) is the first line of the report; do one `display-guard.sh detect` over ssh to see the unit state and stop. Do not start units by hand beyond that.
2. **Clean-up.** The runner's work directory is under `/tmp`; the summary must say `CLEANUP: board work directory removed`. If it says `FAILED`, remove that one directory over ssh and confirm with `ls -d`. Nothing else is left on the board: no binaries, state files or outputs outside the work directory. Pictures (RPi5 only) stay on the host.
3. **Time box.** Per session: about 10 minutes on the board from the first copy to the cleanup line (inferred; plan #461 wants the boards next). The read-only steps take seconds; the TEST_ONLY ladders are the longest (inferred). Stop and clean up if the board has been held longer than 15 minutes.
4. **Leave the board as found.** No reboot, module load, DRM, udev, seat or boot configuration change, no flash. Master or kernel-lease source only. `pending_probe` makes real commits but restores the overlay (and the primary it touched) and prints `RESTORE ok` (`pending_probe.rs`).
5. **No camera on the reTerminal.** Its sessions have no KVM or camera picture checks; only logs are judged (plan text). The RPi5 has a KVM, but none of the four sessions below needs a picture (the tools are TEST_ONLY or count events); `pending_probe` says to judge the picture by eye or with a camera for which overlay is shown (`pending_probe.rs`), which is optional.

### Where plane ids come from (read from source)

`pending_probe --plane ID` needs the id of an overlay plane. `scale_probe` and `downscale_probe` (when it exists) test every plane that can drive the CRTC unless `--plane ID` is given. Ids are never guessed: run the read-only step 1 of the session first and take an id from its output.

- `props /dev/dri/cardN` prints every plane with its type, `possible_crtcs` and properties (`props.rs`; the checklist table says the same).
- `probe --raw /dev/dri/cardN` prints the planes the backend derives (cursor planes excluded) (`docs/rk-hvs-session-checklist.md`, `probe.rs`).
- Pick a plane whose `type` is Overlay and whose `possible_crtcs` includes the CRTC of the connected connector. `pending_probe` and `scale_probe` also print `PLANE` lines before their verdicts.
- The card number `N` is the one whose `DRIVER` is the display driver; with more than one DRM device on the board, `probe` tells which (inferred).

Session step 1 is therefore a separate short runner pass (or a single ssh call outside the runner) only to read ids; steps that need an id are then run in a second runner call. This keeps one display-manager stop per pass. If the ids are read in the same runner call, use the steps that do not need an id first, and run the id-dependent ones in a second call.

## Session 1: RPi5, `rpi5-hvs6-pending-basic-session` (HVS Q6)

Board: Raspberry Pi 5, BCM2712 HVS6. Question: can a nonblocking commit be replaced before its flip event, and what is reported (`docs/hvs-backend-design.md` §7 Q6).

**Step 1.1, read ids (read-only).**

```sh
BOARD_SSH='<from the lease>' scripts/vc4-hvs-session-run.sh --bin-dir BIN --out OUT/ids \
  --step 'probe:probe --raw /dev/dri/cardN' --step 'props:props /dev/dri/cardN'
```

Plane ids: from `OUT/ids/02-props.stdout` as above. Expected: both steps exit 0 and the plane table lists an Overlay plane for the connected CRTC (inferred). Stopping rule: no connected connector, no Overlay plane, or `DRIVER` not the display driver on any card: stop; report; run nothing else.

**Step 1.2, flips then replace (real commits, restored at the end).** One runner call, plane `P` from step 1.1:

```sh
BOARD_SSH='<from the lease>' scripts/vc4-hvs-session-run.sh --bin-dir BIN --out OUT/pending \
  --step 'flips:pending_probe /dev/dri/cardN --plane P --flips 10' \
  --step 'replace1:pending_probe /dev/dri/cardN --plane P --replace' \
  --step 'replace2:pending_probe /dev/dri/cardN --plane P --replace' \
  --step 'replace3:pending_probe /dev/dri/cardN --plane P --replace' \
  --step 'blocking:pending_probe /dev/dri/cardN --plane P --replace-blocking' \
  --step 'cursor:pending_probe /dev/dri/cardN --plane P --cursor-move'
```

The three `--replace` runs are for stability (the checklist asks for three repeats; one run is one sample). Expected lines, read from source (`pending_probe.rs`), not measured:

- `--flips`: `FLIP n=.. fb=.. commit=ok ...` per flip and `SUMMARY flips: submitted=10 events=10 missed=0 ...`.
- `--replace`: `A commit=ok ...`, a `B_TEST_ONLY commit=<ok|errno>` line, `B commit=<ok|errno>`, `EVENTS arrived=.. expected=..`, `COUNTS a_events=.. b_events=..`, `PLANE_FB ...`, and `VERDICT replace_pending: accepted` or `VERDICT replace_pending: refused errno=NAME`.
- `--replace-blocking`: `VERDICT replace_pending_blocking: accepted|refused errno=NAME` with `return_us` on B.
- `--cursor-move`: `VERDICT cursor_move_pending: accepted`, or `CURSOR plane=none` and `skipped` when no ARGB8888 cursor plane is found.
- Every run ends with `RESTORE ok` and `VERDICT pending_probe: DONE`.

Judge on the host with the expect script (`scripts/pending-probe-expect-README.md`):

```sh
python3 -I scripts/pending-probe-expect.py OUT/pending/01-flips.stdout --expect-flips 10
python3 -I scripts/pending-probe-expect.py OUT/pending/02-replace1.stdout
```

`--expect-replace accepted|ebusy` asks the script to check a result you already expect; do not use it to decide the answer beforehand. Either `accepted` or `refused` is a valid finding (inferred); it is the kernel's answer.

Stopping rules (inferred): stop and clean up at once if (a) a step prints `VERDICT pending_probe: FAIL` for a missing DRM master (the guard did not release the card; do not kill any process), (b) `RESTORE` prints an errno, (c) a commit errno other than the documented replace outcomes appears twice, or (d) the 10 minute budget is passed. Always finish with the guard line and cleanup line in `summary.txt`.

## Session 2: RPi5, `rpi5-hvs6-session` (HVS Q1 rest, Q5 rest, Q10 leftovers)

Board: Raspberry Pi 5, BCM2712 HVS6. The Q1 upscale ladder, Q5 plane counts and the listed HDMI modes were taken in earlier sessions (`rpi5-hvs6-scale-session`, `rpi5-hvs6-modes-session`); this session does only what is left. Check those session files first and drop any step they already answer (inferred).

**Step 2.1, plane ids and types (Q5 rest).** As step 1.1. Compare against the arithmetic: `python3 -I scripts/plane-count-expect.py OUT/ids/01-probe.stdout` (output of `probe --raw`; add `--expect-planes N --expect-crtcs M` only if you want a mismatch check against numbers from a merged doc, `scripts/plane-count-expect-README.md`). Extra plane types: the Cursor and any other `type` values in the `props` output, per plane with its `possible_crtcs`; the question is whether the planes beyond Primary and Overlay are cursors. Answer from `props`: count planes per type and CRTC. Expected shape: a table of planes with type; no verdict line (read from source: `props.rs` prints properties, it has no verdict).

**Step 2.2, downscale ladder (Q1 rest). PLACEHOLDER: needs item `downscale-probe-tool` merged.** Until then only `scale_probe` downscale (0.5, 0.75, 0.9 on each axis and both, `scale_probe.rs`) exists, and that was run earlier. When the tool exists:

```sh
BOARD_SSH='<from the lease>' scripts/vc4-hvs-session-run.sh --bin-dir BIN --out OUT/down \
  --step 'down:downscale_probe /dev/dri/cardN <flags from its doc comment>'
```

Optionally also `--step 'down-plane:downscale_probe /dev/dri/cardN --plane P <flags>'` once the flags are read (not known now). Expected verdict lines: **PLACEHOLDER**, from `downscale_probe.rs`; judge with `scripts/downscale-probe-expect.py` once item `downscale-probe-expect` has merged (name only; its flags are unknown now). The result is TEST_ONLY like `scale_probe`, so no picture is needed (inferred).

**Step 2.3, upscale tail, only if the earlier file left `+` maxima.** A maximum ending in `+` means no rejection up to the factor tried (`scale_probe.rs`). If the earlier session file shows such a line, run a larger ladder:

```sh
--step 'up:scale_probe /dev/dri/cardN --max-factor 256'
python3 -I scripts/scale-probe-expect.py OUT/.../NN-up.stdout
```

Expected, read from source: `SCALE ... test_only=accepted|rejected errno=N` lines and one `RESULT plane=.. kind=.. max_upscale_h=.. max_upscale_v=.. max_upscale_both=.. downscale=.. min_downscale=..` per plane, ending `VERDICT scale_probe: OK`. Add `--dst WxH` with the mode size to bound the ladder at the mode size (`scale_probe.rs`). The expect script's `--profile-up F` and `--profile-down F` compare against the profile's claim; use them only with the numbers from `crates/composition-drm/src/profile.rs`, and a mismatch is a finding for the profile item, not a fix here.

**Step 2.4, Q10 leftovers (modes).** Only for modes the connected display lists but which earlier sessions did not test, `mode_test` (TEST_ONLY, nothing committed, `mode_test.rs`):

```sh
--step 'modes:mode_test /dev/dri/cardN --min-clock 297000'
python3 -I scripts/mode-test-expect.py OUT/.../NN-modes.stdout
```

Expected lines, read from source: `CONNECTOR <id> crtc <id> modes <n>`, `LISTED ...` per mode, `mode WxH@Hz clock=.. test=ok` or `test=refused errno=..`, and a final `mode_test: tested=.. ok=.. highest_ok_clock=..`. Use `--mode 3840x2160@60` to test one named mode. A refusal is the answer, not a failure; exit 0 either way. The `--min-clock` value above is an example, to be set from the earlier session's highest tested clock (inferred). A refusal on a display that lists the mode is the HDMI limit evidence; a mode the display does not list cannot be tested (inferred). Do not write EDID identity or the display's manufacturer into the file; give modes as `WxH@Hz` only.

Stopping rules (inferred): stop if step 2.1 shows no connected connector; stop the ladder if a `scale_probe`/`downscale_probe` step exits 2 (device unusable or no master); do not run step 2.3 unless the earlier file really has a `+` maximum; stop at the 15 minute limit. All steps here are TEST_ONLY (read from source), so there is no state to restore beyond the guard.

## Session 3: reTerminal CM4, `cm4-hvs5-pending-session` (HVS5 Q6)

Board: reTerminal, BCM2711 HVS5. **No camera**: judge by logs only. The built-in panel may be a DSI panel; the tools use the first connected connector unless `--connector ID` is given (`scale_probe.rs`, `pending_probe.rs`, plus the checklist). Use the connector id from `props` if more than one is connected.

Steps: exactly steps 1.1 and 1.2 of session 1, with `OUT/cm4-ids` and `OUT/cm4-pending` and the plane id from this board's `props`. Add `--connector C` after the card in each `pending_probe` step if `props` shows more than one connected connector. Expected lines, expect-script calls and stopping rules are those of session 1. Additionally (inferred): the `--cursor-move` step may print `CURSOR plane=none` if the DSI path has no ARGB8888 cursor plane for that CRTC; that is a result, not a failure.

Compare with the RPi5 result line by line: both HVS generations use the same tool and steps (inferred), so one file can hold both side by side.

## Session 4: reTerminal CM4, `cm4-hvs5-session` (HVS5 Q1 rest)

Board: reTerminal, BCM2711 HVS5. No camera. The scale ladder up to 2x and 1/2 and the earlier `scale_probe` run were taken in `cm4-hvs5-scale-session`; this session adds the downscale ladder.

Steps:

1. Plane ids: as step 1.1.
2. **PLACEHOLDER: downscale ladder, needs item `downscale-probe-tool` merged.** The step line is the one of step 2.2 with `OUT/cm4-down`. Expected verdict lines: placeholder from `downscale_probe.rs`; judge with `scripts/downscale-probe-expect.py` after item `downscale-probe-expect` merges.
3. Optional, same condition as step 2.3: `scale_probe --max-factor 256` when the earlier file shows a `+` maximum, judged with `scripts/scale-probe-expect.py`.

Stopping rules: those of session 2 (inferred), plus: if the panel is the only output and the display manager does not come back (`NOT confirmed active`), stop at once, do the one `detect`, and report. No picture can be taken to check the panel, so the guard line is the only evidence that the display returned (inferred).

## After every session, on the host

1. Write the result to the dated session file the plan names (`docs/vc4-hvs-session-<date>.md` style), with date and host UTC from the tool's `DATE` line, the kernel from the `.header` file, and the tool commit; mark only quoted tool output as observed.
2. Run, on the new file: `scripts/check-doc-tags.sh`, `scripts/check-doc-links.sh`, `scripts/check-no-board-secrets.sh`, `scripts/check-no-farm-ids.sh`.
3. State in the report: board model, kernel, steps run, and the guard and cleanup lines of `summary.txt`.
