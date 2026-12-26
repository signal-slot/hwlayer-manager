# galcore ABI probe on stm32mp257f-dk (ST galcore 6.4.21), observed 2026-12-26

Plan #496, item `galcore-q8-boards`. It measures the two `not measured` rows of Q8 in
[open-questions.md](open-questions.md) on the STM32MP257F-DK: the board-build
`sizeof(gcsHAL_INTERFACE)` with the `hardwareType` that answers, and whether the ST build refuses the
NXP-form `VERSION` call without side effects. The predictions it is compared with are §6 and §2.3 of
[galcore-size-check-source.md](galcore-size-check-source.md); the design is
[vendor-gpu-fence-sources-design.md](vendor-gpu-fence-sources-design.md) §5.3 and §9. This is
**portability evidence only**: it counts toward none of M1, M2 or M3.

All board results are observed 2026-12-26 (host date) over ssh as root, on the running OpenSTLinux
image (kernel 6.6.129, `/dev/galcore` `crw-rw-rw-`), with weston running before and after (same pid).
No reboot, flash, module load, galcore debugfs, DRM master or commit. The outputs are in
[galcore-abi-probe-stm32mp257f-dk-2026-12-26/](galcore-abi-probe-stm32mp257f-dk-2026-12-26/).

## What ran

- Tool: `drm-harness galcore-abi-probe` ([README](../../tools/drm-harness/README.md)), built from
  this branch's commit `9ea3eead` (the probe of item `galcore-probe` plus the sentinel fix below) with
  `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`: static aarch64
  musl, 2511504 bytes, sha256 `3fe69e00…46b5` (full value in `build.txt`; the same on the board after
  the copy). Copied under `/tmp`, removed after the runs.
- Three runs, each with the full `dmesg` read right before and right after it:
  `--checks refusal` (alone, as the README asks, so the size scan's refused calls do not mix in),
  `--checks size-scan` (default `--max-size 512`: 64 to 512 in steps of 8 plus 376 and 384, 57
  sizes), `--checks hw-type`.
- Safety gate (read before the run): every `VERSION` buffer is at least 56 bytes
  (`VERSION_MIN_SIZE`, `crates/composition-fd/src/galcore.rs`, checked in `send_version_sized`); the
  NXP form is 64 bytes and the scan starts at 64 (`GALCORE_SCAN_MIN`,
  `tools/drm-harness/src/fence_source.rs`). The merged probe sent `status = 0` and `id = 0`, which
  cannot tell a silent rejection from success (source page §2.2); this branch presets `status` to
  `0x5a5a5a5a` and `CREATE`'s `id` to `0x7a7a7a7a` before the run, and the refusal check's NXP-form
  call reports whether its buffer came back byte for byte as sent (`untouched=`).

## Output, as printed

`refusal.out.txt` (exit 0):

```
galcore_abi_probe check=version form=nxp-6.4.11 size=64 ret=-1 errno=25
galcore_abi_probe check=version form=st-6.4.21 size=376 ret=0 status=0 version=6.4.21 build=1058597
galcore_abi_probe check=version result=st-6.4.21
galcore_abi_probe check=refusal step=st-before size=376 ret=0 status=0 version=6.4.21 build=1058597
galcore_abi_probe check=refusal mark=dmesg-before-nxp-form
galcore_abi_probe check=refusal step=nxp-form size=64 ret=-1 errno=25 untouched=yes
galcore_abi_probe check=refusal mark=dmesg-after-nxp-form
galcore_abi_probe check=refusal step=st-after size=376 ret=0 status=0 version=6.4.21 build=1058597
galcore_abi_probe check=refusal result=no-side-effect refused=yes same_reply=yes usable=yes untouched=yes
galcore_abi_probe result=done abi=st-6.4.21
```

`size-scan.out.txt` (exit 0; the 57 `size=` lines are in the file, every one but 376 is
`ret=-1 errno=25`):

```
galcore_abi_probe check=size-scan size=368 ret=-1 errno=25
galcore_abi_probe check=size-scan size=376 ret=0 status=0 version=6.4.21 build=1058597
galcore_abi_probe check=size-scan size=384 ret=-1 errno=25
galcore_abi_probe check=size-scan result=done sizes=57 accepted=376 inference=exact sizeof=376
galcore_abi_probe result=done abi=st-6.4.21
```

`hw-type.out.txt` (exit 0):

```
galcore_abi_probe check=hw-type hw_type=2 create=ok signal_id=413 destroy=ok
galcore_abi_probe check=hw-type hw_type=1 create=ok signal_id=414 destroy=ok
galcore_abi_probe check=hw-type result=answered answered=2 answering=2,1
galcore_abi_probe result=done abi=st-6.4.21
```

`dmesg.txt`: `dmesg | wc -l` was 804 before and 804 after each of the three runs, and the full
before/after reads were identical (no new line). The last line before and after each run is the same
(kept in the file, redacted with `scripts/redact-board-log.sh`).

## Results

| Question | Result | Tag |
|---|---|---|
| Board-build `sizeof(gcsHAL_INTERFACE)` | **376**: of the 57 sizes only 376 was accepted, every other one refused, so the exact-size rule holds and the accepted size is the `sizeof` (an inference from accepted sizes, not a reading of the struct; sizes off the 8-byte grid were not sent, and the struct has 8-byte alignment) | observed 2026-12-26; inferred (sizeof from the accepted size) |
| Errno of a refused size | **`ENOTTY` (25)** for the NXP form and for every refused scan size | observed 2026-12-26 |
| `hardwareType` that answers `USER_SIGNAL` `CREATE`/`DESTROY` | **2 (3D) and 1 (3D2D) both answered**, with `status` and `id` written by the driver over the sentinels; the fence source's order picks 2 | observed 2026-12-26 |
| NXP form refused without side effects | **yes**: refused (`errno 25`), its buffer untouched (sentinel and all bytes as sent), the ST `VERSION` reply identical before and after, the fd still answers the ST form with 6.4.21 build 1058597, and no new dmesg line | observed 2026-12-26 |
| No dmesg line for a refused call | none for any of the 60 refused calls of the three runs (refusal run: the NXP form twice; scan run: the NXP form of the `VERSION` probe and 56 scan sizes; hw-type run: the NXP form once). By source page §2.3 a `DEBUG=1` module would log one `KERN_ERR` line per refusal, so the module is not a `DEBUG=1` build | observed 2026-12-26 (no line); inferred (not `DEBUG=1`) |
| `gcdIGNORE_DRIVER_VERSIONS_MISMATCH` | not set on the board's module: with it, sizes below 376 would be accepted (source page §2) | inferred from the observed refusals |

## Against the predictions of [galcore-size-check-source.md](galcore-size-check-source.md) §6

- `in = out = 376` the only accepted size, reply 6.4.21 build 1058597, status 0: **as predicted**.
- Every other size, including 64 and 384, refused with `ENOTTY` before any write-back: **as predicted**
  (`untouched=yes` for the NXP form).
- No dmesg line in a non-debug module: **as predicted** for a non-debug build; the board's module
  behaves as one.
- `USER_SIGNAL CREATE` accepted for `hardwareType` 1 to 5 with core 0: types 2 and 1 answered, **as
  predicted**; 3, 4 and 5 were not sent.
- Nothing here contradicts the source page or design §5.3. The host fakes of the probe's tests refuse
  the ST rule with `EINVAL` (22); the board refuses with `ENOTTY` (25). The probe reads only "refused",
  so this does not change a result.

## Not measured here

- Sizes off the 8-byte grid and pairs with different input and output sizes (the probe sends equal
  sizes); `hardwareType` 0 and 3 to 5; `CHIP_INFO`.
- Anything about GPU job fences, the display, or M1 to M3.
