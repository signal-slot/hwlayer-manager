# `galcore` preflight and kill -9 orphan release on armadillo-x2 (i.MX 8M Plus, galcore, imx-drm), observed 2026-12-22

Plan #481, item `x2-galcore-preflight`, following §4, §7.1 and §7.3 of
[`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md). **This page is a preflight
only.** It opens `/dev/galcore` as the `galcore` fence source, runs the source's self-test, and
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

**Short result (observed 2026-12-22).**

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

The fence scenarios were not run in this preflight, so all five are BLOCKED with that reason.
They are placeholders for item `x2-galcore-fences` and are not display results.

```
VERDICT fence-hold BLOCKED not run: galcore preflight only, F1 belongs to item x2-galcore-fences
VERDICT fence-signal BLOCKED not run: galcore preflight only, F2 belongs to item x2-galcore-fences
VERDICT fence-error BLOCKED not run: galcore preflight only; galcore cannot error a fence (read from source), so F3a is expected to stay BLOCKED
VERDICT fence-badfd BLOCKED not run: galcore preflight only, F3b belongs to item x2-galcore-fences
VERDICT fence-timeout BLOCKED not run: galcore preflight only, F4 belongs to item x2-galcore-fences
```

`inferred`: with `reason=opened` as root and a working release by id, the `x2-galcore-fences` run
can take `--fence-source galcore` on `imx-drm` (`card1` today), and F1, F2 and F4 can run as
user-signal (software) results instead of BLOCKED `no fence source`. Whether LCDIF under `imx-drm`
waits on these fences is `not measured`.

## End state (observed 2026-12-22, over ssh only)

- The board work directory was removed. `ls /tmp` after equals `ls /tmp` before
  (`board-tmp-*.txt`).
- No `drm-harness` process and no `/dev/galcore` holder remained. The only ids set by
  `galcore-release` were the session's own (105, 106, and the already-freed 101).
- Nothing on the board was changed: no boot loader, U-Boot environment, kernel, device-tree,
  module, tunable or service change, no reboot. The boot id was the same at the start and the end
  (`b2f08ade-…`); uptime 666.53 s at the start and 726.71 s at the end.
- The kernel log had 424 lines at the start and at the end.
