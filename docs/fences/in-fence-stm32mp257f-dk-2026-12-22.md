# `galcore` preflight and kill -9 orphan release on stm32mp257f-dk (STM32MP257F, galcore, stm32-display), observed 2026-12-22

Plan #481, item `stm32-galcore-preflight`, following §4, §7.2 and §7.3 of
[`vendor-fence-board-runbook.md`](vendor-fence-board-runbook.md). **This page is a preflight
only.** It opens `/dev/galcore` as the `galcore` fence source, runs the source's self-test, and
runs the kill -9 recovery test of runbook §7.3. It makes no display commit, does not open a DRM
card, takes no DRM master, uses no display-guard and leaves weston running. F1–F4 are not run
here: they belong to item `stm32-galcore-fences`, which extends this page (preflight section
below). This is portability evidence only: it claims nothing about M1, M2 or M3.

`galcore` is a Vivante user signal wrapped as a native fence, **not a producer** and not a GPU job
fence: the harness sets the signal itself from the CPU (`read from source`, design §0 and §5 of
[`vendor-gpu-fence-sources-design.md`](vendor-gpu-fence-sources-design.md)). A `release_ms`
below is the time from the harness's signal set to the fence reading signalled. It is not a GPU
completion time.

All board results are observed 2026-12-22 (board `date -u` 18:29Z to 18:30Z) over ssh as root,
on the running OpenSTLinux image with weston up, unless tagged otherwise.

**Short result (observed 2026-12-22).**

- `FENCE-SOURCE galcore reason=opened` in all three preflight runs, exit 0 each. Detected ABI
  `st-6.4.21` (in code `Abi::St6_4_21`; `VERSION` reply 6.4.21 build 1058597, `hw_type=2`), as
  design §5.3 expected. Self-test `release_ms` 0.041, 0.040 and 0.040.
- kill -9 test: a holder made two fences (`signal_id=167`, `168`) and was killed with SIGKILL
  during its hold. A second process, `drm-harness galcore-release --signal-id 167 --signal-id 168`
  (the command `scripts/galcore-orphan-ids.sh --command` printed from the holder's log), set both:
  `result=set`, exit 0. No reboot was needed.
- The kernel had **not** freed the two signal ids on the holder's exit: they were still in the
  driver's signal table about 10 s later, when the release set them (observed 2026-12-22). After
  the release the same ids were gone (`status=-19` on a repeat, the same answer as an id the
  harness had released and destroyed normally) (observed 2026-12-22). This is the same outcome as
  on the Armadillo-X2 the same day ([`in-fence-armadillo-x2-2026-12-22.md`](in-fence-armadillo-x2-2026-12-22.md)).
- No new galcore kernel line, no reboot (same boot id), no harness process left, weston's three
  `/dev/galcore` holders as found, `/tmp` as found.

Evidence directory: [`in-fence-stm32mp257f-dk-2026-12-22/`](in-fence-stm32mp257f-dk-2026-12-22/).
It holds no address, host name, serial number or credential. The board work directory's name is
replaced by `<dir>`.

| File | What |
| --- | --- |
| `build.txt` | commit, toolchain, size, sha256 on the host and on the board, host test runs |
| `source-facts.txt` | read-only board facts: kernel, image, `/dev/galcore` and `/dev/dri` modes, DRM driver, config symbols, `/dev/galcore` holders, weston service, kernel log length |
| `preflight.txt` | the three `fence-source-check` runs with `date -u` and exit codes, and a `--hold 2 --hold-ms 2000` control run that was not killed |
| `galcore-fence-records.txt` | every `galcore_fence point= signal_id=` record of the session |
| `orphan-release.txt` | the kill -9 test: holder log, fds, holders, kill, `/proc` check, the script's command, the release output, the repeat release and the negative control |
| `board-tmp-before.txt`, `board-tmp-after.txt`, `end-state.txt` | `ls -A /tmp` before and after (equal), and the end-state check |

## Build

- Commit `ea6b7fc6f8941120b65f955e2639f1ca7c982f79` (tip of `main` when the item started). Built
  with `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`:
  `toolchain: active, target: aarch64-unknown-linux-musl`, rustc 1.100.1, linked by `rust-lld`.
  The binary is static aarch64 musl, 2299952 bytes, sha256
  `c36f4205918e2962ef005aae5d8a5b06b82c78b51d30f314d23b2c7664359474`: the same bytes as the
  2026-12-22 Armadillo-X2 and AM62P preflight binaries (no harness source changed since). The
  sha256 was checked again on the board after the copy and was equal (observed 2026-12-22).
- `cargo test -p composition-fd` and `cargo test -p composition-drm-harness` passed on the host
  before the copy (observed 2026-12-22, host only, not a board result).

## Board facts (observed 2026-12-22)

- ST OpenSTLinux Weston 5.0.17 (`openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10`), kernel
  `6.6.129`, `aarch64`, systemd.
- `/dev/galcore` is `crw-rw-rw- root video 199,0` (`0666`), as on 2026-12-21 (design §5.5). The
  lease logs in as root, so the harness ran as root; a run as an unprivileged user was not tried
  (`not measured`). With mode `0666` no root should be needed (`inferred`).
- `card0` is bound to `stm32-display` (connector `HDMI-A-1`, connected). There is no render node.
- `/proc/config.gz`: `CONFIG_SYNC_FILE=y`, `# CONFIG_SW_SYNC is not set`.
- `/dev/galcore` holders before the session: `weston`, `weston-keyboard` and
  `weston-desktop-shell` (one fd each), `weston-graphical-session.service` active. These are
  other users of the driver-global signal table; the session touched only the ids its own
  `galcore_fence` records named (runbook §7.2).
- The kernel log was 638 lines at the start and 640 at the end. The two new lines (18:29:53Z,
  between the kill and the release) are from the network stack (`icmp: detected local route ...`,
  addresses withheld), not from galcore (observed 2026-12-22).
- galcore's debugfs was not read (runbook §1).

## Preflight (observed 2026-12-22)

The form used is `drm-harness fence-source-check --fence-source galcore`, three runs in a row as
root, with the display stack as found (weston up). This form opens no DRM card and commits nothing
(`read from source`, the command's `--help`). The output, verbatim, from `preflight.txt`
(each run also prints its `harness version=0.1.0 ...` header line first):

```
FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=st-6.4.21 version=6.4.21 build=1058597 hw_type=2 release_ms=0.041
fence_source_check source=galcore held=0 result=opened
exit=0

FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=st-6.4.21 version=6.4.21 build=1058597 hw_type=2 release_ms=0.040
fence_source_check source=galcore held=0 result=opened
exit=0

FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=st-6.4.21 version=6.4.21 build=1058597 hw_type=2 release_ms=0.040
fence_source_check source=galcore held=0 result=opened
exit=0
```

- ABI: `st-6.4.21` (in code, `Abi::St6_4_21`), not `galcore-abi-unknown` (observed 2026-12-22).
  The `VERSION` reply 6.4.21 build 1058597 matches design §5.3.
- Probe order: the source sends the NXP form (64-byte buffer) first and the ST form second
  (`read from source`, design §5.3). The ST build refused the NXP form with no kernel log line
  and no visible side effect: the kernel log stayed at 638 lines through all preflight runs, and
  weston kept running (observed 2026-12-22). That the refusal happens before dispatch is still
  `inferred` from the source, not measured directly.
- `hw_type=2`: the 3D hardware type answered `USER_SIGNAL`, so the 3D2D fallback was not needed
  (observed 2026-12-22; design §9 had it `not measured`).
- Self-test `release_ms`: 0.041, 0.040, 0.040 (observed 2026-12-22). Each is one user-signal set
  on the self-test's own signal, timed to the fence reading signalled (`read from source`,
  `tools/drm-harness/src/fence_source.rs`). It is a CPU signal-set time, not GPU completion:
  three samples of one path and no latency claim.
- No `fence_source ... hold_limit_ms=` line is printed by this form (observed 2026-12-22); galcore
  sets no hold limit (`read from source`).
- Opening `/dev/galcore` alongside weston's three holders did not disturb weston: the service was
  active and the process running at the end (observed 2026-12-22). Whether it caused a visible
  glitch on the screen is `not measured` (no picture device leased).

Control run, not killed (`--hold 2 --hold-ms 2000`, observed 2026-12-22), to show the normal
release path before the kill test:

```
FENCE-SOURCE galcore reason=opened
GALCORE-SOURCE abi=st-6.4.21 version=6.4.21 build=1058597 hw_type=2 release_ms=0.042
galcore_fence point=1 signal_id=163
galcore_fence point=2 signal_id=164
fence_hold held=2 hold_ms=2000 pid=2958
fence_cleanup signalled_to=2 result=ok
fence_source_check source=galcore held=2 result=released
exit=0
```

## kill -9 orphan release (runbook §7.3, observed 2026-12-22)

Both entry points exist on this commit: `drm-harness galcore-release` and
`scripts/galcore-orphan-ids.sh` (checked before the test).

1. **Holder.** `./drm-harness fence-source-check --fence-source galcore --hold 2 --hold-ms 60000
   > holder.log` in the background (`setsid nohup`), as root, at 18:29:43Z. Its log:

   ```
   FENCE-SOURCE galcore reason=opened
   GALCORE-SOURCE abi=st-6.4.21 version=6.4.21 build=1058597 hw_type=2 release_ms=0.043
   galcore_fence point=1 signal_id=167
   galcore_fence point=2 signal_id=168
   fence_hold held=2 hold_ms=60000 pid=2973
   ```

   During the hold, pid 2973 held fd 3 `/dev/galcore` and fds 4 and 5 `anon_inode:sync_file`;
   the other `/dev/galcore` holders were weston's three processes.
2. **kill -9.** `kill -9 2973` at 18:29:48Z, `kill_rc=0`. One second later `/proc/2973` was gone,
   no `drm-harness` process remained, the `/dev/galcore` holders were weston's three again, and the
   log had no line after `fence_hold` (no `fence_cleanup`: the harness's own release did not run).
3. **Ids from the log.** On the host, `sh scripts/galcore-orphan-ids.sh --command holder.log`
   printed `drm-harness galcore-release --signal-id 167 --signal-id 168` (rc 0). These are the
   holder's own ids from its `galcore_fence` records.
4. **Release by id from a second process** (18:29:58Z, about 10 s after the kill):

   ```
   galcore_release signal_id=167 result=set
   galcore_release signal_id=168 result=set
   exit=0
   ```

   The release succeeded on this board (observed 2026-12-22). No reboot was done or needed, and
   no galcore kernel line appeared.
5. **Repeat release and negative control** (18:30:00Z):

   ```
   galcore_release signal_id=167 result=failed step=signal status=-19
   galcore_release signal_id=168 result=failed step=signal status=-19
   exit=1
   galcore_release signal_id=163 result=failed step=signal status=-19
   exit=1
   ```

   Id 163 is from the control run, which the harness released and destroyed itself. So on this
   driver a set of an id that no longer exists fails with driver status `-19` (observed
   2026-12-22; the name of status `-19` was not read from source here). Caveat (`inferred`): with
   weston creating signals in the same table, an id freed by the harness could in principle be
   handed to weston later; the repeat and the control ran 2 s after the release and the driver
   answered `-19` for all three, so nothing of weston's was set.

What this says, and what it does not:

- **Did the kernel release the fences on process exit?** The signal ids were **not** freed on
  exit: a set of a freed id fails with `-19` (step 5), and the set of 167 and 168 after the kill
  succeeded (step 4) (observed 2026-12-22). That the fences stayed **unsignalled** until the
  release is `inferred`, not measured: no process kept a `sync_file` fd open across the kill
  (`fence-source-check` has no such mode), so the fence status itself was not read after the
  kill. The source reading of design §4.6/§5 (process teardown only drops a reference, nothing
  signals the fence) agrees with what was seen.
- After the set, the ids were freed (step 5) (observed 2026-12-22). That the set signalled the
  fences and dropped the last references, leaving nothing behind, is `inferred` from that.
- In this test the killed holder was the only holder of the two `sync_file`s. On a display run
  the DRM commit also holds the in-fence. Whether the release by id unblocks a stuck LTDC commit
  is `not measured`; the runbook's rule stands: never send SIGKILL to a harness during a display
  run.
- It says nothing about other ids, a release long after the kill, or a release while weston is
  stopped (`not measured`).

## Scenario verdicts

The fence scenarios were not run in this preflight, so all five are BLOCKED with that reason.
They are placeholders for item `stm32-galcore-fences` and are not display results.

```
VERDICT fence-hold BLOCKED not run: galcore preflight only, F1 belongs to item stm32-galcore-fences
VERDICT fence-signal BLOCKED not run: galcore preflight only, F2 belongs to item stm32-galcore-fences
VERDICT fence-error BLOCKED not run: galcore preflight only; galcore cannot error a fence (read from source), so F3a is expected to stay BLOCKED
VERDICT fence-badfd BLOCKED not run: galcore preflight only, F3b belongs to item stm32-galcore-fences
VERDICT fence-timeout BLOCKED not run: galcore preflight only, F4 belongs to item stm32-galcore-fences
```

`inferred`: with `reason=opened` and a working release by id, the `stm32-galcore-fences` run can
take `--fence-source galcore` on `stm32-display` (`card0` today) under display-guard, and F1, F2
and F4 can run as user-signal (software) results instead of BLOCKED `no fence source`. Whether
LTDC under `stm32-display` waits on these fences is `not measured`.

## End state (observed 2026-12-22, over ssh only)

- The board work directory was removed. `ls -A /tmp` after equals `ls -A /tmp` before
  (`board-tmp-*.txt`).
- No `drm-harness` process remained. The `/dev/galcore` holders were weston's three processes, as
  at the start. The only ids set by `galcore-release` were the session's own (167, 168, and the
  already-freed 163).
- weston as found: `weston-graphical-session.service` active and the `weston` process running.
- Nothing on the board was changed: no boot partition, eMMC, kernel, device-tree, module, tunable
  or service change, no reboot. The boot id was the same at the start and the end
  (`6c3081c6-…`); uptime 342.17 s at the start and 393.12 s at the end.
- The kernel log had 638 lines at the start and 640 at the end (two network-stack lines, no
  galcore line).
