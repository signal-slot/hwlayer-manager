# drm-lease-manager: daemon and service configuration, read from source

This page covers the **daemon and service side** of the lease route: how `drm-lease-manager` is started, configured and named, where its sockets are, and how the AGL layer `meta-agl-drm-lease` runs it. The client side (`libdlmclient`, the socket protocol) is covered by the client API read, not here. No statement on this page comes from running anything: the daemon was **not run** for this page.

Tags: "read from source (date)" means the file named was read on that date; "inferred" means a conclusion drawn from what was read; "observed" is used only for statements copied from other repository records, with their date.

## 1. What was read

| Item | Pin | Basis |
| --- | --- | --- |
| drm-lease-manager, `gerrit.automotivelinux.org/gerrit/src/drm-lease-manager` | commit `68c48758c46d93c8e83abb2fb1ec168fa13d1a53` (version `0.1.0`, `meson.build:4`), the pin of `docs/dlm-aarch64.md` and `docs/third-party-licences.md` §3.1 | read from source (2026-11-29): the checkout of exactly that commit in the project's dependency cache (its `HEAD` is the full hash). Files read in full: `doc/configuration-guide.md`, `meson.build`, `meson_options.txt`, `drm-lease-manager/main.c`, `lease-config.c`, `lease-manager.c`, `common/socket-path.c`, and `lease-server.c` lines 136-262. Not read: `libdlmclient/`, `lease-server.c` outside those lines, the tests |
| `meta-agl-drm-lease` layer, inside `meta-agl` (`gerrit.automotivelinux.org/gerrit/AGL/meta-agl`) | commit `3cb893411904a7fe1ff27e9c76011c8210f012ce`, branch `master`, committed 2026-11-25, cloned 2026-11-28 (read from source, 2026-11-29: `git log -1`) | read from source (2026-11-29): `README.md`, `conf/include/agl-drm-lease.inc`, `recipes-graphics/drm-lease-manager/` (both recipes, the `.service` file, the `.ini` file) and `recipes-graphics/weston/weston_agl-drm-lease.inc`. Not read: the Weston, kmscube, Qt and psplash patches (another item), the licence files |

The layer **pins a different daemon commit** than this repository: `drm-lease-manager_git.bb` has `PV = "0.2+git..."` and `SRCREV = "e9cd6b5c03f707709310b0ab91e9b9da41c296e5"` (read from source, 2026-11-29). That commit is not in the shallow checkout of `68c48758c46d` (`git cat-file -t` fails, 2026-11-29), so **what differs between the two daemon commits is not known**. Everything in section 2 to 6 is about `68c48758c46d`; section 7 is about the layer and may describe a newer daemon.

## 2. Command line

`drm-lease-manager [OPTIONS] [<DRM device>]` (`main.c:31-44`, `:57-96`; read from source, 2026-11-29).

| Option | Effect | Source |
| --- | --- | --- |
| `-h`, `--help` | usage, exit 0 | `main.c:86-91` |
| `-c`, `--config PATH` | TOML file; default `/etc/drm-lease-manager.toml` | `main.c:60,80-82` |
| `-v`, `--verbose` | enable debug log | `main.c:71-73,98` |
| `-t`, `--lease-transfer` | a request for a lease that is already granted revokes it and grants it again to the new client (`lm_lease_transfer`), instead of refusing | `main.c:74-76,132-133`, `lease-manager.c:738-754` |
| `-k`, `--keep-on-crash` | on client disconnect (not on an explicit release) do not close the lease fd | `main.c:77-79,165-166` |
| `-u`, `--enable-universal-plane` | enable `DRM_CLIENT_CAP_UNIVERSAL_PLANES` on the daemon's DRM fd, so primary and cursor planes can be leased | `main.c:83-85`, `lease-manager.c:524-536` |
| positional `<DRM device>` | the device node to open; if absent the first device from `drmGetDevices2` that `drm_device_get_resources` accepts (at least one connector, CRTC and encoder) | `main.c:95-96`, `lease-manager.c:590-611` |

Details that matter when writing a command line (read from source, 2026-11-29):

- **`-u` takes an argument** in both forms: the short-option string is `"vtkhcu:"` and the long option is `required_argument` (`main.c:46,53`). The value is ignored. The CM4 trial's command `... -v -u 1 /dev/dri/card0` (`docs/observed/bcm2711-cm4-coexistence-2026-11-28.md`, observed 2026-11-28) is consistent with this: `1` is the argument of `-u`, the device is the positional. Written as a bare flag before the device, `-u /dev/dri/card0` would swallow the device path as the argument (inferred).
- **Short `-c` has no argument slot**: `"c"` has no colon in the short-option string (`main.c:46`) while the long `--config` is `required_argument` (`:52`). So `--config PATH` works by the code, and `-c PATH` leaves `optarg` unset (inferred from getopt semantics; not run). `docs/dlm-aarch64.md` and the observed runs use `--config`. Use the long form.
- The usage text has a misplaced comma: the `-u` line is passed as an argument to `printf`, so it is printed in place of the program name and is not listed as an option line (`main.c:33-43`, inferred from the code). Cosmetic.
- `-v` only turns on debug messages. Grants are not logged (observed 2026-11-28, same CM4 record, order 2).
- The process loop exits with `EXIT_FAILURE` when the request loop ends (`main.c:174-178`); the daemon has no "stop" request.
- With `-DHAVE_SYSTEMD_DAEMON` (meson option `enable-systemd`, default false) it calls `sd_notify(1, "READY=1")` after the sockets exist (`main.c:122-124`, `meson_options.txt`). The AGL service is `Type=notify` and the recipe passes `-Denable-systemd=true` when the distro has systemd (section 7).

## 3. Configuration file

**Format: TOML**, parsed with tomlc99 (`lease-config.c:22,107`; `meson.build:33` `dependency('libtoml')`). The file name is not fixed: the AGL layer installs a `.ini` file that is TOML inside (section 7). Semantics are in `doc/configuration-guide.md` and in `lease-config.c` (read from source, 2026-11-29):

```toml
[[lease]]                       # one table per lease; "name" required (string)
name = "hdmi"
connectors = ["HDMI-A-1"]       # DRM connector names; array of strings

[HDMI-A-1]                      # optional table named like a connector string
optional = false                # bool, default false
planes = [91, 237, 248]         # integer array of DRM plane IDs
```

| Key | Meaning | Source |
| --- | --- | --- |
| `[[lease]]` array | required; without it the file is rejected | `lease-config.c:116-121` |
| `name` | required string; becomes the lease name and so the socket file name (section 5) | `lease-config.c:134-140` |
| `connectors` | string array; a lease may hold several. A lease with no `connectors` key parses but has no connector, CRTC or plane | `lease-config.c:142-148`; guide §4 |
| `[<connector name>]` | a **top-level** table keyed by the connector string, shared by every lease that names the connector (the lookup is `toml_table_in(global_table, name)` on the file root) | `lease-config.c:69-72` |
| `optional` | missing connector: `false` fails the lease, `true` warns and skips it | `lease-config.c:74-77`, `lease-manager.c:395-415` |
| `planes` | restricts the plane candidates for that connector (section 4); sets `have_plane_setting` | `lease-config.c:79-91` |

**Failure falls back silently to defaults** (read from source, 2026-11-29): `parse_config` returns 0 when the file cannot be opened (`:103-105`, no message at all), on a TOML syntax error, a missing `lease` array, a lease without `name`, a non-string connector or a non-integer plane (`:109-120`, `:134-138`, `:62-66`, `:85-88`; these log an error except the unopenable file). `main.c:101-104` then calls `lm_create_with_config` with zero configs, which creates the default leases of section 5. So a typo in the path or in the file produces **one lease per connector named `cardN-<connector>`**, not an error exit. The guide says the same (§4). Check the lease names in the startup log or the socket directory.

A lease that cannot be built (mandatory connector missing, unknown plane ID, no CRTC) is skipped with an error and the other leases are still created; the daemon exits only when **no** lease could be created (`lease-manager.c:624-633`; `main.c:106-109`).

## 4. How a lease maps to connectors, CRTCs and planes

For each lease and each connector in it, `lease_create` (`lease-manager.c:355-454`) does the following (read from source, 2026-11-29):

1. Finds the connector by name among the device's connectors. Names are built as `<type>-<type_id>` from a fixed type table: `DSI`, `HDMI-A`, `eDP`, `DP`, `LVDS`, `DPI`, `Virtual`, `Writeback`, ... (`:74-114`); an `Unknown` type uses the connector ID as the number. These are the kernel's connector names, for example `HDMI-A-1`, `DSI-1`.
2. Picks **one CRTC** for the connector (`drm_get_crtc_index`, `:157-183`): first the CRTC its encoder is **currently driving**, otherwise the first CRTC that is in the daemon's `available_crtcs` mask and in the encoder's `possible_crtcs`. `available_crtcs` is computed once at start by removing every CRTC that an encoder currently drives (`:185-203`), so a CRTC running fbcon at start is not "available" but is still reused through the active-CRTC rule. A CRTC taken by the second rule is removed from the mask, so two leases do not pick the same free CRTC. Two leases that name connectors on the same already-active CRTC are not prevented from sharing it (inferred; the guide says not to do that).
3. Adds planes (`lease_add_planes`, `:232-265`). The candidates are the connector's `planes` list if there is one, otherwise **all planes the DRM fd reports**. A candidate is kept when its `possible_crtcs` includes the chosen CRTC and either the connector has an explicit list or the plane is not shared with another CRTC (`possible_crtcs == crtc_mask`). So: **without a `planes` list, planes that can also sit on other CRTCs (shared overlays) are never leased**; with a list they can be. An unknown ID in the list fails the whole lease (`:249-254`).
4. Appends the CRTC ID and the connector ID. The lease is the object list `[planes..., crtc, connector, ...]` passed to `drmModeCreateLease` when a client asks (`:718-720`).

Consequences for the lease route (inferred from the above):

- Without `-u`, `DRM_CLIENT_CAP_UNIVERSAL_PLANES` is off on the daemon's fd (`:524-536`), so the plane list it enumerates holds **overlay planes only** and a lease built that way carries no primary or cursor plane. The CM4 record ran with `-u` and explicit plane lists that include primary planes 91 and 79 (`docs/observed/bcm2711-cm4-coexistence-2026-11-28.md`, observed 2026-11-28); the M1 record on the Verdin iMX95 used planes 31 and 51 in the TOML file (`docs/wp5-proposal.md`, O4, observed 2026-11-27). Whether an explicit `planes` list also needs `-u` to reach the primary plane is **not read to the end**: `drmModeGetPlane` by ID (`:247`) is not documented in the sources read here to need the cap, so this is not decided.
- The harness's engine then sees exactly the leased objects (observed 2026-11-28, CM4 record: "only the leased planes 91, 237, 248"). Plane IDs in the TOML file are board- and kernel-specific and must come from a probe of the target.
- Two leases need **disjoint plane lists** because the kernel leases an object to one lessee (the CM4 record's inference, 2026-11-28); the daemon does not check this itself (no overlap check in `lease_add_planes`).

## 5. Lease names and sockets

- **Configured lease**: the `name` string is used as is (`lease-manager.c:371`).
- **Default lease** (no config, or a config that failed to parse): one lease per connector, named `card<minor>-<connector name>` where `<minor>` is the minor of the DRM node's `st_rdev` (`:116-125`, `:467-500`; `dev_id` set at `:565`). The guide's example: `card0-LVDS-1`. Note the minor is the **device-node minor**, so a render node or a card with another minor gives another prefix (inferred from `minor(dev_id)`). The default leases are for `lm->drm_resource->count_connectors` connectors; CRTCs run out first on a board with more connectors than CRTCs, and those leases are skipped (inferred from `:624-631` plus the CRTC step above; the guide says "up to the number of available CRTCs").
- **Socket**: one `AF_UNIX` `SOCK_SEQPACKET` socket per lease at `<dir>/<lease name>`, with a lock file `<dir>/<lease name>.lock` (`lease-server.c:35,139-165,191-204`; `common/socket-path.c:27-48`). The lock is `flock(LOCK_EX|LOCK_NB)`: a second daemon, or two leases with the same name, makes the second fail with "in use. Possible duplicate lease name or multiple drm-lease-manager instances" (`:161-166`). A stale socket is unlinked before `bind` (`:187`). The socket is unlinked at shutdown (`:244`).
- **Directory** `<dir>`: the environment variable `DLM_RUNTIME_PATH` if set, otherwise the compile-time `DLM_DEFAULT_RUNTIME_PATH` (`socket-path.c:31`), which meson builds as `<localstatedir>/<runtime_subdir>` with `runtime_subdir` default `run/drm-lease-manager` (`meson.build:20-21`, `meson_options.txt`). The daemon does **not create the directory**: if the lock file cannot be opened it logs "Cannot access runtime directory" (`lease-server.c:156-158`). The directory must exist and be writable before start (inferred: no `mkdir` anywhere in the files read; `grep` over `common/` and `drm-lease-manager/` found none). Client and daemon must use the same value, because the client path code is the same file.
- **Length**: the full path must fit `sockaddr_un.sun_path` (108 bytes on Linux); a longer one fails with `ENAMETOOLONG` (`socket-path.c:40-46`). Long lease names or a deep `DLM_RUNTIME_PATH` hit this (inferred for the 108 figure, which is the Linux value of the struct, not read from a header here).

## 6. Permissions

Read from source (2026-11-29): the daemon contains **no access control of its own**. There is no `chmod`, `chown`, `umask`, `SO_PEERCRED` or group check in the files read; the lock file is created with mode `0660` (`lease-server.c:153-154`, subject to the umask); `bind` creates the socket with the process umask applied. Who may connect is therefore decided by the runtime directory's mode and ownership and by the umask of the process, which the service unit sets (section 7). Any process that can `connect` to a lease socket can ask for that lease (inferred; the client protocol is not read here). The daemon itself needs to open the DRM device read-write and be DRM master at the moment a lease is created: `drmModeCreateLease` is called on the daemon's fd (`lease-manager.c:718-720`) and it never calls `drmSetMaster` or `drmDropMaster`. The CM4 record shows the consequence (observed 2026-11-28): with a compositor started first, `drmModeCreateLease failed on lease hdmi: Permission denied`.

## 7. The AGL layer: `meta-agl-drm-lease`

Read from source (2026-11-29), `meta-agl` commit `3cb893411904a7fe1ff27e9c76011c8210f012ce`.

**Service unit** `recipes-graphics/drm-lease-manager/drm-lease-manager/drm-lease-manager.service`:

```ini
[Unit]
Description=DRM Lease Manager
After=basic.target

[Service]
Type=notify
ExecStart=drm-lease-manager --config=/etc/xdg/drm-lease-manager/drm-lease-manager.ini -t
Group=video
UMask=0007
RuntimeDirectory=drm-lease-manager

[Install]
WantedBy=multi-user.target
```

What it means (inferred from systemd semantics and the daemon source above):

- Config file `/etc/xdg/drm-lease-manager/drm-lease-manager.ini`, the long form `--config=`, with lease transfer (`-t`). No `-u`, no `-k`, no `-v`, and **no DRM device argument**, so the daemon picks the first usable device (section 2). On a board with more than one DRM device that choice is by enumeration order, not by name.
- No `User=`: it runs as root with group `video`. `UMask=0007` makes sockets and lock files `0770`/`0660`: owner root and group `video` only; others cannot connect. `RuntimeDirectory=drm-lease-manager` makes systemd create `/run/drm-lease-manager` for the service (default directory mode `0755`, owned by the service user, that is root). That matches the compiled-in default `<localstatedir>/run/drm-lease-manager` only when the recipe builds with `localstatedir=/var` so that it resolves to `/var/run/drm-lease-manager`, a symlink to `/run` on systemd images (inferred; the recipe's `rm -rf ${D}/${localstatedir}` and meson defaults were read, the image's `/var/run` was not). The unit sets no `DLM_RUNTIME_PATH`.
- `Type=notify` needs the daemon built with `-Denable-systemd=true`; the recipe sets that through `PACKAGECONFIG[systemd]` when `DISTRO_FEATURES` has `systemd` (`drm-lease-manager_git.bb:27-28`).
- Clients (a lease-aware Weston, `kmscube -L`, a harness) must be root or in group `video` to connect (inferred from the umask). The harness in this repository connects with `--source dlm --lease <name>` (CM4 record, observed 2026-11-28).

**Configuration file the layer ships** (`drm-lease-manager-init.bb`, `drm-lease-manager-init/drm-lease-manager.ini`): installed to `/etc/xdg/drm-lease-manager/drm-lease-manager.ini`, `PACKAGE_ARCH = "${MACHINE_ARCH}"`, so a machine layer can override it. Its content is one lease:

```toml
[[lease]]
name="lease0"
connectors=["Virtual-1"]
```

So **the image's default lease is named `lease0` and targets `Virtual-1`**, a virtual connector. On a board without a `Virtual-1` connector that lease is skipped (mandatory connector not found) and, if it is the only one, the daemon exits with "DRM Lease initialization failed" (section 3; inferred). The layer's `README.md` says instead that "this will create 1 lease for each output connection ... `card0-<output name>`", i.e. the default leases of section 5. The two statements **disagree** (read from source, 2026-11-29): the README describes the no-config behaviour, the shipped file is a config with `lease0`. Which one a given image shows was not observed. A board image therefore needs its own `.ini` naming the real connectors and, for a shared-overlay setup, plane IDs.

**Recipes**: `drm-lease-manager_git.bb` is `LICENSE = "Apache-2.0"`, inherits `meson pkgconfig systemd ptest`, `DEPENDS = "libdrm libcheck fff tomlc99"`, builds the daemon and `libdlmclient`, installs the unit and removes `${localstatedir}` from the install. `RDEPENDS` includes `drm-lease-manager-init`. `drm-lease-manager-init.bb` is `LICENSE = "MIT"`. Both are read from the recipe text only; the layer's own licence files were not read (see the layer licence item).

**Enabling**: `conf/include/agl-drm-lease.inc` adds the AGL feature `agl-drm-lease`. `weston_agl-drm-lease.inc` adds three patches and `PACKAGECONFIG:append = " drm-lease"` (`-Ddrm-lease=true`, depends on `drm-lease-manager`). The patches themselves were not read here (another item).

**How the layer's README starts it**: `systemctl start drm-lease-manager` after shutting down any window system, because "the drm-lease-manager must be the only process to directly open the DRM device"; then `weston --drm-lease=<lease name>` or `kmscube -L -D<lease name>` (layer `README.md`, read from source, 2026-11-29). That matches the master requirement of section 6.

## 8. Relation to the lease route in this repository

- **`docs/wp5-proposal.md`** (O4, the standalone leased-output route): the daemon is a separate process, and this repository's tools only speak its socket. What the proposal can say about service configuration is limited to section 3 to 7 above. Nothing here changes what is offered; it fixes what an image must provide: a TOML file naming real connectors, a runtime directory, the right group, and a DRM device that no compositor opened first.
- **`docs/weston-imx-lease.md`**: AGL's Weston is a lease **client** of this daemon through `--drm-lease=<name>` (rows S7, S8 there). For the Verdin iMX95 image the lease name is whatever the daemon's TOML file defines, or `card0-<connector>` by default. Whether the image's Weston has lease support is the question of the Weston-version observation, not settled by this page.
- **CM4 record, `docs/observed/bcm2711-cm4-coexistence-2026-11-28.md`**: its two outcomes follow from the source read here. "Compositor first": the compositor opens `card0` and gets master, so `drmModeCreateLease` in the daemon returns `EACCES` (section 6). "Lease manager first, then clients": the daemon is master, each lease is a separate `AF_UNIX` socket (section 5), and leases need disjoint plane lists (section 4). A compositor can share the card with the daemon only as a lease client of it (inferred, as the record says); that is what the AGL unit's `-t` plus `--drm-lease=<name>` Weston arrangement provides, and it was **not** run here or on any board by this page.
- The CM4 record ran the daemon **by hand** with `DLM_RUNTIME_PATH` pointing at a temporary directory and `-v -u 1`, not through the AGL unit; the AGL unit's `Group=video`/`UMask=0007` arrangement was **not observed** on any board of this repository.

## 9. Not read, not measured

- The daemon commit the layer pins (`e9cd6b5c03f7`): not read; differences to `68c48758c46d` unknown.
- `lease-server.c` outside lines 136-262 and the client side: not read here.
- Whether an explicit `planes` list reaches primary planes without `-u`: not decided (section 4).
- Which of the layer's two default behaviours (`README.md` vs the shipped `.ini`) a built image shows: not observed.
- The Verdin iMX95 image: whether `drm-lease-manager` is installed, how it is started and under which unit: not read here.
- Anything about runtime behaviour, timing or robustness of the service: not measured.
