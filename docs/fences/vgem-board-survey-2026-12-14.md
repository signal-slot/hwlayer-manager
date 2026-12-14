# vgem survey on the boards without `sw_sync`, observed 2026-12-14

Read-only survey of five idle boards (NanoPC-T6, the second NanoPC-T6,
STM32MP257F-DK, reterminal, Armadillo-X2), plan #448 items `vgem-nanopc-t6`,
`vgem-nanopc-t6-2`, `vgem-stm32mp257f-dk`, `vgem-reterminal` and
`vgem-armadillo-x2`. The question: could the `vgem` module replace the missing
`sw_sync` as the in-fence source on these boards? The 2026-12-12 in-fence pages
([`in-fence-nanopc-t6`](in-fence-nanopc-t6-2026-12-12.md),
[`in-fence-nanopc-t6-2`](in-fence-nanopc-t6-2-2026-12-12.md),
[`in-fence-stm32mp257f-dk`](in-fence-stm32mp257f-dk-2026-12-12.md),
[`in-fence-reterminal`](in-fence-reterminal-2026-12-12.md),
[`in-fence-armadillo-x2`](in-fence-armadillo-x2-2026-12-12.md)) record that
the kernels have no `sw_sync`, so F1, F2 and F4 are BLOCKED `no fence source`.
This is portability evidence only. It makes no M1, M2 or M3 claim.

**Short result.** No: on none of the five boards is `vgem` available. All five
kernels have `CONFIG_DRM_VGEM` unset and ship no `vgem.ko`. The guard never
loaded anything and the `a_vgem_fence_signals_when_signalled` round trip was
not run on any board. F1, F2 and F4 stay BLOCKED `no fence source` on all five.
Because nothing was loaded, no `same-as-before=` line exists for any board.

Raw files (read only, one directory per board, each fact dated inside):
[`nanopc-t6/`](vgem-board-survey-2026-12-14/nanopc-t6/),
[`nanopc-t6-2/`](vgem-board-survey-2026-12-14/nanopc-t6-2/),
[`stm32mp257f-dk/`](vgem-board-survey-2026-12-14/stm32mp257f-dk/),
[`reterminal/`](vgem-board-survey-2026-12-14/reterminal/),
[`armadillo-x2/`](vgem-board-survey-2026-12-14/armadillo-x2/). Each holds
`config.txt`, `modules.txt`, `guard.txt`, `tmp-before.txt`, `tmp-after.txt`,
`notes.txt` and, where a test verdict was written, `test-run.txt`.

## Table

Every cell is observed 2026-12-14 (session date UTC, repository commit
`50c5ba93` for four boards, `f3380e6a` for the reterminal). Tag per row:
`observed (<board>, 2026-12-14)`.

| Board | Kernel | `CONFIG_DRM_VGEM` | `CONFIG_SYNC_FILE` | `CONFIG_SW_SYNC` | vgem.ko shipped (modinfo, `/lib/modules`) | `a_vgem_fence_signals_when_signalled` | user / sudo | guard restore line |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| NanoPC-T6 | `6.18.55-current-rockchip64` | not set | `y` | not set | no (`Module vgem not found`; guard `shipped=no loaded=no`) | not run: nothing to load; `test-run.txt` absent, `notes.txt` says not run | user not recorded in the files; no sudo used | none: no load, no restore ran |
| NanoPC-T6 (second) | `6.18.65-current-rockchip64` | not set | `y` | not set | no (`Module vgem not found`, rc 1; no `vgem*` under `/lib/modules/<release>`; guard `shipped=no loaded=no`) | not run: vgem not shipped | lease user (uid 0); no sudo needed | none: `Guard restore line: not applicable (no load)` |
| STM32MP257F-DK | `6.6.129` | not set | `y` | not set | no (`Module vgem not found`; no `vgem*` under `/lib/modules/6.6.129`; guard `shipped=no loaded=no`) | not run: `shipped=no`; nothing loaded, built or copied beyond the guard script | sudo not used | none: no `same-as-before` line exists |
| reterminal | `6.12.47+rpt-rpi-v8` (aarch64) | not set | `y` | not set | no (`Module vgem not found`, rc 1, run non-root with sbin on PATH; `find` empty; not in `/proc/modules`; guard `shipped=no loaded=no`) | not run: vgem not shipped; `test-run.txt` absent | non-root; no sudo used | none: no load, no state file |
| Armadillo-X2 | `6.12.105-0-at` (aarch64) | not set | `y` | no line (`CONFIG_DEBUG_FS` is not set) | no (`find` empty, `modinfo` prints `not found`; guard printed `shipped=yes`, a false positive, see below) | not run: vgem.ko absent and `sudo` missing; no binary copied | no sudo (`sudo: missing`) | none: no load, no restore ran |

Notes per row:

- NanoPC-T6, observed (nanopc-t6, 2026-12-14): `uname -r` and `date -u` read at
  09:41 UTC, config from `/proc/config.gz`. No cross toolchain used.
- NanoPC-T6 second, observed (nanopc-t6-2, 2026-12-14): session about
  09:44 to 09:50 UTC, config from `/proc/config.gz`. The only change on the
  board was a temp directory under `/tmp`, created and removed
  (`tmp-before.txt`, `tmp-after.txt`; the listings differ by the timestamp of
  `.`). The two NanoPC-T6 boards run different kernel releases (`6.18.55` and
  `6.18.65`) with the same result.
- STM32MP257F-DK, observed (stm32mp257f-dk, 2026-12-14): the board clock is not
  synchronised (it read 2026-12-11 during the session), so the dates here are
  the host-side observation dates, not board time. Config from
  `/proc/config.gz`; `/boot/config-*` is absent.
- reterminal, observed (reterminal, 2026-12-14): `/proc/config.gz` is missing
  (the `configs` module is not loaded and was not loaded by the session), so the
  config source was `/boot/config-6.12.47+rpt-rpi-v8`. Plain `PATH` has no
  `modinfo`; it was run with sbin on `PATH`. DRM nodes seen elsewhere on this
  board: card0 (`vc4`), card1 (`v3d`) plus `renderD128`.
- Armadillo-X2, observed (armadillo-x2, 2026-12-14): the guard's `detect`
  printed `VGEM-GUARD shipped=yes loaded=no` although the module does not
  exist. The board's busybox `modinfo` exits 0 after `module ... not found`
  (`modinfo-rc=0`), and the guard decides `shipped` from the exit code. `find`
  shows no vgem file. `CONFIG_SW_SYNC` has no line because it depends on
  `DEBUG_FS`, as the 2026-12-12 page already records.

## Method

- Config: `uname -r`, `date -u` and `grep` for `CONFIG_DRM_VGEM`,
  `CONFIG_SYNC_FILE` and `CONFIG_SW_SYNC` in `/proc/config.gz` (reterminal:
  `/boot/config-<release>`).
- Shipped: `modinfo vgem` and `find /lib/modules/<release> -name 'vgem*'`.
- Guard: `scripts/vgem-module-guard.sh detect`, copied to a temp directory on
  the board and removed afterwards. The plan was `load`, the test, then
  `restore`, which prints `VGEM-GUARD restored same-as-before=yes|no`; `load`
  runs `sudo -n modprobe vgem` only when `shipped=yes` and `loaded=no`. Since no
  board shipped the module, `load` and `restore` never ran.
- Cross-build and test (planned, not executed on any board): the static
  aarch64 test binary from `scripts/cross-aarch64.sh` (test build, no run), run
  on the board as `<binary> --ignored a_vgem_fence_signals_when_signalled`. This
  is the board-side form of `cargo test -p composition-fd -- --ignored
  a_vgem_fence_signals_when_signalled`, because cargo is not on the boards. No
  cross toolchain was used in any session.

## Limits

- One boot per board, one session each, on 2026-12-14. A different kernel build
  or a module package could change the answer.
- A `vgem` kernel round trip would not be a screen-observed in-fence run: it
  would show that a vgem fence signals, not that a plane commit waited on it
  and a picture appeared.
- `drm-harness` has no `--fence-source vgem` yet.
- Read-only: no module loaded, no kernel, DRM, udev or seat setting changed.
  Only temp directories under `/tmp` were made and removed.
- The guard's `shipped` check is unreliable on boards with busybox `modinfo`
  (Armadillo-X2, above). Other busybox boards may show the same false positive;
  cross-check with `find /lib/modules`.

## Next steps

Inside the roadmap only:

1. `--fence-source vgem` in `drm-harness` (plan #434, harness-vgem, waiting for
   the Raspberry Pi 5). The Pi kernels are the boards where the source reading
   in [`vgem-fence-source.md`](vgem-fence-source.md) points.
2. Screen-observed in-fence runs on the boards where a vgem round trip works.
   This survey finds none among the five; making vgem or `sw_sync` available
   on them needs a kernel or module change, which is outside this plan.
3. For the planner, not done here: fix the guard's `shipped` check for busybox
   `modinfo` (for example require that `modinfo` names a file, or that `find`
   returns a `vgem*` file).
