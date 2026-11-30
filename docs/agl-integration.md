# Running the engine under AGL: a DRM lease next to Weston

Status: written 2026-11-29 from the tree at commit `b536b1edd290`. It puts together what is already on
`main` and links to it. **No new hardware result is claimed**: nothing was built, run or measured for
this file, and it counts toward no milestone. It covers SoW §4.1 (DRM Lease integration), §4.2 (Weston
coexistence), WP2 and WP5 in [`../SoW.md`](../SoW.md), and is the `docs/agl-integration.md` that SoW §12
lists.

## Tags

- **observed** (with its date, for example 2026-11-27): seen on a device on that date, in the linked doc or under
  `docs/platform-capabilities.md`. The date is on the same line or in the section heading. A line with this tag
  repeats a record; it does not add one.
- **read from source**: read in a source tree at the revision named in the linked doc. It says what
  the code does, not what a board does.
- **inferred**: a conclusion drawn from those lines, or from a board that is not the target. A line
  without a tag is inferred.
- **not measured**: nobody has looked. The linked open question says what would settle it.
- **desk only**: no dated record of this step running on a board was found on `main`. It may have
  been built or read on the development machine; that is said where it matters.

Every step below carries one of these, or `desk only`. The dated records are in
[`m1-imx95/lease-run.md`](m1-imx95/lease-run.md) and
[`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal).

## 0. How it fits together

- SoW §4.1: the engine takes a DRM device or an **already obtained lease fd**. A lease gives exclusive
  access to the leased objects, so in the first AGL model the engine owns the whole leased output and
  its usable planes. Producers send buffers to the engine; they do not commit the same CRTC.
- SoW §4.2: the first mode is the standalone leased output, which needs no Weston change. The
  Weston-owned-output mode is later work, because a lease does not let a second process change planes
  on a CRTC Weston still owns.
- The pieces: `drm-lease-manager` (a daemon that holds the DRM master and hands out leases on a Unix
  socket), `libdlmclient` (the client that asks for one and gets an fd), the engine's DRM backend
  (`crates/composition-drm`, which takes that fd), and Weston, which may run on the other connectors.

## 1. The DRM lease: drm-lease-manager and libdlmclient

1. **What a lessee can see and test.** A lessee sees only the leased connector, CRTC and planes, and
   can run `TEST_ONLY` commits on them. Read from source (mainline 6.18, 2026-11-28) in
   [`drm-lease-source.md`](drm-lease-source.md). The kernel lease route on the NanoPC-T6 (primary plus
   six overlays) was observed 2026-11-27, as that file's opening paragraph says.
2. **The client interface.** Four functions and one opaque type in `libdlmclient/dlmclient.h`. Read
   from source (2026-11-28) in [`dlm-client-api-source.md`](dlm-client-api-source.md), at the commit
   `docs/dlm-aarch64.md` pins. desk only for the API itself; the run is step 4.
3. **The aarch64 build.** [`dlm-aarch64.md`](dlm-aarch64.md) pins three sources by full commit hash
   (drm-lease-manager `0.1.0`, libdrm `2.4.123`, tomlc99) and records a build on the x86-64
   development machine on 2026-11-28 (observed on the development machine, not on a board).
   `scripts/build-dlm-aarch64.sh`, read from the script:
   - takes the first cross toolchain it finds (`DLM_CC`, `aarch64-linux-gnu-gcc`,
     `aarch64-linux-musl-gcc`, `zig cc`, clang with `DLM_SYSROOT`, then clang with a Debian arm64
     sysroot and aarch64 GNU binutils unpacked under the dependency directory) and prints which;
   - fetches each source by 40-hex hash only, checks out detached and compares `HEAD` with the pin;
   - cross-builds libdrm (static, GPU drivers off), tomlc99 as `libtoml.a` plus a `.pc` file, and
     drm-lease-manager with docs, tests and systemd off;
   - writes `bin/` and `lib/` under `$BUILD_DIR/out`, runs `file` on the executables and fails
     unless `drm-lease-manager` is `ARM aarch64`, and only warns (does not fail) if it is not
     statically linked; it refuses source and build directories under
     `/tmp` or `/var/tmp`.
4. **Run on the Verdin iMX95, observed 2026-11-27.** The daemon built by that script, started from
   `/tmp` with a config that lists the LVDS connector and two planes, granted a lease that carries the
   overlay, and the harness composed two planes through it (`--source dlm`). The details, commands
   and the Weston stop and restore around it are in [`m1-imx95/lease-run.md`](m1-imx95/lease-run.md);
   read that file for what it does and does not show. `docs/dlm-aarch64.md` still says "nothing has
   been run on a board" in its status line; it predates this record, and this file does not edit it.
5. **Lease loss or revocation.** Not measured here; follow the lease-run record and the
   [`open-issues.md`](open-issues.md) table rather than this file. desk only.
6. **The engine's own adapter for libdlmclient.** SoW §4.1 asks for a small optional adapter. This
   file does not describe code beyond what the lease-run record names (`tools/drm-harness`, `--source
   kernel-lease` and `--source dlm`); whether a production adapter exists is for
   [`architecture.md`](architecture.md). desk only.

## 2. Coexistence with Weston

What the sources say, none of it a board run on the i.MX95:

1. **No lease code in the Weston on the NXP side.** NXP's `weston-imx` has no lease code at the three
   revisions searched. Read from source (2026-11-28) in [`weston-imx-lease.md`](weston-imx-lease.md),
   with the diff against upstream in [`weston-imx-nxp-read.md`](weston-imx-nxp-read.md). desk only.
2. **Upstream Weston.** Released `12.0.5` and `16.0.2` have no lease XML and no lease search hit.
   Read from source (2026-11-28) in [`weston-drm-lease-source-read.md`](weston-drm-lease-source-read.md);
   plane assignment in the DRM backend is in [`weston-release-read.md`](weston-release-read.md). desk only.
3. **What AGL ships.** AGL carries lease patches that make Weston a lease **client**
   (`-Ddrm-lease=true`, taking an fd from `drm-lease-manager`), not a lease source. Read from source
   (2026-11-28) in [`agl-weston-version-source.md`](agl-weston-version-source.md). desk only.
4. **What the Toradex layers say.** They contain no Weston recipe and no lease setting; the recipe is
   in NXP `meta-imx`. That the Toradex image builds that recipe is inferred, not read. Read from
   source (2026-11-28) in [`toradex-weston-recipe-source.md`](toradex-weston-recipe-source.md). desk only.
5. **Weston running while the engine leases, on the Verdin iMX95.** Weston was **stopped** for the
   lease run and restored afterwards; it did not own another connector (one panel). observed
   2026-11-27 in [`m1-imx95/lease-run.md`](m1-imx95/lease-run.md), section "Weston before and after".
   Coexistence on this board is therefore not measured (open issue WP5-07 below).
6. **Idle-board survey.** Three Linux DRM boards were read over ssh on 2026-11-28: none runs a
   compositor, and each would need a second sink or a started compositor for the trial. observed
   2026-11-28 in [`wp5-coexistence-survey.md`](wp5-coexistence-survey.md). It is a survey, not the trial.
7. **Coexistence trial on a CM4 (portability evidence only).** A compositor-owned connector and a
   drm-lease-manager lease on the other connector, on one vc4 card, with a second harness standing in
   for the compositor in one row. observed 2026-11-28 in
   [`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal);
   that file says it says nothing about the i.MX95 or Weston and counts toward no milestone. The
   trial plan is [`wp5-compositor-trial-plan.md`](wp5-compositor-trial-plan.md). The Weston-owned
   output mode (§4.2, mode 2) has no run. desk only.

## 3. Cross-build steps for the aarch64 side

Commands, as the linked READMEs give them. Both exist on `main`; both are run by the person following
this file, not by it. Steps 3.1 and 3.2 were built on the development machine and by CI, never on the
board itself; the harness binary running on the board is part of the dated record in
`m1-imx95/lease-run.md` (observed 2026-11-27).

```sh
# 3.1  the engine side: probe + drm-harness, static aarch64 musl, linked by rust-lld
scripts/cross-aarch64.sh --locked -p composition-drm
scripts/cross-aarch64.sh --locked -p composition-drm --example probe
scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness

# 3.2  the lease side: drm-lease-manager, dlm-client-test, libdlmclient.a
#      pass a dependency directory outside /tmp and /var/tmp
scripts/build-dlm-aarch64.sh "$CONNECTED_DEPS_DIR"
#      route override, e.g. DLM_CC="zig cc -target aarch64-linux-musl" scripts/build-dlm-aarch64.sh DIR
```

- 3.1 `scripts/cross-aarch64.sh`: see [`../scripts/cross-aarch64-README.md`](../scripts/cross-aarch64-README.md)
  for the toolchain routes and the cache. CI runs these three `--locked` lines, as in `.github/workflows/ci.yml` ([`ci.md`](ci.md)); that
  step only compiles and links. Built on the development machine and in CI. A run of the result on
  the Verdin iMX95 is observed 2026-11-27 in the lease-run record.
- 3.2 `scripts/build-dlm-aarch64.sh`: see section 1, step 3. Built on the development machine
  2026-11-28; run on the board observed 2026-11-27 per the lease-run record. The two dates are as
  that record gives them; the host and board clocks may differ.
- 3.3 (no command here) copying the binaries to the board's `/tmp` and starting the daemon: the exact command line and
  config are in the lease-run record (observed 2026-11-27) and in `dlm-aarch64.md` "Run on the board".
  This file repeats neither.
- Installing the daemon into an AGL image (the `meta-agl-drm-lease` route in
  `agl-weston-version-source.md` §5): desk only.

## 4. Open questions

Not edited and not restated here; read them in [`open-issues.md`](open-issues.md):

- **WP5-01**: which Weston the board and AGL ship, and whether it carries lease support. The source
  reads above are the desk side; the `weston --version` observation on the running image is the
  missing board side. not measured.
- **WP5-07**: coexistence (a leased output while Weston owns another connector). The Verdin setup has
  one panel; the CM4 trial in section 2, step 7 is the only dated record of the shape. not measured
  on the i.MX95.

The surrounding analysis is in [`wp5-gap-analysis.md`](wp5-gap-analysis.md) and
[`wp5-evidence.md`](wp5-evidence.md).
