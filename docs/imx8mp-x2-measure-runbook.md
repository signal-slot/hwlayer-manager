# Armadillo-X2 pitch, format and alpha session: step-by-step runbook

Status: procedure, written 2026-11-30 for the x2-measure board session (SoW §5.3, evidence only; outside M1-M3, claimed for no milestone). No board, KVM or console was used to write it, and **no result is claimed here**. Tags: **read from source** = a script, example or README of this repository (the file is named); **observed 2026-11-28** = a fact recorded in [imx8mp-x2-board.md](imx8mp-x2-board.md); **inferred** = reasoning. Results go into `imx8mp-x2-board.md` and a new dated `observed/` directory (step 11), never into this file.

Placeholders: `<board>` is the ssh destination, `<card>` the selected `/dev/dri/cardN` path, `<date>` the session date (`YYYY-MM-DD`, UTC, from the host clock), `<board-name>` the board's host name. Put none of their real values into a file, a commit message or a dump. `<board>` comes from the environment (`X2_SSH='ssh <board>'`), never from a file.

## The three cases this session answers

The cases are the ones [imx8mp-x2-board.md](imx8mp-x2-board.md) marks *not measured* (observed 2026-11-28 for the gaps; proposal items 4 and 5 there):

1. A framebuffer **pitch change**, committed with and without `ALLOW_MODESET` (`lcdif_probe pitch`).
2. `TEST_ONLY` of **RG16, XB24, AB24, AR15 and XR15** with plain ADDFB2, no modifier flag (`lcdif_probe testonly-formats`; XR24 and AR24 run as controls).
3. Whether **AR24/AB24 alpha changes the KVM picture** (`lcdif_probe alpha`, judged with `scripts/camera-check.py`; the criterion is fixed in [imx8mp-x2-alpha-check.md](imx8mp-x2-alpha-check.md) before any commit).

## Rules (all of them, for the whole session)

- Files on the board go **only under `/tmp`** (a fresh `/tmp/x2-session.XXXXXX`), and are **removed afterwards** (step 9). Host scratch goes under `$TMPDIR`, not `/tmp`.
- **No change to the boot chain, U-Boot or the kernel command line.** Enabling LVDS (`video=LVDS-1:d`) is out of scope. No `reboot`, no flash, no `fw_setenv`.
- **No package installs** on the board (no `apk add`, no pulling container images). The only things copied are the static aarch64 binary and the two helper scripts the session wrapper copies.
- Select the card by by-path link or driver name, **never by `card1`**: the number depends on probe order (read from source, [`scripts/drm-card-select-README.md`](../scripts/drm-card-select-README.md)).
- Never stop anything except a display manager that holds DRM master, and then restore it (step 6).
- No addresses, host names, serials or credentials in any file (step 10 checks).

## Tools (all on the tip; usage as in each README)

| Tool | Path | Used in step |
| --- | --- | --- |
| cross-build | [`scripts/cross-aarch64.sh`](../scripts/cross-aarch64.sh) | 1 |
| display-state before/after | [`scripts/x2-display-state.sh`](../scripts/x2-display-state.sh), [README](../scripts/x2-display-state-README.md) | 4, 7 |
| card selection | [`scripts/drm-card-select.sh`](../scripts/drm-card-select.sh), [README](../scripts/drm-card-select-README.md) | 3 |
| session wrapper (state, deploy, run, state, cleanup) | [`scripts/x2-session.sh`](../scripts/x2-session.sh), [README](../scripts/x2-session-README.md) | 5 |
| the probe | `crates/composition-drm/examples/lcdif_probe.rs` (modes `testonly-formats`, `pitch`, `alpha`) | 5 |
| KVM picture check | [`scripts/camera-check.py`](../scripts/camera-check.py), [README](../scripts/camera-check-README.md) | 5c |
| console filter | [`scripts/x2-console-filter.py`](../scripts/x2-console-filter.py), [README](../scripts/x2-console-filter-README.md) | 8 |
| scrubber | [`scripts/scrub-kms-dump.py`](../scripts/scrub-kms-dump.py), [README](../scripts/scrub-kms-dump-README.md) | 10 |
| secrets check | [`scripts/check-no-board-secrets.sh`](../scripts/check-no-board-secrets.sh), [README](../scripts/check-no-board-secrets-README.md) | 10 |
| board cleanup | [`scripts/x2-board-cleanup.sh`](../scripts/x2-board-cleanup.sh), [README](../scripts/x2-board-cleanup-README.md) | 9 |
| alpha criterion | [`docs/imx8mp-x2-alpha-check.md`](imx8mp-x2-alpha-check.md) | 5c |

All of these exist on the tip this file was written on (inferred from `ls`, 2026-11-30). The docs checkers named in step 10 are also on the tip.

## Steps, in order

### 0. Before touching the board (host)

- Confirm the three leased devices (ssh target, KVM, console) are yours and nothing else uses them. Read `docs/imx8mp-x2-board.md` ("Display-manager state") for the 2026-11-28 baseline: OpenRC, no display manager, no DRM holder (observed 2026-11-28).
- Start the console capture on the console device (any logger that writes a file with timestamps); keep that file on the host under `$TMPDIR`. Note the start time.
- Test the KVM path with a still: capture one frame of the HDMI output (the fbdev console is expected, observed 2026-11-28) and save it under `$TMPDIR`.

### 1. Cross-build (host)

```
scripts/cross-aarch64.sh -p composition-drm --example lcdif_probe
```

Output: `target/aarch64-unknown-linux-musl/release/examples/lcdif_probe` (read from `scripts/x2-session-README.md`). Note the commit (`git rev-parse --short HEAD`) for the README of step 11.

### 2. Read-only reachability (board, over ssh)

Run `uname -r` and `ls /dev/dri/by-path` through `ssh <board>`. Expect a link `platform-display-subsystem-card` (observed 2026-11-28). Install nothing; if a command is missing, note it.

### 3. Select the card

Copy nothing yet. Run the selector on the board: the session wrapper does this for you in step 5, but check it by hand once so you know the card:

```
sh scripts/drm-card-select.sh --by-path platform-display-subsystem-card
```

Fallback if the link is missing: `sh scripts/drm-card-select.sh --driver imx-lcdifv3` (the kernel driver bound to the platform device; the DRM name is `imx-drm`). Exit 3 means more than one match: use `--by-path`. Record the answer as `<card>` in your notes only. `lcdif_probe` itself takes `--by-path NAME` or `--driver NAME` (here the DRM driver name `imx-drm`); it has no card-index option.

### 4. Display-state snapshot before

`scripts/x2-session.sh` (step 5) records it itself. If you run by hand instead, run on the board, in the session directory:

```
sh x2-display-state.sh snapshot before.txt
```

Read it: it lists active display units, running containers and DRM holders. If a **DRM holder** or an active display-manager unit appears, go to step 6 before step 5.

### 5. Run the probe, one mode per session call

Use the wrapper: it makes a fresh `/tmp/x2-session.XXXXXX`, snapshots before, selects the card, copies the binary, runs the command, snapshots after, compares, and always cleans up (read from `scripts/x2-session-README.md`):

```
BIN=target/aarch64-unknown-linux-musl/release/examples/lcdif_probe
X2_SSH='ssh <board>' scripts/x2-session.sh --bin "$BIN" --out "$TMPDIR/x2-<date>-a" -- \
    '{dir}/lcdif_probe' --by-path platform-display-subsystem-card testonly-formats
X2_SSH='ssh <board>' scripts/x2-session.sh --bin "$BIN" --out "$TMPDIR/x2-<date>-b" -- \
    '{dir}/lcdif_probe' --by-path platform-display-subsystem-card pitch
X2_SSH='ssh <board>' scripts/x2-session.sh --bin "$BIN" --out "$TMPDIR/x2-<date>-c" -- \
    '{dir}/lcdif_probe' --by-path platform-display-subsystem-card alpha --seconds 20
```

Redirect each run's output to a file under `$TMPDIR` (`> .../a.txt 2>&1`). If the by-path link is absent, use `--driver imx-drm` in the probe and `--driver imx-lcdifv3` for the wrapper's own selection. The wrapper's exit status: 0 ok, 1 command failed, 4 display state differs after the run, 5 cleanup failed (read from its README); anything but 0 goes into the record.

**a. `testonly-formats`** answers case 2. Each `RESULT testonly format=... addfb=... commit=...` line is one fact; `addfb=EINVAL commit=skipped` means the format could not even get a framebuffer. It runs every TEST_ONLY with ALLOW_MODESET, so the answer is about the format only (read from the example's doc comment). The expected `ok`/errno values are **not** pre-written here.

**b. `pitch`** answers case 1: `step=base`, then `step=wide`, `testonly=0|1`, `allow_modeset=0|1`, then `step=reset`. Record every line, including each errno; the real commit with `allow_modeset=0` may change the picture or fail, which is the point. The probe restores the primary plane at exit (`RESTORE ok`); verify that line is present.

**c. `alpha`** answers case 3. The example holds XR24, AR24 and AB24 pictures (quadrants of `#ff8000` with alpha 0x00, 0x40, 0xc0, 0xff for tl, tr, bl, br) for `--seconds` each and prints `PHASE alpha format=...` when each goes up. For each phase:

1. Watch the output for the `PHASE` line, then wait for the KVM lag (the picture lagged the board by several seconds, observed 2026-11-28; use `--seconds 20` or more, never the default 5).
2. Capture a KVM frame; confirm it shows the quadrant pattern (not the console) before trusting it.
3. Judge it with `python3 scripts/camera-check.py FRAME.png EXPECT.json --panel full --rotation 0` (convert a JPEG to PNG, or have Pillow). Write `EXPECT.json` for the quadrant layout of the `LAYOUT alpha` line, one file for "alpha ignored" (all four quadrants `#ff8000`) and one for "blended against black" (quadrant colours scaled by 0, 0.25, 0.75, 1), with regions at quadrant centres away from edges. **Caveat:** [imx8mp-x2-alpha-check.md](imx8mp-x2-alpha-check.md) was written for four vertical white/red bands (`a00`, `a80`, `aff`, `red`), whereas `lcdif_probe alpha` draws quadrants. Use the method and the "exactly one file passes; if neither, record the measured colours with `--json` and retune nothing" decision rule, not its region coordinates. Compare AR24 and AB24 against the XR24 picture as the reference.
4. Strip metadata from a saved frame with `scripts/check-photo-metadata.py` before it enters the repository (as the 2026-11-28 capture was).

A KVM picture from the frame is one half of the evidence; the `RESULT alpha` lines are the other. Keep both.

### 6. If a display manager or other process holds DRM master

`lcdif_probe` never stops other processes and exits with status 2 and `VERDICT lcdif_probe: FAIL` when it cannot become master (read from its doc comment). On 2026-11-28 nothing held the card and no display manager ran (observed 2026-11-28), so this step is expected to be skipped. If step 4's record or a probe failure shows a holder:

1. Identify it from the `dri` and `unit`/`container` lines of `before.txt`. Note the exact unit or service name. Do not stop anything that is not named there.
2. Stop it with the init system the board has. The board is OpenRC without `systemctl` (observed 2026-11-28), so: `rc-service <name> stop`; with systemd it would be `systemctl stop <name>`; for a container, `podman stop <name>`. Record the command you used and the time.
3. Run the probe call that needed it.
4. **Restart it** with the matching command (`rc-service <name> start`, `systemctl start <name>`, `podman start <name>`), even if the run failed.
5. **Check it is back:** take a fresh snapshot (step 7) and compare against `before.txt`; the `unit`/`container`/`dri` lines must be identical (`SAME`). Also check `rc-service <name> status` (or `systemctl is-active <name>`) and that the KVM shows the original picture again. If it is not back, do not leave: restart again, and if that fails put the failure in the report as the first line.

`scripts/display-guard.sh` (`detect`, `stop`, `restore`) exists for the systemd case; it found nothing on the X2 on 2026-11-28 (observed 2026-11-28).

### 7. Display-state snapshot after, and compare

The wrapper does this and exits 4 on a difference. By hand, in the session directory:

```
sh x2-display-state.sh snapshot after.txt
sh x2-display-state.sh compare before.txt after.txt     # exit 0 SAME, 1 DIFFERENT
```

Keep `before.txt` and `after.txt` (they hold no host name, IP or serial, read from the README). A `DIFFERENT` result, or a different `boot` line (a reboot), is a finding: write it down; do not hide it.

### 8. Console log

Stop the capture. Filter it on the host:

```
python3 -I scripts/x2-console-filter.py "$TMPDIR/console.log"
```

Add `--since MARKER` / `--until MARKER` with the literal text of a marker line only if you echoed one; the probe prints no `CASE` markers, so use the timestamps of the `PHASE`/`RESULT` lines instead. Exit 0 = no errors, 1 = errors (underrun, timeout, WARNING ...), 2 = usage. Keep the filtered output; it never states whether the run was clean, you do.

### 9. Remove the binaries from the board

The wrapper removes its files and directory itself (also on failure). Verify, then remove anything left:

```
X2_SSH='ssh <board>' scripts/x2-board-cleanup.sh --dry-run /tmp/x2-session.<id>/lcdif_probe
X2_SSH='ssh <board>' scripts/x2-board-cleanup.sh /tmp/x2-session.<id>/lcdif_probe
```

It only deletes regular files strictly under `/tmp/`, and refuses anything else (read from its README). Then `ssh <board> ls /tmp` and confirm no `x2-session.*` directory and no `lcdif_probe` remains; `rmdir` an empty session directory. If you ran by hand without the wrapper, the equivalent manual step is `rm -f /tmp/<your dir>/lcdif_probe /tmp/<your dir>/*.sh /tmp/<your dir>/*.txt` followed by `rmdir /tmp/<your dir>`, with the path checked first.

### 10. Scrub, check, and look by hand (host)

Scrub every text output. Scrub only what comes from the board; the scrubber reads a file or stdin:

```
python3 scripts/scrub-kms-dump.py --hostname armadillo,<board-name> in.txt > out.txt
```

Then **by hand**:

- Check `soc_uid` and `soc_id` (and any `serial` line) in every file that has them, such as the board facts. `soc_id` is the SoC name (`i.MX8MP`, observed 2026-11-28) and is fine to keep; a `soc_uid` is a unique chip identifier and must not be committed. The scrubber does not know the name `soc_uid` (inferred from its README table: only `serial` values are replaced), so delete such a value yourself.
- Read each scrubbed file for IPs, MACs, host names, the kernel command line (it names the UART device; the 2026-11-28 session left it out) and paths under a home directory.
- Run the project checks from the repository root:

```
scripts/check-no-board-secrets.sh
scripts/check-doc-tags.sh docs/imx8mp-x2-board.md docs/observed/imx8mp-x2-<date>/README.md
scripts/check-doc-links.sh
bash scripts/check-imx8mp-x2-docs.sh docs/imx8mp-x2-board.md
```

`check-no-board-secrets.sh` passes only when the added lines hold no address or host name. Fix a finding in the file; do not add the `secrets-ok` marker to a real dump.

### 11. Where the results go

- **`docs/imx8mp-x2-board.md`**: replace each "not measured" sentence for the three cases with the measured answer, each carrying the observed tag with the session date written as YYYY-MM-DD (a line using that tag needs the date, as `check-doc-tags.sh` and `check-imx8mp-x2-docs.sh` require). The answers may be negative or surprising; record what the lines say. Keep the display-manager before/after paragraph updated (what `before.txt` and `after.txt` showed, and `SAME`/`DIFFERENT`). Say plainly what was **not** run (a case that errored out, a KVM frame that did not show the pattern). Say nothing about M1, M2 or M3: §5.3 is outside them.
- **`docs/observed/imx8mp-x2-<date>/`** (new): the scrubbed `RESULT` outputs (`testonly-formats.txt`, `pitch.txt`, `alpha.txt`), `before.txt`, `after.txt`, the filtered console output, the KVM frames (metadata stripped) with the `EXPECT.json` files and `camera-check` verdict text, and a **`README.md`** modelled on `docs/observed/imx8mp-x2-2026-11-28/README.md` (deleted by commit `7a876efb`; read it with `git show 7a876efb^:docs/observed/imx8mp-x2-2026-11-28/README.md`): date, board and kernel as before, the commit the binary was built from, the exact commands (with placeholders), what was removed from the board, whether anything was stopped and restored, how many replacements the scrubber made per file, and a file table.
- This runbook is not edited by the session; a procedure fix goes into the session report for the planner.

### 12. Final state, before leaving the board

Confirm over ssh: no `/tmp/x2-session.*` remains, no process holds `/dev/dri/*` that did not at the start, any stopped service is running again (step 6.5), the boot id matches `before.txt`, and the kernel command line and boot chain were never touched. Report each of these in the session handoff.

## What this runbook does not do

It does not predict any answer, change a script, code or other document, or claim a result. It does not cover the SoW §10 scenarios A1-A6 (a separate session) or enabling LVDS.
