# drm-lease-manager lease setup for DSI-1 and HDMI-A-1 on the OK3572-C: read from source

Written 2026-12-20 on the host. **Nothing was run** for this page: no board, no daemon. Portability evidence for WP5-07 only; it says nothing about M1, M2 or M3.

Tags: **read from source** (file and commit named), **observed YYYY-MM-DD** (copied from a dated repository record), **inferred**, **not measured**.

Source: drm-lease-manager at commit `68c48758c46d93c8e83abb2fb1ec168fa13d1a53` (version `0.1.0`), the pin of `scripts/build-dlm-aarch64.sh` and `docs/dlm-aarch64.md`. Read from source (2026-12-20): the single commit was fetched shallowly by hash (not the history) and these files read: `drm-lease-manager/main.c`, `lease-config.c`, `lease-manager.c`, `lease-server.c` (grep only), `common/socket-path.c`, `libdlmclient/dlmclient.c`. `file:line` below are to that commit. Board facts (connector names, CRTC and plane ids) come only from `3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20.md`. The earlier reads `dlm-service-config-source.md` and `dlm-client-api-source.md` were re-checked against the code and agree on every point used here; this page adds the single end-to-end recipe and the points marked **new**.

## 1. Answer

The daemon **does read a config file** (TOML), so `scripts/ok3572-dlm-leases.conf` is delivered. Invocation, as root, the device **last**:

```sh
mkdir -p "$W/dlm"
env DLM_RUNTIME_PATH="$W/dlm" \
    drm-lease-manager --config "$W/ok3572-dlm-leases.conf" -v -u 1 /dev/dri/card0
```

| Lease name (what a client passes) | Connector | CRTC (observed 2026-12-20) | Planes | Client |
|---|---|---|---|---|
| `dsi` | `DSI-1` | 141 | 106, 203, 167 | patched Weston: `weston --drm-lease=dsi` |
| `hdmi` | `HDMI-A-1` | 94 | 59, 184, 149 | harness: `drm-harness --source dlm --lease hdmi ...` |

Sockets: `$W/dlm/dsi`, `$W/dlm/hdmi` and a `.lock` file for each. Every client needs the same `DLM_RUNTIME_PATH`. The file is the one used on 2026-12-20 (`session/board/dlm.toml`, observed 2026-12-20: both leases granted, HDMI-A-1 planes 59, 149 and DSI-1 planes 106, 167 committed by the harness). **Consistent with `docs/wp5-lease-client-runbook-ok3572.md`**: same names, same planes, same `--config`, `-u 1`, device last; I disagree with nothing in it (it was not edited).

## 2. Command line (read from source, `main.c` at the pin)

| Option | Effect | Line |
|---|---|---|
| `--config PATH` | TOML file; default `/etc/drm-lease-manager.toml` | `main.c:52,60,80-82` |
| `-v`, `--verbose` | debug log only | `:71-73` |
| `-t`, `--lease-transfer` | a request for a granted lease revokes and re-grants it to the new client instead of refusing | `:74-76,132` |
| `-k`, `--keep-on-crash` | on a client disconnect (not an explicit release) keep the lease fd | `:77-79,165` |
| `-u`, `--enable-universal-plane` | sets the universal-planes client cap on the daemon fd, so **primary and cursor planes can be leased** (`lease-manager.c:527-536`) | `:53,83-85` |
| positional device | the node to open; else the first device from `drmGetDevices2` that has resources | `:95-96`, `lease-manager.c` `drm_find_drm_device` |

Pitfalls (read from source; the behaviour was not run):

- `-u` takes an argument: the short string is `"vtkhcu:"` and the long option is `required_argument`; the value is ignored. Write `-u 1` and put the device last, else `-u /dev/dri/card0` swallows the device.
- Short `-c` has **no** argument slot (`"c"` without a colon), so `-c PATH` leaves `optarg` NULL. **New:** `config_file = optarg` is then NULL and `fopen(NULL)` in `parse_config` is undefined behaviour (likely a crash, inferred). Use `--config`.
- **No config, an unopenable file, or a parse error does not stop the daemon:** `parse_config` returns 0 (`main.c:101`, `lease-config.c`, `parse_config`; the unopenable file with no message) and `lm_create_with_config` makes the default leases `card0-<connector>` (`lease-manager.c`). A typo in the path therefore gives sockets `card0-HDMI-A-1`, `card0-DSI-1`, `card0-Writeback-1` and no `hdmi` or `dsi`. Check the socket directory before starting a client (inferred consequence).

## 3. How connectors, CRTCs and planes get into a lease (read from source)

Config format (`lease-config.c`):

```toml
[[lease]]                    # one table per lease; "name" is required (a string)
name = "dsi"
connectors = ["DSI-1"]       # kernel connector names, <type>-<type id>; a lease may hold several
[DSI-1]                      # top-level table named like the connector (not nested in the lease)
planes = [106, 203, 167]     # optional; also "optional = true|false" (default false)
```

- Connector names are the kernel's (`DSI-1`, `HDMI-A-1`), built by `drm_create_connector_name` from a type table in `lease-manager.c`. A name that is not found fails the lease ("mandatory connector ... not found") unless `optional = true`; the other leases still start, and the daemon exits only when **no** lease could be built (`lease-manager.c`, `lm_create_leases`).
- The per-connector table is looked up at the **file root** (`toml_table_in(global_table, name)`), so it is shared by every lease naming that connector. Bare keys may contain dashes, so `[HDMI-A-1]` is valid TOML (inferred from the TOML grammar; tomlc99 at its pin was not run). Both the 2026-12-20 file and this one use it, and it worked then (observed 2026-12-20).
- **CRTC**, one per connector (`drm_get_crtc_index`): the CRTC its encoder currently drives; if none, the first CRTC that is both free (not driven by any encoder when the daemon started, `drm_find_available_crtcs`) and in the encoder's `possible_crtcs`. A CRTC taken by the second rule is removed from the free mask, so leases processed later pick another one, **in file order** (inferred: lease order `hdmi`, `dsi` is what the observed run used). The active-CRTC rule does not remove the CRTC from the mask.
- **Planes** (`lease_add_planes`): the connector's `planes` list if present, else every plane the fd reports. A plane is kept if its `possible_crtcs` includes the chosen CRTC; without an explicit list, planes that can also sit on another CRTC are dropped; with a list they are allowed. An unknown plane id fails the whole lease. The daemon does **not** check that two leases' lists are disjoint (no code for it); the lists in section 1 are disjoint (observed 2026-12-20 plane split).
- The object list of a lease is `[planes..., crtc, connector]` passed to `drmModeCreateLease` **when a client asks**, not at start (`lm_lease_grant`).
- **New: does the primary plane need `-u`?** Without `-u` the cap is set to 0 and the plane list the daemon enumerates has no primary planes; an explicit list goes through `drmModeGetPlane(id)` (by id). Whether the kernel returns a primary plane by id without the cap is not read here; the observed run used `-u 1`, so keep it (observed 2026-12-20 for the run that worked; the need for it **not measured**).

## 4. Does an unused connector stay with dlm?

Read from source: only objects named in a lease are ever passed to `drmModeCreateLease`; dlm never lists, modesets or releases anything else, and the daemon's own fd stays open for its lifetime (`lm_destroy` closes it). On this board `Writeback-1` is not in either lease (connector list observed 2026-12-20). Consequences (inferred from DRM lease semantics, not read in the kernel): `Writeback-1`, planes outside both lists and any CRTC not named stay on dlm's master fd and are visible to no lessee, so a compositor lessee cannot see or use them. The 2026-12-20 harness leases listed only their own output and planes (observed 2026-12-20). **Implication for plan #474 (inferred):** a DSI-1 lessee Weston cannot use the writeback connector for a DSI-1 picture; that needs a lease that names `Writeback-1` (not set up here, **not measured**).

## 5. Names, sockets, who may connect (read from source)

- A configured lease name is used as is (`lease-manager.c`, `lease_create`) and is also the socket file name: `<dir>/<name>` plus `<dir>/<name>.lock` (`lease-server.c`, `common/socket-path.c:27-48`). Names are free; keep them short because the whole path must be below `sockaddr_un.sun_path` (108 bytes on Linux; `ENAMETOOLONG` otherwise).
- `<dir>` is `$DLM_RUNTIME_PATH`, else the build-host path compiled in by meson. **Always set it** for both daemon and clients. The daemon does not create the directory (no `mkdir` in the files read), so create it first.
- The lock is `flock(LOCK_EX|LOCK_NB)`: two leases of one name, or a second daemon on the same directory, fail. A stale socket is unlinked before `bind`; the socket is unlinked at shutdown (`lease-server.c`, `unlink` calls).
- No access control in the daemon: anyone who can reach the socket gets the lease. Restrict with the directory mode (inferred).
- dlm must be DRM master when a lease is created (`drmModeCreateLease` on its own fd, never `drmSetMaster`), which is why it must be the first and only opener of `card0` (the runbook's step 4). On this board the vendor kernel's `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y` lets a non-master create leases anyway (observed 2026-12-20), so a grant does not prove dlm was master.

## 6. What a client passes (read from source, `dlmclient.c`)

`libdlmclient` has one entry point that takes a name: `struct dlm_lease *dlm_get_lease(const char *name)`. It connects to `<$DLM_RUNTIME_PATH or built-in dir>/<name>` (`AF_UNIX`, `SOCK_SEQPACKET`), sends `DLM_GET_LEASE`, and receives one fd (`dlm_lease_fd`). **The lease name is the `name` string of the `[[lease]]` table, nothing else**: no connector name, no CRTC id.

- Weston with the AGL patch: `--drm-lease=dsi` (the runbook, from `agl-drm-lease-patches-source.md`). The runbook's caveat stands: a wrong name does not stop Weston but falls back to opening `card0` itself.
- Harness: `--source dlm --lease hdmi` with `DLM_RUNTIME_PATH` set, as on 2026-12-20 (observed 2026-12-20).
- A refusal (lease already granted without `-t`, or `drmModeCreateLease` failed) is the daemon closing the connection; the client sees `EACCES`. A missing socket is `ENOENT` (`dlmclient.h` errno table, read 2026-11-28 in `dlm-client-api-source.md`). With `-t` a second client for the same name takes the lease over from the first; the runbook does not use `-t`, and it is a way to hijack a lease by mistake, so leave it off.

## 7. Not read, not measured

- Whether a lease built here yields what Weston needs (atomic cap, universal planes on the lessee fd): not part of this note; see `weston15-lease-fd-source.md`.
- The AGL layer pins a newer daemon (`e9cd6b5c03f7`); what differs from the pin read here is unknown, and the build script uses the pin read here.
- Kernel behaviour on revoke or on a lessee that is killed: not read, not measured.
- tomlc99's acceptance of `[HDMI-A-1]` and `[DSI-1]` is observed only through the 2026-12-20 run, which used the same text.
