# The Wayland lease protocol (`wp_drm_lease_device_v1`): who serves it, who uses it

Status: **partial**. Written 2026-11-29 for SoW §8 WP5 (the lease route of the
upstreaming proposal). Several reads that were planned could not be done in
this session and are marked **not read** below; nothing in those rows is
filled in from memory.

Tags: `read from source (2026-11-29)` means the file was fetched at the pinned
tag and read in this session. `observed (2026-11-29)` is used only for
`git ls-remote` output. `inferred` is reasoning from those reads. `not read`
and `not measured` mean exactly that.

## 1. The two lease routes being compared

| | Route A: `drm-lease-manager` (DLM) | Route B: Wayland `wp_drm_lease_device_v1` |
|---|---|---|
| Who owns DRM master | the `drm-lease-manager` daemon | the compositor |
| Client asks via | `libdlmclient` over a unix socket (`dlm_get_lease`) | the Wayland protocol, on the compositor's socket |
| Compositor needed | none (or a compositor that is itself a DLM client) | one that serves the protocol |
| Used by this repository | yes, `tools/drm-harness` and the M1 demo ([wp5-demo.md](wp5-demo.md)) | no |

How Route A behaves is covered in [drm-lease-source.md](drm-lease-source.md)
and [weston-imx-lease.md](weston-imx-lease.md); this document covers Route B.

## 2. Protocol version

| Item | Value | Tag |
|---|---|---|
| Newest `wayland-protocols` tag | `1.50` = `cd14622888ca6f71f5162a1459681eb0bd58e6d0` (`git ls-remote`, gitlab.freedesktop.org/wayland/wayland-protocols) | observed (2026-11-29) |
| Path of the XML | `staging/drm-lease/drm-lease-v1.xml` | the path is the one KWin, Mutter and Smithay import (below); the XML itself was **not read** |
| Interfaces the servers below implement | `wp_drm_lease_device_v1`, with connector objects, request objects and a lease object | read from source (2026-11-29), from the server code |
| Interface version KWin binds | `s_version = 1` (`DrmLeaseDeviceV1Interface`) | read from source (2026-11-29) |
| Interface version Mutter binds | symbol `META_WP_DRM_LEASE_DEVICE_V1_VERSION`; its value was **not read** | not read |
| Which `wayland-protocols` release first had `staging/drm-lease` | **not read** (gitlab.freedesktop.org refused automated fetches in this session; `git clone` was not permitted) | not read |
| Licence header of the XML | **not read** | not read |

Server-side message flow, as implemented by KWin v6.8.3 and Smithay v0.7.0 (read
from source (2026-11-29)): on bind the server sends `drm_fd` (a non-master
fd), then one `connector` per offered connector, then `done`. The client sends
`request_lease`, adds connectors, and `submit`s. On success the server sends
`lease_fd` and withdraws the leased connectors from every other client; on
denial, or when the lease ends, it sends `finished`. The client's `destroy`
revokes the lease.

## 3. Compositors that serve it

Pins are tags verified with `git ls-remote` (observed (2026-11-29)). Files were
read from the same tags through GitHub mirrors or the repository pages, except
where a row says otherwise.

| Compositor | Pinned tag (commit) | Serves it? | Which connectors are offered | First release that had it | Tag |
|---|---|---|---|---|---|
| KWin | `v6.8.3` (`495f813641e48438ff75224376959d94dcf99163`), https://invent.kde.org/plasma/kwin | yes: `src/wayland/drmlease_v1.cpp`, one global per `DrmGpu` | non-desktop outputs only (`if (!drmOutput \|\| !drmOutput->isNonDesktop()) return;`) | not read (file header says 2021-2022) | read from source (2026-11-29) |
| Mutter | `51.1` (`d5ebd031dd4387455a4a7bdc0ae3d7bb9d7a8f4b`), https://gitlab.gnome.org/GNOME/mutter | yes: `src/wayland/meta-wayland-drm-lease.c`, native backend only | non-desktop connectors, plus connectors the user configured for lease (`meta_kms_connector_is_non_desktop (connector) \|\| is_connector_configured_for_lease (connector)`) | not read (header of `src/backends/native/meta-drm-lease.c` says 2023 Red Hat) | read from source (2026-11-29) |
| Sway | `1.12` (`88869399f421d9180dd8b6ed0b5a1f4a3585d252`), https://github.com/swaywm/sway | yes, through wlroots: `wlr_drm_lease_v1_manager_create(server->wl_display, server->backend);` in `sway/server.c` | non-desktop only (comment `We only offer non-desktop outputs`) | not read | read from source (2026-11-29) |
| wlroots | `0.20.2` (`7621df59d572696a09979cff03615fa51c893f24`), https://gitlab.freedesktop.org/wlroots/wlroots | yes by inference from Sway's call to `wlr_drm_lease_v1_manager_create`; `types/wlr_drm_lease_v1.c` itself **not read** | the compositor decides in its request handler (Sway: non-desktop only) | not read | inferred |
| Smithay (library) | `v0.7.0` (`a166cf4c94b5aedc332a65aa1dd753e8148829c3`), https://github.com/Smithay/smithay | yes: `src/wayland/drm_lease/mod.rs`; the compositor adds connectors and decides | compositor's choice | not read | read from source (2026-11-29) |
| cosmic-comp | `epoch-1.12.0` (`0681eaf68324d2afd8cac175d1e10a22b7d34cdf`), https://github.com/pop-os/cosmic-comp | yes: `src/wayland/handlers/drm_lease.rs` | only connectors in `leased_connectors`; others are rejected with "Lease requested for desktop connector, denying request" | not read | read from source (2026-11-29) |
| Hyprland | `v0.57.2` (`11cbc6c577b84ffb1edf4df3fc5b6128c3ae6947`), https://github.com/hyprwm/Hyprland | yes: `src/protocols/DRMLease.cpp` | not read (decided by the callers of `offer`) | not read | read from source (2026-11-29) |
| Weston | `16.0.2` (`41d888493b03573ee455d3079bef57d8a1502f29`), https://gitlab.freedesktop.org/wayland/weston | **no**: the existing whole-tree search found no lease code in 16.0.2 or in NXP's 12.0.5; see [weston-release-read.md](weston-release-read.md) (R1). I did not repeat that search | none | none at those two versions. Whether any other Weston release has it was **not read** | read from source (earlier read, cited; not repeated here) |
| Weston in AGL | `meta-agl` tag `unagi_20.92.0` | no: the AGL patches make Weston a client of `drm-lease-manager` (`--drm-lease=<name>`), not a server of `wp_drm_lease_device_v1`; see [weston-imx-lease.md](weston-imx-lease.md) (S7, S8) | n/a | n/a | read from source (earlier read, cited) |
| gamescope | `3.17.0` (`e6674a98118ca7b098b98a3874b8f195ae1bf750`), https://github.com/ValveSoftware/gamescope | no drm-lease XML in `protocol/meson.build` and no match for "lease" in `src/meson.build`; the large backend files were only partly read | n/a | n/a | read from source (2026-11-29), partial |

KWin details a client depends on, read from source (2026-11-29) at `v6.8.3`:

- A lease is created with `drmModeCreateLease` after the pipelines are tested;
  the leased connectors and CRTCs are removed from KWin's own modesets.
- Release: client `destroy`, a compositor-side revoke, or removal of a leased
  connector sends `finished` once and calls `drmModeRevokeLease`. The
  connectors stay withdrawn until KWin's next output query re-offers them if
  still connected and not leased.
- KWin polls `drmModeListLessees`. If a lessee disappears (the client closed
  the lease fd), KWin treats the lease as ended (comment: "SteamVR doesn't
  always behave correctly").

Mutter details, read from source (2026-11-29) at `51.1`: a lease needs a free
CRTC and a free primary plane per connector (a missing cursor plane only logs);
`finished` is sent after `meta_kms_device_revoke_lease`; if the session is
inactive at bind time, the bind waits until it is active; on session pause the
leased connectors are revoked.

## 4. Clients

| Client | Pinned tag | Uses `wp_drm_lease_device_v1`? | Tag |
|---|---|---|---|
| Monado (OpenXR runtime; direct-mode Wayland window) | `v25.1.0` (`a9852583c64d4578b6245bf36e3f4c5543a2f3f8`, observed (2026-11-29)), https://gitlab.freedesktop.org/monado/monado | **not read.** gitlab.freedesktop.org blocked automated fetches and no mirror was found. It is the first project to read when this is re-done: `src/xrt/compositor/main/comp_window_direct_wayland.c` is the file to check, a guess about where the code is | not read |
| SteamVR | closed source | **not read**; the KWin comment above is the only source-side mention found | not read |
| WiVRn | `v26.11` (`b0c05813fec30edaca338ece79ab9910999dff87`), https://github.com/WiVRn/WiVRn | no direct use found in `CMakeLists.txt`, `server/CMakeLists.txt` or the directory listings of `server/`, `server/driver`, `server/utils`, `client/`, `client/linux`; `server/compositor` was not opened. Its CMake pulls Monado from gitlab, so any use would be through Monado | read from source (2026-11-29), partial |
| gamescope | `3.17.0` (above) | not found in the files read (see §3) | read from source (2026-11-29), partial |
| xrizer, SDL (`release-3.4.20`), Godot (`4.7.2-stable`), Kodi | | not checked | not read |

No client of the protocol was confirmed by reading its source in this session.
The statement "Monado uses it" is therefore **not established here**. Of the
three hosts the Route B decision depends on (compositor, client, protocol
XML), only the compositor side was read.

## 5. What a client needs

From the server code in §3 (read from source (2026-11-29)); these are
statements about the server side, not about any client:

- **Seat / DRM master:** the client receives a non-master DRM fd with
  `drm_fd`, so it needs no seat and no DRM master of its own. The compositor
  holds master (KWin, Mutter) and must itself have the seat. If Mutter's
  session is inactive, the bind is delayed.
- **Connector:** only connectors the compositor chooses to offer. KWin, Sway
  and cosmic-comp offer non-desktop connectors only; Mutter also offers
  user-configured ones. A normal panel is therefore not leasable by default.
- **What is leased:** connector, CRTC and a primary plane (Mutter, cosmic-comp
  also try a cursor plane). Overlay planes: not stated in the code read.
  cosmic-comp disables overlay scanout while a lease is active.
- **Release behaviour:** `finished` arrives when the compositor revokes, when
  the client destroys, or when the connector disappears; after that the
  client must stop using the lease fd. Connectors are re-offered by the
  compositor later (KWin, Mutter), not by the client.

## 6. Which route fits (inferred)

Both statements are **inferred** from the tables above and from the repository's
earlier reads. Neither was tried on a device in this work.

- **`tools/drm-harness`: inferred, Route A fits.** The harness is a standalone
  program that must obtain a lease with no compositor in front of the display,
  and the M1 demo does exactly this through `drm-lease-manager`. Route B would
  need a compositor on the board that serves the protocol and offers the
  harness's connector; KWin, Sway and cosmic-comp offer non-desktop
  connectors only, so an ordinary panel would not be offered without
  compositor-specific configuration. Mutter's user-configured lease is the one
  exception found, and Mutter is not a candidate for these boards.
- **An AGL image: inferred, Route A fits.** The AGL patches read earlier make
  Weston a client of `drm-lease-manager`, and the layer has `agl-drm-lease`
  enabled through `PACKAGECONFIG`. Weston at 16.0.2 and 12.0.5 has no lease
  server code, so Route B would require a different compositor or new Weston
  code. This is the reason the proposal's lease route names
  `drm-lease-manager`.
- **Where Route B would matter (inferred):** a desktop compositor already
  running on a board, with the harness as a Wayland client wanting a spare
  connector. That case is what the CM4 coexistence record is about; Route B
  has not been tried there.

## 7. What was not done, and what the clones settled

The first pass of this document could not clone (gitlab.freedesktop.org
answered with an anti-bot page, and cloning or `curl` was not permitted).
A second pass on 2026-11-29 read full (not shallow) clones of the three
repositories from gitlab.freedesktop.org, kept in the project's dependency
cache. Each clone's checked-out `HEAD` was compared with the peeled commit of
the tag in its `packed-refs`; all three match. The text search was
`grep -rn wp_drm_lease` over the whole tree, excluding `.git`.

`git log -S wp_drm_lease --oneline` was **not run**: in that session every
`git` command on the clones (including `git log`, `git rev-parse` and
fetching the tags into another repository) was refused by the session's
permission settings, and so was a fresh `git clone`. The first commits that
added the protocol are therefore **not read**; the rows say so.

| Repository | Tag (tag object → commit) | `grep -rn wp_drm_lease` | `git log -S wp_drm_lease` | Tag |
|---|---|---|---|---|
| wayland-protocols | `1.50` (`cd14622888ca6f71f5162a1459681eb0bd58e6d0` → `3eab2dccf4bfdd85c16d312a6c8c8fbc2a6e73a8`) | 30 matches, all in `staging/drm-lease/drm-lease-v1.xml`. It defines `wp_drm_lease_device_v1`, `wp_drm_lease_connector_v1`, `wp_drm_lease_request_v1` and `wp_drm_lease_v1`, each `version="1"`. `meson.build` line 57 lists it as staging `'drm-lease': {'v1': []}`. The XML copyright block names NXP (2018), Status Research & Development GmbH (2019) and Xaver Hugl (2021) and carries the MIT (Expat) permission text. `staging/drm-lease/README` lists three maintainers | not run (see above); the first commit and the first release with `staging/drm-lease` are **not read** | read from source (2026-11-29) |
| wlroots | `0.20.2` (`7621df59d572696a09979cff03615fa51c893f24` → `d783533489e1f75d6886c2ab5c5960090ef268f8`) | 35 matches, all in `types/wlr_drm_lease_v1.c`, which implements the server side of all four interfaces (`DRM_LEASE_DEVICE_V1_VERSION 1`). It is built from `types/meson.build` line 114, and `protocol/meson.build` line 32 takes the XML from `staging/drm-lease/drm-lease-v1.xml`. This replaces the "inferred" in the §3 wlroots row: wlroots serves the protocol | not run; first commit and first release **not read** | read from source (2026-11-29) |
| Monado | `v25.1.0` (`a9852583c64d4578b6245bf36e3f4c5543a2f3f8` → `3b450e37b624f5edea366492ee2d267d673a35aa`) | 32 matches, all in `src/xrt/compositor/main/comp_window_direct_wayland.c` (header: Copyright 2019 Collabora, `SPDX-License-Identifier: BSL-1.0`). The file binds `wp_drm_lease_device_v1` from the registry, handles connector `name` and `description` events, and calls `wp_drm_lease_device_v1_create_lease_request`, `wp_drm_lease_request_v1_request_connector` and `wp_drm_lease_request_v1_submit`, with listeners for `lease_fd` and `finished`. It is compiled only when `XRT_HAVE_WAYLAND_DIRECT` is on (`src/xrt/compositor/CMakeLists.txt` lines 260-266). `CMakeLists.txt` line 239 makes that option depend on Wayland, libdrm and `WAYLAND_PROTOCOLS_VERSION VERSION_GREATER_EQUAL 1.22` | not run; first commit **not read** | read from source (2026-11-29) |

What this changes in the rows above:

- **Monado is a client of the protocol at `v25.1.0`.** The grep shows it, and
  this answers the open question in §4. It uses the protocol only in builds
  with `XRT_HAVE_WAYLAND_DIRECT` on. Whether a given distribution package
  enables that option was **not read**.
- **wlroots serves the protocol at `0.20.2`.** The §3 wlroots row was
  "inferred"; the server code is now read.
- **The protocol XML has been read at `1.50`**: it is in `staging`, the
  interfaces are version 1, and it is MIT-licensed.
- **First release of `staging/drm-lease` in wayland-protocols: inferred, not
  read.** Monado's build requires wayland-protocols ≥ 1.22 for direct mode,
  which suggests the XML arrived in 1.22 or earlier. This is inferred from
  Monado's CMake only. Running `git log -S wp_drm_lease --oneline` in the
  clone settles it.

Still open:

- `git log -S wp_drm_lease --oneline` in all three clones (first commits):
  **not run**, for the permission reason above.
- First release of the protocol in each compositor of §3: **not read** for
  all of them.
- Mutter's `META_WP_DRM_LEASE_DEVICE_V1_VERSION` value (§2): **not read**.
