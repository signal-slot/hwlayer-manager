# WP5-07 on the OK3572-C with Weston as a drm-lease-manager lessee: board-session runbook

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is a **step list for a later board session**. Written 2026-12-20 on the host. **Nothing in it was run for
this page**: no board was accessed, and every step is **not observed** until a dated record under
`docs/observed/ok3572-c-coexistence-<date>/` says otherwise. It is portability evidence for WP5-07 in
`docs/open-issues.md` only. It says nothing about M1, M2 or M3 and counts toward no milestone.

It follows [`wp5-coexistence-runbook-ok3572.md`](wp5-coexistence-runbook-ok3572.md) (the plan #473 runbook:
structure, tags, placeholders, rules). That runbook's section 6c ("Weston as a lease client") was blocked by the
image; this one is the case it could not run: a Weston that **is** a lessee of `drm-lease-manager` (dlm) on
DSI-1, while this repository's harness is the lessee on HDMI-A-1.

Tags: **observed YYYY-MM-DD** (copied from a named dated record), **read from source** (a file named),
**inferred**, **proposal** (a choice made here for the session), **not observed** (not run yet).
Statements about board state are copies of dated records and may be stale; step 2 re-reads them.

Reconciled 2026-12-20 (host only) with the delivered build, lease config, `weston.ini`, session driver, judge and
snapshot (section 14 lists what changed). Still nothing here was run on a board.

Placeholders: `<board>` is the ssh destination the farm lease gives for the run. `$W` is a fresh board directory
under `/tmp` made in step 3 (`mktemp -d`); it holds the staged files, the config and every log. `$P` is the private
prefix of the patched Weston: **`/tmp/wl`**, the path the build compiled in (`docs/weston-lease-aarch64.md`
section 6), unpacked from the tarball with `tar -xzf <prefix-tar> -C /`; it is **not** inside `$W`.
`<date>` is the UTC date of the session. `<hostname>` is whatever the board calls itself. `$HOST_OUT` is
`docs/observed/ok3572-c-coexistence-<date>/` (with a `-b` suffix on the directory and the page, i.e.
`ok3572-c-coexistence-2026-12-20-b`, if `<date>` is 2026-12-20). The Weston tag is `15.0.2`.
`<prefix-tar>` is `$TMPDIR/weston-lease-aarch64-build/weston-lease-aarch64.tar.gz` from
`scripts/build-weston-lease-aarch64.sh` (2704 KiB, observed 2026-12-20, host build). No address, host name,
user, serial path, credential or farm id goes into any file, log or commit.

## 0. Preconditions and what is known going in

| Fact | Tag | Source |
|---|---|---|
| The board's factory Weston `14.0.2` has no lease client; the AGL patches do not apply to it. The case needs a Weston 15.0.x with the AGL patches, built on the host | read from source (docs); observed 2026-12-20 for the image | [`weston-14.0.2-lease-client-source.md`](weston-14.0.2-lease-client-source.md), `observed/ok3572-c-coexistence-2026-12-20/preflight.md` |
| Buildroot ships neither `libdlmclient` nor the daemon, so the lessee is "blocked by the image, not in principle": both come from the private prefix | read from source | [`buildroot-weston-lease-source.md`](buildroot-weston-lease-source.md) |
| AGL patch 0002 adds `--drm-lease=<name>` to Weston's DRM backend loader; the name is the dlm lease name; the fd goes through `libdlmclient` into `config.device_fd` and is imported by `import_drm_device_fd()` | read from source (2026-11-29) | [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md) rows 5, 8, 12 |
| The launcher is bypassed for the imported fd (row 13). **A wrong or unobtainable lease name does not stop Weston: `device_fd` stays below 0 and Weston falls back to the normal device search, i.e. opens `card0` itself** (row 14). A NULL lease may read an uninitialised fd (row 15); **the build's `drm_fd = -1` fix makes the failed lease return -1, so with this prefix it does fall back to `card0`**; fd 0 counts as "not set" (row 16) | read from source (2026-11-29); consequence inferred | same note; fix: [`weston-lease-aarch64.md`](weston-lease-aarch64.md) section 1 |
| The patches have no revoke handler and never call `release_drm_lease()`; the lease ends when Weston exits (rows 18, 19) | read from source (2026-11-29) | same note |
| The AGL patches apply to Weston 15.0.0, 15.0.1 and 15.0.2; the build pins `15.0.2` (`de09947f...`) and applies all three, plus our own `int drm_fd = -1;` fix (`WESTON_FD_FIX=1`, default) | read from source (2026-12-20); applied cleanly in the host build, observed 2026-12-20 | [`agl-weston15-lease-build-source.md`](agl-weston15-lease-build-source.md), [`weston-lease-aarch64.md`](weston-lease-aarch64.md) section 1 |
| `agl-compositor` is a second lease client of the same shape (`--drm-lease=<name>`); it is not the compositor of this runbook | read from source (2026-11-30) | [`agl-compositor-lease-source.md`](agl-compositor-lease-source.md) |
| dlm: `--config PATH` (not `-c`), `-u` needs an argument (`-u 1`) with the device **last**; sockets at `$DLM_RUNTIME_PATH/<lease name>` plus `.lock`; the compiled-in default dir is a build-host path, so always set `DLM_RUNTIME_PATH`; no access control (anyone who can connect gets the lease) | read from source | [`dlm-aarch64.md`](dlm-aarch64.md), [`dlm-service-config-source.md`](dlm-service-config-source.md) |
| dlm with `-v` printed nothing in every run on this board; grants are seen from the clients | observed 2026-12-20 | [`observed/ok3572-c-coexistence-2026-12-20.md`](observed/ok3572-c-coexistence-2026-12-20.md) |
| With dlm first and alone on `card0`: dlm master `y`; both harness lessees master `y`; HDMI-A-1 and DSI-1 leases granted; a DSI-1-only factory Weston 14.0.2 started **as a non-master that opened `card0` itself** and drove vp1 alongside the leases | observed 2026-12-20 | page above, cases b1 to b4 |
| The board kernel has `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y`; a non-master client could create a lease and modeset. So the 12-20 coexistence depends on the bypass until a run shows otherwise | observed 2026-12-20 (config); dependence of the run observed 2026-12-20 for the non-master Weston | page above (Verdict) |
| The KVM on HDMI-A-1 works but lagged 4 to 9 minutes on 2026-12-19 and 2026-12-20; one shot is not trustworthy | observed 2026-12-19, 2026-12-20 | [`board-regression-ok3572-c-2026-12-19.md`](board-regression-ok3572-c-2026-12-19.md), page above |
| Plane split of 2026-12-20: HDMI-A-1 (CRTC 94) planes 59, 184, 149; DSI-1 (CRTC 141, 1024x600) planes 106, 203, 167 | observed 2026-12-20 | `observed/ok3572-c-coexistence-2026-12-20/session/board/dlm.toml` |
| Weston logs `DRM: does not support atomic modesetting` on this card; its effect on a lease fd | observed 2026-12-20 (log line); effect not observed | preflight page |

Go/no-go before the board is touched (host): `<prefix-tar>` exists and `file` says `bin/weston` is aarch64
(observed 2026-12-20, host build; `libdlmclient.a` is **static**, linked into `libexec_weston.so`, so no shared
`libdlmclient` is loaded on the board). The prefix carries its own libdrm, libwayland, libinput, libxkbcommon and
pixman; it needs only the board's **glibc 2.34 or newer** (`GLIBC_2.34` is the highest symbol version, e.g.
`__libc_start_main`) and `libudev.so.1` (`LIBUDEV_183`). The board's glibc version is **not measured**; step 2.6
reads it. If it is older than 2.34, **do not start anything**: write the dated page as "blocked by the image" with
`__libc_start_main@GLIBC_2.34` as the reason (proposal, matching the 2026-12-08 CM4 wording).

## 1. Differences from the plan #473 runbook

| Step in #473 | Here | Tag |
|---|---|---|
| 6a: DSI-1-only Weston on `card0` with a `mode=off` config for HDMI-A-1 | Not needed. The lease holds DSI-1 only, so Weston never sees HDMI-A-1. A private `--config` is still used (`scripts/ok3572-weston-lease.ini`: pixman, kiosk shell, no input needed) | inferred (a lease fd exposes only its connector, per `dlm-aarch64.md`); not observed for Weston |
| 6b: two harness instances on two leases | One lease is held by Weston, one by the harness | proposal |
| 6c: lease client blocked | Run, if `<prefix-tar>` exists | proposal |
| Weston is run as non-master by the bypass | Weston is meant to be a lessee, and nothing but dlm may open `card0` | proposal |
| Verdict lines | Same, plus the bypass-dependence lines of section 8 | proposal |

Board rules are those of section 4 of the #473 runbook, unchanged: board-side changes only under `$W` in
`/tmp`, all removed at the end; no package installed; no edit of `/etc`, init scripts or `weston.ini`; **no DRM,
udev or seat configuration touched**; no kernel or module parameter write; no reboot unless the run broke the
board and the lease rules allow it. Not used: the Verdin AM62P, the NanoPC-T6, the Raspberry Pi boards, the
STM32MP257. The board is leased only through the farm; console and power resources are for recovery only.

## 2. Preflight: re-read the board state (read only)

Over ssh to `<board>`; each output kept as `$HOST_OUT/look-*.txt`, redacted.

1. `uname -r; cat /etc/os-release; id -u; cut -d' ' -f1 /proc/uptime; date -u`.
2. `weston --version; ls -l /etc/init.d/S49weston; sed -n '1,80p' /etc/init.d/S49weston` (compare with
   observed 2026-12-19: start = `/usr/bin/weston 2>&1 | tee /var/log/weston.log &`, stop = `killall weston`).
3. `ps -o pid,ppid,user,args` for `weston`, `tee`, `weston-keyboard`, `weston-desktop-shell`; the debugfs `clients`
   file (`cat /sys/kernel/debug/dri/0/clients`, the directory whose `name` names the VOP2 device); holders through
   `scripts/drm-holders.sh` (busybox `fuser` has no `-v`, observed 2026-12-20).
4. Connectors: `for c in /sys/class/drm/card0-*; do echo $c; cat $c/status $c/enabled; done`. If `HDMI-A-1` is
   not connected, stop: record "second sink absent" and go to 10.
5. `zcat /proc/config.gz | grep IGNORE_IOTCL_PERMIT` (record the line, read only).
6. What the prefix needs from the image (read from source, `weston-lease-aarch64.md` section 5): glibc 2.34 or
   newer and `libudev.so.1`; everything else is in the prefix. Read: `/lib/libc.so.6 | head -1` (glibc prints its
   version when executed; `readelf` and `ldd` are absent on the image), `ls -l /lib/libudev.so.1 /lib/ld-linux-aarch64.so.1`,
   and that `/tmp` is not `noexec` (`grep ' /tmp ' /proc/mounts`). A glibc below 2.34 or a `noexec` `/tmp`: stop here
   and take the "blocked by the image" outcome.
7. Board state record: run `sh scripts/drm-lease-state-snapshot.sh` (staged to `$W` in step 3; read only; sections
   `date`, `processes`, `connectors`, `debugfs state`, `clients`, `holders`, `dlm sockets`; see
   `scripts/drm-lease-state-snapshot-README.md`) after step 3, plus `/tmp` content and the `dmesg` line count.
   Keep it as `$HOST_OUT/state-before.txt`. It replaces the 12-20 `state.sh`. It reads `dri/0` only; the
   driver's `snapshot` command (section 5) also covers every `dri/*` directory.
8. Plane reach: `cat /sys/kernel/debug/dri/0/state` and, if needed, `probe /dev/dri/card0`. The 12-20 split
   (section 0) is reused; re-check it is still valid (planes 59, 184, 149 reach CRTC 94; 106, 203, 167 reach
   CRTC 141). A plane in both leases is a stop.
9. `dmesg | wc -l` and `dmesg | tail -n 5` as the baseline; `cat /sys/module/drm/parameters/debug` (read only).

## 3. Stage

Host first (proposal): `python3 scripts/scenario-expect.py --scenario two-planes --width 1920 --height 1080 >
$HOST_OUT/expect-two-planes.json`; the harness built as in #473 section 3 (`scripts/cross-aarch64.sh --locked -p
composition-drm-harness --bin drm-harness`); the Weston prefix built with
`PATH=$CONNECTED_DEPS_DIR/meson-venv/bin:$PATH sh scripts/build-weston-lease-aarch64.sh "$CONNECTED_DEPS_DIR"`
(read `weston-lease-aarch64.md`). The prefix already holds `bin/drm-lease-manager` (a dynamic build against the
prefix's libdrm, same pin as `scripts/build-dlm-aarch64.sh`), so the separate dlm build is not needed.

Board:

```sh
W=$(ssh <board> -- 'mktemp -d /tmp/lc.XXXXXX')      # proposal; keep $W for every later step
scp drm-harness scripts/drm-holders.sh scripts/drm-lease-state-snapshot.sh scripts/ok3572-lease-session.sh \
    scripts/ok3572-dlm-leases.conf scripts/ok3572-weston-lease.ini <prefix-tar> <board>:$W/
ssh <board> -- "cd $W && cp ok3572-dlm-leases.conf dlm.toml && cp ok3572-weston-lease.ini weston-lease.ini \
    && mkdir -p xdg dlm && chmod 700 xdg && tar -xzf weston-lease-aarch64.tar.gz -C /"
```

Record the sha256 of each file staged (not the paths). The unpacked prefix is `$P` = `/tmp/wl` (observed layout in
`weston-lease-aarch64.md` section 4, host build 2026-12-20): `bin/weston`, `bin/weston-lease` (wrapper),
`bin/weston-simple-shm`, `bin/drm-lease-manager`, `lib/` (shared libraries), `lib/libweston-15/drm-backend.so`,
`lib/weston/kiosk-shell.so`, `lib/weston/libexec_weston.so.0.0.0`, `share/libinput/`, `var/run/drm-lease-manager/`.
There is **no shared `libdlmclient`**: the static archive is linked into `libexec_weston.so`. **`$P` is outside `$W`,
so teardown removes both** (section 10). The tarball unpacks with `-C /` and touches nothing but `/tmp/wl`.
`$W/xdg` is the `XDG_RUNTIME_DIR` of the Weston and the weston-simple-shm client (the 12-20 sessions used the same
arrangement, observed 2026-12-20); the wrapper's own default is `$P/run`.

Read-only first checks of the prefix on the board (from `weston-lease-aarch64.md` section 6):
`/tmp/wl/bin/weston-lease --help` runs and lists `--drm-lease`.

`dlm.toml` is `scripts/ok3572-dlm-leases.conf` (staged by copy, not retyped): leases `hdmi` (HDMI-A-1, planes
59, 184, 149) and `dsi` (DSI-1, planes 106, 203, 167). Plane ids observed 2026-12-20 and are kernel ids: step 2.8
re-checks them. Explained in `dlm-ok3572-lease-config.md`.

`weston-lease.ini` is `scripts/ok3572-weston-lease.ini` (read from source, Weston 15.0.2; **not observed** to be
accepted): `[core]` `backend=drm`, `renderer=pixman`, `shell=kiosk`, `require-input=false`, `idle-time=0`, and
`[output]` `name=DSI-1`. Renderer spelling: `renderer=pixman` in `[core]` or `--renderer=pixman`, both read from
`frontend/main.c` 15.0.2. The earlier proposal keys (`repaint-window=-1`, which Weston rejects, `require-outputs=none`,
the desktop-shell `[shell]` keys and `[keyboard]`) were dropped; the reasons are in
`scripts/ok3572-weston-lease-README.md` section 6. There is **no ini key for the lease**; it is only the command-line
option `--drm-lease=dsi`.

## 4. Stop the factory Weston and start dlm first

1. `ssh <board> -- '/etc/init.d/S49weston stop'` (`killall weston`). Wait 3 s. Then holders and `clients`
   must be empty; `ps` shows no `weston`. If a `weston` remains, `killall weston` once, re-check; else abort (13).
   (observed 2026-12-19 and 2026-12-20: this is how the board's Weston is stopped.)
2. Start dlm **before anything else**, so that it is the only opener of `card0` and therefore DRM master
   (the order of the 2026-12-20 cases b1 to b4; the README of the AGL layer says the same, read from source,
   2026-11-29):

   ```sh
   env DLM_RUNTIME_PATH=$W/dlm $W/drm-lease-manager --config $W/dlm.toml -v -u 1 /dev/dri/card0 \
       > $W/dlm.log 2>&1 &
   ```

   (`--config`, not `-c`; `-u 1` then the device last; as root. read from source, `dlm-aarch64.md`.) The
   `$W/dlm` path is short enough for `sockaddr_un` (proposal; 108 bytes, `dlm-service-config-source.md`).
3. Check: sockets `$W/dlm/hdmi`, `$W/dlm/dsi` (+ `.lock`); `clients` shows `drm-lease-manag` with master **`y`**;
   `drm-holders.sh` shows only dlm. If master is `n` or dlm exited, record it (it decides the section 8 result)
   and go to 13. An empty `dlm.log` is normal (observed 2026-12-20).
4. `dmesg | tail` kept as the baseline for the run.

## 5. Start the patched Weston as the DSI-1 lessee

Command (read from source in `scripts/ok3572-weston-lease-README.md` section 3 and
`weston-lease-aarch64.md` section 6; **not observed**). Two equivalent entry points; use the first:

```sh
# (a) the prefix's wrapper: sets LD_LIBRARY_PATH, WESTON_MODULE_MAP, LIBSEAT_BACKEND=noop, DLM_RUNTIME_PATH,
#     XDG_RUNTIME_DIR; runs weston --backend=drm --renderer=pixman --shell=kiosk; adds --no-config unless --config given
env DLM_RUNTIME_PATH=$W/dlm XDG_RUNTIME_DIR=$W/xdg \
    $P/bin/weston-lease --drm-lease=dsi --config=$W/weston-lease.ini --continue-without-input \
        --socket=wl-lessee --log=$W/weston-lease.log > $W/weston.out 2>&1 &

# (b) the bare binary, the line of ok3572-weston-lease-README.md section 3
env LD_LIBRARY_PATH=$P/lib:$P/lib/libweston-15:$LD_LIBRARY_PATH \
    XDG_RUNTIME_DIR=$W/xdg DLM_RUNTIME_PATH=$W/dlm LIBSEAT_BACKEND=noop \
    $P/bin/weston --drm-lease=dsi --config=$W/weston-lease.ini --renderer=pixman --shell=kiosk \
        --continue-without-input --socket=wl-lessee --log=$W/weston-lease.log > $W/weston.out 2>&1 &
```

With `$P` = `/tmp/wl` the compiled-in module directories (`/tmp/wl/lib/libweston-15`, `/tmp/wl/lib/weston`) are
right for (b) (read from source, build options); the wrapper maps the modules itself.

| Option or variable | Why | Tag |
|---|---|---|
| `--drm-lease=dsi` | the lease name in `dlm.toml`; **the** option the AGL patch adds; no weston.ini key exists | read from source (2026-12-20), `ok3572-weston-lease-README.md` section 1 |
| `DLM_RUNTIME_PATH=$W/dlm` | `libdlmclient` finds the socket; the compiled-in default is `/tmp/wl/var/run/drm-lease-manager`, which is **not** where dlm was started above | read from source |
| `XDG_RUNTIME_DIR=$W/xdg` | Weston needs a private one; the client of 5.1 gets the same | read from source; the 12-20 runs used a private directory (observed 2026-12-20) |
| `--config=$W/weston-lease.ini` | keeps `/etc/xdg/weston/weston.ini` untouched; without it the wrapper adds `--no-config` | read from source |
| `--renderer=pixman`, `--shell=kiosk` | repeat the ini; the command line wins, so a mistyped ini key cannot change the run. `kiosk-shell.so` is in the prefix | read from source |
| `--continue-without-input` | no input device is needed to show a picture (`[core] require-input=false` is the same) | read from source |
| `LIBSEAT_BACKEND=noop` | 15.0.2 has only the libseat launcher; the board has no seatd or logind; `noop` opens devices directly. libseat was built with a real client backend (seatd) | read from source; effect **not measured** |
| `--socket=wl-lessee` | the Wayland socket name under `$W/xdg` | read from source |
| `--log=$W/weston-lease.log` | the log stays in `$W`, not `/var/log` | proposal |
| root, no `--tty`/`--seat` | 15.0.2 has no direct launcher and no `--no-launcher` (the earlier proposal's launcher options do not exist) | read from source |

**Do not** start `seatd`, edit any seat or udev file, or use `loginctl`. `LIBSEAT_BACKEND=noop` is a process
environment variable only. If Weston stops with `libseat: could not open seat`, record "blocked by the
launcher/seat on this image" with the log lines and go to 10.

**With the session driver instead** (`scripts/ok3572-lease-session.sh`, host-tested only; see
`scripts/ok3572-lease-session-README.md`): `sh $W/ok3572-lease-session.sh up $P $W` does 4.1, 4.2, 5 and 6 in one
go; `snapshot $W` writes `snapshot-<stamp>.txt`; `down $W` is the stop, removal of its own files and
`S49weston start`. Differences to take care of: the driver does **not** set `LIBSEAT_BACKEND` and defaults
`WESTON_BIN` to `$P/bin/weston`, so set `WESTON_BIN=$P/bin/weston-lease` (the wrapper sets `noop`) and
`DLM_BIN=$P/bin/drm-lease-manager HARNESS_BIN=$W/drm-harness`; its default `WESTON_ARGS` lacks
`--continue-without-input` and `--socket`, so set `WESTON_ARGS` to the (a) options with the paths written out (no
spaces, no `..`). Its `up` does **not** judge the run: the checks below stay with the session. `$P` and the staged
files are still removed by section 10. Not observed.

Watch `$W/weston-lease.log` for, in this order (**not observed**; `ok3572-weston-lease-README.md` section 5):

1. `Trying libseat launcher...`;
2. the imported-fd line, then `Output 'DSI-1' enabled with head(s) DSI-1`, and no `HDMI-A-1` line.

The run is a lessee run only if the log has **no `Could not get DRM lease dsi`** and **no `libseat: could not open seat`**.
The exact imported-fd string is **not measured** and two reads of source differ. The ini note derives
`using imported DRM device fd` (the name the 0001 patch passes to `drm_backend_update_kms_device`, printed by
`init_kms_caps`). `scripts/coexistence-summary.py` says the patch logs nothing on success and so also accepts the
`Command line: ... --drm-lease=<name>` line Weston prints at start; it matches both. The page states which of them the
real log had. `using /dev/dri/card0` means the run is **not** a lessee run.

- **fall-through path (row 14):** `Could not get DRM lease dsi`, then `using /dev/dri/card0` and, under the bypass,
  outputs on **both** connectors or DSI-1 as a non-master. Weston is then **not** a lessee; the run does not count as
  the lessee case. With the build's `drm_fd = -1` fix a failed lease does fall back this way (read from source).

Detect the fall-through with three checks together (proposal):

1. the log lines above (the imported-fd line vs `using /dev/dri/card0`, and `Could not get DRM lease`);
2. `cat /sys/kernel/debug/dri/0/clients`: dlm master `y`; a lessee shows as its own row, master `y`, like the
   harness lessees did (observed 2026-12-20); a Weston that opened `card0` itself shows as `weston` master
   `n` (observed 2026-12-20, non-master Weston under the bypass) or, without the bypass, does not start
   (inferred from the CM4 record). A second master-holding row besides dlm means a fall-through;
3. `ls -l /proc/<weston pid>/fd | grep -E 'dri|socket'` (proposal): whether the fd the log names is a DRM node
   fd and whether the lease socket is still held; it cannot tell a lease fd from `card0` by name alone (lease fds
   are on the same node, inferred), so use it only to count DRM fds (one expected).

If it fell through: stop Weston by pid (`kill <pid>`), record the lease name used, the dlm sockets and the log; fix
the typo or the socket directory; **retry at most twice**. Do not give Weston `card0` on purpose, and do not
argue coexistence from a fall-through run (that is the 12-20 result, observed 2026-12-20).

5.1. **A client on DSI-1** (read from source, `weston-lease-aarch64.md` section 6; kiosk-shell shows it full screen,
inferred): `env XDG_RUNTIME_DIR=$W/xdg WAYLAND_DISPLAY=wl-lessee $P/bin/weston-simple-shm &`. Without a client the
kiosk shell paints a plain background (inferred, not measured).

5.2. **Snapshot** once Weston and the client are up: `sh $W/drm-lease-state-snapshot.sh "" $W > $HOST_OUT/during-snapshot-lessee.txt`
(or the driver's `snapshot $W`). Keep its `clients` section for section 8.

When Weston is up as a lessee: the DSI-1 panel shows the client. There is no camera on DSI-1, so this
is **not observed by picture**; the evidence is `Output 'DSI-1' enabled`, the debugfs `state` (plane 106 or 203 or
167 on CRTC 141 with a Weston framebuffer, not CRTC 94) and the `dmesg` mode line (`Update mode ... for vp1`,
observed 2026-12-20 for the same panel). A panel photo, if the farm has one, is a bonus; none is assumed.

## 6. The harness on HDMI-A-1

With Weston running and holding DSI-1:

```sh
env DLM_RUNTIME_PATH=$W/dlm $W/drm-harness --source dlm --lease hdmi --seconds 600 two-planes \
    > $W/harness-hdmi.log 2>&1 &
```

(`--source dlm --lease <NAME> [--dlm-dir <DIR>]`, read from source in `tools/drm-harness/src/main.rs` through the
#473 runbook. `--seconds 600` is long enough for the KVM lag below; proposal.) Check the log has
`master=yes`-style lease lines (`lease route=drm-lease-manager socket=$W/dlm/hdmi`, observed 2026-12-20 for the
form) and that the planes it commits are within 59/184/149 (observed 2026-12-20 for the form: planes 59 + 149).

Pictures: only HDMI-A-1 is photographed. The ok3572-c-kvm capture lagged 4 to 9 minutes on 2026-12-19 and
2026-12-20, so (proposal):

1. Before the run, take one KVM shot of the live factory desktop and note the lag against a known change
   (the stale-frame check of the #473 runbook).
2. During the harness run take a **chain** of shots, one per marker line, at least every 2 minutes for 12
   minutes; keep each JPEG with its shot time and the board time of the harness marker it should show.
3. Judge each with `python3 scripts/camera-check.py <shot> $HOST_OUT/expect-two-planes.json --rotation 0 --json`
   (exit 0 PASS, 1 FAIL, 2 input error; `--palette camera` only if colours clip; KVM colour shifts observed
   2026-12-19). The scenario-expect judge (`scripts/scenario-expect.py --scenario two-planes ...`) gives the
   expect file.
4. A PASS counts only for a shot **after** the lag since the marker (a stale black or old frame is not a FAIL
   of the run, it is "lag"). Record `<n> shots, first PASS at <t> s after the marker`.
5. Optionally, a second row `--lease hdmi --seconds 40 modeset`.

While both run: one more `sh $W/drm-lease-state-snapshot.sh "" $W > $HOST_OUT/during-snapshot-both.txt` (it holds
`clients`, `holders`, the debugfs `state` with CRTC 94 planes from the harness and CRTC 141 from Weston, and
`dlm sockets`), `drm-holders.sh`, and the `dmesg` tail. Save as `$HOST_OUT/during-*.txt`.

## 7. Verdict lines

Print with `scripts/coexistence-summary.py` (one `--case` per start order; here only one order was run:
**dlm first, then Weston, then the harness**), for example:

```sh
python3 scripts/coexistence-summary.py --case lessee-dlm-first \
    --client weston=$HOST_OUT/weston-lease.log --client harness=$HOST_OUT/harness-hdmi.log \
    --dlm $HOST_OUT/dlm.log
```

The summary now classes a Weston on a dlm lease as `access=lease`: it needs an imported-fd line or a
`Command line: ... --drm-lease=<name>` line, an `Output '...' enabled` line and no `Could not get DRM lease` (read from
source, `scripts/coexistence-summary.py`). A Weston that fell through to `card0` is `access=master`. Take the true
access from the `clients` table and the log lines of step 5 as well; the `access=` label alone is not the proof.

Other lines (proposal; the same wording as the #473 runbook):

```text
second sink present: yes|no (HDMI-A-1 connected, EDID <n> bytes, besides DSI-1)
lease granted (drm-lease-manager master): HDMI-A-1 yes|no, DSI-1 yes|no
compositor as lease client: yes (log names the imported fd) | fell through to card0 | blocked by image | blocked by launcher/seat
harness on leased HDMI-A-1: two-planes PASS|FAIL
KVM picture of HDMI-A-1: judged PASS|FAIL by camera-check.py (<n> shots, lag <m> min)
DSI-1 picture: not taken (no camera) | <result>
dlm master: yes|no; weston and harness only on lease fds: yes|no|not shown
depends on CONFIG_DRM_IGNORE_IOTCL_PERMIT: no (shown by 8.1) | yes | not measured
weston restored by S49weston: yes|no
board restored: yes|no
```

## 8. Does the run depend on `CONFIG_DRM_IGNORE_IOTCL_PERMIT`?

Background: the 12-20 coexistence ran with non-master clients doing lease creation and modesetting, so it
depends on the bypass (observed 2026-12-20). The question for this session: with dlm as master and **both**
clients on lease fds, does anything still need it? The kernel option itself is **not toggled** (no kernel or
parameter write, section 1); the board's running kernel is the one with `=y`. So this session can show only
whether the bypass was **exercised**, not what the kernel would do with it off.

What stays inferred in every case: that a lessee needs no non-master privilege is read from the kernel's lease
design (a lease fd is master of its own lease, as the harness lessees showed: `clients` master `y`, observed
2026-12-20), not seen with the bypass off. What the bypass skips in the Rockchip source is the subject of the
`ignore-permit-source` item of the plan, if its note has landed (read it first; it is not duplicated here).
**A "no" result below is "not exercised on this run", tagged inferred for the kernel without the option;
it is never "observed without the bypass".** An actual run without the option needs another kernel
(WP5-07 on a kernel without the bypass: **not measured**).

**Judge call** (read from source, `scripts/lease-bypass-judge-README.md`; the verdict is **inferred** from the
snapshot plus upstream semantics, not a test of the kernel). Run it over the `clients` tables of the snapshots taken
with Weston and harness up (step 5.2, section 6), with the three roles:

```sh
python3 -I scripts/lease-bypass-judge.py \
    --role drm-lease-manager=lessor --role weston=lessee --role drm-harness=lessee \
    $HOST_OUT/during-snapshot-lessee.txt $HOST_OUT/during-snapshot-both.txt
```

Exit 0 `NOT-NEEDED` (every labelled row prints master `y`), 1 `NEEDED` (a labelled row prints `n`), 3 `UNKNOWN`, 2
usage. A lessee prints `y`, because its lessor chain ends at the device master (read from source, `drm_auth.c`,
v6.18). `NOT-NEEDED` is weak: no bypass was needed for those clients at that instant, **inferred**, never "observed
without the bypass". A `labels-unused=` entry means a label matched no row (a typo, or a process that never opened
the card): record it. Put the two output lines in the page.

**8.1 Observations that would show the run did not use it** (proposal; all taken from this session):

1. dlm master `y` and it was the **first and only** `card0` opener: `clients` before Weston start lists only
   `drm-lease-manag`, master `y` (step 4.3).
2. Weston's log names the **imported DRM device fd** and contains no `using /dev/dri/card0` and no launcher
   open of the card (step 5). Weston's `clients` row, if any, is a lessee row with master `y`.
3. Weston's and the harness's DRM fds are lease fds: `clients` shows no `weston` or `drm-harness` row with master
   `n` that holds `card0` itself; no process but dlm holds `card0` (`drm-holders.sh`).
4. No non-master modeset: the debugfs `state` shows the CRTC 141 plane with a Weston framebuffer and the CRTC 94
   plane with a harness one, while every `allocated by` owner is a lessee; and no DRM `-EACCES`/`-EPERM`
   ioctl failures are logged (`dmesg`, both client logs) while they work.
5. Both leases were created by dlm as master (the grant is seen from the clients, dlm's own log is empty,
   observed 2026-12-20).

If 1 to 5 all hold, record "**the run did not rely on a non-master modeset or a non-master lease creation**:
inferred it did not need the bypass; not measured with the option off".

**8.2 Observations that would show it does** (any one):

1. Weston fell back to `card0` itself (step 5) and drew as a non-master (`clients` master `n`), as on
   2026-12-20: then the picture is the bypass at work, not a lease.
2. dlm was not master (`clients` master `n`, or another process held `card0` before dlm); a lease then could only
   be created through the bypass (observed 2026-12-20 for the non-master `drmModeCreateLease`).
3. Any client commit succeeding on a fd that is not a lease fd and not the master fd.
4. If dlm's `drmModeCreateLease` or a lessee's first commit **fails** with `EACCES`/`EPERM`, that is evidence
   the bypass is not covering it (a failure with the bypass on is worse evidence than success).

Not measured in this runbook: any kernel without the option; any non-root lessee; which ioctls the bypass
skips on this vendor tree (the source note); whether Weston 15.0.x's atomic path works on a lease fd (the
`does not support atomic modesetting` line of the factory Weston, observed 2026-12-20, is not explained).

## 9. Abort rules

Abort on ssh or console loss, a kernel oops or driver error in `dmesg`, a hung process, a holder state not as
expected, a process that cannot be stopped, or the lease ending. Then step 10 and 11 at once.

## 10. Teardown and restore

1. Stop what the session started, **by name or pid, only those**: `kill` the `weston-simple-shm` client, the
   patched Weston by pid, then the harness (`killall drm-harness`), then dlm (`killall drm-lease-manager`); or
   `sh $W/ok3572-lease-session.sh down $W` if the driver started them (it also runs `S49weston start`; step 3
   then becomes a check). Check `ps` first; the patched Weston is `/tmp/wl/bin/weston`, the factory one
   `/usr/bin/weston` (not running at this point). Wait until `clients` is
   empty and `drm-holders.sh` shows no holder. Sockets in `$W/dlm` are removed by dlm on exit; check.
2. `rm -rf $W /tmp/wl` (the staged files, sockets, logs, the xdg dir, **and the prefix unpacked at `/tmp/wl`**).
   `ls -la /tmp` must show nothing of the session.
   Fetch what is wanted (logs, `state-*.txt`, shots) **before** this and redact it with
   `scripts/redact-session-logs.sh --out $HOST_OUT --host <hostname> --user <login> <dir>`.
3. `ssh <board> -- '/etc/init.d/S49weston start'` (it re-runs `tee /var/log/weston.log`); wait 5 s.
4. **Confirm over ssh that Weston is running** (do not skip):
   - `ps -o pid,ppid,user,args | grep -E 'weston|tee'` shows `weston`, `weston-keyboard`, `weston-desktop-shell`
     and the `tee`, with parents as found in step 2.3 (names and parents, not pids);
   - `drm-holders.sh` (copied back temporarily, or from a copy kept off `$W`) shows `weston` on `card0`;
     `clients` shows `weston` master `y` only (a last `sh drm-lease-state-snapshot.sh` kept off `$W`, as
   `state-after.txt`, holds the same);
   - `tail -n 20 /var/log/weston.log` shows `Output 'HDMI-A-1' enabled` and `Output 'DSI-1' enabled`;
   - debugfs `state`: CRTC 94 and 141 active again.
   Print `weston restored by S49weston: yes`.
5. If Weston does not come up after two tries: use the console resource only; no reboot unless the lease rules
   allow; record "not restored" and report; do not edit any script.
6. State after, as a table in the dated page: processes, holders, CRTCs and planes, `dmesg` delta, `/tmp`
   content, "no install, `/etc`, DRM, udev or seat change, no reboot" (each observed `<date>` if true).
   (The 12-20 page's "State after" is the shape, observed 2026-12-20.)

The Verdin AM62P is not used. No other board is touched.

## 11. Dated page and artefacts

- Page: `docs/observed/ok3572-c-coexistence-<date>.md`; artefacts: `docs/observed/ok3572-c-coexistence-<date>/`.
  If `<date>` is 2026-12-20, use the suffix `-b` on both (`...-2026-12-20-b.md`, `...-2026-12-20-b/`) so the
  earlier page is not overwritten.
- Layout (proposal): `look-*.txt`, `state-before.txt`, `state-after.txt`, `dlm.log`, `weston-lease.log`,
  `weston.out`, `harness-hdmi.log`, `during-*.txt`, `bypass-judge.txt`, `shots/` with `pictures.log` and the judge output,
  `expect-two-planes.json`, `verdicts.txt`, `restore.txt`, `sha256.txt`.
- The page has the shape of the 12-20 page (Verdict, Probe before, Build and set-up, the lessee run, Verdict
  lines, State after, What remains), every row tagged `observed <date>`, `read from source`, `inferred`, or
  `not measured`; the bypass-dependence result states "not measured" for a kernel without the option.
  It must pass `sh scripts/check-coexistence-page.sh <page>`. That script requires the S49weston restore
  section and both start orders or a statement that one was not run: say that **only one order (dlm, then
  Weston, then harness) was run** (the other orders were done on 2026-12-20 and are linked).
- Checks, from the repository root: `sh scripts/check-md-links.sh <page>`,
  `sh scripts/check-no-board-secrets.sh -- <page>`, `sh scripts/check-no-farm-ids.sh <page>`,
  `sh scripts/check-non-milestone.sh <page>`. The page claims nothing about M1, M2 or M3.
- The index updates (`docs/open-issues.md` WP5-07 row, `docs/wp5-coexistence-survey.md`,
  `docs/wp5-evidence-index.md`) are the plan's `wp5-07-index-update` item, not this runbook.

## 12. Outcomes the page may record

| Outcome | What the page says |
|---|---|
| Prefix does not run on the image's userland | **blocked by the image**, the exact missing library or ABI, no board run |
| Launcher/seat fails before an output | blocked by launcher/seat on this image; log lines; state after |
| Weston fell through to `card0` | not a lessee run; the 12-20 bypass finding again; the lease name and socket checked |
| Weston lessee on DSI-1 and harness lessee on HDMI-A-1 both up | lessee coexistence **observed `<date>`** on this board; DSI-1 picture not taken; bypass dependence per section 8 |

## 13. Not observed (to date)

Everything in sections 2 to 10: the patched Weston on this board, whether it starts on a lease fd, whether the
glibc is 2.34 or newer and `/tmp` is not `noexec`, the libseat `noop` route without udevd, legacy versus atomic KMS
on the leased fd, the libinput quirks under `/tmp/wl/share/libinput`, the lessee log line, DSI-1 output, the HDMI-A-1 pictures under a lessee Weston, the KVM lag on
the run day, the bypass-dependence result, the `S49weston` restore after this session, and any Weston 15.0.x
lease behaviour on the vendor kernel.

## 14. What the 2026-12-20 reconcile changed (host only, nothing run)

Against the earlier text of this runbook: `$P` is `/tmp/wl` from the tarball (not inside `$W`) and is removed at
teardown; no shared `libdlmclient` (static, linked in); board needs are glibc 2.34 or newer and `libudev.so.1`
only; `dlm.toml` and `weston-lease.ini` are the files `scripts/ok3572-dlm-leases.conf` and
`scripts/ok3572-weston-lease.ini` (the earlier ini keys `repaint-window=-1`, `require-outputs=none` and the
desktop-shell keys are gone; kiosk shell instead); the launcher is libseat only, `LIBSEAT_BACKEND=noop` (the
`builtin` option is gone); `card0-*` sockets mean the dlm config did not parse; the lessee client is
`weston-simple-shm` on `wl-lessee`; the verdict caveat of the summary script is closed (`access=lease`); the
`scripts/lease-bypass-judge.py` call with `drm-lease-manager=lessor`, `weston=lessee`, `drm-harness=lessee` and the
`scripts/drm-lease-state-snapshot.sh` steps were added; the session driver is documented as an alternative with its
differences. Kept: the stop and restore through `/etc/init.d/S49weston` and the ssh confirmation.
