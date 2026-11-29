# WP5 design sketch: shipping the engine and the lease client in a Yocto/AGL image

Written 2026-11-30. This page is a **design sketch** for SoW §8 WP5. It serves the reproducible demo (WP5-08, [`wp5-demo.md`](wp5-demo.md)) and the AGL side of the upstreaming proposal ([`wp5-proposal.md`](wp5-proposal.md) §5). It describes how a Yocto layer could build and install the engine's C library, its header and the lease client. The example placement is a layer next to `meta-agl-drm-lease`.

**bitbake: not run.** No recipe on this page has been parsed, fetched, built or packaged, and no Yocto build tree was set up. `cargo-bitbake`, `devtool` and `bitbake-layers` were not run either. The recipe text below is a sketch in a code block. It is not a file in this repository, and none is proposed as a commit. Each line of it comes either from existing recipes (read from source) or from what the build classes are believed to do (inferred). Nothing here says that AGL or any maintainer would accept a layer or a recipe.

## Tags

- **read from source (date)**: read in a named file on that date. For files of other projects, the pinned commit is named.
- **inferred**: derived from what was read. Not run.
- **not run** / **not tested** / **not measured**: no such run or measurement exists.

## 1. What was read

| Item | Source and pin | Tag |
| --- | --- | --- |
| Layer `meta-agl-drm-lease`: collection `agl-drm-lease`, priority 80, `BBFILES` matches `recipes-*/*/*.bb` and `.bbappend`, `LAYERDEPENDS_agl-drm-lease = "core"`, `LAYERSERIES_COMPAT_agl-drm-lease = "wrynose"` | `meta-agl-drm-lease/conf/layer.conf` of `meta-agl` (`https://gerrit.automotivelinux.org/gerrit/AGL/meta-agl`), branch `master`, commit `3cb893411904a7fe1ff27e9c76011c8210f012ce`. This is the commit that [`agl-contribution-policy-read.md`](agl-contribution-policy-read.md) records. The cached clone's `HEAD` was checked to be this commit on 2026-11-30 | read from source (2026-11-30) |
| Recipe of the lease manager: `LICENSE = "Apache-2.0"`, `LIC_FILES_CHKSUM = "file://LICENSE;md5=3b83ef96387f14655fc854ddc3c6bd57"`, `SRC_URI` is the AGL gerrit `src/drm-lease-manager` on `branch=${AGL_BRANCH}`, `PV = "0.2+git${SRCPV}"`, `SRCREV = "e9cd6b5c03f707709310b0ab91e9b9da41c296e5"`, `inherit meson pkgconfig`, `inherit systemd`, `inherit ptest`, `DEPENDS = "libdrm libcheck fff tomlc99"`, `RDEPENDS:${PN} = "drm-lease-manager-init"`, `PACKAGES =+ "libdlmclient"`, `FILES:libdlmclient = "${libdir}/libdlmclient${SOLIBS}"`, `SYSTEMD_SERVICE:${PN} = "drm-lease-manager.service"` | `meta-agl-drm-lease/recipes-graphics/drm-lease-manager/drm-lease-manager_git.bb`, same commit | read from source (2026-11-30) |
| The daemon's unit: `ExecStart=drm-lease-manager --config=/etc/xdg/drm-lease-manager/drm-lease-manager.ini -t`, `Group=video`, `UMask=0007`, `RuntimeDirectory=drm-lease-manager` | `.../drm-lease-manager/drm-lease-manager.service`, same commit | read from source (2026-11-30) |
| The config recipe `drm-lease-manager-init.bb` (`LICENSE = "MIT"`, `PACKAGE_ARCH = "${MACHINE_ARCH}"`, `S = "${UNPACKDIR}"`) installs `drm-lease-manager.ini`. That file holds one lease, `name="lease0"`, `connectors=["Virtual-1"]` | `.../drm-lease-manager-init.bb` and `.../drm-lease-manager-init/drm-lease-manager.ini`, same commit | read from source (2026-11-30) |
| The layer also has `recipes-support/tomlc/tomlc99_git.bb`, `tomlc17_git.bb`, `recipes-support/fff` and `recipes-graphics/weston/weston_15.0.%.bbappend` | directory listing, same commit | read from source (2026-11-30, file names only) |
| The lease manager built for this project's M1 runs is pinned at `68c48758c46d93c8e83abb2fb1ec168fa13d1a53` (version `0.1.0`), **not** at the recipe's `e9cd6b5c03f7`. The two were not compared | [`dlm-aarch64.md`](dlm-aarch64.md), "Pinned source" | read from source (2026-11-30, this repo) |
| Licence of `drm-lease-manager` and `libdlmclient`: Apache-2.0, at `68c48758c46d` | [`third-party-licences.md`](third-party-licences.md) §3.1; the recipe's `LICENSE` line above agrees for `e9cd6b5c03f7` | read from source (2026-11-28 in that page; recipe line 2026-11-30) |
| The lease client `drm-harness` does **not** link `libdlmclient`. It speaks the daemon's socket protocol itself (`src/wire.rs`). Socket directory: `--dlm-dir <DIR>`, else `$DLM_RUNTIME_PATH`, else `/var/run/drm-lease-manager` | `tools/drm-harness/README.md`; [`third-party-licences.md`](third-party-licences.md) §3.1 says the same | read from source (2026-11-30, this repo) |
| `drm-harness` is the `[[bin]]` of package `composition-drm-harness`. Its dependencies are `composition-core`, `composition-drm`, `composition-trace`, `drm = "0.15"`, `signal-hook` (no default features) and `rustix = "1"` | `tools/drm-harness/Cargo.toml` | read from source (2026-11-30, this repo) |
| `composition-ffi` is `crate-type = ["rlib"]` only. `composition-ffi-staticlib` builds `libcomposition_engine.a` (`[lib] name = "composition_engine"`, `crate-type = ["staticlib"]`, features `std` (default) and `panic-handler`). There is no `cdylib` in the workspace | `crates/composition-ffi/Cargo.toml`, `crates/composition-ffi-staticlib/Cargo.toml`, a search for `cdylib` in every `Cargo.toml` under `crates/`, `tools/` and `backends/` | read from source (2026-11-30, this repo) |
| The C header is `crates/composition-ffi/include/composition_engine.h`. There is no `include/` at the repository root. The header is written by hand and "must match crates/composition-ffi/src"; `ce_abi_check()` checks the structure sizes at run time | the header, lines 1 to 14 | read from source (2026-11-30, this repo) |
| Workspace: `rust-version = "1.83"`, `edition = "2021"`, `license = "Apache-2.0"`, `Cargo.lock` committed | `Cargo.toml`, `Cargo.lock` | read from source (2026-11-30, this repo) |
| The cross-build used so far: `scripts/cross-aarch64.sh`, target `aarch64-unknown-linux-musl`, fully static, linked by `rust-lld`, with a fallback to `aarch64-unknown-linux-gnu` | header of `scripts/cross-aarch64.sh` | read from source (2026-11-30, this repo) |
| Board image of the M1 demo: Toradex Reference Multimedia Image 7.8.0, `scarthgap`, Yocto, not Torizon, Weston 12.0.4 | [`wp5-demo.md`](wp5-demo.md) §1, which cites board observations of 2026-11-27 and 2026-11-28 | read from source (2026-11-30, this repo) |

## 2. What would be shipped

| Deliverable | Form | Basis |
| --- | --- | --- |
| `libcomposition_engine.a` and `composition_engine.h` | Static library from `composition-ffi-staticlib` with feature `std`, for a hosted Linux target, plus the header, for C compositors. The source does **not** offer a shared library. One would need a new `cdylib` crate, which this sketch does not add | read from source for the crate types; the choice is inferred |
| `drm-harness` | One executable from package `composition-drm-harness`: the lease client and demo tool | read from source (`tools/drm-harness/Cargo.toml`) |
| Lease manager daemon and `libdlmclient` | Not rebuilt by a new recipe. The layer's existing `drm-lease-manager` recipe provides both. This project's recipe would only depend on the daemon at run time | inferred |
| Lease configuration for a machine | A `drm-lease-manager-init.bbappend` that replaces the `Virtual-1` lease with the board's connector. On the M1 board that is `LVDS-1` (see [`wp5-demo.md`](wp5-demo.md) §1) | inferred from the config recipe above |

Whether a C consumer wants the `std` build or the `no_std` one is open. The size of either is **not measured** here.

## 3. Rust in the recipe: two options

Both options are inferred. Neither was run.

1. **`cargo-bitbake` output with `inherit cargo`.** `cargo bitbake`, run in the repository, writes a recipe with one `crate://crates.io/<name>/<version>` entry in `SRC_URI` per locked crate. The `cargo` class is believed to be in `openembedded-core` (inferred). Whether it exists, and what its helpers are called, in the `wrynose` and `scarthgap` trees was **not checked**. The crate list has to be generated from the committed `Cargo.lock`. This sketch does not generate it, because `cargo-bitbake` was not installed or run.
2. **`inherit cargo` with a vendored tree.** `cargo vendor` output is packed as a second `SRC_URI` entry and the build runs offline. The recipe is simpler, the source download larger, and the vendored crates' licences still have to be listed. Same status: not run.

The sketch uses option 1, with the generated list replaced by a placeholder comment.

## 4. Sketch: `composition-engine_git.bb`

Placement (inferred): `recipes-graphics/composition-engine/composition-engine_git.bb`, in a layer whose `LAYERDEPENDS` names `agl-drm-lease`, so that the recipe can name `drm-lease-manager`. The repository URL is the `repository` field of the workspace `Cargo.toml`.

```bitbake
SUMMARY = "Hardware composition engine (C ABI) and DRM lease client"
HOMEPAGE = "<PROJECT-PAGE-OF-THE-REPOSITORY>"

# --- Licence: OWNER DECISION, left unfilled on purpose. ----------------------
# See docs/wp5-licence-options.md and docs/wp5-proposal.md section 2. Today the
# repository says Apache-2.0 (LICENSE, Cargo.toml); this sketch does not decide.
LICENSE = "<OWNER-DECIDES>"
LIC_FILES_CHKSUM = "file://LICENSE;md5=<FILL-AFTER-THE-LICENCE-DECISION> \
                    file://NOTICE;md5=<FILL-AFTER-THE-NOTICE-HOLDER-IS-NAMED>"

SRC_URI = "git://github.com/signal-slot/hwlayer-manager.git;protocol=https;branch=main"
SRCREV = "<PIN-A-FULL-40-HEX-COMMIT>"
PV = "0.0+git${SRCPV}"
# S: the AGL recipes of the release read use ${UNPACKDIR}; set S to where the
# release's git fetcher unpacks (release specific, NOT CHECKED).

# Written by `cargo bitbake` from Cargo.lock (NOT RUN): one crate:// entry per
# locked crate, and the licence checksums of those crates.
# SRC_URI += "crate://crates.io/<name>/<version> ..."
# LIC_FILES_CHKSUM += "file://<crate licence file>;md5=<...>"

inherit cargo

# Workspace floor is Rust 1.83 (Cargo.toml). The release's Rust must be at
# least that: NOT CHECKED against any release.
# drm-harness is expected to link no C library: the static musl build of
# scripts/cross-aarch64.sh links it without one (inferred; the build scripts
# of the drm crates were NOT read).
DEPENDS = ""

# Build the two packages. Shown as plain cargo calls; inside the real class
# they must go through its ${CARGO} and environment (NOT RUN).
do_compile() {
    cargo build --release --locked -p composition-ffi-staticlib
    cargo build --release --locked -p composition-drm-harness
}

do_install() {
    install -d ${D}${bindir} ${D}${libdir} ${D}${includedir}
    install -m 0755 <CARGO-TARGET-DIR>/release/drm-harness ${D}${bindir}/drm-harness
    install -m 0644 <CARGO-TARGET-DIR>/release/libcomposition_engine.a ${D}${libdir}/
    install -m 0644 ${S}/crates/composition-ffi/include/composition_engine.h ${D}${includedir}/
}

PACKAGES =+ "${PN}-harness"
FILES:${PN}-harness = "${bindir}/drm-harness"
FILES:${PN}-staticdev = "${libdir}/libcomposition_engine.a"
FILES:${PN}-dev = "${includedir}/composition_engine.h"

# The harness needs the lease daemon at run time. The daemon's unit makes
# /run/drm-lease-manager (RuntimeDirectory=); the harness defaults to
# /var/run/drm-lease-manager, or takes --dlm-dir / DLM_RUNTIME_PATH.
RDEPENDS:${PN}-harness = "drm-lease-manager"

# libdlmclient is NOT needed by drm-harness (it has its own src/wire.rs). Add
# drm-lease-manager to DEPENDS only for a C consumer that links libdlmclient.
```

Notes on the sketch. All of them are inferred, none was run:

- `<CARGO-TARGET-DIR>` stands for the cargo output directory of the class, including the target triple sub-directory. Its real variable name was not checked.
- The `-dev` / `-staticdev` split follows bitbake's default package names. How these `FILES` lines interact with the defaults was not tested.
- A Yocto build uses the image's cross toolchain and a glibc target triple, not the musl target of `scripts/cross-aarch64.sh`. The recipe therefore gives a dynamically linked `drm-harness`, a different binary from the demo's. Whether it passes the M1 scenes is **not tested**.
- The `drm-harness` unit (systemd) is not in the sketch. The demo starts the harness by hand ([`wp5-demo.md`](wp5-demo.md) §5).
- `cargo test` does not run in the sketch. A `ptest` package, as the lease manager recipe has, is left out.

## 5. Dependencies on the lease side

| Dependency | Relation | Basis |
| --- | --- | --- |
| `drm-lease-manager` (daemon) | Needed at run time: `drm-harness --source dlm --lease <NAME>` connects to the daemon's socket. The recipe says `RDEPENDS` | read from source (`tools/drm-harness/README.md`); the `RDEPENDS` is inferred |
| Socket directory | The unit creates `/run/drm-lease-manager`. The harness default is `/var/run/drm-lease-manager`. These are the same directory only where `/var/run` points to `/run`; that was not checked on any image. `--dlm-dir /run/drm-lease-manager` avoids the question | read from source (unit, README); the equivalence is inferred |
| Access | The unit runs with `Group=video` and `UMask=0007`, so the harness user needs group `video` to reach the socket | read from source (unit); consequence inferred, **not tested** |
| `libdlmclient` | Build-time only, for a C client of the lease protocol. The harness does not use it. The layer's recipe packages `${libdir}/libdlmclient${SOLIBS}` separately | read from source (recipe); consequence inferred |
| Lease configuration | `drm-lease-manager-init` installs one lease on `Virtual-1`. The M1 demo needs a lease on the board's panel connector, so an image would ship a machine-specific `.ini` through a `.bbappend` | read from source (config recipe); packaging inferred |
| Daemon version | The layer pins `e9cd6b5c03f7` (`0.2+git`). This project's evidence is from `68c48758c46d` (`0.1.0`) | read from source; compatibility **not tested** |
| Release | The layer declares `wrynose`. The M1 board image is `scarthgap` | read from source; whether the layer builds on `scarthgap` is **not tested** |

## 6. Licence fields

- `LICENSE` and `LIC_FILES_CHKSUM` are **placeholders** in the sketch. The licence of this project's code is an owner decision ([`wp5-licence-options.md`](wp5-licence-options.md), [`wp5-proposal.md`](wp5-proposal.md) §2). This page does not decide it.
- After the decision, the checksum is the md5 of the `LICENSE` file at the pinned commit. Today the repository's `LICENSE` is the Apache License 2.0 text, and `NOTICE` names "The hwlayer-manager contributors" as holder (read from source, 2026-11-30).
- A built image also carries the licences of every crate in `Cargo.lock` that ends up in the output. [`third-party-licences.md`](third-party-licences.md) §2 lists them, with each one's licence field (read from source there, 2026-11-29). In a recipe they would come from the `cargo bitbake` output (inferred, not run).
- The licence of recipe metadata is separate from the licence of the code it builds. AGL's own recipes in this layer use `MIT` for metadata-only recipes, for example `drm-lease-manager-init.bb` (read from source, 2026-11-30). What licence a recipe sent to AGL would carry is for the owner and AGL ([`agl-contribution-policy-read.md`](agl-contribution-policy-read.md)).
- AGL's AI-coding rules apply to anything sent there. A human must author and sign off the submission. This page is AI-drafted text, not a patch ([`agl-contribution-policy-read.md`](agl-contribution-policy-read.md)).

## 7. What is untested

- **bitbake: not run.** Nothing was parsed, fetched or built, and no `do_compile`, `do_install` or `do_package` ran. No `devtool`, `bitbake-layers` or `cargo-bitbake` run either.
- Variable names come from the AGL recipes read above and from what the classes are believed to provide. `<CARGO-TARGET-DIR>` and the plain `cargo build` calls are placeholders.
- No Yocto release was checked for its Rust version or for the `cargo` class and its helpers.
- The layer declares `wrynose` and the board image is `scarthgap`. Whether the layer can be used on that image is **not tested**.
- A glibc, dynamically linked `drm-harness` has not been built or run. Only the static musl one has ([`wp5-demo.md`](wp5-demo.md)).
- `libcomposition_engine.a` has been linked into a C program on the host only ([`wp5-proposal.md`](wp5-proposal.md), O2). It has not been linked in a Yocto sysroot.
- Size, build time and run time are **not measured**.
- No upstream acceptance is promised or implied.

## 8. Decisions for the owner

1. The licence of the project's code and the holder named in `NOTICE`. This fills `LICENSE` and `LIC_FILES_CHKSUM`.
2. Static library only, or a `cdylib` crate for a shared library. The second changes the Cargo workspace and is outside this sketch.
3. Where a recipe lives: in `meta-agl-drm-lease`, in a separate layer, or only in this repository's documentation.
4. Which daemon version the image pins: the layer's `e9cd6b5c03f7`, or `68c48758c46d`, which this project's evidence uses.
5. Which Yocto release to target (`wrynose` like the layer, or `scarthgap` like the board image).
