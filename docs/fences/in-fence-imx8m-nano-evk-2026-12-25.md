# F1–F4 with `galcore` in one-layer frame mode on the i.MX 8M Nano EVK (galcore, LCDIF under `imx-drm`), observed 2026-12-25

Plan #491, item `fences-f1-f5`, following §4, §5, §7 and §7.3 of
[`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md). The model is the Armadillo-X2 page
[`in-fence-armadillo-x2-2026-12-23.md`](in-fence-armadillo-x2-2026-12-23.md) (same galcore 6.4.11.p4,
same one-plane LCDIF under `imx-drm`). It runs the in-fence scenarios F1–F4 with
`--fence-source galcore --frame-layers 1`, because this card has a single plane (primary 33 on CRTC
35, [`../observed/imx8mn-probe-2026-12-24.md`](../observed/imx8mn-probe-2026-12-24.md)). The F5 run
of the same session is on [`readiness-latch-imx8m-nano-evk-2026-12-25.md`](readiness-latch-imx8m-nano-evk-2026-12-25.md).

This is **portability evidence only**, outside the milestones: it counts toward none of M1, M2 or M3
(Portability evidence only, never M1-M3).

`galcore` is a Vivante user signal wrapped as a native fence, **not a producer** and not a GPU job
fence: the harness sets the signal itself from the CPU (read from source, §0 and §4 of
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md)). The PASS results below
are **software-timeline (user-signal) results about the display driver's in-fence handling, not GPU
completion**. A `release_ms` is the time from the harness's signal set to the fence reading
signalled, not a GPU completion time.

All board results are observed 2026-12-25 (board `date -u` 00:10:22Z to 00:31:18Z) as root on the
**serial console** (the board has no ssh), on the running NXP i.MX Distro (Wayland/XWayland,
`6.18-wrynose`), unless tagged otherwise.

**Screen: not watched (KVM unavailable).** The NanoKVM of this board was not leased to this item. No
picture was taken and none is claimed. The kernel-side reading is the imx-drm debugfs state
(`/sys/kernel/debug/dri/1/state`); what it can and cannot show is in "Kernel-side reading" below.

**Short result (observed 2026-12-25).** `FENCE-SOURCE galcore reason=opened`; the probe detected
ABI **`nxp-6.4.11`** (`GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2`), the
same ABI as on the Armadillo-X2. F1 `fence-hold` PASS, F2 `fence-signal` PASS (n=20, median 15.5 ms,
max 16.2 ms, 0 violations), F4 `fence-timeout` PASS, F3a `fence-error` BLOCKED (expected: galcore has
no error path), F3b `fence-badfd` FAIL in two-layer planning (expected: F3b keeps two layers and the
card has one plane). The runbook's §7.3 kill -9 check (preflight form, no display) released both
orphaned ids by id. 24 `galcore_fence` records in the F1–F4 run, all released
(`fence_cleanup signalled_to=24 result=ok`); a later release by id answered `status=-19` for each.
No new kernel line, no reboot, no power cycle; weston restored and active at the end.

## Scenario verdicts

Every VERDICT and SUMMARY line, verbatim from `harness-fences.log` (observed 2026-12-25):

```
VERDICT fence-hold PASS no latch for 5000 ms, frame A kept on its planes
VERDICT fence-signal PASS presented after signal n=20 median_ms=15.5 max_ms=16.2 violations=0
VERDICT fence-error BLOCKED no fence source that can signal an error
VERDICT fence-badfd FAIL validate: Plan(NoPlane { layer: 1, reasons: IN_USE })
VERDICT fence-timeout PASS below L=2500ms: timeout_reported=yes latched_after_signal=yes second_timeout=no; above L=10000ms: timeout_reported=no latched_after_signal=yes second_timeout=no
SUMMARY passed=3 failed=1 blocked=1
```

| Row | Verdict | Tag |
| --- | --- | --- |
| F1 `fence-hold` (one layer) | PASS: no latch of B in 5000 ms while the galcore in-fence was unsignalled (`b_latched_in_hold=false a_released_in_hold=false b_dropped=false b_presented_after_signal=true`) | observed 2026-12-25 |
| F2 `fence-signal` (one layer) | PASS: 20 of 20 `early=false`, `order=ok`, `flip_from=vblank`; signal to presented min 15.009 ms, median 15.5 ms, max 16.201 ms | observed 2026-12-25 |
| F3a `fence-error` | BLOCKED `no fence source that can signal an error` (galcore cannot signal an error, open question Q9) | observed 2026-12-25 |
| F3b `fence-badfd` | FAIL `validate: Plan(NoPlane { layer: 1, reasons: IN_USE })`: F3b keeps two layers (`fence_frame_layers scenario=fence-badfd layers=2`), the card has one plane, so it stops in planning before any bad fd is tried. A plane-count limit, not a fence result | observed 2026-12-25 |
| F4 `fence-timeout` (one layer) | PASS: at L=2500 ms the latch timeout was reported and B latched after the signal; at L=10000 ms no timeout, B latched after the signal; no second timeout in either run | observed 2026-12-25 |

- **F1, F2, F4** reached a fence-wait result and PASSed: LCDIF under `imx-drm` held frame B while
  the `galcore` in-fence was unsignalled and presented it after the signal (observed 2026-12-25).
  These are software-timeline results, not GPU completion.
- **F2 latency** (observed 2026-12-25): signal set to presented, n=20, 15.0 to 16.2 ms at 60 Hz, as
  on the Armadillo-X2 on 2026-12-23 (15.2 to 16.2 ms). That this is the next vblank after the signal
  is inferred; 20 samples of one path, no latency claim.
- **F3a** BLOCKED as expected. One `galcore_fence` record (point 22, `signal_id=1639`) was printed
  just before the F3a line; that it is F3a's source check is inferred from the log order, as on the
  X2.
- **F3b** FAIL as on the X2 on 2026-12-23, for the same reason. The bad-fd refusals on this board stay
  `not measured`. Which rows a one-plane card can run at all is the subject of the plan's read-from-source
  item (`fence-rows-one-plane-source.md`), which was not on the tip when this ran.
- Exit status 1 (one FAIL), as the runbook's §5 exception for one-plane boards says (observed
  2026-12-25).

## Build

Commit `2f60b1b4e3e2` (tip of `main` when this item started), built with
`scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`
(`toolchain: rustup, target: aarch64-unknown-linux-musl`, rustc 1.100.1, `rust-lld`), with
`CARGO_PROFILE_RELEASE_OPT_LEVEL=z`, `_LTO=true`, `_CODEGEN_UNITS=1`, `_STRIP=symbols` in the
environment to shorten the console transfer, as on
[`../board-regression-imx8m-nano-evk-2026-12-24.md`](../board-regression-imx8m-nano-evk-2026-12-24.md)
(no repository file changed): static aarch64 musl, 1249096 bytes, sha256
`823ca178b5fe05f7f503b157b3e03d425e84f0fbccb967ec93ba7d604322f27c`. The harness and
`scripts/display-guard.sh` went to the board as one tar, `xz -9e`, base64 stream typed into the
console (`cat > pkg.b64`, 711610 bytes, 70.8 s); the tarball sha256 and both file sha256 values were
equal on host and board (observed 2026-12-25). Two small helper scripts (a debugfs sampler and a
run wrapper, text in `board-helpers.txt`) went the same way. `cargo test --workspace` and
`cargo fmt --all --check` passed on the host (2026-12-25, host only, not a board result). See
`build.txt`.

## Board facts (observed 2026-12-25)

- NXP i.MX Distro `6.18-wrynose`, kernel `6.18.20-2.0.0-gb096ce610e95`, `aarch64`, systemd. Up 4 h 37 min
  at the start; same boot id at the start and the end, so not rebooted by this item.
- `/dev/galcore` `crw-rw-rw- root video 199,0` (0666 on this image; the X2 has 0600). `card0` is
  `galcore` (the `vivante` GEM node), `card1` is `imx-drm`; `card1-HDMI-A-1` connected, enabled,
  1920x1080@60.
- `CONFIG_SYNC_FILE=y`, `CONFIG_SW_SYNC` not set, `CONFIG_DRM_VGEM` not set: galcore is the only
  fence source here. Nothing was loaded or enabled.
- Display: `weston.service` (`display-guard.sh detect`). Before the session weston and seatd held
  `card1`, and weston, weston-keyboard and weston-desktop-shell held `/dev/galcore` (weston is a galcore
  client on this image, as on the STM32MP257F-DK). The harness touched only ids it created.
- `fence-caps` on `card1` (exit 0): `plane 33: IN_FENCE_FD yes`, `crtc 35: OUT_FENCE_PTR yes`.
- Kernel log 737 lines at the start and at the end: no new line in the session.
- galcore's debugfs was not read (runbook §1). DRM debugfs `name` and `state` of `dri/1` were read.

## Preflight and detected ABI (observed 2026-12-25)

Form: `drm-harness fence-source-check --fence-source galcore`, run with weston up (no DRM card, no
commit, read from source, runbook §4). Each of the three recorded runs printed, with exit 0:

```
FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.040
fence_source_check source=galcore held=0 result=opened
```

- **Detected ABI** (observed 2026-12-25): `abi=nxp-6.4.11`, `VERSION` 6.4.11 build 1190909,
  `hw_type=2` (3D). This is the X2's ABI and build (`Nxp6_4_11`), so the NXP form of the probe
  answered first; no `galcore-abi-unknown`. Whether the board's 6.4.11.p4 layout matches the NXP form
  field by field is read from source on the plan's `galcore-abi-imx8mn-source.md` page, not here.
- Self-test `release_ms` 0.040, 0.039 and 0.038 in the recorded runs; four more runs that morning gave
  0.033 to 0.038 (`preflight.txt`). CPU signal-set to readable, not GPU time; no latency claim.

### §7.3 kill -9 check, preflight form (observed 2026-12-25)

The runbook forbids F1–F4 on a galcore board before its kill -9 check has been recorded (§7). This
board had none, so it was run first, in the preflight form (no display commit; weston up). It is not
the Q7 kill during a display hold, which is a separate item of the plan.

```
./drm-harness fence-source-check --fence-source galcore --hold 2 --hold-ms 60000 > holder.log 2>&1 &
galcore_fence point=1 signal_id=1610
galcore_fence point=2 signal_id=1611
fence_hold held=2 hold_ms=60000 pid=<holder>
(kill -9 of the holder; /proc/<pid> gone; wait status 137)
$ ./drm-harness galcore-release --signal-id 1610 --signal-id 1611     (10 s after the kill)
galcore_release signal_id=1610 result=set
galcore_release signal_id=1611 result=set
exit=0
(repeat: both status=-19, exit 1)
```

The command came from `scripts/galcore-orphan-ids.sh --command` on the holder's log. After the kill
both ids were still in the driver's signal table and a second process set them (exit 0); a repeat
answered `status=-19`, the answer for an id already released. No reboot needed (observed
2026-12-25, `orphan-release.txt`). Same outcome as the X2 and the STM32 on 2026-12-22.

## F1–F4 run (observed 2026-12-25)

`display-guard.sh stop <dir>/guard.state` at 00:17:05Z printed `DISPLAY-GUARD stopped
weston.service` (exit 0; systemd noted `weston.socket` stayed active), and no process held
`/dev/galcore` or `/dev/dri/*` afterwards. The run, board `date -u` 00:17:17Z to 00:17:35Z, in one
`mktemp -d` work directory (`<dir>`), through a wrapper that only starts the command in the
background with a debugfs sampler next to it (`board-helpers.txt`):

```
./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --fence-source galcore --frame-layers 1 --hold-ms 5000 --trace <dir>/trace-fences.log fences
```

Header lines (`harness-fences.log`, observed 2026-12-25):

```
FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.038
FENCE-WRITEBACK absent (not used)
plane 33: IN_FENCE_FD yes
crtc 35: OUT_FENCE_PTR yes
fence_frame_layers scenario=fence-hold layers=1
session scenario=fences source=master device=/dev/dri/card1 driver=imx-drm master=yes profile=generic producers=local
output index=0 id=35 connector=HDMI-A-1 width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500 selected=yes
plane id=33 kind=primary zpos=fixed:0 on_output=yes alpha=false blend_mask=2 scaling=false formats=XR24,AR24,RG16,XB24,AB24,RX24,RA24,AR15,XR15,AB15,XB15,BG16
assign step=fence-hold-a layer=0 buffer=1 plane=33 kind=primary zpos=0 alpha=0xffff blend=Opaque src=0,0,1920x1080 dst=0,0,1920x1080
plan step=fence-hold-a layers=1 assigned=1 planes=33
galcore_fence point=1 signal_id=1618
...
commit step=fence-hold-b submission=2 fenced=yes planes=33
```

- `fence_frame_layers` printed `layers=1` for fence-hold, fence-signal and fence-timeout and
  `layers=2` for fence-error and fence-badfd. Every `assign` line of F1, F2 and F4 is one layer on
  plane 33, `kind=primary`; no `BLOCKED one-layer frame not on the primary plane`. Every fenced commit
  says `fenced=yes planes=33` (observed 2026-12-25).
- 24 `galcore_fence` records, points 1 to 24, signal ids 1618 to 1641 (F1: 1; F2: 20; F3a: 1; F4: 2);
  `fence_cleanup signalled_to=24 result=ok` (`galcore-fence-records.txt`).
- `trace-check` on the board (`trace-check.txt`, exit 0): `lines 232`, `validate 47`, `commit 46`,
  `commit_ok 46`, `commit_err 0`, `latched 46`, `released 45`, `latch_timeout 1`, dropped and
  device-lost 0; the harness's own `trace lines=232 failed=0`.
- `scripts/check-fence-order.sh` on the host (`check-fence-order.txt`, exit 0): `FENCE-ORDER
  total=23 violations=0`.
- Kernel log: no new line (`dmesg-fences.txt`). Exit status 1 (`run-output-fences.txt`).

## Kernel-side reading: imx-drm debugfs state (observed 2026-12-25)

Screen not watched (KVM unavailable). Plane 33's block of `/sys/kernel/debug/dri/1/state` was
sampled about every 0.2 s during the run (`plane-state-samples.txt`), dumped in full 2.5 s into the
run (inside the F1 hold, `plane-state-during-f1.txt`) and after the harness exited
(`plane-state-after.txt`):

| Moment | plane 33 `fb=` / `allocated by` | Tag |
| --- | --- | --- |
| before the session (weston up) | `fb=43`, `weston`, XR24 1920x1080 | observed 2026-12-25 |
| first sample after start (uptime 17059.57 s) | `fb=40`, `[fbcon]` (weston stopped) | observed 2026-12-25 |
| F1 hold, 17059.78 to 17064.52 s (23 samples), and the full dump at 17062.07 s | `fb=44`, `drm-harness`, XR24 1920x1080, `crtc=crtc-0` | observed 2026-12-25 |
| first sample after the F1 signal (signal at 17064.677 s, sample at 17064.74 s) | `fb=45`, `drm-harness` | observed 2026-12-25 |
| after the harness exited (17077.67 s) | `fb=40`, `[fbcon]` | observed 2026-12-25 |
| 5 s after the weston restore | `fb=44`, `weston` | observed 2026-12-25 |

What this reading shows and does not show:

- During the whole F1 hold plane 33 pointed at one harness framebuffer (`fb=44`), and it changed only
  after the signal (observed 2026-12-25). The kernel never left the plane without a framebuffer and no
  DRM line was logged.
- **The debugfs `state` file is the plane's committed software state, not the scanned-out buffer.**
  For a nonblocking commit `drm_atomic_helper_commit` swaps the new state in before the worker waits
  for the in-fences (read from source, Linux v6.18, [`drm-core-atomic-helper.md`](drm-core-atomic-helper.md)
  §2), and the harness commits B nonblocking (`AtomicCommitFlags::NONBLOCK` in `composition-drm`,
  read from source). B's commit came about 1 ms after A latched (trace `latched sub=1` at
  17059.675 s, `commit step=fence-hold-b` before `fence-hold-start` at 17059.676 s), before the first
  sample. So `fb=44` during the hold is most likely **frame B's framebuffer, already in the committed
  state and waiting on its fence**, and `fb=45` after the signal is F2's first frame (inferred; the
  harness does not print framebuffer ids, so the mapping of ids to frames is not measured). The
  readiness-latch samples of the same session agree with this reading: in its `above-hold` case the
  plane kept one id through the hold and past the flip after the signal
  ([`readiness-latch-imx8m-nano-evk-2026-12-25.md`](readiness-latch-imx8m-nano-evk-2026-12-25.md)).
- So the debugfs state cannot show that frame A stayed on screen during the hold. That claim rests on
  the harness's verdicts (no latch event for B in 5000 ms; B's flip only after the signal), as on the
  X2 page where no picture was taken either. No picture is claimed.

## Orphan check (observed 2026-12-25)

After both display runs, before the restore (no holder of `/dev/galcore` or `/dev/dri/*` at the time),
`sh scripts/galcore-orphan-ids.sh --command` on the logs of the fences run and the readiness-latch run
printed `drm-harness galcore-release` with the session's 27 ids (1618 to 1641, 1644 to 1646). Run on
the board at 00:30:45Z, every id answered `galcore_release signal_id=<id> result=failed step=signal
status=-19`, exit 1 (`orphan-check.txt`). So no galcore fence of the session was left pending.
Nothing needed releasing.

## End state (observed 2026-12-25, serial console only)

- `display-guard.sh restore <dir>/guard.state` at 00:30:57Z:

  ```
  DISPLAY-GUARD restored weston.service active
  restore_exit=0
  active
  ```

  `restored ... active` is unit state only (runbook §5), so it was checked by hand 5 s later
  (`guard-restore.txt`): `weston.service` `active`; weston, weston-keyboard and weston-desktop-shell
  running; weston and seatd hold `card1` and the weston processes hold `/dev/galcore` again, as before
  the session; no task in D state; plane 33 in the debugfs state scans a framebuffer `allocated by =
  weston` (1920x1080). No kill had been sent during a display run, so no release-before-restart
  ordering was needed.
- `end-state.txt` (00:31:18Z): work directory removed and `ls -a /tmp` equal to the listing before it
  was made (`board-tmp-*.txt`); no `drm-harness` process; same boot id; `lsmod` hash unchanged; 737
  kernel-log lines; `card1-HDMI-A-1` connected and enabled; `weston.service` `active`. The console's
  `stty echo` was put back.
- Nothing on the board was changed: no boot loader, U-Boot environment, kernel, device tree, module,
  package, tunable or service change; no reboot and no power cycle (the power switch was not used).

What this does not show: GPU completion (the fence is a user signal set from the CPU); the bad-fd
refusals (F3b did not reach them); two-layer behaviour (one plane); the picture on the screen (KVM
unavailable); which buffer LCDIF scanned out during the hold (debugfs shows committed state); a kill
during a display hold (item `q7-kill`).

## Evidence

Directory [`in-fence-imx8m-nano-evk-2026-12-25/`](in-fence-imx8m-nano-evk-2026-12-25/). It holds no
address, host name, serial number or credential; the board work directory is `<dir>`, the boot id
`<boot-id>`, and buffer addresses in the debugfs dumps are `<redacted>`.

| File | What |
| --- | --- |
| `build.txt`, `board-helpers.txt` | commit, toolchain, size, sha256 on host and board, console transfer; the two helper scripts |
| `source-facts.txt` | read-only board facts before the run |
| `fence-caps.txt` | `fence-caps` on `card1` and exit code |
| `preflight.txt` | the three recorded `fence-source-check` runs with `date -u` and exit codes |
| `orphan-release.txt` | the §7.3 kill -9 check (holder, kill, release by id, repeat) |
| `galcore-fence-records.txt` | every `galcore_fence` record and the `fence_cleanup` line |
| `guard-stop.txt`, `guard-restore.txt` | display-guard stop and restore, with the hand check after the restore |
| `run-output-fences.txt`, `harness-fences.log`, `trace-fences.log`, `dmesg-fences.txt` | the `fences` run: start/end and exit, harness log, trace, kernel-log count |
| `trace-check.txt`, `check-fence-order.txt` | trace-check on the board, fence order on the host |
| `plane-state-before.txt`, `plane-state-during-f1.txt`, `plane-state-after.txt`, `plane-state-samples.txt` | imx-drm debugfs state: before, inside the F1 hold, after; plane-33 samples |
| `orphan-check.txt` | the release-by-id check of the session's 27 ids |
| `board-tmp-before.txt`, `board-tmp-after.txt`, `end-state.txt` | `/tmp` before and after, end-state check |
