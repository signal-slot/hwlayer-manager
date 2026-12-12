# check-yakogl-r5f-ready.sh

Static check of a yakogl checkout against blockers B1 to B5 of
[docs/am62p-r5f-yakogl-gap.md](../docs/am62p-r5f-yakogl-gap.md): can yakogl's
AM62P display drivers be built for the 32-bit MCU R5F? It only greps and
tests files. It does not build, run or change anything, and it needs no
board.

```sh
sh scripts/check-yakogl-r5f-ready.sh /path/to/yakogl      # or YAKOGL_DIR=...
```

| Name | Blocker | Reported when |
|---|---|---|
| `kconfig-arm64` | B1 | `depends on ARM64` alone in `YAKOGL_DRV_DSS_AM62P` or `YAKOGL_DRV_DSI_CDNS_J721E` (`driver/zephyr/Kconfig.am62p`) |
| `cmake-aarch64-only` | B2 | CMake says "built for aarch64 only", or never mentions `armv7r` and sets the aarch64 Rust target |
| `rust-layout-asserts` | B3 | `assert!(size_of/offset_of ...)` in `env.rs`, `ffi/am62p.rs` or `ffi/board.rs` with no `target_pointer_width` in that file |
| `header-lp64` | B4 | `#error` about LP64 in `driver/rust/include/yakogl_drivers.h` |
| `tisci-poll-client` | B5 | `yakogl_drv_tisci_version` is defined only under `driver/lib/tisci_zephyr/` |

Output: one `BLOCKER <name>: <file>:<line>` or `CLEAR <name>` line per check
(paths relative to the checkout), then `YAKOGL R5F READY` (exit 0) or
`YAKOGL R5F NOT READY (n blockers)` (exit 1). No path: a usage line, exit 2.

Limits: B6 (barriers) and B7 (bus addresses) are runtime questions and are
not checked. `READY` means the static blockers are gone, not that the build
links or that the display works. The checks are heuristics tied to the
layout of yakogl at `cff840fa56bc`; the fixes may be written differently
(for example the header's four i.MX 95 assertions are not checked), so
a `CLEAR` is to be confirmed with the west build.

Test: `sh scripts/check-yakogl-r5f-ready.test.sh` (two fake trees).

Recheck (2026-12-12): the script was rerun on yakogl `main` at
`1eb103fbfef9b561758322355005dfa40487141e` and its patterns still matched
that layout. It printed `YAKOGL R5F NOT READY (5 blockers)`: all five
blockers (B1 to B5) are still reported, none missing because of a layout
change. See
[Recheck 3 (2026-12-12)](../docs/am62p-r5f-yakogl-gap.md#recheck-3-2026-12-12).
