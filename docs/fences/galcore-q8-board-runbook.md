# Runbook: measuring Q8's two not-measured galcore rows on the boards

Date: 2026-12-26. A procedure, not a result: no board was accessed to write it, and nothing here is
`observed`. It is for the later board item `galcore-q8-boards`. It measures the two `not measured` rows of
Q8 in [open-questions.md](open-questions.md):

- **Row A**: the board-build `sizeof(gcsHAL_INTERFACE)`, and the `hardwareType` that answers on the STM32.
- **Row B**: whether the ST build refuses the NXP-form `VERSION` call without side effects.

Sources: the Q8 section of [open-questions.md](open-questions.md); the source reading
[galcore-size-check-source.md](galcore-size-check-source.md) (cited as *SC* §n); the design
[vendor-gpu-fence-sources-design.md](vendor-gpu-fence-sources-design.md) §4.3, §5.3, §9; and
`drm-harness galcore-abi-probe` in `tools/drm-harness` (`src/main.rs`, `src/fence_source.rs`, `README.md`).
This page does not change the probe, the crates or `open-questions.md`; the board item fills the rows in.
Every result is portability evidence for the fence path, never M1, M2 or M3.

## 0. Rules for both boards

- **Board addresses, logins, keys and serials come from the lease environment** (the resources
  `stm32mp257f-dk` and `armadillo-x2`). Write none of them into a result page, a log you commit or a command
  you paste. Below, `$BOARD` stands for "the leased board's ssh target as the lease gives it".
- **Root is needed on the X2** (`/dev/galcore` is `0600`). On the STM32 use root too, for `dmesg`.
- The probe is read-only: it sends only `VERSION` and `USER_SIGNAL` `CREATE`/`DESTROY`, opens no DRM card,
  takes no DRM master and commits nothing. No compositor needs stopping. It still must not run while another
  harness run holds galcore signals.
- **Hazard (X2, NXP build): never send an input size below 12 bytes, and in practice none below 56.** The NXP
  `drv_ioctl` has no initialiser for its stack `gcsHAL_INTERFACE` and copies only `InputBufferSize` bytes
  (SC §3). Below 12 bytes `devIndex` (offset 8) is stack garbage, and `devices[]` has only 2 entries
  (`gcdDEVICE_COUNT`), so `devices[iface.devIndex]` can index outside the array and crash the kernel. 56 is
  the smallest size that covers the `VERSION` member (offset 40 plus 16). **The X2 scan starts at 56, never
  lower.** The harness enforces a floor of 64 (`GALCORE_SCAN_MIN`, the scan starts at 64 and `--max-size` is
  at least 64), which is above 56. There is no flag to lower it: do not patch one in and do not use any other
  tool (`ioctl` by hand, a script) to send smaller sizes on the X2.
- A scan on the X2 ends with `--max-size` as given; a size above the full struct is refused with `ENOTTY`
  (SC §3), which is harmless.
- Only the commands below. Do not read galcore debugfs `dump_trigger`, `mmu` or `load` (design, STM32
  survey §2.5).
- Keep each full output as a log of the run (host side, no addresses in it) and quote its `galcore_abi_probe`
  lines in the result page.

## 1. Build (host)

The board runs aarch64; build statically with the repository script (README "Build"):

```sh
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness
# the binary: target/aarch64-unknown-linux-musl/release/drm-harness
```

The script prints the executable path on stdout and may fetch a private rustup into
`${HWLAYER_XBUILD_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/hwlayer-manager/xbuild}` on its first run. It is the
same binary for both boards. Check the subcommand exists before copying: the host's own
`drm-harness galcore-abi-probe --help` (any build) prints the usage with `--checks` and `--max-size`.
Copy it to the board's `/tmp` with the lease's own scp/ssh settings (`scp <binary> "$BOARD":/tmp/`), and run
it on the board as `/tmp/drm-harness`.

Exit status of every probe run: 0 if the ABI is known and every check run passed; 1 if not; 2 on a usage
error. Record the status of each run.

## 2. STM32MP257F-DK (ST build, gcnano 6.4.21, expected `st-6.4.21`)

Expected from source (`inferred`, SC §6): the ST build accepts only `in = out = sizeof` and refuses all
other pairs with `ENOTTY`, the NXP form (64 bytes) included; `sizeof` is 376 (host compile).

1. **Baseline state** (on the board, root):

   ```sh
   dmesg > /tmp/dmesg.0            # whole log, to diff later
   dmesg | wc -l                   # N0
   ls /sys/module/galcore 2>&1; cat /sys/module/galcore/refcnt 2>&1   # see §4: only if present
   ```

2. **Row B first, alone, so the dmesg count is clean** (the size scan sends many refused sizes and would
   drown it):

   ```sh
   /tmp/drm-harness galcore-abi-probe --checks refusal
   dmesg | wc -l                   # N1
   dmesg > /tmp/dmesg.1
   ```

   This run sends the NXP form **twice**: once in the always-run `VERSION` probe and once between the
   `mark=dmesg-before-nxp-form` and `mark=dmesg-after-nxp-form` lines. So a build that logs one line per
   refusal adds 2 lines, not 1. Read the lines per §5.
3. **Default probe** (all checks, scan 64..=512 plus 376 and 384; the refusal runs again inside it):

   ```sh
   dmesg | wc -l                   # N2
   /tmp/drm-harness galcore-abi-probe
   dmesg | wc -l                   # N3
   ```

   The scan sends about 58 sizes, of which all but 376 should be refused. N3 − N2 tells whether the ST driver
   logs one line per refused size (not yet measured; SC §2.3 says only a `DEBUG=1` module does).
4. **Size scan with an explicit range.** The default 512 already covers 376 and 384. To show the upper side is
   closed and to rule out an `open-ended` result, also run once with a wider range (a multiple of 8, at most
   4096):

   ```sh
   /tmp/drm-harness galcore-abi-probe --checks size-scan --max-size 1024
   ```

   If the scan ends `inference=open-ended`, rerun with a larger `--max-size` (up to 4096) until it does not.
5. **`hardwareType` report:**

   ```sh
   /tmp/drm-harness galcore-abi-probe --checks hw-type
   ```

6. **After state and re-check:**

   ```sh
   /tmp/drm-harness galcore-abi-probe            # default probe again
   dmesg > /tmp/dmesg.2
   ```

   Then the checks of §4 (diff of `/tmp/dmesg.0`, `.1`, `.2`; the last default probe must answer as the
   one in step 3).
7. Bring the result logs and the three dmesg files back to the host, without addresses, and remove the
   binary and files from `/tmp` of the board.

## 3. Armadillo-X2 (NXP build, galcore 6.4.11.p4 built in, expected `nxp-6.4.11`)

Expected from source (`inferred`, SC §6): every size from the safe floor up to the full struct is accepted,
for input and output independently, and sizes above it are refused with `ENOTTY`; the accepted maximum is
384 if the design's host compile holds. `VERSION` fills the version words only when `OutputBufferSize >= 56`.
The ST form is never sent to the X2 by this probe (`refusal` is `not-applicable` there).

Use the idle X2 (resource `armadillo-x2`; `kvm-armadillo-x2` only if the board needs a console). The device is
root-only. The hazard of §0 applies to every command in this section: **the scan starts at 56, never lower**;
the harness's own start is 64.

1. **Baseline state** (on the board, as root):

   ```sh
   dmesg > /tmp/dmesg.0
   dmesg | wc -l                   # N0
   ```

   The galcore driver is built into the kernel, so there is no `/sys/module/galcore` module directory to
   expect (check, see §4).
2. **Default probe:**

   ```sh
   /tmp/drm-harness galcore-abi-probe
   ```

   It runs the `VERSION` probe (NXP form, 64 bytes), then `refusal` (`result=not-applicable`), the size scan
   64..=512 plus 376 and 384, and `hw-type`. Every size it sends is at least 64.
3. **Size scan with its range.** Name the range explicitly; the highest useful value is above the
   expected 384 so the refusal above the full struct is seen:

   ```sh
   /tmp/drm-harness galcore-abi-probe --checks size-scan --max-size 512
   ```

   Expect `inference=upper-bound sizeof=<n>`. If it ends `open-ended`, rerun with a larger `--max-size`.
4. **`hardwareType` report:**

   ```sh
   /tmp/drm-harness galcore-abi-probe --checks hw-type
   ```

5. **After state and re-check:**

   ```sh
   dmesg > /tmp/dmesg.1
   dmesg | wc -l                   # N1
   /tmp/drm-harness galcore-abi-probe            # default probe again
   ```

   Then the checks of §4.
6. The refusal check (Row B) is **not run on the X2**: the ST build is not there. Its Q8 row stays an STM32
   measurement.

## 4. Checking for side effects

Do all of these on the STM32 (they are the Row B evidence) and the dmesg and re-probe ones on the X2 too.

1. **dmesg before and after**: counts `N0`, `N1`, `N2`, `N3` as numbered above and `diff /tmp/dmesg.0
   /tmp/dmesg.1` for the refusal-only run. A ring buffer that wraps can hide lines: if `dmesg | wc -l`
   shrinks, say so and use the timestamps instead. Record every new line verbatim. Expected without
   `DEBUG=1`: no new galcore line (SC §2.3). With `DEBUG=1` expect one `gcmkONERROR: status=-1(...) @
   drv_ioctl(655)` `KERN_ERR` line per refused call, i.e. 2 in the refusal-only run (SC §2.3). Any line
   mentioning the GPU, a clock, a power domain, a reset or a fault that is not that one is a finding: write it
   up as such and do not call the refusal side-effect free.
2. **A default probe again afterwards must answer as before.** The last `galcore-abi-probe` run's
   `check=version result=...`, `version=...`, `build=...` and `check=hw-type result=answered answered=...
   answering=...` lines must equal those of the first default run. A different line is a side effect.
3. **The probe's own check** (STM32): the `check=refusal` line (§5) already compares the two ST replies and
   asks that the fd still answers (`same_reply=yes usable=yes`). It sees one fd only; the repeat probe in 2
   is a fresh open, which covers the driver's per-open state.
4. **galcore's state under /sys or /proc: none is named by the source.** The source reading (SC §2.3) finds no
   state of the refused call outside the log: no lock, refcount, process database entry, power-up or
   clock enable before the size check; the first driver-state store (`data->devIndex`) is after it. The
   reading and the design name **no `/sys` or `/proc` file** for galcore; the only galcore state named is
   debugfs, whose `dump_trigger`, `mmu` and `load` entries must not be read. So there is nothing to compare
   there by the source. The generic checks, which are not from the source and are `observed` only if you
   record them: on the STM32 (a module) `ls /sys/module/galcore` and `cat /sys/module/galcore/refcnt` before
   and after (the harness's fd is closed after each run, so `refcnt` must return to its baseline value),
   and `grep galcore /proc/interrupts` counts do not need to match (the GPU is idle, a change alone is no
   evidence). If a file does not exist, write "not present" and do not guess a path. Write nothing
   about a debugfs read.

## 5. What each output line means for the two Q8 rows

All lines start `galcore_abi_probe`.

| Line | Meaning | Feeds |
|---|---|---|
| `check=version form=<abi> size=<n> ret=-1 errno=<e>` | one `VERSION` form sent and refused. On the STM32 the first line is the NXP form (`size=64`) with `errno=25` (`ENOTTY`) expected (SC §2.1). | Row B (refused, and the errno) |
| `check=version form=<abi> size=<n> ret=0 status=<s> version=<maj.min.patch> build=<b>` | a form that was accepted. X2: NXP form, 6.4.11 build 1190909. STM32: the ST form (`size=376`), 6.4.21 build 1058597. | which ABI; whether the ST build's size equals what was sent |
| `check=version result=<nxp-6.4.11\|st-6.4.21\|abi-unknown>` | the ABI found. `abi-unknown` ends the probe with nothing more sent; report it and stop. | context for both rows |
| `check=refusal step=st-before`, `step=nxp-form` (between the two `mark=` lines), `step=st-after` | the ST form, the NXP form, the ST form again. The marks are for correlating with dmesg by hand: the harness does not read the log. | Row B |
| `check=refusal result=no-side-effect refused=yes same_reply=yes usable=yes` | the NXP form was refused, the two ST replies are identical and the fd still answers: **no side effect visible to the harness**. Row B is `observed` only with §4 1 and 2 agreeing (no new dmesg line, or the expected debug lines only; repeat probe unchanged). | Row B: the answer |
| `result=side-effect` | the refused call changed the next reply or the fd's usability. Record all three fields: Row B is "refuses with a side effect". | Row B |
| `result=not-refused` | the ST build accepted the NXP form (`refused=no`): `gcdIGNORE_DRIVER_VERSIONS_MISMATCH` or another build option (SC §2). Row B is then "does not refuse"; stop and report. | Row B |
| `check=refusal result=not-applicable` | NXP build (the X2): no refusal check. | none |
| `check=size-scan size=<n> ret=... ` | one `VERSION` size tried; `ret=0` accepted, `ret=-1 errno=25` refused. On the NXP build the version words are read only if the size is at least 56. | Row A |
| `check=size-scan result=done sizes=<count> accepted=<runs> inference=exact sizeof=<n>` | one size only accepted: the ST rule. **`sizeof` is that size**: STM32 expected 376. | Row A on the STM32: the board-build `sizeof` is an inference from the accepted sizes, not a reading of the struct, so tag it `observed` for the accepted size and `inferred` for "equals `sizeof`". |
| `... inference=upper-bound sizeof=<n>` | every size from the first up to `n` accepted, none above: the NXP rule. `n` is the board-build `sizeof` (X2 expected 384 = 376 + 8). | Row A on the X2 (an extra, the Q8 row asks for the STM32, but the X2 is the check of the NXP rule) |
| `... inference=open-ended` | accepted up to the last size: rerun with a larger `--max-size`. No answer yet. | Row A |
| `... inference=irregular` / `none` | no clean rule: record the accepted sizes verbatim, do not give a `sizeof`. | Row A |
| `check=hw-type hw_type=<n> create=ok signal_id=<id> destroy=ok` | `USER_SIGNAL CREATE`/`DESTROY` accepted with that `hardwareType`. A `create=failed step=create` line gives `status=<s>` or `errno=<e>`. Types 2 (3D) then 1 (3D2D) are tried, both always. | Row A, the `hardwareType` part |
| `check=hw-type result=answered answered=<n> answering=<list>` | `answered` is the type the fence source would pick; `answering` is every type that created and destroyed. **This is the `hardwareType` that answers on the STM32.** Expect 2 (and possibly 1) from the source (SC §4: 1 to 5 are accepted at core 0). | Row A |
| `check=hw-type result=none` | neither type answered: the fence source cannot be used; record it. | Row A |
| `galcore_abi_probe result=done abi=<abi>` | all checks run passed. | |
| `galcore_abi_probe result=failed abi=<abi>` | a check failed (side effect, no type answered, a destroy failed): read the line before. | |
| `galcore_abi_probe result=open-failed errno=<e>` | the device did not open (X2 without root: `13`). Nothing was sent. | |

A note on `hw_type=2` in the earlier fence-source runs: `VERSION` answers for any `hardwareType` (SC §4), so
those `hw_type=2` values were what the harness sent; only the `check=hw-type` lines show that `USER_SIGNAL`
`CREATE` was accepted with that type.

## 6. What to write into Q8, and what stays open

- Row B, STM32 (after §4 agrees with §5): "refused with `ENOTTY`, no change in the next reply, no dmesg
  line" (or the lines observed, and whether the module logs on refusal), with counts N0..N3 and the date.
  Say whether the ST driver logs one line per refused size (N3 − N2), which was `not measured`.
- Row A, STM32: the accepted size and the `hardwareType` list, tagged as in §5. If the scan says
  `exact sizeof=376` and the `hw-type` line answers 2, the design's `inferred` offsets (§5.3) have their first
  board support; say so with the date.
- Whatever the X2 gives (`upper-bound`, accepted maximum, `hw-type`) goes in as an extra, tagged `observed`
  with the date and the "scan from 64, never lower than 56" note.
- Not measured by this runbook, and to stay `not measured`: whether the module was built with `DEBUG=1`
  or with `gcdIGNORE_DRIVER_VERSIONS_MISMATCH` beyond what the dmesg lines and the refusal result show; the
  offsets inside the struct (only sizes are scanned); anything about GPU job completion.
- Before the task ends, nothing on either board is left changed: the probe loads and writes nothing, and the
  binary and the temporary files are removed. (The Verdin AM62P is not used here, so its Torizon rule does
  not apply.)
