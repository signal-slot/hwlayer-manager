# yakogl for a 32-bit AM62P MCU R5F display build: what is missing

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Source study, 2026-12-11. This lists what stops yakogl's AM62P display
drivers (the DSS, the Cadence DSI host and the SN65DSI8x bridge) from
building for the MCU Cortex-R5F of the Verdin AM62P. That build is what
[tests/board/am62p_r5f_m3_03](../tests/board/am62p_r5f_m3_03/README.md) and
[tests/board/am62p_r5f](../tests/board/am62p_r5f/README.md) need. The owner
has ruled that the display path uses yakogl's drivers and that no driver is
written in this repository. So this file is a list for upstream. It holds no
patch, and yakogl was not changed.

yakogl: <https://github.com/signal-slot/yakogl>, branch `main` at commit
`cff840fa56bc67393457931325f37719f2044849` (committed 2026-12-11). Every
yakogl path and line below is at that commit. The READMEs of this repository
cite the older commit `31531fb448ba`. There are 71 commits between the two,
and none of them touches a file named below (read from source: `git log
31531fb448ba..cff840fa56bc` on those paths is empty).

Tags:

- **read from source**: read in yakogl at the commit above.
- **observed (date)**: a command that was run on 2026-12-11 on this
  repository's build host, with rustc 1.100.1 and the Zephyr SDK 1.0.1
  `arm-zephyr-eabi-gcc` 14.3.0. Each run worked on yakogl's files as they
  are, or on a scratch copy outside the yakogl checkout. Nothing was
  linked into a Zephyr image, and nothing ran on a board.
- **inferred**: a conclusion drawn from the above.

## Recheck (2026-12-12)

The study above is not stale: yakogl `main` still has B1 to B5.
`sh scripts/check-yakogl-r5f-ready.sh` was run on 2026-12-12 on a fresh
clone of <https://github.com/signal-slot/yakogl> at `main`, commit
`92196679aba08095d03f8cdbcc810733d6acbf47` (committed 2026-12-12). A check
of the same script at `6fe487a461839d30317d30eb48ab79c920c003fd` was reported
with the same verdicts; it was not rerun here. That commit is an ancestor of
the one above, with two commits between them (stm32mp2 display, mp2 U-Boot
self-test).

- B1 `kconfig-arm64`: BLOCKER at `driver/zephyr/Kconfig.am62p:58` (observed,
  2026-12-12).
- B2 `cmake-aarch64-only`: BLOCKER at `driver/zephyr/CMakeLists.txt:185`
  (observed, 2026-12-12).
- B3 `rust-layout-asserts`: BLOCKER at `driver/rust/src/env.rs:152` (observed,
  2026-12-12).
- B4 `header-lp64`: BLOCKER at `driver/rust/include/yakogl_drivers.h:3059`
  (observed, 2026-12-12).
- B5 `tisci-poll-client`: BLOCKER at `driver/include/yakogl_drv/tisci_poll.h:21`
  (observed, 2026-12-12). The check ends with `YAKOGL R5F NOT READY (5
  blockers)` (observed, 2026-12-12).
- B6 and B7 are runtime questions and the check does not cover them.

None of the files cited in this study changed since `cff840fa56bc` (read from
source: `git log cff840fa56bc..92196679aba0` on `driver/drivers`,
`driver/include`, `driver/lib/tisci_zephyr`, `driver/rust` and `driver/zephyr`
is empty). So the line numbers below still hold (inferred). yakogl was not
changed.

## Recheck 3 (2026-12-12)

yakogl `main` still has B1 to B5. `sh scripts/check-yakogl-r5f-ready.sh` was
run on 2026-12-12 on a fresh clone of <https://github.com/signal-slot/yakogl>
at `main`, commit `8e808cf7ffaab31b5f25fbccad939118bf9a369f` (committed
2026-12-12), 63 commits after `92196679aba0`. The script exited 1 and printed
(observed, 2026-12-12):

```
BLOCKER kconfig-arm64: driver/zephyr/Kconfig.am62p:58
BLOCKER cmake-aarch64-only: driver/zephyr/CMakeLists.txt:185
BLOCKER rust-layout-asserts: driver/rust/src/env.rs:152
BLOCKER header-lp64: driver/rust/include/yakogl_drivers.h:3059
BLOCKER tisci-poll-client: driver/include/yakogl_drv/tisci_poll.h:21
YAKOGL R5F NOT READY (5 blockers)
```

The file and line of every verdict equal those of the section above. B6 and B7
are runtime questions and the check does not cover them.

`git log cff840fa56bc..8e808cf7ffaa -- driver/drivers driver/include
driver/lib/tisci_zephyr driver/rust driver/zephyr` is not empty any more: it
lists four commits dated 2026-12-11 and 2026-12-12 (read from source). All four
touch the STM32MP2 display, GPU power and LTDC code (`driver/rust/src/soc/stm32mp2`,
`driver/rust/src/model_mp25_display*`, `driver/rust/src/ip/stm32_ltdc.rs`,
`driver/include/yakogl_drv/stm32_ltdc.h`, `driver/zephyr/lib/board/stm32mp2`)
plus `driver/rust/Cargo.toml`. Of the files that carry B1 to B5, only
`driver/zephyr/CMakeLists.txt` changed: a block of 6 added lines at line 269 for
an STM32MP2 feature, below the aarch64 check at line 185. `Kconfig.am62p`,
`env.rs`, `yakogl_drivers.h` and `tisci_poll.h` have no commit since
`cff840fa56bc` (read from source). So the line numbers of the study still hold
(inferred). yakogl was not changed and no west build was tried.

Conclusion: B1 to B5 are all still present, so the M3-03 image is still not
buildable from unpatched yakogl `main` (inferred from the blockers).

## Recheck 3, line numbers at the newest main (2026-12-12)

Read from source on 2026-12-12 in a fresh clone of
<https://github.com/signal-slot/yakogl> at `main`, commit
`eb54d86912f69051a3e9afe32ae7a79d47e4569d`. Correction to Recheck 3: the six
lines added to `driver/zephyr/CMakeLists.txt` (commit `3143b1387`, in the
crate-feature block, an STM32MP2 `stm32mp2-bootstate` feature) are already
present at `8e808cf7ffaa`, so the line numbers of B2 and B5 had already moved
there; "the line numbers still hold" in Recheck 3 is true only for lines
before the added block. `8e808cf7ffaa` and `eb54d869` have the same
`driver/zephyr/CMakeLists.txt` (empty `git diff`, read from source). The
earlier sections are not rewritten; this table gives the numbers that hold at
the head. Every CMakeLists citation of this document:

| Citation | Where in the document | Old (`cff840fa56bc`) | New (`eb54d869`) |
|---|---|---|---|
| `185` (FATAL_ERROR `if(NOT CONFIG_ARM64)`) | B2, Recheck 3 | 185 | 185 (same) |
| `184-186`, `181-186`, `181-183` | B2, Summary | as cited | same |
| `188` (`YAKOGL_DRIVERS_RUST_TARGET` default) | B2, Summary | 188 | 188 (same) |
| `170-177` (FP/SIMD reason) | B2 | as cited | same |
| `192-276` (features chosen from Kconfig) | B2 | 192-276 | 192-282 |
| `284` (`TARGET` passed to `yakogl_add_rust_archive`) | B2 | 284 | 290 |
| `378-382` (`CONFIG_YAKOGL_DRV_TISCI_ZEPHYR` block) | B5 | 378-382 | 384-388 |
| "6 added lines at line 269" | Recheck 3 | n/a | the block sits at about 269-274 |

The blockers' content is unchanged (read from source): the
`if(NOT CONFIG_ARM64)` stop at line 185, the aarch64 target default at line 188
and the TISCI block (now 384-388) read as described. `git log
8e808cf7ffaa..eb54d869 --` over `driver/zephyr/Kconfig.am62p`,
`driver/rust/src/env.rs`, `driver/rust/include/yakogl_drivers.h`,
`driver/include/yakogl_drv/tisci_poll.h` and `driver/lib/tisci_zephyr` lists
no commit (read from source), so the other citations are the same. No build was
tried.

## Recheck 4 (2026-12-12)

yakogl `main` still has B1 to B5. `sh scripts/check-yakogl-r5f-ready.sh` was
run on 2026-12-12 with `YAKOGL_DIR` set to a fresh clone of
<https://github.com/signal-slot/yakogl> at `main`, commit
`1eb103fbfef9b561758322355005dfa40487141e` (committed 2026-12-12), 9 commits
after `eb54d86912f69051a3e9afe32ae7a79d47e4569d`. The script exited 1 and
printed (observed, 2026-12-12):

```
BLOCKER kconfig-arm64: driver/zephyr/Kconfig.am62p:58
BLOCKER cmake-aarch64-only: driver/zephyr/CMakeLists.txt:185
BLOCKER rust-layout-asserts: driver/rust/src/env.rs:152
BLOCKER header-lp64: driver/rust/include/yakogl_drivers.h:3059
BLOCKER tisci-poll-client: driver/include/yakogl_drv/tisci_poll.h:21
YAKOGL R5F NOT READY (5 blockers)
```

Per blocker at `1eb103fbfef9` (read from source, each line opened in the
clone):

| Blocker | Present | File:line | Line reads |
|---|---|---|---|
| B1 Kconfig | yes | `driver/zephyr/Kconfig.am62p:58` | `depends on ARM64` |
| B2 CMake | yes | `driver/zephyr/CMakeLists.txt:185` | `FATAL_ERROR` "built for aarch64 only" |
| B3 Rust layout | yes | `driver/rust/src/env.rs:152` | `assert!(size_of::<YdEnv>() == 56);` |
| B4 C header | yes | `driver/rust/include/yakogl_drivers.h:3059` | `#error "yakogl_drivers.h: LP64 targets only"` |
| B5 TISCI client | yes | `driver/include/yakogl_drv/tisci_poll.h:21` | `yakogl_drv_tisci_version(...)` (the only TISCI client is a Linux-style poll header; the Zephyr block is `driver/zephyr/CMakeLists.txt:384`, `if(CONFIG_YAKOGL_DRV_TISCI_ZEPHYR)`) |

The five lines equal those of Recheck 3 and of the line-number correction
above. `git diff eb54d869 1eb103fb --` over `driver/zephyr/Kconfig.am62p`,
`driver/zephyr/CMakeLists.txt`, `driver/rust/src/env.rs`,
`driver/rust/include/yakogl_drivers.h`, `driver/include/yakogl_drv/tisci_poll.h`
and `driver/lib/tisci_zephyr` is empty (read from source), so the CMakeLists
numbers of the table above (192-282, 290, 384-388) also hold. B6 and B7 are
runtime questions and the check does not cover them. yakogl was not changed
and no west build was tried.

Conclusion: B1 to B5 are all still present, so the M3-03 image is still not
buildable from unpatched yakogl `main` (inferred from the blockers).

## Recheck 5 (2026-12-14)

yakogl `main` at `a7e36f79ccabb90450d47326662857ab79f763c2` (committed
2026-12-14) still has B1 to B5 (`YAKOGL R5F NOT READY (5 blockers)`), and the
unpatched M3-03 west build does not link: it stops at configuration on B1
(observed, 2026-12-14). Details, per-blocker table and build output:
`am62p-r5f-yakogl-recheck-5-2026-12-14.md`.

## Recheck 6 (2026-12-19)

yakogl `main` at `b3d5a3c0877be8558d520cf970e16ea9be570087` (committed
2026-12-18) still has B1 to B5 (`YAKOGL R5F NOT READY (5 blockers)`). Only one
line moved: B4's `#error` from `driver/rust/include/yakogl_drivers.h:3247` to
`:3349` (observed, 2026-12-19). Neither image builds unpatched:
`tests/board/am62p_r5f_m3_03` stops at configuration on B1 (its own guard) and
`tests/board/am62p_r5f`, which has no guard, stops on B2 at
`driver/zephyr/CMakeLists.txt:185` (observed, 2026-12-19). B5 is not settled:
the only `yakogl_drv_tisci_*` implementation is the interrupt-driven one in
`driver/lib/tisci_zephyr/`, and the polling client the R5F needs is missing
from the tree. Details, per-blocker table, B5 verdict and both build outputs:
[am62p-r5f-yakogl-recheck-6-2026-12-19.md](am62p-r5f-yakogl-recheck-6-2026-12-19.md).

The Summary table below is unchanged: it cites the study's base commit
`cff840fa56bc`, and at `b3d5a3c0877b` the B1 and B2 lines it names
(`Kconfig.am62p:58`, `:81`, `CMakeLists.txt:184-186`, `:188`) are still the
same lines (observed, 2026-12-19).

## Summary

| # | Blocker | yakogl path | Kind |
|---|---|---|---|
| B1 | The DSS and DSI drivers `depends on ARM64` | `driver/zephyr/Kconfig.am62p:58`, `:81` | configuration |
| B2 | CMake stops when the image is not arm64; the Rust target defaults to aarch64 | `driver/zephyr/CMakeLists.txt:184-186`, `:188` | configuration |
| B3 | The Rust crate fails 31 layout assertions for `armv7r-none-eabihf` | `driver/rust/src/env.rs:150-160`, `driver/rust/src/ffi/am62p.rs:46-66`, `:258-262`, `driver/rust/src/ffi/board.rs:175-178` | build error |
| B4 | The C header is LP64 only (`#error`), and 4 static assertions outside the LP64 block fail first | `driver/rust/include/yakogl_drivers.h:2622`, `:3058-3060`, `:1292-1293`, `:1358-1359` | build error |
| B5 | There is no TISCI client for the R5F: the polling client is declared but not implemented | `driver/include/yakogl_drv/tisci_poll.h`, `driver/lib/tisci_zephyr/tisci_zephyr.c`, `driver/zephyr/Kconfig.am62p:30-37` | missing code |
| B6 | Register access on a non-aarch64 target has no barriers and is marked "never run against hardware" | `driver/rust/src/mmio.rs:118-141`, `:186-198` | runtime (not a build error) |
| B7 | The safety buffers' CPU address is used as the DSS bus address ("the A53 maps DDR 1:1") | `driver/drivers/display/display_am62p_dss_rust.c:364-365`, `driver/rust/src/soc/am62p/dss.rs:112` | runtime (to check) |

Patch trial: observed (2026-12-12), with B1 to B4 patched in a scratch copy
of yakogl, the image links once the B5 calls are stubbed; nothing was run
([am62p-r5f-yakogl-patch-trial.md](am62p-r5f-yakogl-patch-trial.md)).

B1 to B4 stop the build. B5 to B7 do not stop it, but each needs an answer
before a display result on the R5F means anything.

Studies since (read from source, 2026-12-12): B5 options in
[am62p-r5f-tisci-options-source.md](am62p-r5f-tisci-options-source.md), B6
in [am62p-r5f-mmio-barriers-source.md](am62p-r5f-mmio-barriers-source.md),
B7 in [am62p-r5f-dss-address-source.md](am62p-r5f-dss-address-source.md).
Draft issues for B1 to B4 (unfiled):
[am62p-r5f-yakogl-issue-drafts.md](am62p-r5f-yakogl-issue-drafts.md).

## B1. Kconfig: `depends on ARM64`

Read from source:

- `driver/zephyr/Kconfig.am62p:54-60`: `config YAKOGL_DRV_DSS_AM62P` has
  `depends on DT_HAS_YAKOGL_AM62P_DSS_ENABLED` and, at line 58,
  `depends on ARM64`. It selects `YAKOGL_DRV_DISPLAY_RUST` and `DISPLAY`.
- `driver/zephyr/Kconfig.am62p:77-83`: `config YAKOGL_DRV_DSI_CDNS_J721E`
  has `depends on DT_HAS_YAKOGL_CDNS_DSI_J721E_ENABLED` and, at line 81,
  `depends on ARM64`. It selects `YAKOGL_DRV_DISPLAY_RUST` and `MIPI_DSI`.
- `driver/zephyr/Kconfig:659-663`: `config YAKOGL_DRV_SN65DSI8X` has no
  architecture dependency. It selects `YAKOGL_DRV_DISPLAY_RUST`. So with the
  bridge node enabled, the Rust library is requested even though both
  drivers above are off. That request is what reaches B2.
- `driver/zephyr/Kconfig:563-571`: the help of `YAKOGL_DRV_DISPLAY_RUST`
  says the library is built for `aarch64-unknown-none-softfloat`.

What fails (from this repository's earlier build record,
[tests/board/am62p_r5f/README.md](../tests/board/am62p_r5f/README.md),
"What does not build"): with the nodes enabled, the `.config` has
`CONFIG_DT_HAS_YAKOGL_AM62P_DSS_ENABLED=y` and
`CONFIG_DT_HAS_YAKOGL_CDNS_DSI_J721E_ENABLED=y`, but neither driver symbol.
That record is at yakogl `31531fb448ba`. The lines are unchanged at
`cff840fa56bc` (read from source).

What a 32-bit-safe change needs: let the two symbols also be enabled on
`ARM` (Cortex-R), for example `depends on ARM64 || CPU_CORTEX_R5`, once
B2 to B4 hold. The help text of `YAKOGL_DRV_DISPLAY_RUST` names the target,
so it changes too.

## B2. CMake: aarch64 only

Read from source, `driver/zephyr/CMakeLists.txt`:

- Lines 181-186: when `CONFIG_YAKOGL_DRV_DISPLAY_RUST` (or one of the other
  options on line 181-183) is set, `if(NOT CONFIG_ARM64)` leads to
  `message(FATAL_ERROR "yakogl-drivers: libyakogl_drivers.a is built for aarch64 only")`.
- Line 188: `YAKOGL_DRIVERS_RUST_TARGET` defaults to
  `aarch64-unknown-none-softfloat`. Lines 170-177 give the reason: there are
  no FP/SIMD registers, because the code runs at `PRE_KERNEL_1` and in ISRs.
- Line 284: the target is passed to `yakogl_add_rust_archive`. The crate's
  features are chosen from Kconfig at lines 192-276 (`am62p` at
  `CONFIG_YAKOGL_DRV_DSS_AM62P OR CONFIG_YAKOGL_DRV_DSI_CDNS_J721E`). Nothing
  there is architecture-specific.

What fails: the configuration stops at line 185 (this repository's record,
[tests/board/am62p_r5f_m3_03/README.md](../tests/board/am62p_r5f_m3_03/README.md),
"Build", at `31531fb448ba`; the line is the same at `cff840fa56bc`).

What a 32-bit-safe change needs: accept `CONFIG_ARM` with a Cortex-R CPU,
and default the Rust target to an Armv7-R target that matches the image's
float ABI. This repository's R5F images set `CONFIG_FPU=y` and build the
engine for `armv7r-none-eabihf`
(`tests/board/am62p_r5f_m3_03/prj.conf:27-29`). On the softfloat question:
the archive built in B3 has no VFP instruction in its yakogl objects
(observed, 2026-12-11; see B3). The answer is still a choice for upstream:
`armv7r-none-eabihf` matches the image, and `armv7r-none-eabi` keeps the
"no FP registers" rule.

Study (2026-12-12): inferred, from the link probe's configuration,
[docs/am62p-r5f-float-abi-source.md](am62p-r5f-float-abi-source.md)
concludes `armv7r-none-eabihf` for the MCU R5F image.

## B3. Rust crate: 31 layout assertions for `armv7r-none-eabihf`

Observed, 2026-12-11, in yakogl's checkout at `cff840fa56bc`:

```sh
cargo check --locked -p yakogl-drivers --features am62p --target armv7r-none-eabihf
```

It exits with status 101 after about 3 s, with `could not compile
yakogl-drivers (lib) due to 31 previous errors`. All 31 are
`error[E0080]: evaluation panicked: assertion failed`. There is no other error.

These structures are `#[repr(C)]` twins of structures in
`yakogl_drivers.h`. The assertions pin the LP64 numbers. Each failure comes
from a field that is pointer-sized: `usize`, a raw pointer or a function
pointer. That is 8 bytes on aarch64 and 4 on the R5F, and a `u64` that
follows such a field is aligned to 8 on both.

| Group | Cause (field types) | Assertions that fail | 32-bit value (LP64 value) |
|---|---|---|---|
| `YdEnv`, `env.rs:150-160` (reported as 1 error at line 152, because all eight asserts are in one `const` block and the first fails) | `ctx: *mut c_void` and six `extern "C" fn` pointers (`env.rs:31-46`) | `size_of` (line 152); the six `offset_of` after `ctx` (lines 154-159) would fail too | size 28 (56); fields at 4, 8, 12, 16, 20, 24 (8, 16, ..., 48) |
| `DssData`, `ffi/am62p.rs:46-66` (21 errors) | five `usize` register bases `common`, `vid`, `vidl1`, `ovr`, `vp` (`soc/am62p/dss.rs:106-111`): 20 bytes instead of 40, then `safety_buf: [u64; 2]` aligned to 8 at 24 | `size_of` and every `offset_of` from `vp` to `app_busy_all` | size 168 (184); `vp` 16 (32); `safety_buf` 24 (40); every later field 16 lower, e.g. `app_addr` 40 (56), `stats` 92 (108), `app_addr_pending` 120 (136), `app_busy_all` 160 (176) |
| `YdCdnsDsiData`, `ffi/am62p.rs:258-262` (5 errors) | three `usize` bases `dsi`, `wrap`, `dphy` (`ffi/am62p.rs:218-220`); then `rate: u64` aligned to 8 | `size_of`, `wiz`, `rate`, `band`, `line_bytes` | size 56 (64); `wiz` 12 (24); `rate` 24 (32); `band` 44 (52); `line_bytes` 48 (56) |
| `GmListScene`, `ffi/board.rs:175-178` (4 errors) | `info`, `error: *const u8` and `info_len`, `error_len: usize` (`ffi/board.rs:164-173`) | `size_of`, `error`, `entry`, `why` | size 32 (48); `error` 8 (16); `entry` 16 (32); `why` 28 (44) |

Notes:

- `GmListScene` is the glmark2 list of the board record and not part of the
  display path. It is compiled for every target because `ffi.rs:43`
  (`mod board;`) has no feature gate (read from source). So a 32-bit build
  of the display drivers meets it too.
- These assertions pass on 32-bit (read from source; no error at these
  lines in the run above): `DssConfig` and `DssStats` (`ffi/am62p.rs:39-45`),
  `YdAm62pDssPlane` (`:67-69`) and `YdCdnsDsiRequest` (`:263-266`). They
  hold only fixed-width integers.
- The 32-bit values in the table come from the C side (observed,
  2026-12-11: `yakogl_drivers.h` compiled with `arm-zephyr-eabi-gcc
  -mcpu=cortex-r5 -mfloat-abi=hard -mfpu=vfpv3-d16`, the `offsetof` and
  `sizeof` values read back from the object). That the Rust `repr(C)`
  twins have the same numbers on `armv7r-none-eabihf` is inferred, because
  `repr(C)` follows the target's C ABI.
- Observed, 2026-12-11: in a scratch copy of the yakogl tree (taken with
  `git archive cff840fa56bc`), with exactly these assertions commented out
  (the 26 failing lines of `ffi/am62p.rs`, the 4 of `ffi/board.rs` and the
  8 of the `env.rs` block), `cargo build --locked --release -p
  yakogl-drivers --features am62p --target armv7r-none-eabihf` finishes in
  about 7 s with one warning (unused imports `offset_of`, `size_of`) and no
  error. In the archive:
  - It exports the 20 entry points of the display path
    (`yd_am62p_dss_*` ×11, `yd_cdns_dsi_*` ×4, `yd_sn65dsi8x_*` ×5).
  - Its only undefined symbol is `yd_panic`, which yakogl's
    `driver/drivers/common/yd_zephyr.c` defines.
  - Its yakogl objects contain no VFP instruction.
  - The object attributes are `Tag_CPU_arch: v7`, profile Realtime,
    `Tag_FP_arch: VFPv3-D16`, `Tag_ABI_VFP_args: VFP registers`.
  - It defines weak `__aeabi_memclr4`, `__aeabi_memcpy`, `memcpy` and
    `memset` (compiler_builtins).

  This only shows that nothing other than the layout pins stops the crate.
  It is not a proposed change, because commenting the pins out removes the
  C/Rust layout check.
- Inferred: `DssData`'s `AtomicU64` fields compiled for Armv7-R, which has
  64-bit exclusive loads and stores. Whether the ISR and the thread see
  them atomically on the R5F is not measured.

What a 32-bit-safe change needs, one of:

1. Pin the layout per pointer width: `#[cfg(target_pointer_width = "32")]`
   and `"64"` blocks with the two sets of numbers in Rust, and the matching
   `#if UINTPTR_MAX == 0xffffffff` / `__LP64__` blocks in the header (B4).
2. Make the shared fields fixed width, so that one set of numbers holds
   on both: `u64` register bases and `u64` lengths in `YdEnv`-style tables.
   For the bases this means converting to `usize` where `Mmio` takes an
   address (`mmio.rs:20-23`). The function pointers in `YdEnv` cannot be
   widened, so `YdEnv` needs option 1 or explicit padding.

Option 1 changes no Rust code outside the assertions. Option 2 changes the C
shims that fill the bases (`display_am62p_dss_rust.c:338-354` and the DSI
shim) as well.

## B4. C header: LP64 only

Read from source, `driver/rust/include/yakogl_drivers.h`:

- Line 10: "LP64 only (aarch64)".
- Line 2622: `#if defined(__LP64__)` opens the layout pins. Line 3058-3060:
  `#else` / `#error "yakogl_drivers.h: LP64 targets only"` / `#endif`.
- Pointer-sized types in the structures of the display path:
  - `struct yd_env` (lines 33-41): `void *ctx`, six function pointers, and
    `size_t` parameters.
  - `struct yd_am62p_dss_data` (lines 2480-2510): `uintptr_t common, vid,
    vidl1, ovr, vp` at lines 2481-2485.
  - `struct yd_cdns_dsi_data` (lines 2545-2555): `uintptr_t dsi, wrap,
    dphy` at lines 2546-2548.
  - `struct yd_gm_list_scene` (lines 194-203): `const char *` and `size_t`.
- Every C shim of the display path includes the header:
  - `driver/drivers/common/yd_zephyr.c:14`
  - `driver/drivers/display/display_am62p_dss_rust.c:28`
  - `driver/drivers/display/bridge_sn65dsi8x.c:25`
  - `driver/drivers/mipi_dsi/dsi_cdns_rust.c:25`

Observed, 2026-12-11: a file that only includes the header, compiled with
`arm-zephyr-eabi-gcc -mcpu=cortex-r5 -mfloat-abi=hard -mfpu=vfpv3-d16
-std=c11 -fsyntax-only`, fails with five errors:

- `static assertion failed` at lines 1292 and 1293
  (`struct yd_imx95_display_bases`: `sizeof == 72`, `offsetof(tpm) == 64`).
- `static assertion failed` at lines 1358 and 1359
  (`struct yd_imx95_lvds_bases`).
- `#error "yakogl_drivers.h: LP64 targets only"` at line 3059.

The four i.MX 95 assertions are outside the `__LP64__` block and belong to
another SoC, but they stop every 32-bit compile of the header.

Observed, 2026-12-11: with `-D__LP64__=1` added, which skips the `#error`
for this test only, the same compile reports 150 static assertion
failures. The ones that belong to the display path, which match B3 one for
one:

- `yd_env`: lines 2646 and 2648-2653 (7; `ctx` at 2647 holds).
- `yd_gm_list_scene`: lines 2683-2686 (4).
- `yd_am62p_dss_data`: lines 3001-3021 (21).
- `yd_cdns_dsi_data`: lines 3025-3029 (5).

The other failures belong to other SoCs' structures (i.MX 8M Plus HDMI and
PWM, RK3588, PowerVR, i.MX 95). They would stop a 32-bit compile of the
header just as much, so a 32-bit-safe change has to cover them or put them
behind their SoC.

What a 32-bit-safe change needs:

- Replace the `#error` with a 32-bit set of pins (or fixed-width fields), as
  in B3.
- Move the i.MX 95 assertions at 1292-1293 and 1358-1359 into the
  width-specific blocks.
- Keep the C and Rust numbers equal for each width, which is the purpose of
  the pins.

## B5. No TISCI client for the R5F

Read from source:

- `driver/include/yakogl_drv/tisci_poll.h:1-13` describes a "minimal
  polling TISCI client for cores without a secure-proxy RX interrupt (the
  AM62P MCU R5F: no SEC_PROXY line in its VIM)". That claim is wrong as
  worded: the [secure-proxy interrupt study](am62p-r5f-secproxy-irq-source.md)
  (inferred, from TI's TISCI guide) finds a line for thread 18, VIM input 79
  of the MCU R5F core, fed by the interrupt aggregator's virtual interrupt
  183. The header still declares nine functions
  (`yakogl_drv_tisci_version`, `_device_on`, `_device_ensure_on`,
  `_device_off`, `_device_is_on`, `_clock_set_state`, `_clock_set_parent`,
  `_clock_set_freq`, `_clock_get_freq`).
- The only implementation is `driver/lib/tisci_zephyr/tisci_zephyr.c`, on
  Zephyr's interrupt-driven TISCI driver. `driver/zephyr/CMakeLists.txt:378-382`
  builds it only with `CONFIG_YAKOGL_DRV_TISCI_ZEPHYR`, which
  `driver/zephyr/Kconfig.am62p:30-37` gates with `depends on TISCI`. The
  help at lines 36-37 says "The MCU R5F firmware uses a polling client
  instead". A search of yakogl's `driver/` for `tisci_poll` finds only that
  header's users (the two shims, `tisci_power_on.c`, `tisci_zephyr.c` and
  `Kconfig.am62p`). No polling implementation exists.
- The shims accept a node without a `tisci` phandle:
  `display_am62p_dss_rust.c:284-287` logs "no TISCI: assuming DSS already
  powered and clocked" and returns 0, and `dsi_cdns_rust.c:57-60` does the
  same for the DSI and D-PHY. This repository's R5F board nodes are written
  that way ([tests/board/am62p_r5f/README.md](../tests/board/am62p_r5f/README.md),
  item 5).
- The calls after that check (`display_am62p_dss_rust.c:291-328`,
  `dsi_cdns_rust.c:64-78`) are compiled whatever the devicetree says.

Inferred: without any implementation of `tisci_poll.h`, the link needs the
compiler to drop the calls after the NULL check. `cfg->tisci` comes from
`DEVICE_DT_GET_OR_NULL` in a `const` config
(`display_am62p_dss_rust.c:429`), so it may be folded, but this was not
checked. Whether the DSS, DSI and D-PHY are powered and clocked when the
R5F starts through remoteproc under Torizon is not measured.

What a 32-bit-safe change needs, one of:

- A polling implementation of `tisci_poll.h` for the MCU R5F, built when
  `TISCI` is absent.
- An explicit "no TISCI" build option in yakogl that compiles the shims
  without those calls, together with a statement of who powers the display
  blocks.

Study (2026-12-12): read from source, in
[am62p-r5f-tisci-options-source.md](am62p-r5f-tisci-options-source.md): the
DSS and DSI shims use the nine `tisci_poll.h` calls (the bridge uses none),
and the study lists three options for answering them, without ranking them.
The patch trial
([am62p-r5f-yakogl-patch-trial.md](am62p-r5f-yakogl-patch-trial.md)) shows
the missing implementation as 16 link errors, observed (2026-12-12); the
compiler did not drop the calls after the NULL check (this settles the
"not checked" point above for that build). Which option to take is the
owner's decision.

Board facts (2026-12-12): read from source, in
[am62p-r5f-tisci-board-facts-source.md](am62p-r5f-tisci-board-facts-source.md):
the MCU R5F's TISCI host ID is 30 (`MCU_0_R5_0`), and its secure-proxy
threads are 18 (receive) and 19 (send) on `DMASS0_SEC_PROXY_0`. The
disagreement that document records (TI's TISCI guide names
`MCU_R5FSS0_CORE0/CPU0_INTR_79` for thread 18, `tisci_poll.h` says there is
no secure-proxy line in the VIM) is settled on paper by the
[secure-proxy interrupt study](am62p-r5f-secproxy-irq-source.md): inferred,
the line exists, so yakogl's wording is wrong; polling can still be right
because the aggregator interrupt is reserved by the system firmware. Not
measured on a device: whether the interrupt fires, and whether the firmware
enables it for host 30.

## B6. Register access on Armv7-R

Read from source, `driver/rust/src/mmio.rs`:

- Lines 55-116: on aarch64, `Hw` reproduces Zephyr's arm64
  `sys_read32`/`sys_write32`: `ldr` then `dmb sy`, and `dmb sy` then `str`.
- Lines 118-141: every other architecture gets plain `read_volatile` and
  `write_volatile` with no barrier. The comment at 118-119 says "a host
  `cargo check` of the staticlib ... never run against hardware".
- `Mmio16` is the same at lines 186-198.

This does not stop the build. Inferred: an R5F image would use these
accesses against the DSS, so the register order around the GO bit, which is
what M3-03 measures, would rest on code that its author marks as not meant
for hardware.

What a 32-bit-safe change needs: an Armv7-R `Mmio`/`Mmio16` implementation
with the barriers of Zephyr's Arm (Cortex-R) `sys_read32`/`sys_write32`, or
a statement that plain volatile access is correct for device memory on the
R5F. Zephyr's Arm `sys_io` was not read for this study.

Study (2026-12-12): read from source, in
[am62p-r5f-mmio-barriers-source.md](am62p-r5f-mmio-barriers-source.md):
Zephyr's own 32-bit `sys_read32`/`sys_write32` use `ldr`/`str` with a `DMB`.
Inferred there: with the springboard's strongly-ordered region 0 for the
registers, the barrier that matters is a `DSB` between the last cache clean
and the first register write that publishes a buffer, not a `DMB` per
access. Whether it shows on the board is not measured; scene 12 of M3-03
is built to show it.

## B7. Buffer addresses and size on the R5F

Read from source:

- `driver/rust/src/soc/am62p/dss.rs:112` says the safety buffers are "bus
  addresses; the A53 maps DDR 1:1".
- `driver/drivers/display/display_am62p_dss_rust.c:364-365` stores the CPU
  address of `safety_fb0`/`safety_fb1` as that bus address
  (`(uint64_t)(uintptr_t)`).
- Lines 64-74 make the two buffers `__noinit`, `width × height` ARGB8888
  each ("~2.4 MB each").
- Without `CONFIG_MMU` (the R5F has an MPU), lines 350-354 store the
  devicetree's physical register addresses as the bases, with no mapping.

Not a build blocker. Not checked:

- whether the R5F's address of a DDR buffer is the DSS's bus address in the
  image's memory layout;
- whether the register blocks are reachable from the R5F at the
  devicetree's addresses;
- whether about 4.8 MB of safety buffers fit where the image places them.

The memory limits are in
[docs/am62p-r5f-memory-fit.md](am62p-r5f-memory-fit.md).

What a change needs: a CPU-to-bus address translation hook in the shim, or a
statement that the R5F's DDR addresses are bus addresses on this SoC. The
B7 questions are answered on the board, not in yakogl's source.

Study (2026-12-12): inferred, in
[am62p-r5f-dss-address-source.md](am62p-r5f-dss-address-source.md): for a
buffer in the DDR carve-out the R5F's address is the DSS bus address, so B7
is not a problem for the images built here. It would be one for a buffer in
an R5F-local memory or with a programmed address translator. The open
check is that the buffers of the new driver build land in the carve-out
(not measured).

## What this repository needs after the change

Once yakogl `main` has the changes for B1 to B4, and an answer for B5:

1. Rebuild
   [tests/board/am62p_r5f_m3_03](../tests/board/am62p_r5f_m3_03/README.md)
   with the command in its "Build" section, against a `YAKOGL_DIR` at the
   new yakogl commit, and record the link (map file, sizes, the commit).
   Do the same for
   [tests/board/am62p_r5f](../tests/board/am62p_r5f/README.md).
2. Run the M3-03 board session as
   [docs/m3-03-session-procedure.md](m3-03-session-procedure.md) describes,
   using the GO-bit timing already measured
   ([docs/m3-03-am62p-report-2026-12-11.md](m3-03-am62p-report-2026-12-11.md)).
   The B6 and B7 questions are answered there: does the panel show what the
   `HOLD` lines say?
