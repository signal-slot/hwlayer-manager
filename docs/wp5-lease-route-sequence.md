# The lease route, step by step (WP5)

Written 2026-11-29 for plan #470 item `lease-route-sequence`. It assembles facts that other docs of this
repository already recorded, plus a read of this repository's own code on 2026-11-29 (commit `6e88233`). No
board was touched, nothing was run or built, and no upstream source was re-fetched. It promises no upstream
acceptance of anything.

Tags: **read from source** `(date, file:commit)`, **observed** `(date, record)` or **inferred**. A step that
no one has seen on a board is marked **not observed** (or **not measured** when it is a number).

Sources and pins:

| Short name | What | Pin |
|---|---|---|
| kernel | `drivers/gpu/drm/drm_lease.c` and friends | `v6.18` = `7d0a66e4bb9081d75c82ec4957c50034cb0ea449` (`docs/drm-lease-source.md` §1) |
| dlm | AGL drm-lease-manager and libdlmclient | `68c48758c46d93c8e83abb2fb1ec168fa13d1a53` (`docs/dlm-aarch64.md`) |
| weston | upstream Weston `12.0.5` and `16.0.2` | `3d2cd9978c68c6338e902e9369266dbe8c4766c3`, `530ae6c769d2fd55ea5157542654810be81a3193` (`docs/weston-release-read.md`) |
| agl-patches | `meta-agl-drm-lease` Weston patches | `meta-agl` tag `unagi_20.92.0` = `8611917335f6d1f5b29ea495c8f4c2c914183e8a` (`docs/weston-imx-lease.md` §4) |
| harness | this repository's `tools/drm-harness`, `crates/composition-drm` | `6e88233` |
| cm4 | the coexistence trial | `docs/observed/bcm2711-cm4-coexistence-2026-11-28.md` |

`docs/dlm-client-api-source.md` and `docs/weston-drm-lease-source-read.md` are **not on this tip** (checked
2026-11-29), so nothing below cites them. Where a step would benefit from them it says so.

## 1. Who holds what (summary)

| Object | Holder, drm-lease-manager route | Holder, Weston route |
|---|---|---|
| DRM master of `/dev/dri/cardN` | drm-lease-manager (the daemon) | the compositor (through its launcher and seat session) |
| The leased connector, CRTC, planes | the lessee, through the lease fd; the lessor keeps owning them in the kernel's tree | same, if the compositor were the lessor |
| The leased display | the harness (lessee) | a Wayland client of the compositor |
| Everything not leased | the lessor; the lessee gets `-ENOENT`/`-EACCES` on it | the compositor |

Only one process holds master at a time, so a compositor and drm-lease-manager cannot run side by side on
one card (**observed** 2026-11-28, cm4 "Short answer"). The coexisting arrangement is therefore: the lessor
holds master and everyone else, including a compositor, is a lessee.

## 2. Route A: drm-lease-manager, harness as lessee

Chart (each arrow is one numbered step below):

```text
 drm-lease-manager (lessor)        kernel DRM            drm-harness (lessee)
        |                              |                        |
 A1     |--open(card), master -------->|                        |
 A2     |  bind/listen <dir>/<lease>   |                        |
 A3     |                              |      connect(<dir>/<lease>), send 00 00 00 00
        |<---------------------------------------------------- A3
 A4     |--drmModeCreateLease(conn,CRTC,planes)->|              |
        |<-- lease fd -----------------|                        |
 A5     |--sendmsg(1 byte + SCM_RIGHTS fd)--------------------->|
 A6     |                              |<--ioctls on lease fd---|
 A7     |                              |   (atomic commits)     |
 A8     |<-- 01 00 00 00 / EOF --------------------------------|
        |--revoke lease--------------->|                        |
 A9     |                              |  ioctls on fd now fail |
```

| # | Step | Tag |
|---|---|---|
| A0 | **Precondition: nobody else is master.** drm-lease-manager must be master when a client asks. If a compositor opened the card first, the daemon starts and creates its socket, but `drmModeCreateLease` returns `Permission denied` and the client sees EOF (`lease refused`). Reverse order: the compositor exits with `Permission denied (os error 13)` on its first present | observed (2026-11-28, cm4 "Order 1", "Order 2") |
| A1 | **The daemon opens the card and holds master.** It opens the device and never calls `drmSetMaster` or `drmDropMaster` itself; it is master because it is the first opener with no other master present. With `-u <n>` universal planes and atomic are enabled so primary, cursor and overlay planes can be named | read from source (2026-11-28, `drm-lease-manager/lease-manager.c`, `main.c`:68c4875, as summarised in cm4 "Read-only probe" and `docs/dlm-aarch64.md` caveats). Observed that it was the only process in `fuser` and that the lease worked: observed (2026-11-28, cm4 "Order 2"). The exact open path in `lease-manager.c` was **not re-read** here (`docs/dlm-aarch64.md` "Not read") |
| A2 | **The daemon creates one socket per lease.** `AF_UNIX`, `SOCK_SEQPACKET`, non-blocking, at `<dir>/<lease name>` (`<dir>` = `$DLM_RUNTIME_PATH`, else the compiled-in path), plus `<path>.lock`. It does not create `<dir>`; create it first. The name is the TOML `name`, or `card<minor>-<connector>` by default | read from source (2026-11-28, `lease-server.c:191-204`, `common/socket-path.c:27-48`:68c4875, via `docs/dlm-aarch64.md`). Sockets `dsi` and `hdmi` seen on a CM4: observed (2026-11-28, cm4) |
| A3 | **The client connects and asks.** `drm-harness --source dlm --lease <name> [--dlm-dir <dir>]` connects to the socket and sends one 4-byte native-endian request, `0` = `DLM_GET_LEASE`. The harness implements the wire protocol itself (`wire.rs`: `dlm_socket_path`, `dlm_request_lease`); it does not link libdlmclient | read from source (2026-11-29, `tools/drm-harness/src/wire.rs`, `source.rs:77-79`:6e88233; protocol side `common/dlm-protocol.c:24-66`:68c4875). Observed to work against the real daemon on a CM4: observed (2026-11-28, cm4 "Order 2"). On the i.MX95: **not observed** |
| A4 | **What goes into the lease.** The daemon calls `drmModeCreateLease` with the configured connector(s), the CRTC that drives them and, per the TOML `[<connector>] planes = [...]` list, those planes; a listed plane id that does not exist fails creation. With `-u` and an explicit list shared overlays are permitted. In the kernel the lessor decides the set: each id must exist, be a CRTC, connector or plane, and not be leased already (`-EBUSY`); at least one CRTC and one connector are required. If the lessor has universal planes **off**, each leased CRTC's primary and cursor plane are added automatically; with it **on**, planes must be named explicitly. Overlay sets given to two leases must be disjoint | read from source (2026-11-28, `docs/drm-lease-source.md` E4, E5, `drm_lease.c:fill_object_idr`, `validate_lease`:v6.18; `configuration-guide.md:69-72`, `:131-132`:68c4875, via `docs/dlm-aarch64.md`). The CRTC choice inside `lease-manager.c` was not re-read. Observed on a CM4 with lists `[91,237,248]` and `[79,127,138]`: observed (2026-11-28, cm4 "Build and set-up", "Order 2") |
| A5 | **The lease fd reaches the harness.** The reply is one `sendmsg`: a 1-byte payload (content undefined) and one `SCM_RIGHTS` control message carrying exactly one fd. The client treats "one fd" as success, EOF as refusal (EACCES) and any other fd count as protocol error. `Source::open` hands that fd to `DrmBackend::from_fd`; the harness never opens the device node on this route and does not take master (`needs_master` is true only for `--source master`) | read from source (2026-11-28, `common/dlm-protocol.c:68-149`:68c4875; `wire.rs:dlm_request_lease`, `source.rs:77-87,111-113`, `session.rs:243-262`:6e88233). Observed on a CM4 (`lease route=drm-lease-manager`): observed (2026-11-28, cm4 "Order 2") |
| A6 | **What the lessee sees.** The kernel lists only leased CRTCs, connectors and planes; a lessee's `possible_crtcs` is masked and renumbered to the leased CRTC list; object ids outside the lease fail with `-ENOENT` (as objects) or `-EACCES` (as `CRTC_ID` value) even in `TEST_ONLY`; framebuffers, blobs and property definitions are not lease-controlled. The engine reads capabilities from this fd, so they cover exactly the lease. `IN_FORMATS`, zpos range and rotation read as for master | read from source (2026-11-28, `docs/drm-lease-source.md` §2-§5:v6.18; `crates/composition-drm/src/lib.rs:4-6`:6e88233). Observed on a CM4: the engine saw only planes 91, 237, 248 (HDMI-A-1) and 79, 127, 138 (DSI-1): observed (2026-11-28, cm4 "Order 2") |
| A7 | **The harness drives the display.** Atomic commits and modesets go through the lease fd (`modeset`, `two-planes` and the other scenarios). Observed on a CM4: HDMI-A-1 `modeset` PASS with 2398 of 2398 commits latched at 1920x1080, KVM capture; DSI-1 `two-planes` PASS (state from debugfs, no picture capture). On the i.MX95 | observed (2026-11-28, cm4 "Order 2"); i.MX95: **not observed** |
| A8 | **Normal end.** On exit the harness drops its `DlmLease`, which sends `DLM_RELEASE_LEASE` (4 bytes, `1`), then closes the lease fd and the socket. libdlmclient does the same (`dlm_release_lease`). The daemon revokes the lease on release and, if the socket is closed without a release, treats the disconnect like a release (`LS_REQ_CLIENT_DISCONNECT`); with `-k` (keep-on-crash) a crash disconnect keeps the lease object | read from source (2026-11-29, `wire.rs:258-268`:6e88233; `libdlmclient/dlmclient.c:140-149`, `main.c:159-166`:68c4875, via `docs/dlm-aarch64.md`). Observed that the display returned to fbcon and `fuser` was empty after all processes stopped (CM4, DSI/HDMI planes back on `[fbcon]`): observed (2026-11-28, cm4 "State after"). The release message itself was not captured: not observed |
| A9 | **What the lessee sees after revoke.** Every ioctl on the lease fd fails; the lessee is **not told** (no event on the fd). `DrmBackend::probe_device` finds the leased CRTC gone and queues `DeviceLost`; a failing commit (`EACCES`/`EPERM`/`ENODEV`) marks the device lost the same way. The kernel destroys a lease when the last descriptor of the lessee is closed, after which a lessor's revoke returns `ENOENT` (`Lessor::end` treats that as normal) | read from source (2026-11-29, `crates/composition-drm/src/lib.rs:905-965,1396-1400`, `tools/drm-harness/src/lease.rs:134-170`:6e88233). Revoke mid-run is tested only for `--source kernel-lease` (`revoke` scenario); against drm-lease-manager's release/disconnect revoke while a lessee is still drawing: **not observed**. On the kernel-lease route a board run exists in other records (not re-read here) |
| A10 | **One client per lease.** A second `DLM_GET_LEASE` on a held lease is refused (the daemon disconnects the client) unless `-t` (`--lease-transfer`) is given, which disconnects the old client instead. The harness's own `lessor` mode copies the refusal | read from source (2026-11-29, `main.c:130-146`:68c4875, via `docs/dlm-aarch64.md`; `tools/drm-harness/src/lessor.rs:47-56`:6e88233). Not observed on a board |

The CM4 run also showed two leases at once (two lessees, two connectors, one card): observed (2026-11-28,
cm4 "Both lease clients at once"). The second client there was a harness, **not a compositor**.

### 2.1 The composition-drm examples

- The examples under `crates/composition-drm/examples/` take a device **path** (`twoplane /dev/dri/cardN`,
  `DrmBackend::open(&options.device, ...)`) and have no `--source dlm` option and no socket code (search for
  `dlm` and `SEQPACKET` in the examples found nothing). So a lease reaches them only if the path names a
  node they can open as master; they cannot receive an fd from drm-lease-manager. read from source
  (2026-11-29, `crates/composition-drm/examples/twoplane.rs:5,98,1391`:6e88233). Several examples call
  `Card::from_fd` on a file they opened themselves, which is not a lease (`plane_commit.rs:956`).
- To run the same scenes through a lease today, use `tools/drm-harness` (`--source dlm` or
  `--source kernel-lease`), which builds the engine from the fd. Adding a lease source to an example would be a
  code change and is not part of this item (inferred).
- The harness binary and the `probe` example are built by `scripts/cross-aarch64.sh`; drm-lease-manager by
  `scripts/build-dlm-aarch64.sh` (`docs/dlm-aarch64.md`). Observed building both and running them on a CM4:
  observed (2026-11-28, cm4 "Build and set-up"). On the i.MX95 the daemon has never been run: **not observed**
  (the doc's own status line).

## 3. Route B: a compositor as lessor, Weston's `wp_drm_lease_device_v1`

This is the route that would let a real compositor own one connector while a Wayland client holds another.
**It does not exist in the Weston this project targets.**

| # | Step | Tag |
|---|---|---|
| B0 | **Weston has no lease source.** A whole-word search for `lease`, `leases`, `leasing`, `leased`, `drm-lease`, `drm_lease`, plus `drm.?lease` and `wp_drm`, over upstream `12.0.5` and `16.0.2` has no hit; `protocol/` holds only Weston's own XML; the DRM backend has no lease file and no meson option or `weston.ini` key for it. NXP's `weston-imx` has none at `12.0.5`, `14.0.2`, `15.0.1`. Newer trees (`main`) were not searched | read from source (2026-11-28, `docs/weston-release-read.md` R1:530ae6c and 3d2cd99; `docs/weston-imx-lease.md` S3-S5:a29bbd0, be99fd1, bfd5abc) |
| B1 | **Who would hold master.** Weston's DRM backend calls no `drmSetMaster`/`drmDropMaster`; it opens the card through its launcher (`weston_launcher_open`, libseat or logind) and master comes with the seat session. For a lease source the compositor would be the lessor, keep master, and any lease it creates is carved out of objects it would stop using | read from source (2026-11-28, `docs/weston-release-read.md` M1, M2:530ae6c, 3d2cd99); "master comes with the session" is inferred there |
| B2 | **Protocol sequence of `wp_drm_lease_device_v1` (`drm-lease-v1`).** The compositor advertises the global; the client binds it and receives a `drm_fd` event (a DRM fd it may use only to look up objects, not to modeset), one `connector` event per leasable connector (as `wp_drm_lease_connector_v1`, with name, description and id), then `done`. The client creates a `wp_drm_lease_request_v1`, adds connectors with `request_connector`, and calls `submit`, getting a `wp_drm_lease_v1`. The compositor answers with a `lease_fd` event carrying the lease fd, or `finished` for a refusal. The compositor later sends `finished` on the lease to revoke it, and the client destroys the lease object to release it | **inferred**: recalled from the `wayland-protocols` staging protocol, **not read** in this repository (`docs/weston-drm-lease-source-read.md` K-notes say the XML was not fetched). Do not quote request or event names from this row as verified |
| B3 | **How planes and the CRTC are chosen.** In the protocol the client names connectors only; the compositor picks the CRTC and the planes. Whether a compositor can give a client a chosen plane set (as drm-lease-manager's TOML does) is not stated by the protocol as recalled | inferred; not read |
| B4 | **How the fd reaches the harness.** It would arrive over the Wayland socket as `SCM_RIGHTS`. The harness is not a Wayland client and has no code for this; `--source` has `master`, `kernel-lease` and `dlm` only | read from source (2026-11-29, `tools/drm-harness/src/source.rs`:6e88233); the Wayland-socket part is inferred |
| B5 | **A compositor on the CM4 image that may offer it.** The Slint launcher binary (`/opt/slint-demo/launcher`) contains smithay 0.7.0's `wayland/drm_lease` module and the `wp_drm_lease_device_v1` protocol names in its strings. Whether it offers a lease, and to which connector, was not tested | observed (2026-11-28, cm4 "Read-only probe": strings only); everything beyond that: **not observed** |
| B6 | **End of lease.** On revoke the compositor sends `finished` and the fd stops working; the kernel side is the same as A9 | inferred (protocol recalled; kernel part read from source (2026-11-28, `docs/drm-lease-source.md`:v6.18)) |

## 4. Route C: Weston as a client of drm-lease-manager (AGL patches)

This is what AGL does, and what the "compositor on one connector, harness on the other" arrangement needs
when both are served from one card.

| # | Step | Tag |
|---|---|---|
| C1 | The AGL layer `meta-agl-drm-lease` patches **Weston 13.0.x** (OE-core, not `weston-imx`): `0001-backend-drm-Add-method-to-import-DRM-fd.patch`, `0002-Add-DRM-lease-support.patch`, a repaint fix. The `agl-drm-lease` feature adds `PACKAGECONFIG += drm-lease` (`-Ddrm-lease=true`, depends on `drm-lease-manager`). Patch headers say `Upstream-Status: Pending`; authors Collabora and IGEL | read from source (2026-11-28, `docs/weston-imx-lease.md` S7:`8611917`) |
| C2 | Weston gets a `--drm-lease=<name>` option. `compositor/drm-lease.c` calls `dlm_get_lease()` from libdlmclient (steps A3-A5 above, with libdlmclient instead of the harness) and passes the fd to the DRM backend through a new "import DRM fd" method; the backend then bypasses the launcher, so Weston is never master | read from source (2026-11-28, `docs/weston-imx-lease.md` S8:`8611917`, first 170 lines of patch 0002 only; the `drm.c` hunks of patch 0001 not read) |
| C3 | The daemon, not Weston, holds master; Weston and the harness are two lessees on disjoint leases (the CM4 run used two harness instances as stand-in) | inferred from C2 and A4; the two-lessee part is observed with two harnesses (2026-11-28, cm4), **not observed** with Weston |
| C4 | On the i.MX95 image: no Weston lease code (B0); the AGL patches were written against 13.0.x and applying them to `weston-imx` `12.0.5` is a code change. Whether the image's Weston is `12.0.5` is still an inference | read from source (2026-11-28, `docs/weston-imx-lease.md` S11, L8); **not tested**, **not observed** on the board |
| C5 | Weston as lessee, ending: when the lease is revoked or the daemon exits, Weston's imported fd fails as in A9. What Weston does then was not read | not read; **not observed** |

## 5. What the repository would need for each route (inferred)

All inferred from the steps above; none is a promise.

- **Route A** needs no Weston change and has run on a CM4 (A0 to A7). It has not run on the i.MX95: the
  daemon was never executed there (**not observed**). The first i.MX95 run is the job of the demo walk-through
  (`docs/wp5-demo.md`), not of this document.
- **Route B** would need Weston to implement the protocol (new code in its DRM backend, B0) and the harness
  to become a Wayland client (B4). Neither exists.
- **Route C** needs a Weston carrying the AGL patches on the target; the i.MX95 image does not have them (C4).

## 6. Open points

- Read `lease-manager.c` to confirm how the daemon picks the CRTC and puts planes into the lease (A4) and
  whether it opens the card as master explicitly (A1). `docs/dlm-aarch64.md` lists it as not read.
- Observe a revoke or release while a lessee is committing (A8, A9, A10) on a board, with drm-lease-manager
  as lessor.
- Read the `drm-lease-v1` XML and the smithay or AGL implementation to replace B2, B3, B6 (`inferred`).
- Read the AGL patch 0002 beyond line 170 and patch 0001's `drm.c` hunks (C2, C5).
- Fold in `docs/dlm-client-api-source.md` and `docs/weston-drm-lease-source-read.md` once they are on the tip.
