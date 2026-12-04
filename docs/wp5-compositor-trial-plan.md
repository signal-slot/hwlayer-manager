# WP5 compositor trial on hardware: plan

This is a **plan**. Nothing in it was run. It was written on 2026-11-29 from the repository at its integration tip. It covers the roadmap item "a compositor trial on hardware" that follows WP5. It claims no result, promises no upstream acceptance, and every figure about a future run is **not measured**.

Tags: **read from source** (a repository file, named), **observed YYYY-MM-DD** (copied from a dated record, with its source doc), **inferred**, **proposal**, **not measured**. Statements about board state are copies from the cited doc and its date. They are not re-checked here and may be stale.

No board address, host name, user, serial path or credential appears here. `<board>` means the ssh destination the farm lease gives for the run.

## 1. Question and scope

Question: when a real compositor plans plane use for a scene, does `composition_core::advise` (C: `ce_advise`) give the same plane assignment, or a different one that the kernel accepts too?

Why it matters: `docs/advisory-planner-design.md` §5 sketches how a Weston-like compositor would call `advise` (inferred). `docs/wp5-gap-analysis.md` records that Weston's `state-propose.c` was not read line by line. A trial is the first way to compare the two on a real board. Today nothing compares them (not measured).

The advice is "a legal assignment, not Weston's preferred one" (`docs/advisory-planner-design.md` §5, inferred limits). So a **difference is expected and is not a failure**. The trial reports differences. It does not grade the compositor.

Out of scope: any claim about speed, power, image quality or upstream interest (all not measured); changing the compositor; patching Weston; any commit made by `advise` (it never commits, `docs/advisory-planner-design.md` §4).

## 2. Which compositor

**Weston**, the one on the Verdin iMX95 image, because the SoW and `docs/wp5-gap-analysis.md` name Weston and libliftoff's users as the upstream audience.

What the repository knows about that Weston (all from `docs/weston-imx-lease.md`, read 2026-11-28):

| Fact | Tag | Source |
|---|---|---|
| NXP's recipe selects `weston-imx` 12.0.5 for i.MX 9 (`weston_12.0.5.imx.bb`, SRCREV `a29bbd0f65e68b9beda47a94144bd9b2801c42cb`) | read from source 2026-11-28 | `docs/weston-imx-lease.md` L2, L3 |
| That `weston-imx` has no lease code | read from source 2026-11-28 | same doc, S3 |
| That the Toradex 7.8.0 image really runs that Weston | inferred (L8); the plan item that observes `weston --version` on the image was still running when this was written, so its answer is **not used here** | same doc |
| Its DRM backend plans per output with `PLANES_ONLY` and `MIXED` and has a renderer fallback | read from source (upstream Weston at `we@c8d00e2`), `state-propose.c` not read line by line | `docs/wp5-gap-analysis.md` §2, `docs/advisory-planner-design.md` §5 |

Before the trial the owner or the run's agent must read the version the image reports (step 1.2 below). If it differs from 12.0.5, the plan holds, but the version is recorded and every statement about `state-propose.c` is re-read for that version.

**Second compositor: none planned.** The CM4 image has no Weston (observed 2026-11-28, `docs/platform-capabilities.md` (BCM2711 section)). Its only compositor is the Slint launcher, which does not expose a Weston-style plane planner. A Weston on the CM4 would need an image change, which §7 forbids.

## 3. Which boards

| Board | Role | State copied from docs | Tag |
|---|---|---|---|
| Verdin iMX95 | **Primary.** Weston is the image's compositor and owns the display by default | Image: Toradex Reference Multimedia Image 7.8.0, kernel 6.6.157-7.8.0; Weston holds DRM master; rules: write only under `/tmp`, restore Weston afterwards (`docs/imx95-board.md`, `docs/weston-imx-lease.md`). Board description given to the doc's author, no dated board observation in `docs/imx95-board.md` | inferred (`docs/imx95-board.md`); version read 2026-11-28 (`docs/weston-imx-lease.md`) |
| iMX95 plane data | The topology the engine sees on this board is in the i.MX95 observed records | see `docs/m1-imx95-report.md` and `docs/platform-capabilities.md` for the dated rows. Not restated here | not re-checked |
| reTerminal CM4 (BCM2711, vc4) | **Secondary, reduced.** No Weston. Used only for the DRM-state-dump half of the trial, with the harness as the "compositor stand-in" | Kernel `6.12.47+rpt-rpi-v8`; `card0` is vc4; `DSI-1` 720x1280 and `HDMI-A-1` (NanoKVM sink, 1920x1080) connected; no Weston, labwc, sway or other compositor installed; the Slint launcher is the only compositor; it cannot run beside drm-lease-manager because DRM master is exclusive; two lease clients on the two connectors worked. The DSI panel cannot be captured | observed 2026-11-28 (`docs/platform-capabilities.md` (BCM2711 section)) |

The CM4 cannot run a real compositor-versus-advise comparison today. The coexistence record states the harness on DSI-1 "stands in for a compositor. It is not a compositor." So the CM4 part of this plan is a **dry run of the evidence method** (state dump versus advise on a scene the harness itself commits). It says nothing about Weston. The record must say so.

Other boards (AM62P, RK3588, STM32MP257) are out of scope here: the AM62P docs and the rk3588/stm32mp257 records belong to other plans, and no compositor of theirs is read (not measured).

## 4. What the trial would show

For one fixed scene per board, three things are put side by side:

1. **Compositor assignment.** Which plane each view got, and which views went to the renderer, as the compositor actually committed. Read from a DRM state dump or from the compositor's own debug output (§5, step 2). Whichever source is used is named in the record.
2. **Advice.** The output of `advise` for the same scene: `layers[i].placement`, `compose_low..compose_high`, `blocker`/`reasons` (`docs/advisory-planner-design.md` §5 items 3 to 5).
3. **Kernel verdict.** Whether the kernel accepts the advice as an atomic `TEST_ONLY` commit on the same CRTC. This is what makes a difference meaningful: "advise differs and the kernel accepts both" is legal disagreement; "advise assigns a plane the kernel refuses" is a bug in the engine's capability data, a finding for this repository.

Comparison table per scene, one row per view:

| view | compositor: plane or renderer | advise: plane or compose | same? | kernel accepts advice (TEST_ONLY)? |
|---|---|---|---|---|

Allowed conclusions, nothing more:

- "On scene S, board B, compositor version V: N of M views got the same placement" (the record tags it as observed, with the run's date).
- "advise placed view k on plane P, the kernel refused" (same tagging) → capability data bug.
- "advise composed view k with blocker X, the compositor scanned it out" (same tagging) → the engine is more conservative than the kernel for this case; the reason is read from the blocker.

Not allowed: "advise is better", "Weston would benefit", any timing or power claim, any statement about other scenes, boards or compositor versions (all **not measured**).

The scene count is a proposal: 3 to 5 scenes per board, small enough that the compositor can be driven by hand, chosen from the scenes the repository already uses (the M1 two-layer scene of `docs/wp5-demo.md`; the scenes in `docs/board-scenarios.md`). Choosing them is a step (§5, 1.4), not decided here.

## 5. Steps

### 5.A Common preparation, no board

1. Pin the commit of this repository, the `advise` build and the compositor version. Record them.
2. Check that `sh scripts/check-all.sh` passed on that commit (host evidence only, `docs/wp5-evidence-plan.md` §1.5).
3. Decide how the compositor's assignment is read (§5.D). Prefer sources that need no change to the image or compositor binary.
4. Fix the scenes and write each as a Rust or C description of the `ce_layer` list with buffer metadata (size, format, modifier as the compositor allocated them). The metadata must match the real client buffers. If it cannot be read, the comparison for that scene is not valid and is dropped.
5. Build the small tool that, for a recorded plane capability set and a scene, prints the advice in the table form of §4. It does not exist yet (not measured; a possible home is a new example next to `crates/composition-drm/examples/profile_check.rs`; that crate belongs to other plans right now, so a new file elsewhere is safer). Host-test it on the fake backend first.

### 5.B Verdin iMX95 (primary)

Pre-conditions (proposal): the M1 runs of `docs/m1-imx95-test-plan.md` are closed or recorded as blocked; no other plan holds the board; the lease for the board is held only for the trial (short, see §7).

1. **Look, read-only.** `weston --version`, the unit name and state of the Weston service, who holds `/dev/dri/card*`, the connector list, the plane list with `zpos`/format properties from the DRM state. Record all of it as observed with the date. This also settles the compositor version used in §2.
2. **Capability data.** Build `ce_capabilities` for the board's display from the same DRM properties (the `probe` example does this for the engine; `docs/imx95-board.md` has the cross-build). Compare it with the data in the repository. A mismatch stops the trial (§6).
3. **Scene driving.** Start the scene with Weston **as it already runs**. Candidates, to be checked in step 1 and not assumed: `weston-simple-dmabuf-*`, `weston-simple-shm`, `weston-terminal` or the clients installed on the image. If no suitable client is installed, the scene is limited to what is there. Nothing is installed (§7).
4. **Read the compositor's assignment**, one scene at a time, by the sources of §5.D, while the scene is stable. Take the DRM state dump twice, a few seconds apart, and keep it only if both agree.
5. **Run `advise`** on the host (it is pure planning) with the recorded capability data and the scene metadata. Run the TEST_ONLY check **on the board** only through the documented lease route: the harness as lease client of `drm-lease-manager`, as in `docs/wp5-demo.md` §5. That needs the display, so Weston must give it up first (next step).
6. **Hand over the display.** Stop Weston the way `docs/imx95-board.md` allows, run the harness through the lease, then restore Weston and confirm it is active. The TEST_ONLY checks do not light the display, but the lease still needs master, so Weston is stopped for the shortest time possible.
7. **Restore and confirm.** Weston active again, no stray processes, `/tmp` copies removed, nothing else changed. Record the post-state as observed with the date.
8. **Write the record** `docs/platform-capabilities.md (i.MX95 section)<date>.md` with the table of §4 per scene, the log, and a KVM or camera capture only if the display really showed the scene (otherwise say so).

Whether the compositor's own scene can be reproduced through the lease with the harness is **not established**: the harness draws its own buffers, so the kernel-verdict column checks the *advice on the compositor's buffer metadata*, with harness buffers of the same size and format. State this in the record.

### 5.C reTerminal CM4 (secondary dry run)

Pre-conditions (proposal): the board is idle, the lease is held only for the run, nothing is left from `docs/platform-capabilities.md` (BCM2711 section) on the board.

1. **Look, read-only.** Kernel, `card0`, connectors, DRM master holder, `hvs_underrun` counter. Compare with the 2026-11-28 record and note differences with a new date.
2. **Scene.** Use the harness `two-planes` scene on one lease, as the 2026-11-28 record did. The harness is the committer here, not a compositor.
3. **Dump the state** (debugfs `state` or `drm_info`-style output if present; whichever tool the image has, none installed) while the scene runs. Record plane, CRTC, `zpos`, format.
4. **Run `advise`** on the same scene and compare with the dump. Expected result: they agree, because the harness uses this repository's planner. That would show only that the dump reading method works, **not** anything about a real compositor (inferred).
5. **Optionally** run the Slint launcher on one connector, as the 2026-11-28 record did, and dump its plane use. Only the connector it is pinned to is read. This is the one real compositor on the image, but it is not Weston, and the record must say it tells nothing about Weston.
6. **Restore** as the 2026-11-28 record's "State after" lists: processes stopped, planes back on the fbcon framebuffer, services as found, `/tmp` directory removed.
7. **Write the record** `docs/platform-capabilities.md (BCM2711 section)<date>.md`.

### 5.D How the compositor's assignment is read

Options, in the order of least intrusion. None is verified on these boards; each is **not measured**:

1. **DRM state dump** of the live atomic state (debugfs `state` of the DRI device, or an equivalent tool already on the image). Needs root and debugfs; the CM4 record used debugfs plane allocation (`allocated by`, `plane_mask`) and it worked there (observed 2026-11-28). Whether debugfs is mounted and readable on the iMX95 image is not known.
2. **Weston's own debug output**: its DRM backend can log plane assignment decisions and can write a "scene graph" dump through its debug protocol. The exact option names and whether this build has them enabled were **not read** (neither Weston's source for 12.0.5 nor the image). Reading them is a step of 5.A.3. The log goes to a file under `/tmp` on the board. Starting Weston with extra options needs a changed unit, which is **not allowed** (§7). So this source is used only if Weston can be run by hand as a second instance on a lease, or already logs what is needed. Otherwise it is dropped.
3. **A trace of the kernel's atomic commits** (kernel tracepoints through tracefs, if available). Not known to be mounted. Only if it needs no persistent change.

If none works without breaking §7, the iMX95 trial is recorded as **blocked by image** with the reason, as the CM4 record did for the real-compositor case. That is an accepted outcome.

## 6. Evidence to capture

Per run and per board, kept as one dated record under `docs/platform-capabilities.md` (naming above), with the log beside it as in `docs/platform-capabilities.md` (BCM2711 section):

- Commit of this repository; compositor name and version; kernel version; image version (each from the board, with the date).
- The capability data used, and whether it equals the repository's data for that board.
- Per scene: the scene description, the state dump (scrubbed), the advice, the §4 table, the TEST_ONLY result.
- The commands that were run, with `<board>` as the only host placeholder; the exit status of each.
- Start and end state of the board: processes holding DRM, Weston service state, files under `/tmp`.
- A capture of the display (KVM or camera) only when the scene was really shown there. Otherwise write "not captured".
- Everything not done, as **not measured**.

Scrubbing: no address, host, user, serial path or credential in any file or commit. Run `sh scripts/check-no-farm-ids.sh` on the record before commit.

Every record is checked with `sh scripts/check-doc-tags.sh <file>` and `sh scripts/check-doc-links.sh` before it is committed. These checks look at tags, dates and links only. They do not check the content.

## 7. Board-sharing rules

These repeat the rules of `docs/imx95-board.md` and `docs/wp5-evidence-plan.md` §1.6, and the 2026-11-28 CM4 record's practice:

- **Short leases.** Take the board only for the run. Prepare everything on the host first (§5.A). Read-only looks (5.B.1, 5.C.1) can be shared; display use and anything exclusive cannot. If the board is busy, wait or report "not run"; do not interrupt another plan's run.
- **Leave the board as found.** Restore the display owner (Weston on the iMX95), stop every process started, confirm by command output, and write the post-state in the record. If it cannot be restored, say so in the report.
- **Files only under `/tmp` on the board.** Binaries, configs, logs, sockets. Remove them at the end. `/tmp` is memory.
- **No image changes.** No package installed; no change to units, `config.txt`, overlays, udev rules, seat configuration, DRM configuration, the U-Boot environment or the boot chain; never write `mmcblk0boot0` or `mmcblk0boot1`; no reboot unless the run broke the board and the lease rules allow it.
- **No persistent compositor configuration.** Weston's `weston.ini` and unit are not edited. A second Weston started by hand must use its own `XDG_RUNTIME_DIR` under `/tmp` and its own config file under `/tmp`.
- **The AM62P is not used.** If a later run does touch it, the farm rule applies: put it back on the Torizon boot chain and confirm over ssh that Torizon is up before the task ends.
- **No display capture of other people's work.** A KVM capture of a board that another plan is using is not taken.

## 8. Stop conditions

Stop the run, restore the board (§7), and record the reason and the state reached, when any of these holds. Each is a proposal.

Common to both boards:

- The board is held by another plan, or the lease is lost.
- The state found at the start differs from the record being relied on in a way that matters (another DRM master holder, a different kernel or image) and the difference is not understood.
- Restoring the display owner fails once. Do not retry blindly; report it. This stop has priority over finishing the trial.
- A kernel message shows a DRM error, an HVS underrun counter increase, a hang or a watchdog reset during the run.
- The comparison needs a change forbidden by §7 (for example a changed unit to turn debug output on). Record "blocked by image" and stop that scene.
- The scene metadata cannot be matched with the real client buffers (5.A.4). Drop that scene, do not guess.
- The capability data read from the board differs from the repository's data. Stop and report; that is a finding in itself, and `advise` output on wrong data proves nothing.
- The elapsed time passes the lease the farm gave (proposal: no longer than the demo walk-through of `docs/wp5-demo.md` §9; the value is not set here).

Verdin iMX95 only:

- Weston does not come back as active after being stopped.
- `weston --version` is not 12.0.5 and the changed version leaves the source read of `docs/weston-imx-lease.md` without a basis. Continue the observation only; do not draw conclusions about `state-propose.c`.

reTerminal CM4 only:

- The harness or lease manager gets `Permission denied` on the lease because something else holds DRM master (the order problem of the 2026-11-28 record). Stop; do not kill other users' processes.
- Planes 79 and 91 (the fbcon planes of the 2026-11-28 record) do not return to the framebuffer after the run. The plane IDs are copied from that record and may differ.

## 9. After the trial

- A record per board. If the iMX95 part is blocked, that is the result.
- Findings go to the owner as inputs to the WP5-03 decisions and to the proposal's claims. They do not by themselves support an upstream offer (not measured beyond the scenes run).
- Nothing in this plan edits `docs/wp5-proposal.md`, `docs/open-issues.md` or `docs/sow-traceability.md`. The items that own those files fold the result in.

## 10. Not measured (collected)

- Whether Weston on the iMX95 image reports 12.0.5; whether it has a debug option that logs plane assignment; whether debugfs or tracefs is usable there.
- Any comparison of `advise` with any compositor's placement, on any board.
- Any timing, power or image-quality effect of consulting `advise`.
- Whether the Wayland clients needed for a scene are installed on the iMX95 image.
- Whether the harness can reproduce a compositor's buffers closely enough for the TEST_ONLY column.
- Behaviour with a Weston on the CM4, AM62P, RK3588 or STM32MP257.
