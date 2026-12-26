# galcore ABI probe on armadillo-x2 (NXP galcore 6.4.11.p4), observed 2026-12-26

Plan #496, item `galcore-q8-boards`. It measures, on the Armadillo-X2, the board-build
`sizeof(gcsHAL_INTERFACE)` and the `hardwareType` that answers, for the Q8 row of
[open-questions.md](open-questions.md) that the design left `not measured`
([vendor-gpu-fence-sources-design.md](vendor-gpu-fence-sources-design.md) §4.3, §9). The predictions
it is compared with are §3 and §6 of [galcore-size-check-source.md](galcore-size-check-source.md).
The companion STM32 run is [galcore-abi-probe-stm32mp257f-dk-2026-12-26.md](galcore-abi-probe-stm32mp257f-dk-2026-12-26.md).
This is **portability evidence only**: it counts toward none of M1, M2 or M3.

All board results are observed 2026-12-26 (host date) over ssh as root, on the running Armadillo Base
OS (kernel 6.12.105-0-at, galcore built in, `/dev/galcore` `crw-------` root only). No GL client or
container was running. No reboot, U-Boot, kexec, module load, galcore debugfs, DRM master or commit.
The outputs are in [galcore-abi-probe-armadillo-x2-2026-12-26/](galcore-abi-probe-armadillo-x2-2026-12-26/).

## What ran

- Tool: `drm-harness galcore-abi-probe` ([README](../../tools/drm-harness/README.md)), the same binary
  as the STM32 run: commit `9ea3eead`, `scripts/cross-aarch64.sh --locked -p composition-drm-harness
  --bin drm-harness`, static aarch64 musl, 2511504 bytes, sha256 in `build.txt` (the same on the
  board after the copy). Copied under `/tmp` (a tmpfs here), removed after the runs.
- Three runs, each with the full `dmesg` read right before and right after it: `--checks refusal`,
  `--checks size-scan` (default `--max-size 512`, 57 sizes from 64), `--checks hw-type`.
- **Safety gate, NXP build** (source page §3.1: an input size below 12 leaves `devIndex` as stack
  garbage and indexes a 2-entry `devices[]`). Read before the run: `send_version_sized` refuses to send
  any size outside `VERSION_MIN_SIZE..=VERSION_MAX_SIZE` = 56..=4096
  (`crates/composition-fd/src/galcore.rs`), the NXP form is 64 bytes, `USER_SIGNAL` is always the
  64-byte form, and the scan starts at `GALCORE_SCAN_MIN` = 64
  (`tools/drm-harness/src/fence_source.rs`). `Device::call` gives the kernel the buffer's own length
  as both sizes. So the smallest size sent to this board was 64. The `status`/`id` sentinels were
  added on this branch before the run (see the STM32 page).

## Output, as printed

`refusal.out.txt` (exit 0; the refusal check is ST-only and never sends the ST form to this build):

```
galcore_abi_probe check=version form=nxp-6.4.11 size=64 ret=0 status=0 version=6.4.11 build=1190909
galcore_abi_probe check=version result=nxp-6.4.11
galcore_abi_probe check=refusal result=not-applicable abi=nxp-6.4.11
galcore_abi_probe result=done abi=nxp-6.4.11
```

`size-scan.out.txt` (exit 0; all 57 `size=` lines are in the file: 64 to 384 answered with
6.4.11 build 1190909, 392 to 512 `ret=-1 errno=25`):

```
galcore_abi_probe check=size-scan size=64 ret=0 status=0 version=6.4.11 build=1190909
galcore_abi_probe check=size-scan size=376 ret=0 status=0 version=6.4.11 build=1190909
galcore_abi_probe check=size-scan size=384 ret=0 status=0 version=6.4.11 build=1190909
galcore_abi_probe check=size-scan size=392 ret=-1 errno=25
galcore_abi_probe check=size-scan result=done sizes=57 accepted=64..=384 inference=upper-bound sizeof=384
galcore_abi_probe result=done abi=nxp-6.4.11
```

`hw-type.out.txt` (exit 0):

```
galcore_abi_probe check=hw-type hw_type=2 create=ok signal_id=93 destroy=ok
galcore_abi_probe check=hw-type hw_type=1 create=ok signal_id=94 destroy=ok
galcore_abi_probe check=hw-type result=answered answered=2 answering=2,1
galcore_abi_probe result=done abi=nxp-6.4.11
```

`dmesg.txt`: `dmesg | wc -l` was 424 before and 424 after each of the three runs, and the full
before/after reads were identical (no new line).

## Results

| Question | Result | Tag |
|---|---|---|
| Board-build `sizeof(gcsHAL_INTERFACE)` | **384**: every size from 64 to 384 accepted (41 sizes), every size from 392 to 512 refused, so the "any size up to the full struct" rule holds and the largest accepted size is the `sizeof` (an inference; sizes between 385 and 391 were not sent, and the struct has 8-byte alignment) | observed 2026-12-26; inferred (sizeof from the accepted range) |
| Errno of a size above the struct | **`ENOTTY` (25)** | observed 2026-12-26 |
| `hardwareType` that answers `USER_SIGNAL` `CREATE`/`DESTROY` | **2 (3D) and 1 (3D2D) both answered**, `status` and `id` written over the sentinels; the fence source's order picks 2 | observed 2026-12-26 |
| dmesg | no new line for the 16 refused sizes nor for any accepted call; by source page §3 a `DEBUG=1` build would log one line per refusal, so the built-in driver is not a `DEBUG=1` build | observed 2026-12-26 (no line); inferred (not `DEBUG=1`) |
| NXP-form refusal side effects | not applicable: this build accepts the NXP form | observed 2026-12-26 |

## Against the predictions of [galcore-size-check-source.md](galcore-size-check-source.md) §6

- Accepted up to 384, refused at 385 and above with `ENOTTY`: **as predicted** (384 is the design's
  host-compile value of §4.3, now matched on the board build to the 8-byte grid).
- `VERSION` answers 6.4.11 build 1190909 at every accepted size sent (64 to 384; the prediction is for 56 or more): **as predicted**.
- `USER_SIGNAL CREATE` accepted for `hardwareType` 1 and 2 with core 0: **as predicted**.
- Nothing here contradicts the source page or the design.

## Not measured here

- Sizes below 64 (deliberately not sent: the §3.1 hazard), sizes off the 8-byte grid, unequal input
  and output sizes, the ST form on this build (never sent, by the probe order), `hardwareType` 0 and
  3 to 5, `CHIP_INFO`, and anything about GPU job fences, the display, or M1 to M3.
