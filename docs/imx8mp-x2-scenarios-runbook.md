# Armadillo-X2 runbook: SoW §10 scenarios A1-A6 on one-primary-per-CRTC hardware

Purpose: how to run rows A1-A6 of [`board-scenarios.md`](board-scenarios.md)
(design) with `scripts/board-scenarios.sh` (its options and row rules are
read from [`../scripts/board-scenarios-README.md`](../scripts/board-scenarios-README.md))
on the Atmark Techno Armadillo-X2 (i.MX8M Plus). The board record is
[`imx8mp-x2-board.md`](imx8mp-x2-board.md); the method of earlier runs on
other Linux DRM boards is
[`linux-board-scenarios.md`](linux-board-scenarios.md).

Tags: everything here is **inferred** (a conclusion, not a measurement) or
read from the files named, except facts quoted from `imx8mp-x2-board.md`
with their own tag and date (observed 2026-11-28, or read from source
there). **Nothing on this page was measured**: no scenario was run on the
X2 for it. The i.MX8M Plus is SoW §5.3 contrasting-design and portability
evidence only; this page claims no milestone. It holds no addresses, host
names or credentials.

## Board facts the run must design around

From `imx8mp-x2-board.md`, observed 2026-11-28 unless stated:

- One connected output: HDMI-A-1 (connector 41) on CRTC 37, active
  1920x1080@60, 15 modes in its list. LVDS-1 (connector 39) is
  disconnected and forced off by `video=LVDS-1:d` on the kernel command
  line; enabling it would change the command line, so it stays out of
  scope. There is no DSI connector.
- One primary plane per CRTC: plane 35 on CRTC 37, plane 32 on CRTC 34.
  No overlay, no cursor. Every layer of a scene must go on plane 35.
- `TEST_ONLY` accepts plane 35 only full-screen at (0,0) and unscaled:
  offset placements, a smaller-than-mode plane at (0,0), and any
  `SRC` size different from the `CRTC` size are refused (EINVAL, ERANGE).
- `zpos` is immutable 0. No alpha, blend, rotation or scaling property.
  Seven linear formats. `DRM_CAP_ADDFB2_MODIFIERS` is 0.
- No display manager, no compositor, no `systemctl` (Alpine with OpenRC).
  The scanout is the fbdev console (`fb0: imx-drmdrmfb`); plane 35's
  attached framebuffer (FB 44) is that console's (the match is inferred).
  No process held `/dev/dri/*`.
- One real full-screen commit on plane 35 worked and was restored
  (the 2026-11-28 `plane_commit` run), so the board can hold a harness
  session without a compositor to stop.

Consequence (inferred): a scene of two or more layers has no second plane.
It is expressible only if the engine composes all layers into the one
full-screen primary buffer (Route 3,
[`imx8mp-route3-precomposition.md`](imx8mp-route3-precomposition.md)).

## Table: what each row needs, and what the X2 can express (inferred)

`H` is the harness path on the board and `$DEV` the card node chosen in the
session steps. `--profile imx8mp` is the placeholder for the option item
harness-imx8mp adds (item names here are sibling tasks of the plan this
runbook belongs to); until that exists, run without it (see Open points).
Harness scenario and runner option names are as in the runner README
(read from source).

| Row | What it needs | X2 verdict | drm-harness pattern | KVM picture check |
| --- | --- | --- | --- | --- |
| A1 startup | two distinct plane ids on one output; a `master` run then a `kernel-lease` run | **Not runnable as written**: CRTC 37 has one plane (observed 2026-11-28). Two layers are expressible only as composition fallback into one full-screen buffer. A single-primary startup (plane 35, full-screen) is runnable and is the board's own 2026-11-28 pattern | probe first: `H --device "$DEV" --profile imx8mp --source master --seconds 1 two-planes`. If it cannot place one composed plane, select no A1 row: the runner records `NOT-RUN`, and the report gives the reason | quadrants full-screen against `docs/platform-capabilities.md` (i.MX8M Plus section) (that expectation was judged PASS on this board's KVM, observed 2026-11-28); `--rotation 0`; a picture alone never passes the row |
| A2 steady state | `rotate --frames HOLD*FPS --buffers 3`; releases must equal `2*(presented-1)+2*dropped` | **Composition fallback only.** Rotate needs no scaling, so the single full-screen plane can hold it; but the runner's release formula counts two planes (README, read from source), so a one-plane run's releases (`presented-1`, inferred) mismatch: record that as a runner limit, not a board failure | `H --device "$DEV" --profile imx8mp --source master rotate --frames N --buffers 3` (the runner takes `N = hold * fps`) | two pictures inside one hold, compared `changed` on the moving region (`scripts/scenario-expect.py --scenario rotate`) |
| A3 stop / restart | SIGTERM, then SIGKILL, of a long `two-planes`, then a restart that passes A1's master check | **Not runnable as written** (the `two-planes` vehicle). The stop/restart machinery itself is plane-independent: a single-plane hand-run is the design variant | leave the row to the runner's `NOT-RUN`, or hand-run the A1 master pattern with `--seconds 600`, signalled after the first commit | held pattern, then the console after each exit (compared `changed`), then the restarted pattern (`--scenario stop`) |
| A4 lease loss | a kernel lease of output and plane, `revoke` during a rotate run | **Unmeasured here, fallback-only scene.** Leases are a DRM core feature and `imx-drm` accepted the universal-planes cap (observed 2026-11-28), so a lease of CRTC 37 + connector 41 + plane 35 is expected to work (inferred); the rotate scene itself needs the fallback. Record whatever the harness prints; `NOT-RUN` with the reason if the lease call fails | `H --device "$DEV" --profile imx8mp --source kernel-lease revoke --frames 60 --buffers 3` | the last frame before the revoke is expected to stay on screen (as observed 2026-11-28 on Raspberry Pi 5); `--scenario revoke`; not measured on this driver |
| A5 modeset | a second mode on the connector that passes `TEST_ONLY`, switch, restore the original | **Runnable by plane placement** (inferred): HDMI-A-1 offers 15 modes (observed 2026-11-28); a modeset re-programs the CRTC and the primary is full-screen at the new mode, which also fits the pitch-forces-modeset source read. The LVDS-1 half is **not runnable**: it is off, and enabling it is a boot-chain change | `H --device "$DEV" --profile imx8mp --source master modeset` | caveat (inferred): the first other mode is likely `1920x1080@59.94` or `@50`, same pixel size as the active mode (observed 2026-11-28 mode list), so the picture can only show the pattern surviving the switch (the Raspberry Pi 5 bug 7 pattern, read from source). The restored mode comes from the harness's `VERDICT` line |
| A6 display recovery | induce a loss, the engine reports it, then a new run relatches | **Runnable by plane placement** (inferred): disable and re-enable CRTC 37 with the one primary. The design's "compositor takes the display back" variant is N/A: this board has no display manager (observed 2026-11-28) | `H --device "$DEV" --profile imx8mp --source master recovery`; the runner also offers `--loss master|disable` | pattern before the loss and the same pattern after the recovery (compared `same`); the console after the final exit |

One runner call instead of per-scenario calls: copy
`scripts/board-scenarios.sh` beside `H` on the board and run
`sh board-scenarios.sh --rows <selected> --out /tmp/x2-scenarios/results
... H`; unselected rows are recorded `NOT-RUN` by the script itself, which
is how a row this driver cannot express is recorded. Exit 3 means a
selected row is BLOCKED or NOT-RUN and none FAILed. Never record a row the
driver cannot express as PASS.

## Session steps (proposal)

1. **Build on the host.**
   `scripts/cross-aarch64.sh -p composition-drm-harness --bin drm-harness`;
   the binary is `target/aarch64-unknown-linux-musl/release/drm-harness`
   (confirmed for this board by item x2-cross-build).
2. **Copy to the board under `/tmp` only**: the harness,
   `scripts/board-scenarios.sh`, the `--out` directory and the hook file,
   e.g. under `/tmp/x2-scenarios/`. No package install. Run the script on
   the board, where the DRM device is (README, read from source).
3. **Choose the card, never `card1`.**
   `DEV=$(readlink -f /dev/dri/by-path/platform-display-subsystem-card)`.
   card0 is the GPU (`galcore`) and the card numbering can shift, so the
   number is not stable (observed 2026-11-28 layout; the shift is
   `imx8mp-x2-board.md`'s inference). `scripts/drm-card-select.sh` does the
   same selection once item x2-card-select lands (it is not in the
   repository at this writing).
4. **Record the display state before.** `scripts/x2-display-state.sh` once
   item x2-state-record lands; otherwise record what the 2026-11-28 session
   recorded: HDMI-A-1 `connected` and LVDS-1 `disconnected` in sysfs, no
   process holding `/dev/dri/*`, the OpenRC default-runlevel service list,
   fbdev console on the screen. There is no display manager to stop
   (observed 2026-11-28), so stop nothing.
5. **Probe, then run.** First run the short probes in the table
   (`--seconds 1`) and see what the harness does with one usable plane.
   Then run the selected rows with e.g.
   `sh /tmp/x2-scenarios/board-scenarios.sh --out /tmp/x2-scenarios/results
   --rows A2,A5,A6 --device "$DEV" --profile imx8mp --hold 30 --seconds 25
   --hook /tmp/x2-scenarios/hook.sh H`. A hold a picture is taken 20 s or
   more into needs `--seconds` 25 or more (README). The 2026-11-28 examples
   ran as root over ssh (observed 2026-11-28).
6. **Pictures.** The hook logs `ROW PHASE` and the time only; the KVM
   capture is the session's MCP capture tool, not a shell command (the
   2026-11-28 note on `scripts/picture-hook.sh`, read from source). The
   KVM picture lagged the board by several seconds there (observed
   2026-11-28), so credit each picture by what it shows, not when it was
   taken. Judge on the host: `python3 scripts/camera-check.py PICTURE
   EXPECT.json --rotation 0` (a KVM capture is upright, read from
   `linux-board-scenarios.md`). Expectations come from
   `scripts/scenario-expect.py` or the recorded quadrants file; a picture
   verdict is recorded beside the log verdict, never merged with it.
7. **Record the display state after** with the same items as step 4, and
   say whether it matches the before record.
8. **Clean the board.** Remove the harness, the script copy, the hook and
   the whole `--out` directory from `/tmp` (the 2026-11-28 sessions did
   this). Copy the results out first.
9. **Commit the evidence** as the board item directs: scrub dumps with
   `scripts/scrub-kms-dump.py` into a dated `docs/platform-capabilities.md` directory,
   write the dated results in `docs/imx8mp-x2-board-scenarios.md` with
   observed tags, and run `scripts/check-no-board-secrets.sh` before
   committing.

## Out of scope (do not)

- No boot-chain or kernel command line change: `video=LVDS-1:d` stays
  (observed 2026-11-28). CRTC 34 and plane 32 stay untested.
- Nothing written outside `/tmp` on the board; no packages; no DRM, udev
  or seat change; only `--source master` and `--source kernel-lease`.
- No milestone claim: these rows are SoW §5.3 contrast and portability
  evidence, as in `linux-board-scenarios.md`.

## Open points the board session must settle (inferred)

- Whether each harness scenario runs at all on a device with one usable
  plane: every recorded `VERDICT` line on the other boards names two
  planes (read from source). Probe before selecting a row, and record the
  probe output.
- Without `--profile imx8mp`, the `Generic` profile reflects only what KMS
  reports and cannot express the full-output position limit (read from
  source: `imx8mp-x2-board.md`), so an engine-placed layer that does not
  cover the whole mode risks `EINVAL` at commit (inferred).
- Whether DRM leases work on `imx-drm` card1 (not measured).
- The pitch-change case and the AR24/AB24 alpha picture belong to item
  x2-measure, not to these rows.
