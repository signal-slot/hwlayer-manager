# Proposal: building the i.MX95 M7 Zephyr programs in CI

Status: proposal only. First written 2026-11-29, rewritten 2026-12-15 for ten programs, the out-of-tree Verdin board and Zephyr v4.5.0 with SDK 1.0.1. No workflow file exists for it, and `.github/` and `docs/ci.md` are not changed by this document. The YAML below is a code block, not a file in `.github/`.

Tags: "read from source" means read in this repository on 2026-12-15; "inferred" is reasoning, not observation. Nothing here was run on a runner, a board or an emulator for this document.

## Why

`docs/ci.md` says CI builds no board programs (read from source, 2026-12-15). The i.MX95 M7 programs can therefore stop compiling against the pinned Zephyr, or against the Verdin board definition, without any check noticing. The 2026-11-29 version of this proposal covered four apps against Zephyr main; the earlier builds were on a Zephyr main commit, and the project's image now carries v4.5.0 (`docs/zephyr-workspace.md`). A separate, optional workflow would catch drift.

## Programs and boards (read from source)

Ten programs:

| # | Program | Path | Rust | Extra build input |
|---|---|---|---|---|
| 1 | `imx95_m7` | `tests/board/imx95_m7` | no | |
| 2 | `imx95_m7_scanout` | `tests/board/imx95_m7_scanout` | no | |
| 3 | `imx95_m7_dpu_probe` | `tests/board/imx95_m7_dpu_probe` | no | |
| 4 | `imx95_m7_engine` | `tests/board/imx95_m7_engine` | `composition-ffi-staticlib` | cargo run by CMake |
| 5 | `imx95_m7_latch` | `tests/board/imx95_m7_latch` | no | |
| 6 | `imx95_m7_overlay` | `tests/board/imx95_m7_overlay` | no | |
| 7 | `imx95_m7_scene` | `tests/board/imx95_m7_scene` | `composition-ffi-staticlib` | cargo run by CMake |
| 8 | `imx95_m7_rpmsg_echo` | `tests/board/imx95_m7_rpmsg_echo` | no | |
| 9 | `imx95_m7_scmi_probe` | `tests/board/imx95_m7_scmi_probe` | no | |
| 10 | LDB probe sample | `zephyr-drivers/imx95_ldb/samples/probe` | no | `-DZEPHYR_EXTRA_MODULES=<repo>/zephyr-drivers/imx95_ldb` |

Boards:

- `imx95_evk/mimx9596/m7` (TCM, upstream) and `imx95_evk/mimx9596/m7/ddr` (upstream; the DDR variant is what scanout, latch, overlay and scene use for their DPU variants).
- `verdin_imx95/mimx9596/m7`: out-of-tree, `tests/board/boards/toradex/verdin_imx95`, selected with `-DBOARD_ROOT=<repo>/tests/board`. It has no `ddr` variant (256 KB RAM) and no DPU/display labels, by design.

Consequences (read from the app READMEs): the DPU variants of scanout, latch and overlay are built for the EVK DDR board only; on Verdin they are expected not to build (missing display labels, RAM overflow). A CI matrix must therefore not put "DPU on" on the Verdin board. Which board/variant list each app supports is taken from its README, not from this table, if they differ.

## Pins

- Zephyr `v4.5.0`, SDK `1.0.1`, west `1.5.0`, west modules `cmsis cmsis_6 hal_nxp open-amp libmetal` (read from source: `ZEPHYR_TAG`, `SDK_VERSION`, `WEST_MODULES` in `scripts/prepare-zephyr.sh`; `docs/zephyr-workspace.md`). The workflow calls the script, so the pin lives in one place. The 2026-11-29 text listed only three modules; `open-amp` and `libmetal` are needed by the M7 apps (rpmsg).
- The project's build image provides the same versions at `/opt/zephyrproject` (workspace), `/opt/zephyr-sdk-1.0.1` and `/opt/zephyr-venv/bin/west` (read from the app READMEs). A hosted runner has none of these, so it runs `prepare-zephyr.sh`.
- The pin is a tag, not Zephyr main. Earlier M7 build records on main commit `e53873cbd0ef` (VERSION 4.5.99) are not what CI would build; v4.5.0 host builds of the ten programs are recorded in each program's README (2026-12-15, host builds).

## What it would and would not prove

- It would prove (inferred): each program configures, compiles and links for the boards of the table above with Zephyr v4.5.0 and SDK 1.0.1's `arm-zephyr-eabi` toolchain, and engine and scene still link `composition-ffi-staticlib`.
- It would not prove: that anything runs. Nothing is loaded on a board or run in an emulator, so no scanout, latch, overlay, SCMI, rpmsg, ownership or timing claim follows from it. A green run is a host build, never a hardware result, and must not be cited for M2 or put into `docs/m2-status.md` as an M2 result.
- It would not check that the Verdin board definition matches the real board (addresses, clocks, remoteproc memory); it checks only that the devicetree compiles.
- It does not replace the host checks of `ci.yml` and must not be a required check (see Gating).

## Build commands (read from source, READMEs of 2026-12-15)

All commands run from the workspace (`cd "$ZEPHYR_WORKSPACE"`), use `-p always` and a build directory outside the tracked tree, and pass `-DZEPHYR_SDK_INSTALL_DIR="$ZEPHYR_SDK_INSTALL_DIR"`. `R` is the repository root, `B` the build root.

```sh
# 1, 3, 5, 6, 8, 9 (one app each): imx95_m7, imx95_m7_dpu_probe, imx95_m7_latch,
# imx95_m7_overlay, imx95_m7_rpmsg_echo, imx95_m7_scmi_probe
west build -p always -b verdin_imx95/mimx9596/m7 -d $B/<app>-verdin $R/tests/board/<app> -- \
    -DBOARD_ROOT=$R/tests/board -DZEPHYR_SDK_INSTALL_DIR=$ZEPHYR_SDK_INSTALL_DIR
west build -p always -b imx95_evk/mimx9596/m7 -d $B/<app>-evk $R/tests/board/<app> -- \
    -DZEPHYR_SDK_INSTALL_DIR=$ZEPHYR_SDK_INSTALL_DIR
# overlay and latch document the EVK build as imx95_evk/mimx9596/m7/ddr (RAM 42 MB)

# 2 scanout: same, plus the DPU variant on the EVK DDR board only
west build -p always -b imx95_evk/mimx9596/m7/ddr -d $B/scanout-evk-dpu $R/tests/board/imx95_m7_scanout -- \
    -DCONFIG_IMX95_M7_SCANOUT_ENABLE_DPU=y

# 4 engine, 7 scene: CMake runs cargo (thumbv7em-none-eabihf) and links libcomposition_engine.a
west build -p always -b verdin_imx95/mimx9596/m7 -d $B/engine-verdin $R/tests/board/imx95_m7_engine -- \
    -DBOARD_ROOT=$R/tests/board -DZEPHYR_SDK_INSTALL_DIR=$ZEPHYR_SDK_INSTALL_DIR
west build -p always -b imx95_evk/mimx9596/m7/ddr -d $B/scene-evk $R/tests/board/imx95_m7_scene
# alternative: cargo build --locked -p composition-ffi-staticlib --no-default-features \
#   --features panic-handler --target thumbv7em-none-eabihf --release, then pass
#   -DCOMPOSITION_ENGINE_LIB=<path to libcomposition_engine.a>

# 10 LDB probe sample: out-of-tree driver module
west build -p always -b verdin_imx95/mimx9596/m7 -d $B/ldb-probe-verdin $R/zephyr-drivers/imx95_ldb/samples/probe -- \
    -DBOARD_ROOT=$R/tests/board -DZEPHYR_EXTRA_MODULES=$R/zephyr-drivers/imx95_ldb \
    -DZEPHYR_SDK_INSTALL_DIR=$ZEPHYR_SDK_INSTALL_DIR
```

Notes:

- `yakogl` is not needed by any of the ten programs: the scene README says it is not used, and the engine links only this repository's crate (read from source). No YAKOGL_DIR and no clone belongs in the workflow. If a future program needs it, it would be cloned into a separate directory and passed as `YAKOGL_DIR`; that is not proposed now.
- Scanout, latch and overlay each have further configurations (DPU on, overlay placement, scene stage B); the README of each lists them. The workflow should run only the default per board plus, for DPU variants, the EVK DDR build, to keep the run short (inferred choice).
- Commands above are condensed from READMEs; the exact flags per app are those of its README and win if they differ.

## Reused pieces and open points

- `scripts/build-zephyr-apps.sh` (read from source, 2026-12-15) builds every `tests/board/*` and `tests/zephyr/*` app with the board of the first `west build -b` line of its README, and has an opt-in `--verdin-imx95` build of `imx95_m7` only. It therefore does not cover the ten programs, the Verdin board for nine of them, or the LDB sample, and it builds AM62P and QEMU apps as well. Extending it is a change under `scripts/` and is another plan item (build-script-all); this proposal does not depend on that. Until a script covers all ten, the workflow runs an explicit matrix of the commands above.
- Rust: `rustup target add thumbv7em-none-eabihf`; the project's cargo checks stay separate (`ci.yml`).
- The script supports Linux x86_64 only, which matches `ubuntu-latest`.

## Caching

- Zephyr workspace, SDK and venv: one cache entry keyed on the hash of `scripts/prepare-zephyr.sh`, so a pin change refreshes it. Sizes observed on 2026-11-28 (`docs/zephyr-workspace.md`): workspace 2.5 GB, SDK 829 MB, venv 53 MB. That would be the largest cache entry of the repository, against GitHub's 10 GB per-repository limit.
- Rust target and cargo registry: target added each run; a registry cache is optional.
- Not cached: build directories (pristine builds are the point, `-p always`).

## Expected run time

Not measured. A cold run would be dominated by `west update` and the SDK download; a warm run by roughly twenty small builds (ten programs, two boards, a few variants), plus two cargo builds. No figure is claimed. The first run would be timed and the number recorded with its date.

## Proposed workflow

```yaml
# Proposal only: this is not a file in .github/workflows/.
name: m7-build
on:
  pull_request:
    paths:
      - "tests/board/imx95_m7*/**"
      - "tests/board/boards/toradex/verdin_imx95/**"
      - "tests/board/dts/**"
      - "tests/board/soc/**"
      - "zephyr-drivers/imx95_ldb/**"
      - "scripts/prepare-zephyr.sh"
      - "crates/composition-ffi-staticlib/**"
      - "crates/composition-core/**"
      - "Cargo.lock"
      - ".github/workflows/m7-build.yml"
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        include:
          - { app: tests/board/imx95_m7,              board: verdin_imx95/mimx9596/m7 }
          - { app: tests/board/imx95_m7,              board: imx95_evk/mimx9596/m7 }
          # ... one pair per program 2-9 (EVK ddr where the README says so) ...
          - { app: zephyr-drivers/imx95_ldb/samples/probe, board: verdin_imx95/mimx9596/m7,
              extra: "-DZEPHYR_EXTRA_MODULES=${{ github.workspace }}/zephyr-drivers/imx95_ldb" }
    steps:
      - uses: actions/checkout@v5
      - uses: actions/cache@v4
        with:
          path: ${{ runner.temp }}/zephyr-prep
          key: zephyr-${{ hashFiles('scripts/prepare-zephyr.sh') }}
      - name: Prepare Zephyr v4.5.0 and arm-only SDK 1.0.1
        run: |
          sudo apt-get update
          sudo apt-get install -y --no-install-recommends cmake ninja-build device-tree-compiler
          scripts/prepare-zephyr.sh "$RUNNER_TEMP/zephyr-prep"
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: thumbv7em-none-eabihf
      - name: Build (host build only, not a hardware result)
        run: |
          ws="$RUNNER_TEMP/zephyr-prep/zephyr/workspace"
          sdk="$(ls -d "$RUNNER_TEMP"/zephyr-prep/zephyr/sdk/zephyr-sdk-*)"
          . "$RUNNER_TEMP/zephyr-prep/zephyr/venv/bin/activate"
          cd "$ws"
          west build -p always -b "${{ matrix.board }}" \
            -d "$RUNNER_TEMP/b/$(basename "${{ matrix.app }}")-$(echo "${{ matrix.board }}" | tr / _)" \
            "$GITHUB_WORKSPACE/${{ matrix.app }}" -- \
            -DBOARD_ROOT="$GITHUB_WORKSPACE/tests/board" \
            -DZEPHYR_SDK_INSTALL_DIR="$sdk" ${{ matrix.extra }}
```

Passing `-DBOARD_ROOT` for EVK builds is harmless (inferred; unchecked). The YAML was not run and is not validated; the matrix is abbreviated.

## Gating

Optional: path-filtered, not a required check, and non-blocking until it has run green on several pull requests (inferred policy). Its name and summary say "host build only". Its results never go into milestone tables; the evidence rules of `CONTRIBUTING.md` still apply.

## Not done here

Not measured: run time, cache behaviour, whether the YAML runs. Nothing was run on a runner or on a board for this document. No workflow file was created and `.github/` and `docs/ci.md` are unchanged.
