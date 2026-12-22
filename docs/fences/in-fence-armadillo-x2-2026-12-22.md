# `galcore` preflight and kill -9 orphan release on armadillo-x2 (i.MX 8M Plus, galcore, imx-drm), observed 2026-12-22

Plan #481, items `x2-galcore-preflight` and `x2-galcore-fences`, following §4, §5, §7.1 and §7.3
of [`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md). **The first part of this page
is a preflight** (below, up to the end state of the preflight); the F1–F4 run of item
`x2-galcore-fences` is the section "F1–F4 run" at the end, and its verdicts replace the preflight
placeholders. The preflight opens `/dev/galcore` as the `galcore` fence source, runs the source's self-test, and
runs the kill -9 recovery test of runbook §7.3. It makes no display commit, does not open a DRM
card, takes no DRM master and uses no display-guard. F1–F4 are not run here: they belong to item
`x2-galcore-fences`, which extends this page (preflight section below).
This is portability evidence only: it claims nothing about M1, M2 or M3.

`galcore` is a Vivante user signal wrapped as a native fence, **not a producer** and not a GPU job
fence: the harness sets the signal itself from the CPU (`read from source`, design §0 and §4 of
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md)). A `release_ms`
below is the time from the harness's signal set to the fence reading signalled. It is not a GPU
completion time.

All board results are observed 2026-12-22 (board `date -u` 22:57Z to 22:58Z) over ssh as root,
on the running Armadillo Base OS, unless tagged otherwise.

**Short result (observed 2026-12-22).** F1–F4 under `galcore` (last section): F1, F2, F3b and F4 FAIL in the harness's two-layer frame planning (`imx-drm` has one plane per CRTC), before any fence was attached; F3a BLOCKED; nothing PASSed. Preflight:

- `FENCE-SOURCE galcore reason=opened` in all three preflight runs, exit 0 each. Detected ABI
  `nxp-6.4.11` (`VERSION` reply 6.4.11 build 1190909, `hw_type=2`), as design §4.2 expected.
  Self-test `release_ms` 0.029, 0.030 and 0.029.
- kill -9 test: a holder made two fences (`signal_id=105`, `106`) and was killed with SIGKILL
  during its hold. A second process, `drm-harness galcore-release --signal-id 105 --signal-id 106`
  (the command `scripts/galcore-orphan-ids.sh --command` printed from the holder's log), set both:
  `result=set`, exit 0. No reboot was needed.
- The kernel had **not** freed the two signal ids on the holder's exit: they were still in the
  driver's signal table about 7 s later, when the release set them (observed 2026-12-22). After
  the release the same ids were gone (`status=-19` on a repeat, the same answer as an id the
  harness had released and destroyed normally) (observed 2026-12-22).
- No new kernel line, no reboot (same boot id), no harness process or `/dev/galcore` holder
  left, `/tmp` as found.

Evidence directory: [`in-fence-armadillo-x2-2026-12-22/`](in-fence-armadillo-x2-2026-12-22/).
It holds no address, host name, serial number or credential. The board work directory's name is
replaced by `<dir>`.

| File | What |
| --- | --- |
| `build.txt` | commit, toolchain, size, sha256 on the host and on the board, host test runs |
| `source-facts.txt` | read-only board facts: kernel, `/dev/galcore` and `/dev/dri` modes, DRM drivers, config symbols, `/dev/galcore` holders, services, kernel log length |
| `preflight.txt` | the three `fence-source-check` runs with `date -u` and exit codes, and a `--hold 2 --hold-ms 2000` control run that was not killed |
| `galcore-fence-records.txt` | every `galcore_fence point= signal_id=` record of the session |
| `orphan-release.txt` | the kill -9 test: holder log, fds, kill, `/proc` check, the script's command, the release output, the repeat release and the negative control |
| `board-tmp-before.txt`, `board-tmp-after.txt`, `end-state.txt` | `ls /tmp` before and after (equal), and the end-state check |

## Build

- Commit `9e72be71b9cd7883a5d08c1e65fc77bdf05b92d1` (tip of `main` when the item started). Built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`:
  `toolchain: rustup, target: aarch64-unknown-linux-musl`, rustc 1.100.1, linked by `rust-lld`.
  The binary is static aarch64 musl, 2299952 bytes, sha256
  `c36f4205918e2962ef005aae5d8a5b06b82c78b51d30f314d23b2c7664359474` (the same bytes as the
  2026-12-22 AM62P preflight's binary; no harness source changed between the two commits). The
  sha256 was checked again on the board after the copy and was equal (observed 2026-12-22).
- `cargo test -p composition-fd` and `cargo test -p composition-drm-harness` passed on the host
  before the copy (observed 2026-12-22, host only, not a board result).

## Board facts (observed 2026-12-22)

- Armadillo Base OS on Alpine 3.24.1, kernel `6.12.105-0-at`, `aarch64`, OpenRC.
- `/dev/galcore` is `crw------- root root 199,0`: root only, as on 2026-12-21 (design §4.1). The
  harness ran as root. A non-root run was not tried (`not measured`; the lease logs in as root).
- `card0` is bound to `galcore` and `card1` to `imx-drm` (connectors `HDMI-A-1`, `LVDS-1`).
- `/proc/config.gz`: `CONFIG_SYNC_FILE=y`, no `CONFIG_SW_SYNC` line.
- No process held `/dev/galcore` before the session (`/proc/*/fd`), and no compositor process was
  running (none matched weston, sway, cage, X or a GL client). So the harness was the only galcore
  client throughout.
- The kernel log was 424 lines at the start and 424 at the end: no new line in the session.
- galcore's debugfs was not read (runbook §1).

## Preflight (observed 2026-12-22)

The form used is `drm-harness fence-source-check --fence-source galcore`, three runs in a row as
root, with the display stack as found. This form opens no DRM card and commits nothing
(`read from source`, the command's `--help`). The output, verbatim, from `preflight.txt`:

```
FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.029
fence_source_check source=galcore held=0 result=opened
exit=0

FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.030
fence_source_check source=galcore held=0 result=opened
exit=0

FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.029
fence_source_check source=galcore held=0 result=opened
exit=0
```

- ABI: `nxp-6.4.11` (in code, `Abi::Nxp6_4_11`), detected on the first probe form, not
  `galcore-abi-unknown` (observed 2026-12-22). The `VERSION` reply 6.4.11 build 1190909 matches
  design §4.2.
- `hw_type=2`: the 3D hardware type answered `USER_SIGNAL` with the header values of design §4.3,
  which the design had left `inferred` (observed 2026-12-22).
- Self-test `release_ms`: 0.029, 0.030, 0.029 (observed 2026-12-22). Each is one user-signal set
  on the self-test's own signal, timed to the fence reading signalled (`read from source`,
  `tools/drm-harness/src/fence_source.rs`). It is a CPU signal-set time, not GPU completion: three
  samples of one path and no latency claim.
- No `fence_source ... hold_limit_ms=` line is printed by this form (observed 2026-12-22); galcore
  sets no hold limit (`read from source`).

Control run, not killed (`--hold 2 --hold-ms 2000`, observed 2026-12-22), to show the normal
release path before the kill test:

```
FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.029
galcore_fence point=1 signal_id=101
galcore_fence point=2 signal_id=102
fence_hold held=2 hold_ms=2000 pid=2232
fence_cleanup signalled_to=2 result=ok
fence_source_check source=galcore held=2 result=released
exit=0
```

## kill -9 orphan release (runbook §7.3, observed 2026-12-22)

Both entry points exist on this commit: `drm-harness galcore-release` and
`scripts/galcore-orphan-ids.sh` (checked before the test).

1. **Holder.** `./drm-harness fence-source-check --fence-source galcore --hold 2 --hold-ms 60000
   > holder.log` in the background, as root. Its log:

   ```
   FENCE-SOURCE galcore reason=opened
   GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.029
   galcore_fence point=1 signal_id=105
   galcore_fence point=2 signal_id=106
   fence_hold held=2 hold_ms=60000 pid=2243
   ```

   During the hold, pid 2243 was the only `/dev/galcore` holder, with fd 3 `/dev/galcore` and fds
   4 and 5 `anon_inode:sync_file`.
2. **kill -9.** `kill -9 2243` at 22:58:08Z, `kill_rc=0`. One second later `/proc/2243` was gone,
   no `drm-harness` process and no `/dev/galcore` holder remained, and the log had no line after
   `fence_hold` (no `fence_cleanup`: the harness's own release did not run). No new kernel line.
3. **Ids from the log.** On the host, `sh scripts/galcore-orphan-ids.sh --command holder.log`
   printed `drm-harness galcore-release --signal-id 105 --signal-id 106` (rc 0). These are the
   holder's own ids; no other galcore client existed.
4. **Release by id from a second process** (22:58:15Z, about 7 s after the kill):

   ```
   galcore_release signal_id=105 result=set
   galcore_release signal_id=106 result=set
   exit=0
   ```

   The release succeeded on this board (observed 2026-12-22). No reboot was done or needed, and
   no new kernel line appeared.
5. **Repeat release and negative control** (22:58:29Z):

   ```
   galcore_release signal_id=105 result=failed step=signal status=-19
   galcore_release signal_id=106 result=failed step=signal status=-19
   exit=1
   galcore_release signal_id=101 result=failed step=signal status=-19
   exit=1
   ```

   Id 101 is from the control run, which the harness released and destroyed itself. So on this
   driver a set of an id that no longer exists fails with driver status `-19` (observed
   2026-12-22; the name of status `-19` was not read from source here).

What this says, and what it does not:

- **Did the kernel release the fences on process exit?** The signal ids were **not** freed on
  exit: a set of a freed id fails with `-19` (step 5), and the set of 105 and 106 after the kill
  succeeded (step 4) (observed 2026-12-22). That the fences stayed **unsignalled** until the
  release is `inferred`, not measured: no process kept a `sync_file` fd open across the kill
  (`fence-source-check` has no such mode), so the fence status itself was not read after the
  kill. The source reading of design §4.6 (process teardown only drops a reference, nothing
  signals the fence) agrees with what was seen.
- After the set, the ids were freed (step 5) (observed 2026-12-22). That the set signalled the
  fences and dropped the last references, leaving nothing behind, is `inferred` from that.
- In this test the killed holder was the only holder of the two `sync_file`s. On a display run
  the DRM commit also holds the in-fence. Whether the release by id unblocks a stuck commit is
  `not measured`; the runbook's rule stands: never send SIGKILL to a harness during a display run.
- It says nothing about other ids, other boards (the STM32's ST 6.4.21 build), or a release long
  after the kill (`not measured`).

## Scenario verdicts

Every VERDICT and SUMMARY line, verbatim from the `fences` run of the section "F1–F4 run"
(`harness-fences.log`, observed 2026-12-22). The preflight placeholders are replaced.

```
VERDICT fence-hold FAIL validate: Plan(NoPlane { layer: 1, reasons: OUTPUT | IN_USE })
VERDICT fence-signal FAIL validate: Plan(NoPlane { layer: 1, reasons: OUTPUT | IN_USE })
VERDICT fence-error BLOCKED no fence source that can signal an error
VERDICT fence-badfd FAIL validate: Plan(NoPlane { layer: 1, reasons: OUTPUT | IN_USE })
VERDICT fence-timeout FAIL validate: Plan(NoPlane { layer: 1, reasons: OUTPUT | IN_USE })
SUMMARY passed=0 failed=4 blocked=1
```

F1, F2, F3b and F4 are FAIL **before any fence is attached**, in the harness's own frame planning:
the harness's frames use two layers and the `imx-drm` output has one plane (see the next section).
These FAILs are not a result about `galcore`, `LCDIF` or `IN_FENCE_FD` (inferred from the log: no
commit was made). F3a is BLOCKED as expected. No scenario PASSed.

## F1–F4 run (item `x2-galcore-fences`, observed 2026-12-22)

`galcore` is a Vivante user signal wrapped as a native fence, **not a producer** and not a GPU job
fence (`read from source`). Any PASS here would have been a user-signal (software) result about
the display driver's in-fence handling, not GPU completion. There was no PASS. This is
**portability evidence only**; it counts toward none of M1, M2 or M3.

Commit `ea6b7fc6f8941120b65f955e2639f1ca7c982f79`, built with `scripts/cross-aarch64.sh --locked -p
composition-drm-harness --bin drm-harness`: 2299952 bytes, sha256
`c36f4205918e2962ef005aae5d8a5b06b82c78b51d30f314d23b2c7664359474`, equal on the host and on the
board after the copy (observed 2026-12-22; the same bytes as the preflight's binary). Board `date
-u` 23:32:09Z to 23:32:44Z, root over ssh, in one `mktemp -d` work directory (`<dir>`) under `/tmp`.

Preflight result used: the orphan release by id worked on this board (above), so the F1–F4 run was
allowed (runbook §7). No `kill -9` was sent in this run.

Board state before (observed 2026-12-22): `card1` is `imx-drm`, `card0` is `galcore`; `HDMI-A-1`
`connected` at 1920x1080 (the NanoKVM sink; on 2026-12-12 both connectors were `disconnected`) and
`LVDS-1` `disconnected`; no compositor and no `weston`, sway, cage or X process; no holder of
`/dev/galcore` or `/dev/dri/card*`; services as in the preflight (OpenRC, no display service).
`fence-caps` on `card1` (exit 0, `fence-caps.txt`): planes 32 and 35 `IN_FENCE_FD yes`, CRTCs 34 and
37 `OUT_FENCE_PTR yes`, as on 2026-12-12.

Command (inside display-guard, state file under `/tmp`):

```
./display-guard.sh run --drm-master <dir>/guard-fences.state -- \
  ./drm-harness --device /dev/dri/card1 --connector HDMI-A-1 --profile generic \
  --fence-source galcore --hold-ms 5000 --trace <dir>/trace-fences.log fences
```

Exit 1 (four FAIL, one BLOCKED), observed 2026-12-22. Harness lines (`harness-fences.log`):

```
DISPLAY-GUARD no-systemd: units not managed
FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=nxp-6.4.11 version=6.4.11 build=1190909 hw_type=2 release_ms=0.027
session scenario=fences source=master device=/dev/dri/card1 driver=imx-drm master=yes profile=generic producers=local
output index=0 id=37 connector=HDMI-A-1 width=1920 height=1080 refresh_mhz=60000 mode=1920x1080 vrefresh=60 clock_khz=148500 selected=yes
plane id=35 kind=primary zpos=fixed:0 on_output=yes ...
plane id=32 kind=primary zpos=fixed:0 on_output=no ...
galcore_fence point=1 signal_id=112
fence_cleanup signalled_to=1 result=ok
```

- **Why F1, F2, F3b, F4 FAIL (observed 2026-12-22).** The output has two planes in the harness's
  list, but only plane 35 (`kind=primary`, `on_output=yes`) can drive `HDMI-A-1`'s CRTC; plane 32
  belongs to the other CRTC (`on_output=no`). The fenced frames A and B have two layers
  (`layers=2` in the trace), so the planner refused them: `result=plan.no_plane layer=1
  reasons=0x401` (OUTPUT | IN_USE) four times (`trace-fences.log`). `LCDIF` has one plane per CRTC
  and no overlay (read from the `plane` lines). The harness has no one-layer form of these
  scenarios on this commit (read from `--help`: the scenarios and options list no layer count), so
  the in-fence property was never set and no commit was made (`trace-check`: `validate 4`,
  `commit 0`).
- **galcore side (observed 2026-12-22).** The source opened and its self-test passed
  (`release_ms=0.027`, in the range of the preflight's 0.029 to 0.030). One `galcore_fence` record
  was printed (`signal_id=112`, printed just before the F3a line; that it comes from F3a's source check is inferred from the log order) and `fence_cleanup signalled_to=1
  result=ok` released it: nothing was left orphaned. No `galcore_fence` record exists for F1, F2
  or F4 because they never reached fence creation.
- **F3a** BLOCKED as expected (`read from source`: `galcore` cannot signal an error; the preflight
  said so).
- **F3b** needs no fence source, but the harness builds frame A first, which hit the same planner
  refusal; the bad-fd refusals were not tried (not measured on this board).
- **What would unblock F1/F2/F4 (inferred, not done).** A harness frame with one layer, or a board
  with an overlay plane on the CRTC. Both are code or hardware changes outside this item; the
  planner reason is the engine's, so the engine's frame model, not `galcore`, is the limit. No
  code was changed here.
- `display-guard`: `DISPLAY-GUARD no-systemd: units not managed` before and after (the board
  runs OpenRC; nothing to stop or restore).
- `trace-check` on the board (`trace-check.txt`, exit 0): `lines 5`, `hdr 1`, `validate 4`, every
  other count 0. `scripts/check-fence-order.sh` on the host (`check-fence-order.txt`): exit 1,
  `no FENCE-SIGNAL line`, `total=0`: there was no signal to order, so this is "not applicable", not a
  violation.
- Kernel log: 424 lines before and after, no new line (`dmesg-fences.txt`).
- Screen: one KVM still after the run (`kvm-after-run-fbcon.jpg`, observed 2026-12-22): the kernel
  console (fbcon) text of the board's boot log on the HDMI output. No harness frame was ever
  committed, so there is no frame A or B picture. A `fence-hold` run for stills was not made: it
  would hit the same planner refusal (inferred).

Not measured: whether LCDIF under `imx-drm` waits on a `galcore` fence (F1, F2, F4 did not run);
the bad-fd refusals on this board with this harness; non-root use.

## End state of the F1–F4 run (observed 2026-12-22, over ssh only)

`end-state.txt`: work directory removed and `/tmp` as before; no `drm-harness` process and no
holder of `/dev/galcore` or the DRM cards; same boot id and no reboot; 424 kernel-log lines before
and after; `HDMI-A-1` `connected` and `enabled` as before; no display service existed to restore
(display-guard `no-systemd`), and the fbcon console is what the KVM shows. Board `date -u` 23:32:44Z.

## End state of the preflight (observed 2026-12-22, over ssh only)

- The board work directory was removed. `ls /tmp` after equals `ls /tmp` before
  (`board-tmp-*.txt`).
- No `drm-harness` process and no `/dev/galcore` holder remained. The only ids set by
  `galcore-release` were the session's own (105, 106, and the already-freed 101).
- Nothing on the board was changed: no boot loader, U-Boot environment, kernel, device-tree,
  module, tunable or service change, no reboot. The boot id was the same at the start and the end
  (`b2f08ade-…`); uptime 666.53 s at the start and 726.71 s at the end.
- The kernel log had 424 lines at the start and at the end.
