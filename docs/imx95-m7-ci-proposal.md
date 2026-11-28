# Proposal: building the i.MX95 M7 Zephyr apps in CI

Status: proposal only, written 2026-11-29. No workflow file exists for it, and `.github/workflows/ci.yml` and `docs/ci.md` are not changed by this document. The YAML below is a code block, not a file in `.github/`.

## Why

`docs/ci.md` says CI builds no board programs (read from source, `docs/ci.md`, 2026-11-29). The apps under `tests/board/imx95_m7*` (`imx95_m7`, `imx95_m7_scanout`, `imx95_m7_engine`, `imx95_m7_scmi_probe`) can therefore stop compiling against the pinned Zephyr without any check noticing. A separate, optional workflow would catch that.

## What it would and would not prove

- It would prove (inferred): each app configures, compiles and links for `imx95_evk/mimx9596/m7` with the pinned upstream Zephyr and the SDK's arm toolchain, and the engine app still links `composition-ffi-staticlib`.
- It would not prove: that anything runs. Nothing is loaded on a board or run in an emulator, so no scanout, latch, ownership or timing claim follows from it. A green run is never a hardware result and must not be cited for M2.
- It does not replace the host checks of `ci.yml` and must not be a required check (see Gating).

## Reused pieces (read from source, 2026-11-29)

- Zephyr and SDK pins: `scripts/prepare-zephyr.sh` pins Zephyr `v4.5.0`, SDK `1.0.1` (minimal bundle plus only `arm-zephyr-eabi`, with sha256 checks), west `1.5.0`, and fetches the west modules `cmsis cmsis_6 hal_nxp` shallow. The workflow calls the script, so the pin lives in one place. The script supports Linux x86_64 only, which matches `ubuntu-latest`.
- Build: `scripts/build-zephyr-apps.sh` builds every `tests/board/*` and `tests/zephyr/*` app, taking each board from the app's README `west build -b` line, with `ZEPHYR_WORKSPACE` and `ZEPHYR_SDK_INSTALL_DIR` set. Two points to settle before use:
  - It builds all apps, including the AM62P and QEMU ones, not only `imx95_m7*`. Either accept that (the QEMU and `am62p_r5f` apps then also need to build with the arm-only SDK) or add an app filter to the script. A filter is a change under `scripts/`, outside this item, so it goes to the planner. Until then the workflow below runs only the `imx95_m7*` apps through a short loop that uses the same `west build` line the script uses.
  - `imx95_m7_engine` also needs Rust with `thumbv7em-none-eabihf`, because CMake runs cargo (read from source, `tests/board/imx95_m7_engine/README.md`).

## Caching

- Zephyr workspace, SDK and venv: one cache entry keyed on the hash of `scripts/prepare-zephyr.sh`, so a pin change refreshes it. The script is idempotent and skips finished steps. Sizes observed on 2026-11-28 (`docs/zephyr-workspace.md`): workspace 2.5 GB, SDK 829 MB, venv 53 MB. That would be the largest cache entry of the repository, against GitHub's 10 GB per-repository limit.
- Rust target and cargo registry: `rustup target add` each run (cheap); a registry cache is optional.
- Not cached: build directories (pristine builds are the point, `-p always`).

## Expected run time

Not measured. A cold run would be dominated by `west update` and the download of about 172 MB of SDK archives; a warm run by four small builds. No figure is claimed. The first run would be timed and the number recorded with its date.

## Proposed workflow

```yaml
# Proposal only: this is not a file in .github/workflows/.
name: m7-build
on:
  pull_request:
    paths:
      - "tests/board/imx95_m7*/**"
      - "scripts/prepare-zephyr.sh"
      - "scripts/build-zephyr-apps.sh"
      - "crates/composition-ffi-staticlib/**"
      - "crates/composition-core/**"
      - ".github/workflows/m7-build.yml"
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v5
      - uses: actions/cache@v4
        with:
          path: ${{ runner.temp }}/zephyr-prep
          key: zephyr-${{ hashFiles('scripts/prepare-zephyr.sh') }}
      - name: Prepare pinned Zephyr and arm-only SDK
        run: |
          sudo apt-get update
          sudo apt-get install -y --no-install-recommends cmake ninja-build device-tree-compiler
          scripts/prepare-zephyr.sh "$RUNNER_TEMP/zephyr-prep"
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: thumbv7em-none-eabihf
      - name: Build the i.MX95 M7 apps (build only, not a hardware result)
        run: |
          ws="$RUNNER_TEMP/zephyr-prep/zephyr/workspace"
          export ZEPHYR_WORKSPACE="$ws"
          export ZEPHYR_SDK_INSTALL_DIR="$(ls -d "$RUNNER_TEMP"/zephyr-prep/zephyr/sdk/zephyr-sdk-*)"
          . "$RUNNER_TEMP/zephyr-prep/zephyr/venv/bin/activate"
          for app in tests/board/imx95_m7*; do
            [ -f "$app/CMakeLists.txt" ] || continue
            board=$(sed -n 's/.*west build.* -b \([^ ]*\).*/\1/p' "$app/README.md" | head -n 1)
            [ -n "$board" ] || { echo "no board in $app/README.md"; exit 1; }
            (cd "$ws" && west build -p always -b "$board" \
              -d "$RUNNER_TEMP/b/$(basename "$app")" "$GITHUB_WORKSPACE/$app")
          done
```

The `sed` line stands in for the script's own board lookup. Once `build-zephyr-apps.sh` can take an app filter, the loop is replaced by one call to it. The `imx95_m7_scanout` README has a DPU option off and on, and whether its first `west build` match is the right variant is unchecked.

## Gating

Optional: path-filtered, not a required check, and non-blocking until it has run green on several pull requests (inferred policy). Its name and summary say "build only". Its results never go into milestone tables; the evidence rules of `CONTRIBUTING.md` still apply.

## Not done here

Not measured: run time, cache behaviour, whether the YAML runs. Nothing was run on a runner or on a board for this document.
