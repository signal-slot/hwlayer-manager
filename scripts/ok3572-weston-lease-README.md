# Weston 15.0.2 + AGL drm-lease patches as a lessee on DSI-1: weston.ini and command line

Date: 2026-12-20. Desk work on the host: nothing built here, nothing run on a board. Part of plan #474 (WP5-07,
portability evidence only; counts toward no milestone: not M1, M2 or M3). Companion file:
[`ok3572-weston-lease.ini`](ok3572-weston-lease.ini) (stage it as `weston-lease.ini`, the name the runbook uses).

Tags: **read from source** (with date, file and commit), **inferred**, **not measured**. Nothing here is
**observed** on a board.

## 0. Sources read

| What | Pin |
|---|---|
| AGL patches | meta-agl `3cb893411904a7fe1ff27e9c76011c8210f012ce`, directory `meta-agl-drm-lease/recipes-graphics/weston/weston/`: `0001-backend-drm-Add-method-to-import-DRM-fd.patch`, `0002-Add-DRM-lease-support.patch` (single files fetched raw) |
| Weston | tag `15.0.2` = `de09947fc128d4c7af3d8e292a1044a812aee954` (files `frontend/main.c`, `frontend/config-helpers.c`, `libweston/backend-drm/kms.c`, `libweston/launcher-util.c`, `libweston/launcher-libseat.c`, `kiosk-shell/meson.build`, `meson_options.txt`, `doc/sphinx/toc/kiosk-shell.rst`). Tag choice: [`docs/agl-weston15-lease-build-source.md`](../docs/agl-weston15-lease-build-source.md) |
| Cross-reading | [`docs/wp5-lease-client-runbook-ok3572.md`](../docs/wp5-lease-client-runbook-ok3572.md), `scripts/coexistence-summary.py` |

All "read from source" statements below are dated 2026-12-20. Line numbers are of the unpatched 15.0.2 file unless
the patch is named.

## 1. Answer in one line

The patched DRM backend is told to use a lease **only by the command-line option `--drm-lease=<lease name>`**. There
is **no weston.ini key** for it (read from source: patch 0002 adds one `WESTON_OPTION_STRING "drm-lease"` entry to
the options array of `load_drm_backend()` and no `weston_config_section_get_*` call for it). The other settings
(renderer, shell, input) can be given in weston.ini or on the command line.

## 2. Keys, options and where they come from

| Setting | Spelling | Where | Tag |
|---|---|---|---|
| Use a dlm lease | `--drm-lease=dsi` (the name is the `name` of a `[[lease]]` in the daemon config; the daemon's default name is `card0-<connector>`; help text example `card0-HDMI-A-1`) | patch 0002, `frontend/main.c` hunks "usage" and `load_drm_backend`: `{ WESTON_OPTION_STRING, "drm-lease", 0, &drm_lease_name }`; help line is under `#ifdef BUILD_DRM_LEASE_CLIENT`. meta-agl `3cb893411904` | read from source |
| Lease key in weston.ini | none | same | read from source |
| Build switch | `-Ddrm-lease=true` (boolean, default false); adds `dependency('libdlmclient')`, `drm-lease.c`, `BUILD_DRM_LEASE_CLIENT` | patch 0002, `meson_options.txt`, `frontend/meson.build` | read from source |
| How the lease reaches the backend | `config.device_fd = get_drm_lease(&wet->drm_lease, drm_lease_name)` ; `config_init_to_defaults` sets `device_fd = -1`; `drm_backend_create` takes `import_drm_device_fd()` when `config->device_fd > 0`, else `--drm-device` or the primary-GPU search | patches 0002 and 0001 (`libweston/backend-drm/drm.c`) | read from source |
| Output naming / picking | The imported fd is a lease, so the backend sees only the leased connector; its head is named by the connector (`DSI-1`). A weston.ini `[output]` section is matched by `name=` against the head name (`weston_config_get_section(wc, "output", "name", head_name)`, `frontend/main.c:2572`, `2642`). `--drm-lease` picks the lease, not the output | `frontend/main.c` 15.0.2; head naming by connector name is inferred from the drm backend, not read in this item | read from source (`[output] name=`); inferred (head is `DSI-1`); not measured |
| Backend | `[core] backend=drm` or `backend=drm-backend.so`; `--backend=drm` (`-B`). Both short and long names are accepted | `frontend/config-helpers.c:42-62` (`backend_name_map`), `frontend/main.c:5337,5491` | read from source |
| Renderer | `[core] renderer=pixman` (`frontend/main.c:5483`) or `--renderer=pixman`; also `--use-pixman` / `[core] use-pixman=true` (deprecated alias, `main.c:4208,4216`). Valid names: `auto gl vulkan noop pixman`. A conflict between `use-pixman` and a renderer other than auto aborts (`main.c:4222`) | `frontend/main.c`, `frontend/config-helpers.c:75-100` | read from source |
| Shell | `[core] shell=kiosk` or `--shell=kiosk` (`main.c:5340,5599`; `wet_load_shell` appends `-shell.so` unless the name contains `-shell.so`, `main.c:1011-1014`). The doc spells it `shell=kiosk-shell.so`; both load `kiosk-shell.so`. Default is `desktop`. Built when meson option `shell-kiosk` is true (default true) | `frontend/main.c`, `kiosk-shell/meson.build`, `meson_options.txt`, `doc/sphinx/toc/kiosk-shell.rst` | read from source |
| No input devices | `[core] require-input=false` (`main.c:5529`) or `--continue-without-input` (`main.c:4217,4253`) | `frontend/main.c` | read from source |
| Outputs required | `[core] require-outputs=` `any` (default), `all-found`, `none` (`main.c:1157-1161,5533`). This file leaves the default, so a lessee with no output exits instead of idling | `frontend/main.c` | read from source |
| Idle | `[core] idle-time=0` (`main.c:5564`; seconds; `--idle-time`/`-i`) | `frontend/main.c` | read from source |
| Config / log | `--config=<file>` (`-c`), `--no-config`, `--log=<file>` | `frontend/main.c:5348-5352` | read from source |

## 3. Command line

```sh
env LD_LIBRARY_PATH=$P/lib:$P/lib/libweston-15:$LD_LIBRARY_PATH \
    XDG_RUNTIME_DIR=$W/xdg \
    DLM_RUNTIME_PATH=$W/dlm \
    LIBSEAT_BACKEND=noop \
    $P/bin/weston --drm-lease=dsi --config=$W/weston-lease.ini --renderer=pixman --shell=kiosk \
        --continue-without-input --log=$W/weston-lease.log > $W/weston.out 2>&1 &
```

`$P`, `$W`, the lease name `dsi` and `$W/dlm` are the runbook's (section 5). `--renderer=pixman`, `--shell=kiosk` and
`--continue-without-input` repeat what the ini says; keep both so a mistyped ini key cannot silently change the run.
Command line wins over the ini for `renderer`, `shell` and `backend` (read from source: the ini is read only
`if (!renderer)`, `if (!shell)`, `if (!backends)`, `main.c:5482,5598`). The daemon (dlm) must already be running with
a lease named `dsi` on DSI-1 before this line (see section 6).

## 4. Launcher and seat without logind

Read from source (15.0.2): `libweston/launcher-util.c` lists exactly one launcher, `launcher_libseat_iface`, and
`weston_launcher_connect()` logs `Trying libseat launcher...` (`Trying %s launcher...` with `.name = "libseat"`,
`launcher-libseat.c:302`). `drm_backend_create` connects the launcher before it looks at `device_fd` (the 0001 patch
only changes how the card is opened, `weston_launcher_open` is skipped for the imported fd). A failed
`libseat_open_seat` logs `libseat: could not open seat` and Weston stops. There is no `--no-launcher` option and no
`direct` launcher in 15.0.2. Without logind or seatd the only path found in source is libseat's `noop` backend,
selected by the **environment variable `LIBSEAT_BACKEND=noop`** (libseat 0.9.3 `92b1617c50f710699b3a6db6b0cd8197bf3f62ca`,
as read in `agl-weston15-lease-build-source.md` section 3). It needs libseat built with a real client backend too
(`#error` otherwise), which is the build item's job. Effect on a run: **not measured**. Do not start `seatd`, and
do not touch seat or udev configuration.

## 5. What Weston logs when the lease is imported

- Read from source: `init_kms_caps()` (`libweston/backend-drm/kms.c:2010`) prints `using %s` with
  `device->drm.filename`; the 0001 patch passes the name `"imported DRM device fd"` to
  `drm_backend_update_kms_device()`, which stores it as `drm.filename` (`drm.c:4235`). So the log line is
  **`using imported DRM device fd`**.
- `scripts/coexistence-summary.py` matches it as `WESTON_IMPORTED = re.compile(r"\busing imported DRM device fd\b")`
  (read from source). With `Output 'DSI-1' enabled with head(s) DSI-1` (`libweston/compositor.c:8494`, matched by
  `WESTON_UP`) and no `Could not get DRM lease` that script classes Weston as a lessee (it sets `lessee` when
  imported, up and not LEASE-failed, per its lines 64 and 87).
- Failure strings: `Could not get DRM lease dsi` (patch 0002, `get_drm_lease`) matches `LEASE_FAILED`;
  `libseat: could not open seat`; `Trying libseat launcher...` is expected before the import line.
- Exact log text of a real run: **not measured**.

## 6. Disagreements with the runbook (the runbook is not edited)

1. Runbook table row 34 says the AGL patches target Weston 13.0.x. The needs note finds they apply to 15.0.0, 15.0.1
   and 15.0.2 (read from source). The runbook does not say 15.0.2 either; use that tag.
2. Runbook rows 32 and 216: a wrong or unobtainable lease name falls back to opening `card0`. Read from source:
   `get_drm_lease()` has `int drm_fd;` **uninitialised**; with `dlm_get_lease()` returning NULL `drm_fd` is read
   uninitialised (patch 0002). Whether it falls back (value `<= 0`) or imports a bogus fd (value `> 0`) is undefined, so the
   fall-through is not guaranteed. Check the log for `Could not get DRM lease` either way. The local
   `int drm_fd = -1;` fix is a separate item of the build.
3. Runbook ini has `backend=drm-backend.so`: accepted (section 2); this file uses `drm`, which is equivalent.
4. Runbook ini has `repaint-window=-1`: read from source, `main.c:1217` accepts only 1 to 1000 and otherwise logs
   `Invalid repaint_window value in config: -1` and keeps the default. This ini omits it.
5. Runbook ini has `require-outputs=none`: this file keeps the default `any`, so a lessee that gets no output exits
   visibly. Reason: a Weston that is up with no output would look like a success.
6. Runbook ini has `[shell] panel-position=none`, `locking`, `startup-animation` and `[keyboard] vt-switching`: those
   are desktop-shell and input keys. With `shell=kiosk` they are not needed here (kiosk-shell reads only
   `[shell] background-color`, `kiosk-shell.c:699-701`; inferred that the rest is ignored). The runbook uses the default
   (desktop) shell; the plan asks for kiosk.
7. Runbook section 5 passes no `LIBSEAT_BACKEND` first and tries it second; this README puts `noop` in the command line
   because 15.0.2 has no other launcher. The runbook's "direct launcher" option does not exist in 15.0.2.
8. Runbook proposal `LIBSEAT_BACKEND=builtin` (option 2) is a different backend; this README does not use it.

## 7. Not measured

- That Weston 15.0.2 accepts this ini and command line on the board; any real log line; the `Output 'DSI-1' enabled` text on a lease.
- That the lease fd offers atomic modeset on this vendor kernel, and the effect of `DRM: does not support atomic modesetting`.
- That the head is named `DSI-1` and that the kiosk shell paints something with no client (inferred: a plain background).
- That libseat `noop` is compiled into the built prefix and works without a seat; that the udev lookup of the imported fd works without udevd.
- Whether the run depends on `CONFIG_DRM_IGNORE_IOTCL_PERMIT` (not shown by this item).
