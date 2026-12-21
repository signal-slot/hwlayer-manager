# Rockchip `CONFIG_DRM_IGNORE_IOTCL_PERMIT`: what it skips, and whether a lessee run needs it

Date: 2026-12-20. Host only, no board access. Portability evidence only, never M1, M2 or M3.

Tags: **read from source (file, commit)**, **inferred**, **observed 2026-12-20** (with the record named), **not measured**.

## 1. What was read

- Tree: `https://github.com/rockchip-linux/kernel`, branch `develop-6.1`, sparse shallow clone limited to `drivers/gpu/drm` and `include/uapi/drm` (the clone also carries the top-level files, e.g. `Makefile`). Commit **`77168c8d5ab82399f65a80e9f807b50ba37cf483`** (committed 2026-07-29, `Makefile` says 6.1.172). Read from source (this commit), 2026-12-20.
- **Pin caveat.** This is the public branch tip, not the exact build on the OK3572-C. The 12-20 page names no vendor commit for the board kernel, and no Forlinx kernel was read. That the board's `drm_ioctl.c` equals this one is **not measured**; the match is **inferred** from the option name being identical (including the typo "IOTCL") to what the board's `/proc/config.gz` showed (observed 2026-12-20, `3ec4792b:docs/observed/ok3572-c-coexistence-2026-12-20.md`).
- Upstream-derived files read in the same tree: `drivers/gpu/drm/drm_ioctl.c`, `drm_lease.c`, `drm_auth.c`, `drm_mode_object.c`, `drm_framebuffer.c`.

## 2. Where the option appears

Read from source (`77168c8d5ab8`): a search over the sparse tree finds exactly two places.

| Place | Content |
| --- | --- |
| `drivers/gpu/drm/Kconfig:44` | `config DRM_IGNORE_IOTCL_PERMIT`, `bool "Ignore drm ioctl permission"`, `depends on DRM && NO_GKI`. No help text, no default. |
| `drivers/gpu/drm/drm_ioctl.c:533` | `#ifndef CONFIG_DRM_IGNORE_IOTCL_PERMIT` ... `#endif` around the whole body of `drm_ioctl_permit()` (`:531-553`). |

There is no use in `drm_auth.c` or `drm_lease.c` (read from source, same commit). Inferred: `#ifndef CONFIG_...` tests a plain `bool`, so it works with `=y`; `drm_ioctl_permit()` is a static function in drm_ioctl.c, so no other file is affected.

## 3. Exactly what is skipped

With the option set, `drm_ioctl_permit(flags, file_priv)` returns 0 at once. Without it, it returns `-EACCES` for any of these four (read from source, `drm_ioctl.c:533-550`):

1. `DRM_ROOT_ONLY` flag and no `CAP_SYS_ADMIN`.
2. `DRM_AUTH` flag, caller not a render client and `!file_priv->authenticated`.
3. `DRM_MASTER` flag and `!drm_is_current_master(file_priv)`.
4. Caller is a render-node client and the ioctl lacks `DRM_RENDER_ALLOW`.

`drm_ioctl_permit()` is called from `drm_ioctl_kernel()` (`drm_ioctl.c:783`) before the handler runs (read from source). So the option removes the per-ioctl gate only, for every ioctl, on every open fd.

What it does **not** skip (read from source, same commit):

- `drm_master_check_perm()` (`drm_auth.c:236-246`): `DRM_IOCTL_SET_MASTER` is declared with flags `0` (`drm_ioctl.c:598`), so the gate never applied to it, and the check inside the handler still needs `CAP_SYS_ADMIN` or a former master of the same pid.
- The lease-visibility checks: `drm_lease_held()` in `drm_crtc.c:740`, `drm_plane.c:676,703,705,1135,1242`, `drm_mode_config.c:131,159`, and `_drm_lease_held()` in `drm_mode_object.c:149-150`. Those look at the fd's own `drm_master`.
- The `GET_FB` handle check (`drm_framebuffer.c:541`, own `drm_is_current_master()`/`CAP_SYS_ADMIN` test).
- `drm_master_open()` (`drm_auth.c:333-350`): the first opener with no current `dev->master` becomes master; later openers get a reference to that master but `is_master` stays 0.

The ioctls that carry `DRM_MASTER` and so are affected (read from source, `drm_ioctl.c`): `MODE_CREATE_LEASE` (`:717`), `MODE_GET_LEASE` (`:719`), `MODE_REVOKE_LEASE` (`:720`), `MODE_SETCRTC` (`:663`), `MODE_SETPLANE` (`:665`), `MODE_CURSOR` (`:666`), `MODE_PAGE_FLIP` (`:681`), `MODE_OBJ_SETPROPERTY` (`:687`), `MODE_ATOMIC` (`:689`), plus others (not all listed).

## 4. Answers from the same tree

**(a) Is a lessee fd from `DRM_IOCTL_MODE_CREATE_LEASE` a master of its lease without the option?** Yes. Read from source (`drm_lease.c:547-575`): the handler clones the lessor's file, then sets `lessee_priv->master = lessee`, `is_master = 1`, `authenticated = 1`. `drm_is_current_master_locked()` (`drm_auth.c:64-67`) returns `is_master && drm_lease_owner(fpriv->master) == dev->master`; the lessee's lessor is the daemon's master, so it holds (read from source, `drm_lease.c:74-78`). The lessee passes the `DRM_MASTER` gate for modeset ioctls, and `_drm_lease_held_master()` (`drm_lease.c:88-94`) limits it to the leased object ids. Sub-leases are refused (`:497-503`).

**(b) Does dlm need master to create leases, and does it become master when it opens card0 first?**
- Needs master: yes, without the option. `MODE_CREATE_LEASE` is `DRM_MASTER` (`drm_ioctl.c:717`), and the handler takes `drm_file_get_master(lessor_priv)` and refuses a lessor that is itself a lessee (read from source, `drm_lease.c:497-503`). The daemon calls `drmModeCreateLease` on its own fd and never calls `drmSetMaster` (read from source, `docs/dlm-service-config-source.md` §6, daemon commit `68c48758c46d`).
- Becomes master by opening first: yes, if no other fd holds the master. `drm_master_open()` gives `is_master` to the first opener when `dev->master` is NULL (read from source, `drm_auth.c:333-343`). A compositor that opened card0 earlier keeps master; then the daemon's open is non-master and its lease request is refused (inferred from the above; the CM4 record `docs/platform-capabilities.md` shows `Permission denied`, observed 2026-11-28 per `docs/dlm-service-config-source.md`). Stopping Weston first matters for this reason.
- Caveat: on a root-opened fd with `CAP_SYS_ADMIN`, `DRM_IOCTL_SET_MASTER` could also take master once the previous master drops it (read from source, `drm_auth.c:236-246`); the daemon does not call it.

**(c) Does the designed run need the option?** The design is dlm first and master, Weston on the DSI-1 lease fd, the harness on the HDMI-A-1 lease fd. Inferred from (a) and (b) and from source: no. Every ioctl that the three parties issue is made on an fd that is master (the daemon) or a master lessee (each client), so each `DRM_MASTER` gate passes without the option, and the lease checks confine each client to its own objects. The option is needed only if some party is not master: a compositor that opens card0 itself (as the factory Weston 14.0.2 does, per `docs/weston-14.0.2-lease-client-source.md`) or a daemon that lost the race. Whether the real run succeeds on the board with the bypass off is **not measured**: the kernel has it on (observed 2026-12-20) and cannot be rebuilt here.

**Relation to the 12-20 page.** That page inferred "`=y` skips the `DRM_MASTER` ioctl check, so `drmModeCreateLease` from a non-master succeeds" (its Cause rows, inferred; vendor source not read). Source confirms the gate is skipped, and goes further: the option also skips the `DRM_ROOT_ONLY`, `DRM_AUTH` and render-client checks. Its modeset inference is also consistent: a plain non-master fd has `master == dev->master` with no lessor, and `_drm_lease_held_master()` then returns true for every id (`drm_lease.c:91-93`), so with the gate gone a non-master can modeset any object (inferred from source). Nothing in that page needs correcting; this note is a separate record.

## 5. What a board session would show about a hidden dependence

Each item is **not measured** until a run records it. Run with dlm and both clients as in (c).

1. **dlm not master.** Check which fd is master before the leases are made (for example the debugfs `clients` list for the card, column `master`, if present; not measured whether this kernel exposes it). If dlm is not master, but `drmModeCreateLease` still succeeds in its log, the option is what grants it: a hidden dependence. With the option off such a start gives `Permission denied` (the CM4 pattern).
2. **Client modesets outside its lease.** The Weston lessee or the harness succeeding in an atomic commit or `SETCRTC` on an object the other lease holds, or on a connector no lease covers. A true lessee gets `ENOENT`/`EACCES`-style failure from the lease checks (read from source above), which the option does not change. So this is a sign of a client that is not really a lessee (it opened card0), not of the option alone.
3. **Non-master dlm.** Start the daemon after another fd took master (for example the factory Weston left running): grants that still happen show the bypass. This is the 12-20 case.
4. **Lessee fd identity.** Compare each client's fd with the daemon's: the client log must show an fd obtained from `libdlmclient` (not an `open()` of card0). The patched Weston's log should name the lease, not `card0` (access class as the lessee runbook defines it; not read here).
5. **Direct check of the bypass.** Only a kernel without the option (or a run as an unprivileged, non-master fd attempting `MODE_CREATE_LEASE` and `MODE_SETCRTC`) separates "run works because of leases" from "run works because the gate is off". With the option on, both look the same on a success. So the strongest honest tag from one run on the current kernel is "does not need the option by design (read from source); dependence not excluded by measurement".

## 6. What remains

- Read the board's own kernel source or a Forlinx tree (if public) to confirm `drm_ioctl_permit()` matches this commit: not measured.
- A kernel without the option: not measured.
- `drivers/gpu/drm/rockchip` has no use of `drm_is_current_master`, `DRM_MASTER` or `drm_ioctl_permit` (searched, read from source, `77168c8d5ab8`), so no second Rockchip-specific permission hook was found there. Other directories were not searched.
