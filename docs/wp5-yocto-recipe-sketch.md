# WP5: sketch of a Yocto/AGL recipe for the engine (not tested)

Status: design sketch, written 2026-11-29 from repository docs only. **Not
tested**: no layer was fetched, no recipe was parsed by bitbake, no image was
built. Tags: *read from source (2026-11-29)* means the line restates the named
repository doc (which records its own read date); *inferred* means no
repository doc says it.

## 1. What would ship

- `composition-ffi-staticlib`: crate type `staticlib`, library name
  `composition_engine`, with the C header
  `crates/composition-ffi/include/composition_engine.h`. Read from source
  (2026-11-29): `crates/composition-ffi-staticlib/Cargo.toml`, workspace
  `Cargo.toml`. A `cdylib` is not defined anywhere in the workspace; offering
  one is inferred.
- `drm-harness` (package `composition-drm-harness`, `tools/drm-harness`): the
  demo binary that takes a lease. Read from source (2026-11-29):
  `tools/drm-harness/Cargo.toml`. It speaks the daemon's socket protocol with
  its own Rust code and does not link `libdlmclient`:
  `docs/dlm-client-api-source.md`.
- `drm-lease-manager` and `libdlmclient`: an existing dependency, not offered
  code. One upstream tree, pinned in `docs/dlm-aarch64.md` at
  `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, meson project version `0.1.0`,
  licence Apache-2.0. Read from source (2026-11-29): `docs/dlm-aarch64.md`,
  `docs/third-party-licences.md`.
- Build inputs of the daemon: libdrm `>= 2.4.89` and tomlc99 (`libtoml`).
  Read from source (2026-11-29): `docs/dlm-client-api-source.md`,
  `docs/dlm-aarch64.md`.

## 2. Recipe outline

Rust build route, options only:

- `meta-rust` or a `cargo` bbclass in the target release's oe-core. Which one
  exists in the chosen release is inferred and unchecked.
- Cross target: the repository's own route is `aarch64-unknown-linux-musl`
  through `scripts/cross-aarch64.sh`, with `rust-lld` and no committed
  `.cargo/config.toml`. Read from source (2026-11-29):
  `scripts/cross-aarch64.sh`. A Yocto build would use its own target triple
  and sysroot instead (inferred).
- Workspace edition 2021, `rust-version = "1.83"`. Read from source
  (2026-11-29): workspace `Cargo.toml`. All external crates come from
  crates.io and are pinned by `Cargo.lock`: `docs/third-party-licences.md`.
  Offline fetch of them in bitbake (`cargo-update-recipe-crates` or a vendor
  step) is inferred.

```
# sketch, not tested: no layer, no bitbake parse, no image build
SUMMARY = "Hardware composition engine: C ABI library and DRM lease harness"
HOMEPAGE = "https://github.com/signal-slot/hwlayer-manager"
LICENSE = "Apache-2.0"            # owner decision open, see section 3
LIC_FILES_CHKSUM = "file://LICENSE;md5=<placeholder> \
                    file://NOTICE;md5=<placeholder>"
SRC_URI = "git://github.com/signal-slot/hwlayer-manager.git;protocol=https;branch=main"
SRCREV = "<pinned full commit hash, placeholder>"
S = "${WORKDIR}/git"

inherit cargo                      # or meta-rust; option, inferred
CARGO_BUILD_FLAGS += "-p composition-ffi-staticlib -p composition-drm-harness"

do_install() {
    install -d ${D}${bindir} ${D}${libdir} ${D}${includedir}
    install -m 0755 <target-dir>/drm-harness ${D}${bindir}
    install -m 0644 <target-dir>/libcomposition_engine.a ${D}${libdir}
    install -m 0644 crates/composition-ffi/include/composition_engine.h \
        ${D}${includedir}
}
# Split -staticdev / -dev packages as usual (inferred).
RDEPENDS:${PN} = "drm-lease-manager"   # runtime: daemon owns the connector
```

- Licence files: `LICENSE` is the Apache-2.0 text and `NOTICE` names "The
  hwlayer-manager contributors". Neither names a copyright holder.
  Read from source (2026-11-29): `docs/third-party-licences.md`, `NOTICE`.
  Checksums above are placeholders; none was computed.
- The linked `drm*` crates are MIT, so a distributed binary should ship their
  notices. Read from source (2026-11-29): `docs/third-party-licences.md`.
- Runtime: `drm-lease-manager` must run as root with a config and an existing
  socket directory, and the client reads `DLM_RUNTIME_PATH`.
  Read from source (2026-11-29): `docs/dlm-aarch64.md`,
  `docs/dlm-client-api-source.md`.
- Whether `drm-lease-manager` has a recipe is layer-specific. AGL's
  `meta-agl-drm-lease` makes Weston depend on it
  (`PACKAGECONFIG[drm-lease]`, build dependency `drm-lease-manager`). Read
  from source (2026-11-29): `docs/agl-weston-version-source.md`. That the same
  recipe name serves a standalone harness is inferred.

## 3. Open questions

- Layer to target: Toradex BSP or AGL. Read from source (2026-11-29):
  the Toradex layers (`meta-toradex-nxp`, `meta-toradex-bsp-common`) contain
  no Weston recipe and no lease setting, only `weston-init` appends
  (`docs/toradex-weston-recipe-source.md`). AGL appends to Weston 13.0.x
  (`unagi`) or 15.0.x (`vimba`) and has the `drm-lease` option and
  `drm-lease-manager` (`docs/agl-weston-version-source.md`). Which fits the
  owner's goal is open.
- Rust toolchain version in that release: not read. Neither doc records it.
  Needs `>= 1.83` (workspace `Cargo.toml`). Whether the release's Rust meets
  that is not known.
- Licence: Apache-2.0 (repository today) or MIT (what a Weston or libliftoff
  offer might need). An owner decision; this sketch does not decide it and
  `LICENSE` above only restates the current state.
- Recipe maintainer: open. A recipe in an upstream layer needs a named person
  who accepts patches; none is named in any repository doc (inferred).
- Whether the Toradex image builds Weston from NXP `meta-imx` (12.0.5.imx) or
  from oe-core is not settled by source. Read from source (2026-11-29):
  `docs/toradex-weston-recipe-source.md`.
- Which drm-lease-manager revision a layer would carry is open; the protocol
  has no version, so client and daemon must come from compatible trees
  (inferred in `docs/dlm-client-api-source.md`).

## 4. Not measured, not tested

- No Yocto or AGL image was built. No recipe was parsed or run by bitbake. The
  pseudo-recipe above is not tested and may not parse.
- No layer was fetched for this sketch; layer facts are copied from the
  repository docs, which record their own pins and read dates.
- No cdylib exists. No `.bb` or `.bbappend` file exists in the repository.
- Not measured: build time, image size, binary size on the target, runtime
  behaviour of the harness or the engine under a Yocto-built userland.
- No claim is made that a layer maintainer would accept this recipe.

## See also

- [toradex-weston-recipe-source.md](toradex-weston-recipe-source.md)
- [agl-weston-version-source.md](agl-weston-version-source.md)
- [dlm-aarch64.md](dlm-aarch64.md)
- [dlm-client-api-source.md](dlm-client-api-source.md)
- [third-party-licences.md](third-party-licences.md)
- [../NOTICE](../NOTICE), [../scripts/cross-aarch64.sh](../scripts/cross-aarch64.sh)
