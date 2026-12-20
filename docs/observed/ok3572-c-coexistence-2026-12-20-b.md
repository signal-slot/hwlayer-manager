# RK3572 (Forlinx OK3572-C): WP5-07 coexistence with a real lease-client Weston, 2026-12-20 (b)

Date: 2026-12-20, second session of the day. Rows tagged **observed 2026-12-20** were measured on the Forlinx
OK3572-C over ssh, with board clock UTC 13:40:06 to 13:49:09 (Weston logs print board-local time, UTC+8).
The board is a Rockchip RK3572 with VOP2, running the factory Buildroot 2025.02.7 image with kernel 6.12.58.
The HDMI-A-1 pictures come from the NanoKVM on the board's HDMI output, through its MCP `cube_screenshot` tool.

This page closes the gap that [`ok3572-c-coexistence-2026-12-20.md`](ok3572-c-coexistence-2026-12-20.md)
left open in WP5-07 (`docs/open-issues.md`). That page found case (c), Weston as a lease client, blocked by
the image. This page runs that case with a Weston built on the host:

- Weston 15.0.2 with the AGL drm-lease patches, built by
  [`scripts/build-weston-lease-aarch64.sh`](../../scripts/build-weston-lease-aarch64.sh) (see
  [`weston-lease-aarch64.md`](../weston-lease-aarch64.md)), is a lessee of AGL drm-lease-manager and drives
  DSI-1.
- This repository's harness (`tools/drm-harness`) is the lessee of a second lease and drives HDMI-A-1.

The method is [`wp5-lease-client-runbook-ok3572.md`](../wp5-lease-client-runbook-ok3572.md).

This is **portability evidence only**. It says nothing about the i.MX95 and counts toward no milestone (not M1,
M2 or M3). Tags: **observed 2026-12-20** (seen in this session), **read from source** (file named),
**inferred** (a conclusion, not seen), **not measured**. Artefacts, redacted:
[`ok3572-c-coexistence-2026-12-20-b/`](ok3572-c-coexistence-2026-12-20-b/).

## Verdict

**A compositor that really is a drm-lease-manager lease client coexists on this board with the harness on a
second lease** (observed 2026-12-20):

- drm-lease-manager started first, alone on `card0`, and was DRM master (`clients`: `drm-lease-manag` master
  `y`).
- The patched Weston 15.0.2 started with `--drm-lease=dsi`. It logged `using imported DRM device fd` and no
  `Could not get DRM lease`, found only head `DSI-1`, and logged `Output 'DSI-1' enabled with head(s) DSI-1`.
  It had no `using /dev/dri/card0` line, and its `clients` row was master `y`, so it was not the
  12-20 fall-through to `card0`.
- The harness started with `--source dlm --lease hdmi`. It saw only output 94 (HDMI-A-1) with planes 59, 149
  and 184, committed planes 59 and 149, and ended `VERDICT two-planes PASS` (stopped by SIGTERM after 404 s).
- While both ran, the debugfs `state` showed plane 106 on vp1 with Weston framebuffers, changing between
  snapshots, and planes 59 and 149 on vp0 allocated by `drm-harness`.
- Two KVM pictures of HDMI-A-1 taken during the run judged **PASS** with `scripts/camera-check.py` against the
  `two-planes` expectation. Three earlier ones, stale through the KVM lag, judged FAIL. After the restore, the
  desktop compare with the pre-session shot judged PASS.
- `scripts/coexistence-summary.py`: `CASE lessee-dlm-first weston=lease(...) harness=lease(...) dlm=quiet
  RESULT COEXIST-OK`, `OVERALL COEXIST-OK`.
- **Bypass dependence.** In this run every `card0` client printed master `y` (the lessor and both lessees),
  and no client opened `card0` as a non-master. `scripts/lease-bypass-judge.py` gives `BYPASS NOT-NEEDED
  reason=all-labelled-clients-master` over the four `clients` tables of the run (observed 2026-12-20).
  So the run did not exercise `CONFIG_DRM_IGNORE_IOTCL_PERMIT` in the way the 12-20 cases did (inferred).
  Whether it would also run on a kernel **without** the option is **not measured**: the board's kernel has it
  `=y` (observed 2026-12-20), and nothing here toggles it.
- The factory Weston was stopped with `/etc/init.d/S49weston stop` before the run. Afterwards it was
  restored with `/etc/init.d/S49weston start`, and **the restore was confirmed over ssh**: `weston` running,
  master `y`, the only holder of `card0`, both outputs enabled (section "State after").

Only one start order was run: **dlm first, then Weston, then the harness**. The other orders are not run
here; the 12-20 page covers them for the factory Weston. The DSI-1 picture is **not measured**: there is no
capture path on DSI-1, and the KVM registration says no panel is fitted.

## Probe before the trial (read-only)

| Item | Value | Tag |
|---|---|---|
| Image, kernel | `Buildroot 2025.02.7`, Linux `6.12.58`, root shell; uptime 370489 s, so no reboot since the 12-20 session (the factory Weston still had the pid 13168 that 12-20 restored) | observed 2026-12-20 ([`look-preflight.txt`](ok3572-c-coexistence-2026-12-20-b/look-preflight.txt)) |
| glibc | `GNU C Library (Buildroot) stable release version 2.41.` That is above the prefix's floor `GLIBC_2.34` ([`weston-lease-aarch64.md`](../weston-lease-aarch64.md) section 5), so the image does not block the prefix. `libudev.so.1.6.3` present | observed 2026-12-20 |
| `/tmp` | `tmpfs rw,relatime` (not `noexec`), 2.0 G free; contents `.rkaiq_3A`, `dbus`, `fontconfig`, `lighttpd`, `resolv.conf` | observed 2026-12-20 |
| Kernel option | `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y` (`/proc/config.gz`) | observed 2026-12-20 |
| Factory Weston | `weston 14.0.2`, `/usr/bin/weston` with `tee /var/log/weston.log`, `weston-keyboard` and `weston-desktop-shell`, started by `/etc/init.d/S49weston` (start = `/usr/bin/weston 2>&1 \| tee /var/log/weston.log &`, stop = `killall weston`); `clients`: only `weston`, master `y` | observed 2026-12-20; read from source (`/etc/init.d/S49weston`) |
| Connectors | `DSI-1` connected, enabled, 1 mode; `HDMI-A-1` connected, enabled, 20 modes; `Writeback-1` connected, disabled | observed 2026-12-20 |
| CRTCs and planes before | CRTC 94 and 141 active; plane 59 on vp0 at `1844x1080+38+0` and plane 106 on vp1 at `1024x600`, both Weston fb 6573 (mirror); others off | observed 2026-12-20 ([`state-before.txt`](ok3572-c-coexistence-2026-12-20-b/state-before.txt)) |
| `drm.debug` | `0` | observed 2026-12-20 |
| HDMI-A-1 picture before | Shot `00`: the factory desktop; `two-planes` judge FAIL, as expected | observed 2026-12-20 |

## Build and set-up

| Item | Value | Tag |
|---|---|---|
| Repository commit | `b002c3fb` (main snapshot of this item; tree clean) | observed 2026-12-20 |
| Patched Weston and libdlmclient | `PATH=$CONNECTED_DEPS_DIR/meson-venv/bin:$PATH sh scripts/build-weston-lease-aarch64.sh "$CONNECTED_DEPS_DIR"` with meson 1.6.1 from a venv, exit 0. Weston `15.0.2` (`de09947f…`), the three AGL patches from meta-agl `3cb89341…`, our `drm_fd = -1` fix applied. `bin/weston` BuildID `256a3289…`, **the same** as in `weston-lease-aarch64.md`, so the build reproduced. sha256: tarball `d58e29f2c76619d7e10f4a95e12a3ed339cb20fb6495eb4d412a62671b2801b2`, `bin/weston` `74b5d23e…f2780a`, `drm-backend.so` `f99fea07…6755e32`; all in [`sha256.txt`](ok3572-c-coexistence-2026-12-20-b/sha256.txt) | observed 2026-12-20 (host build) |
| drm-lease-manager | `sh scripts/build-dlm-aarch64.sh "$CONNECTED_DEPS_DIR"` (same pins as 12-20; static, `clang --target=aarch64-linux-gnu`), sha256 `6511da1ec4196142764d5ef2c8b45a0c1ec8df9472638a57eff6b909f09afe14`. It differs from the 12-20 binary's sha256; the build is a fresh one on another task machine, so a path or toolchain difference is likely (inferred, not compared). The prefix's own dynamic `bin/drm-lease-manager` was not used | observed 2026-12-20 (host build) |
| Harness | `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` (musl, static), sha256 `7bd7fd3cd85d5e75f386ec145652881414867c46c9e71fbb8a35bc1d5bd4ff45`, **identical** to the 12-20 harness | observed 2026-12-20 (host build) |
| Board copies | Same sha256 on the board for `drm-harness`, `drm-lease-manager`, the tarball, `dlm.toml` and the unpacked `bin/weston` | observed 2026-12-20 |
| On the board | Everything in one `mktemp -d` directory under `/tmp` (`<workdir>` below; the logs keep its random name): binaries, `dlm.toml`, `drm-holders.sh`, `drm-lease-state-snapshot.sh`, the prefix unpacked under `<workdir>/p/tmp/wl`, `DLM_RUNTIME_PATH=<workdir>/dlm`, `XDG_RUNTIME_DIR=<workdir>/xdg`. No package installed, no file outside `<workdir>` written except `/var/log/weston.log` by S49weston itself | observed 2026-12-20 |
| Lease file | [`board/dlm.toml`](ok3572-c-coexistence-2026-12-20-b/board/dlm.toml), the 12-20 file unchanged: lease `hdmi` = `HDMI-A-1` with planes 59, 184, 149; lease `dsi` = `DSI-1` with planes 106, 203, 167 (disjoint) | observed 2026-12-20 |
| `--help` check | `<workdir>/p/tmp/wl/bin/weston-lease --help` ran on the board and listed `--drm-lease=lease` and `--renderer=NAME` (with `pixman`) | observed 2026-12-20 |

## The lessee run: dlm, then Weston on DSI-1, then the harness on HDMI-A-1

| Step (UTC) | Command and result | Tag |
|---|---|---|
| Stop the factory Weston (13:40:47) | `/etc/init.d/S49weston stop`; 3 s later no `weston`, `clients` empty, `drm-holders.sh`: `HOLDER none`. dmesg: `Crtc atomic disable vp1`, `vp0` | observed 2026-12-20 ([`step4-stop-weston-start-dlm.txt`](ok3572-c-coexistence-2026-12-20-b/step4-stop-weston-start-dlm.txt)) |
| drm-lease-manager (13:40:52) | `env DLM_RUNTIME_PATH=<workdir>/dlm ./drm-lease-manager --config <workdir>/dlm.toml -v -u 1 /dev/dri/card0`. Sockets `dsi`, `hdmi` and `.lock`. `clients`: only `drm-lease-manag`, master **`y`**; the only `card0` holder. Its log stayed empty, as on 12-20 | observed 2026-12-20 |
| Patched Weston on lease `dsi` (13:41:03) | `env XDG_RUNTIME_DIR=<workdir>/xdg DLM_RUNTIME_PATH=<workdir>/dlm <prefix>/bin/weston-lease --drm-lease=dsi --continue-without-input --socket=wl-lessee --log=<workdir>/weston-lease.log`. The wrapper runs `weston --backend=drm --renderer=pixman --shell=kiosk --no-config` and sets `LIBSEAT_BACKEND=noop`. Log: `weston 15.0.2`; `Trying libseat launcher...`; `Seat opened with backend 'noop'`; **`using imported DRM device fd`**; `DRM: supports atomic modesetting`; `Using Pixman renderer`; `DRM: head 'DSI-1' found`; `Output DSI-1 (crtc 141) video modes: 1024x600@56.1`; **`Output 'DSI-1' enabled with head(s) DSI-1`**; kiosk-shell loaded. No HDMI-A-1 head, no `Could not get DRM lease`, no `using /dev/dri/card0`. dmesg: `Update mode to 1024x600p56 ... for vp1` | observed 2026-12-20 ([`board/weston-lease.log`](ok3572-c-coexistence-2026-12-20-b/board/weston-lease.log), [`step5-weston-lessee.txt`](ok3572-c-coexistence-2026-12-20-b/step5-weston-lessee.txt)) |
| `clients` with Weston up | `drm-lease-manag` master `y`, `weston` master `y`: one row for Weston, a lessee row like the 12-20 harness lessees | observed 2026-12-20 |
| Weston's DRM fds | Two `card0` fds (14 and 26) but **one** `clients` row. Weston's exit log says `libseat: No device with fd 14 found`, so fd 14 is the imported fd that libseat never opened. fd 26 sharing the same DRM file (a dup) is inferred from the single row; the kernel's `fdinfo` has no `drm-client-id` line to show it. The daemon held `card0` fds 3, 10 and 12, read as its own open plus the two lease fds it keeps (inferred) | observed 2026-12-20 (fds, rows, log line); inferred (mapping) |
| Libinput | `failed to find data files` for the quirks under `/tmp/wl/share/libinput` (the compiled-in prefix path, not `<workdir>`), then three keyboards configured. No effect on output start | observed 2026-12-20 |
| Client on DSI-1 (13:41:19) | `weston-simple-shm` on socket `wl-lessee`, no output; plane 106 fb changed between snapshots (6571, 6575). One Weston warning at that moment: `time until next presentation for output [DSI-1] is abnormal: -11315 msec` | observed 2026-12-20 |
| Harness on lease `hdmi` (13:41:22) | `env DLM_RUNTIME_PATH=<workdir>/dlm ./drm-harness --source dlm --lease hdmi --seconds 900 two-planes`. `lease route=drm-lease-manager socket=<workdir>/dlm/hdmi`; `output index=0 id=94 connector=HDMI-A-1 ... 1920x1080`; planes listed 59, 149, 184 only; `plan ... planes=59,149`; `commit ... commit_us=17944`. Stopped by SIGTERM at 13:48:08: **`VERDICT two-planes PASS 2 buffers on planes 59,149 (bottom,top); stopped by SIGTERM or SIGINT during the hold, buffers released`** | observed 2026-12-20 ([`board/harness-hdmi.log`](ok3572-c-coexistence-2026-12-20-b/board/harness-hdmi.log)) |
| `clients` with all three | `drm-lease-manag`, `weston`, `drm-harness`, all master `y`; holders: those three only | observed 2026-12-20 ([`step6-shm-and-harness-start.txt`](ok3572-c-coexistence-2026-12-20-b/step6-shm-and-harness-start.txt), [`during-2.txt`](ok3572-c-coexistence-2026-12-20-b/during-2.txt)) |
| debugfs `state` during | plane 59 `1920x1080+0+0` and plane 149 `960x540+480+270`, both `allocated by = drm-harness`, on vp0; plane 106 `1024x600+0+0` `allocated by = weston` on vp1; 77, 124, 167, 184, 203 off; CRTC 94 and 141 active | observed 2026-12-20 ([`during-1.txt`](ok3572-c-coexistence-2026-12-20-b/during-1.txt)) |
| Kernel log | vp0/vp1 enable, `1024x600p56` and HDMI `1920x1080` PHY lock lines only; `grep -ciE 'warn\|bug\|error\|fail\|EACCES\|EPERM'` over the lines after the run started gives 0 | observed 2026-12-20 |

Atomic KMS: Weston 15 on the leased fd logged `DRM: supports atomic modesetting`. The factory Weston logs
`does not support atomic modesetting` because `/etc/profile.d/weston.sh` sets `WESTON_DISABLE_ATOMIC=1`
(12-20 page), and the wrapper does not read `/etc/profile` (observed 2026-12-20 for the log lines; the cause
of the difference is inferred). Whether Weston then used atomic commits on vp1 was not traced (not measured).

The other start orders and the other cases of the 12-20 page (case (a) order 1 and order 2, case (b) with two
harness lessees, b4) were not run in this session: only the lessee order above was run.

## KVM pictures

Taken with `cube_screenshot` (1920x1080 JPEG) and judged on the host with `python3 -I
scripts/camera-check.py <shot> expect-two-planes.json --rotation 0`. The EXPECT comes from
`scripts/scenario-expect.py --scenario two-planes --width 1920 --height 1080 --rotation 0 --panel full`
([`expect-two-planes.json`](ok3572-c-coexistence-2026-12-20-b/expect-two-planes.json)). Judge output:
[`shots/camera-check.txt`](ok3572-c-coexistence-2026-12-20-b/shots/camera-check.txt); shot times:
[`shots/pictures.log`](ok3572-c-coexistence-2026-12-20-b/shots/pictures.log); hashes of all shots as
captured: [`shots/all-shots.sha256.txt`](ok3572-c-coexistence-2026-12-20-b/shots/all-shots.sha256.txt).

| Shot (host UTC) | Scene | camera-check | Reading | Tag |
|---|---|---|---|---|
| `00` 13:40:14 (before the stop) | factory mirror desktop | FAIL (blue 159.1, red 177.2) | reference | observed 2026-12-20 |
| `01` 13:41:59 | factory desktop | FAIL | stale: the factory Weston had stopped at 13:40:47 | observed 2026-12-20 |
| `02` 13:43:54 | factory desktop | FAIL | stale, 3 min after the stop | observed 2026-12-20 |
| [`03`](ok3572-c-coexistence-2026-12-20-b/shots/03-lessee-run-two-planes.jpg) 13:46:00 | two-planes | **PASS** (blue 21.1, red 32.3, tol 40) | drawn by the HDMI lessee while Weston held the DSI lease | observed 2026-12-20 |
| `04` 13:48:00 | two-planes | **PASS** (blue 21.1, red 32.3) | same | observed 2026-12-20 |
| `05` 13:51:14, `06` 13:52:31 | two-planes | PASS | stale: the run had ended at 13:48:15 and Weston was restored at 13:49:03 | observed 2026-12-20 |
| [`07`](ok3572-c-coexistence-2026-12-20-b/shots/07-after-restore-desktop.jpg) 13:55:11 | factory mirror desktop | two-planes FAIL; **desktop compare with `00`: PASS** (centre distance 2.2, bars 0.0, all three `compare same` PASS) | restored factory Weston | observed 2026-12-20 |

Attribution of `03` and `04` to this run: `two-planes` was last on HDMI-A-1 on 12-20 at about 05:10. Shots
`00` to `02` show the factory desktop that came between, and from 13:40:47 to the end of the run nothing but
the harness lessee drew on vp0. Inferred from the shot order and the board log. The capture lag was about 4.5
min (the desktop still showed at 13:43:54, and two-planes appeared by 13:46:00 after the 13:41:22 commit;
the restored desktop appeared between 13:52:31 and 13:55:11 after the 13:49:03 restore),
comparable to 12-20 (observed 2026-12-20). Committed JPEGs: `03` and `07`, stripped with
`scripts/strip-photo-meta.py` (1 segment removed each; `03` still judges PASS). The other shots are hashed, not
committed. The desktop compare uses the 12-20 EXPECT
[`desktop-same-as-before.expect.json`](ok3572-c-coexistence-2026-12-20/session/pictures/expect/desktop-same-as-before.expect.json),
unchanged.

**VOP2 `plane-alpha-50`:** not run in this session (only `two-planes`), so the 12-20 overlap result was not
seen again. Not measured here.

## Verdict lines

`scripts/coexistence-summary.py` and `scripts/lease-bypass-judge.py`, verbatim from
[`verdicts.txt`](ok3572-c-coexistence-2026-12-20-b/verdicts.txt) (observed 2026-12-20):

```text
CASE lessee-dlm-first weston=lease(commits ok=n/a fail=n/a errors=-) harness=lease(commits ok=1 fail=0 errors=-) dlm=quiet RESULT COEXIST-OK
OVERALL COEXIST-OK
BYPASS NOT-NEEDED reason=all-labelled-clients-master detail=- snapshots=4 needed=0 unknown=0 not-needed=4 labels-unused=-
```

The judge was given the four `clients` tables taken while lease clients ran. With the empty table from
just after the factory Weston stopped, it prints `BYPASS UNKNOWN reason=no-clients`, which is about that empty
table, not about the run (also in `verdicts.txt`).

Runbook lines (section 7):

```text
second sink present: yes (HDMI-A-1 connected, 20 modes, besides DSI-1)
lease granted (drm-lease-manager master): HDMI-A-1 yes, DSI-1 yes
compositor as lease client: yes (log names the imported fd; Weston 15.0.2 + AGL drm-lease, pixman, kiosk-shell)
harness on leased HDMI-A-1: two-planes PASS
KVM picture of HDMI-A-1: judged PASS by camera-check.py (8 shots: 03 and 04 PASS during the run; 00-02 stale desktop FAIL; lag about 4.5 min)
DSI-1 picture: not taken (no capture path, no panel per the KVM registration)
dlm master: yes; weston and harness only on lease fds: yes (clients master y for all three, no non-master card0 client, Weston log names the imported fd)
depends on CONFIG_DRM_IGNORE_IOTCL_PERMIT: not exercised on this run (inferred); not measured with the option off
weston restored by S49weston: yes (confirmed over ssh)
board restored: yes
```

## Does the run depend on `CONFIG_DRM_IGNORE_IOTCL_PERMIT`?

The checks of runbook section 8.1, against this run:

1. dlm was the first and only `card0` opener, master `y` (observed 2026-12-20).
2. Weston's log names the imported fd and has no `using /dev/dri/card0`; its `clients` row is master `y`
   (observed 2026-12-20).
3. No `weston` or `drm-harness` row with master `n`; the holders are dlm, Weston and the harness, each with
   one `clients` row (observed 2026-12-20). That Weston's two fds are one lease file is inferred (above).
4. The vp1 plane carried Weston framebuffers and the vp0 planes harness ones. No `EACCES`/`EPERM` in
   dmesg or either client log (observed 2026-12-20).
5. dlm's log is empty. The grants are seen from the clients (observed 2026-12-20).

All five hold. So **the run did not rely on a non-master modeset or a non-master lease creation**.
[`rk3572-drm-ignore-ioctl-permit-source.md`](../rk3572-drm-ignore-ioctl-permit-source.md) section 4 reads
from source that the option removes only the `drm_ioctl_permit()` checks, and that a lessee fd is a current
master without the option. From that and this run it is inferred that the option was not needed.
**Not measured**: a run on a kernel without `CONFIG_DRM_IGNORE_IOTCL_PERMIT`. This board's kernel has it `=y`,
and nothing here changes the kernel.

## State after

| Item | State | Compared with before | Tag |
|---|---|---|---|
| Processes I started | `weston-simple-shm`, `drm-harness`, the patched Weston (by pid) and drm-lease-manager stopped with SIGTERM at 13:48:05 to 13:48:15. Then `clients` empty and `HOLDER none` ([`teardown.txt`](ok3572-c-coexistence-2026-12-20-b/teardown.txt)). The dlm sockets were left in `<workdir>/dlm` on SIGTERM, then removed with `<workdir>` | none before, none after: SAME | observed 2026-12-20 |
| Work directory | logs fetched, then `rm -rf <workdir>` at 13:48:29; `ls -a /tmp` shows `.rkaiq_3A`, `dbus`, `fontconfig`, `lighttpd`, `resolv.conf` | SAME as before | observed 2026-12-20 |
| Weston restore through S49weston | `/etc/init.d/S49weston start` at 13:48:29 started Weston, but its `tee` kept the ssh session's pipe as stdout. So at 13:48:54, `S49weston stop`, then `setsid /etc/init.d/S49weston start </dev/null >/dev/null 2>&1`, as the 12-20 display-guard does. Afterwards `tee`'s stdout is `/dev/null` ([`restore.txt`](ok3572-c-coexistence-2026-12-20-b/restore.txt), [`restore-2-setsid.txt`](ok3572-c-coexistence-2026-12-20-b/restore-2-setsid.txt)) | — | observed 2026-12-20 |
| Weston running, confirmed over ssh (13:49:09) | `/usr/bin/weston` (parent 1), `tee /var/log/weston.log` (parent 1), `weston-keyboard` and `weston-desktop-shell` (parent weston). `clients`: only `weston`, master `y`; `card0` holder: `weston` only ([`state-after.txt`](ok3572-c-coexistence-2026-12-20-b/state-after.txt)) | SAME set and parents; pids differ (13168 before), as after any restart | observed 2026-12-20 |
| `weston.log` | `weston 14.0.2`, `Command line: /usr/bin/weston`, `Entering mirror mode.`, `Output 'HDMI-A-1' enabled with head(s) HDMI-A-1`, `Output 'DSI-1' enabled with head(s) DSI-1` | SAME outputs; the file was rewritten by S49weston | observed 2026-12-20 |
| CRTCs and planes | CRTC 94 and 141 `enable=1 active=1`; plane 59 at `1844x1080+38+0` and plane 106 at `1024x600`, same Weston fb (6586) on both; others fb 0 | SAME layout; fb id differs | observed 2026-12-20 |
| Connectors | `DSI-1` connected enabled; `HDMI-A-1` connected enabled; `Writeback-1` connected disabled | SAME | observed 2026-12-20 |
| HDMI-A-1 picture after | Shot `07` (13:55:11): the factory mirror desktop; `camera-check.py --compare` with the pre-session shot `00`: PASS | SAME | observed 2026-12-20 |
| Final check over ssh (13:55:34) | same `weston` (25436), `tee`, keyboard and shell running after the restoring ssh session had closed; `clients`: `weston` master `y` only; `/tmp` as before ([`state-final-check.txt`](ok3572-c-coexistence-2026-12-20-b/state-final-check.txt)) | SAME | observed 2026-12-20 |
| Kernel log | no warn/bug/error/fail line in the session's lines | SAME | observed 2026-12-20 |
| Configuration | No install. No edit of `/etc`, init scripts, `weston.ini` or `/etc/profile.d`. No udev, seat, DRM, kernel-parameter or boot change; no module load. No reboot (uptime 370489 s before, 371035 s after) | SAME | observed 2026-12-20 |
| Recovery tools | Serial console: leased, not written to. KVM power: not used; its MCP server did not connect at session start | — | observed 2026-12-20 |

## What remains (not done here)

- WP5-07 on a kernel without `CONFIG_DRM_IGNORE_IOTCL_PERMIT`: not measured
  ([`ok3572-kernel-without-permit-bypass-source.md`](../ok3572-kernel-without-permit-bypass-source.md)).
- A DSI-1 picture: no capture path; not measured.
- Other start orders with the lessee Weston (Weston first, or the harness first): not run.
- The libinput quirks path of the prefix is fixed at `/tmp/wl` and was not found from `<workdir>`; harmless
  here, as Weston started without them (observed 2026-12-20).
- Whether Weston 15 used atomic commits on the lease, and the cause of the KVM lag: not measured.
