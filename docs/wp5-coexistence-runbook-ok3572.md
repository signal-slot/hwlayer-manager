# WP5-07 coexistence on the OK3572-C (RK3572, VOP2, SysV init): board-session runbook

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

This is a **step list for a later board session**. Written 2026-12-20 on the host. **Nothing in it was run for
this page**: no board was accessed, every step below is **not observed** until a dated record under
`docs/observed/ok3572-c-coexistence-<date>/` says otherwise. It is portability evidence for WP5-07 in
`docs/open-issues.md` only. It follows the method of the CM4 record
[`observed/bcm2711-cm4-coexistence-2026-12-08.md`](observed/bcm2711-cm4-coexistence-2026-12-08.md) and says
nothing about M1, M2 or M3; it is non-milestone work and counts toward no milestone.

Tags: **observed YYYY-MM-DD** (copied from a dated record, the record named), **read from source** (a file named),
**inferred**, **proposal**, **not observed** (not run yet). Statements about board state are copies of dated
records and may be stale; the session re-reads them in step 2.

Placeholders: `<board>` is the ssh destination the farm lease gives for the run. `$W` is a fresh board directory
under `/tmp` made in step 3 (`mktemp -d`). `<date>` is the UTC date of the session. `<hostname>` is whatever
the board calls itself. `$HOST_OUT` is the host directory `docs/observed/ok3572-c-coexistence-<date>/`. `<deps>`
is a host directory under `$CONNECTED_DEPS_DIR` (never `/tmp`). No address, host name, user, serial path or
credential goes into any file, log or commit.

## 0. What is known going in

| Fact | Tag | Source |
|---|---|---|
| Weston `14.0.2` (`/usr/bin/weston`, libweston-14), drm-backend; started by `/etc/init.d/S49weston` (`/usr/bin/weston 2>&1 \| tee /var/log/weston.log &`; stop = `killall weston`; start re-runs `tee`); no systemd, no seatd script | observed 2026-12-19 and 2026-12-20 | [`wp5-compositor-scout-ok3572-2026-12-19.md`](wp5-compositor-scout-ok3572-2026-12-19.md), `observed/ok3572-c-coexistence-2026-12-20/preflight.md` |
| Weston drives `HDMI-A-1` (connector 230, CRTC 94) and `DSI-1` (connector 257, CRTC 141, 1024x600) at once in mirror mode; planes 59 (Esmart0) and 106 (Esmart1) carry the framebuffer; `weston` is DRM master on `card0` and the only holder | observed 2026-12-20 | preflight page |
| `weston --help` has no lease option; no `lease`/`dlm` strings in weston, drm-backend, libweston, gl-renderer; no `wp_drm_lease_device_v1`; no `libdlmclient` or `drm-lease-manager` on the board; Weston opens `/dev/dri/card0` itself ("direct launcher") | observed 2026-12-20 | preflight page |
| Weston logs `DRM: does not support atomic modesetting` on this card | observed 2026-12-20 | preflight page; effect on a lease **not observed** |
| Both connectors connected on 2026-12-19 and 2026-12-20 (`HDMI-A-1` EDID 256 B: the KVM input is the sink); on 2026-12-12 only `DSI-1` was connected | observed 2026-12-12, 2026-12-19, 2026-12-20 | [`observed/ok3572-c-2026-12-12.md`](observed/ok3572-c-2026-12-12.md), preflight page |
| Eight planes: Esmart0 (59), Cursor0 (77), Esmart1 (106), Cursor1 (124), Cluster0 (149), Cluster1 (167), Msmart0 (184), Msmart1 (203); `possible_crtcs` per plane for the lease TOML | ids observed 2026-12-20; per-plane CRTC reach **not observed** in this runbook's inputs (read it in step 2.6) | preflight page |
| A `drm-harness` picture leg on HDMI-A-1 with the leased KVM works, but the capture path lagged by many minutes on 2026-12-19, so a single shot is not trustworthy | observed 2026-12-19 | [`board-regression-ok3572-c-2026-12-19.md`](board-regression-ok3572-c-2026-12-19.md) |
| The case WP5-07 asks for (a compositor on one connector, a harness on the other, one card) has only run on the CM4, where it was **blocked by the image**; there, two harness instances on two drm-lease-manager leases ran, the second standing in for a compositor | observed 2026-12-08 | CM4 record |
| Predicted result for (a) and (c): Weston cannot be a lease client, so (c) is blocked by the image; with `drm-lease-manager` as master Weston should fail like the CM4 launcher | inferred (no run); the kernel-side reasoning is the CM4 record's | preflight page, CM4 record |

## 1. What carries over from the CM4 (vc4, systemd) to this board (VOP2, SysV init)

| CM4 method step | On the OK3572-C | Carries over? | Tag |
|---|---|---|---|
| Two sinks live (DSI-1 panel, HDMI-A-1 through the KVM) | Same two connector names, both connected on the two latest days | yes | observed 2026-12-20 |
| Stop the display client with `systemctl stop`; check `slint-launcher.service` inactive | No `systemctl`. The only display owner is Weston from `/etc/init.d/S49weston`. Stop with `/etc/init.d/S49weston stop` (`killall weston`) and restore with `/etc/init.d/S49weston start` | no, replaced | observed 2026-12-19 |
| Compositor started by hand as the normal user, pinned to DSI-1 with an env variable (`SLINT_DRM_OUTPUT`) | Weston has no such variable. A DSI-1-only Weston needs a **private config under `$W`** (an `[output]` section with `mode=off` for `HDMI-A-1`) given as `--config`, run as root (it opens `card0` itself), with `WESTON_DRM_MIRROR` unset; nothing in `/etc` is edited. Whether Weston honours it and starts is the finding of 6a | partly (proposal) | proposal; not observed |
| `fuser -v /dev/dri/*` shows holders | busybox `fuser` does not support `-v`. Use `scripts/drm-holders.sh` (ran under busybox sh) and the debugfs `clients` file | no, replaced | observed 2026-12-20 |
| `drm-lease-manager` as root, sockets root-only; the harness needs `sudo` | The login is probably root already; run the harness as the user that can connect to the socket (`id -u` in step 2). A failure at `connect: Permission denied` tells nothing about coexistence | yes, check `id` | observed 2026-12-08 (CM4) |
| Lease TOML: connector names, plane lists disjoint between leases | Same file format; the plane ids are this board's (59/77/... above) and each overlay set is disjoint. Plane-to-CRTC reach must be read first | yes, new ids | read from source, `docs/dlm-aarch64.md` |
| `probe` example for plane topology | Same binary, built by `scripts/cross-aarch64.sh`; the `--drm-device` is `/dev/dri/card0` | yes | observed 2026-12-08 (CM4) |
| Debugfs `state` shows `allocated by = <process>` | `/sys/kernel/debug/dri/0/state` is readable as root (the directory whose `name` names the VOP2 device) | yes | observed 2026-12-19 |
| Underrun counter (`hvs_underrun`) | vc4-only. VOP2 has no such counter in the records; use `dmesg` before and after and the harness's own latch counts | no | not observed on this board |
| `/tmp/cx` as the one working directory, removed at the end | Same idea: `$W` under `/tmp`, removed at the end (step 9) | yes | observed 2026-12-08 (CM4) |
| Restore: units inactive and disabled "as found" | Restore means **Weston running again, started through `S49weston`**, new pids, `/var/log/weston.log` rewritten; compare process names, parents and command lines, not pids | changed | observed 2026-12-19 |
| No picture on the CM4 (the capture tool did not connect) | A leased KVM on HDMI-A-1 exists and was used on 2026-12-19. Only HDMI-A-1 is photographed; DSI-1 has no camera | partly | observed 2026-12-19 |

## 2. Repository tools

| Tool | Use here | Tag |
|---|---|---|
| `tools/drm-harness` (build: `scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness`; README `scripts/cross-aarch64-README.md`) | **Harness and lease client.** `--source dlm --lease <NAME> [--dlm-dir <DIR>]` takes a lease fd from the drm-lease-manager socket `<DIR>/<NAME>` (`DLM_RUNTIME_PATH` is the default dir); `--source master` opens `--device` as DRM master (cases (a)); `--source kernel-lease` and `drm-harness lessor` are not needed here | read from source, `tools/drm-harness/src/main.rs` (the `--source`, `--lease`, `--dlm-dir` help) |
| `crates/composition-drm/examples/*` (`twoplane`, `probe`, ...) | **Not a lease client.** They take a device path and have no `--source dlm` and no socket code, so they cannot receive a lease fd. `probe` is used only to read plane topology. `twoplane /dev/dri/cardN` could stand in for a master-opening harness in (a), but `drm-harness --source master` is the one the regression runs use | read from source, [`wp5-lease-route-sequence.md`](wp5-lease-route-sequence.md) section 2.1 |
| `scripts/build-dlm-aarch64.sh [DEPS_DIR]`, [`dlm-aarch64.md`](dlm-aarch64.md) | Host cross-build of `drm-lease-manager` and `dlm-client-test` (static aarch64). Pins: drm-lease-manager `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, libdrm `25dec5b91fe4d2638787d033a0b22b6c1dc145e0`, tomlc99 `62ce93ceb713dc49909d0fef1411f9d37bef83f2`. The compiled-in socket dir is a host path: always set `DLM_RUNTIME_PATH` at run time | read from source; built 2026-12-08 (host) per `dlm-aarch64.md`; the plan's own cross-build item holds the current record |
| `scripts/camera-check.py PICTURE EXPECT.json` and `scripts/scenario-expect.py --scenario NAME` | `scenario-expect.py --scenario two-planes --width 1920 --height 1080 [--phase ..]` writes the EXPECT JSON; `camera-check.py` judges a KVM picture of HDMI-A-1 (exit 0 PASS, 1 FAIL, 2 input error). Use `--rotation 0` for a KVM picture (the 180 default is for a board camera, read `scripts/camera-check-README.md`) and `--palette camera` only if colours clip | read from source; KVM colour shifts observed 2026-12-19 |
| `scripts/board-regression-rk3572-kvm.test.sh`, [`board-regression-ok3572-c-2026-12-19.md`](board-regression-ok3572-c-2026-12-19.md) | The OK3572-C KVM method: one capture per marker line, 1920x1080 JPEG, judged by `board-regression.sh judge --board ok3572-c --capture kvm`. Capture lag was many minutes on 2026-12-19, so take a **stale-frame check** first (step 6.2) | observed 2026-12-19 |
| `scripts/drm-holders.sh`, `scripts/display-guard.sh` | Holders and master. `display-guard.sh` is a `systemctl` helper; this board has none, so it is **not used**; stop and start go through `S49weston` directly | read from source; preflight 2026-12-20 |
| `scripts/redact-session-logs.sh [--out DIR] [--host NAME]... [--user NAME] PATH...` and `scripts/redact-board-log.sh` | Every file fetched from the board passes through one of them before it is kept | read from source |
| `scripts/check-md-links.sh`, `check-no-board-secrets.sh`, `check-no-farm-ids.sh`, `check-non-milestone.sh` | Run on the final page (step 10) | read from source |

## 3. Host preparation (no board)

1. `sh scripts/cross-aarch64.sh --locked -p composition-drm-harness --bin drm-harness` and, for the topology,
   `sh scripts/cross-aarch64.sh -p composition-drm --example probe`. Note the commit (`git rev-parse --short HEAD`).
2. `bash scripts/build-dlm-aarch64.sh <deps>`; keep `out/bin/drm-lease-manager` and `file` output (must say
   `ARM aarch64 ... statically linked`).
3. Write the two lease files to `$HOST_OUT` after step 5.6 has the plane ids (see 5.6 for the draft). Write
   the Weston DSI-1-only config (3a only), a proposal:

   ```ini
   [core]
   backend=drm-backend.so
   require-input=false
   idle-time=0
   [output]
   name=HDMI-A-1
   mode=off
   ```

4. Host judge: `python3 scripts/scenario-expect.py --scenario two-planes --width 1920 --height 1080 > $HOST_OUT/expect-two-planes.json`.
5. Board lease: only through the farm. Console and power resources are for recovery only.

## 4. Board rules

- Board-side changes only under `$W` in `/tmp`, and all removed at the end. No package installed, no edit of
  `/etc` (init scripts, `weston.ini`, `/etc/profile*`), no rename of an `S`/`K` script, no kernel or module
  parameter write, **no DRM, udev or seat configuration touched**, no reboot unless the run broke the board and
  the lease rules allow it (step 8).
- Weston is stopped and started **only through `/etc/init.d/S49weston`**, except the DSI-1-only Weston of (a),
  which is a hand start with a private config and is stopped again with `killall weston` before `S49weston start`.
- Not used: the Verdin AM62P, the NanoPC-T6, the Raspberry Pi boards, the STM32MP257.
- Abort at any time with section 8.

## 5. Read-only look (the preflight, re-read on the day)

Every command runs over ssh to `<board>`; output kept as `$HOST_OUT/look-*.txt`, redacted.

1. `uname -r; cat /etc/os-release; id -u; cut -d' ' -f1 /proc/uptime; date -u`.
2. `weston --version; ls -l /etc/init.d/S49weston; sed -n '1,80p' /etc/init.d/S49weston` (compare with 2026-12-19).
3. `ps -o pid,ppid,user,args` for `weston`, `tee`, `weston-keyboard`, `weston-desktop-shell`; `sh $W/drm-holders.sh`
   after copying it (step 6.1); `cat /sys/kernel/debug/dri/*/clients`.
4. Weston lease support re-checked: `weston --help 2>&1 | grep -i -E 'lease|dlm'` (expect nothing),
   `strings` over `/usr/bin/weston` and the drm-backend library for `lease` not part of `release` and for `dlm`.
5. Connector status: `for c in /sys/class/drm/card0-*; do echo $c; cat $c/status $c/enabled; done`. If
   `HDMI-A-1` is **not** connected, stop: (a) and (b) need both sinks; record "second sink absent" and go to 9.
6. Topology: `cat /sys/kernel/debug/dri/<vop2 dir>/state > $W/state-before.txt` and copy off; run `probe` once
   (`$W/probe /dev/dri/card0`). From these write the plane ids per output and the `possible_crtcs` reach.
7. Kernel log mark: `dmesg | tail -n 5` (to compare after), `cat /sys/module/drm/parameters/debug` (read only).

## 6. Board session

Stale-frame check, once, before everything: stop nothing, take a KVM shot and compare it with the live Weston desktop
(tells whether the capture lags).

6.1 Stage: `W=$(ssh <board> -- 'mktemp -d /tmp/cx.XXXXXX')`; `scp drm-harness probe drm-lease-manager
scripts/drm-holders.sh <lease-tomls> <weston-dsi.ini> <board>:$W/`. Record the sha256 of each (not the path).

### 6a. Weston on DSI-1 plus a harness on HDMI-A-1, both orders (no drm-lease-manager)

Harness command (both orders): `$W/drm-harness --source master --device /dev/dri/card0 --connector HDMI-A-1
--seconds 20 two-planes`. Weston command: `weston --config=$W/weston-dsi.ini --log=$W/weston-a.log` (root; no
other option). Before each order run `/etc/init.d/S49weston stop`, then check `drm-holders.sh` shows no holder.

- **Order A1 (Weston first):** start the DSI-1-only Weston in the background; wait until its log shows
  `Output 'DSI-1' enabled` and no `HDMI-A-1`; `drm-holders.sh`; start the harness on HDMI-A-1; record its exit,
  its `VERDICT` line and whether the open or the first commit fails with an `EACCES`/`EBUSY`-style error (or
  not). Predicted: the harness gets no master (inferred from the CM4 order-1 result; **not observed**).
- **Order A2 (harness first):** start the harness with `--seconds 60`; after 5 s start Weston with the same
  config; record whether Weston exits or fails to open the card and whether the harness keeps its commits.
  Predicted: Weston fails, harness runs on (inferred; **not observed**).
- After each order: `killall weston`, wait for the harness, `drm-holders.sh`, debugfs `state`, `dmesg` tail,
  KVM shot of HDMI-A-1 judged against `expect-two-planes.json` (only while the harness is holding).
- Print per order: `second DRM master fails: yes|no|not tried (<cause>)`.

If Weston refuses the private config or still opens `HDMI-A-1`, record that as the finding of 6a and use
`S49weston`'s Weston as found in the step-8 restore only; do not edit `/etc`.

### 6b. drm-lease-manager leasing HDMI-A-1 and DSI-1 to two harness instances

1. `/etc/init.d/S49weston stop`; `drm-holders.sh` must show no holder.
2. Lease TOML (draft; replace ids from 5.6, disjoint sets; the shape is the CM4's):

   ```toml
   [[lease]]
   name = "hdmi"
   connectors = ["HDMI-A-1"]

   [[lease]]
   name = "dsi"
   connectors = ["DSI-1"]

   [HDMI-A-1]
   planes = [<plane ids reaching CRTC 94>]

   [DSI-1]
   planes = [<plane ids reaching CRTC 141>]
   ```

3. `env DLM_RUNTIME_PATH=$W/dlm $W/drm-lease-manager --config $W/dlm.toml -v -u /dev/dri/card0` in the background
   (the runtime dir `$W/dlm` made first). Record its log and whether `drmModeCreateLease` succeeds on each lease.
4. Harness 1: `env DLM_RUNTIME_PATH=$W/dlm $W/drm-harness --source dlm --lease hdmi --seconds 60 two-planes`;
   harness 2 on `dsi` at the same time, `--seconds 30 two-planes`. (Second harness stands in for a compositor.
   **It is not a compositor.**)
5. KVM pictures of HDMI-A-1, one chained shot per marker (as 2026-12-19): shot, then
   `python3 scripts/camera-check.py <shot> $HOST_OUT/expect-two-planes.json --rotation 0 --json`; keep the JPEG and
   the judge output. Two shots, second judged; if the first shot is a stale frame (6 stale-frame check) wait and retake.
   `modeset` on HDMI-A-1 (`--seconds 40 modeset`) is an optional second row.
6. While both run: `drm-holders.sh`, debugfs `state` (planes `allocated by` each harness), `dmesg` tail.
7. Stop the harnesses, then `drm-lease-manager`; check no process and no socket left under `$W/dlm`.
8. Print `lease granted: HDMI-A-1 yes|no, DSI-1 yes|no`, and each harness's `VERDICT` line.

(If Weston was started in 6a and the board has no atomic modeset path in the driver view of Weston, that is
Weston's own log line; the harness uses the kernel's atomic API on a lease fd and is not affected by it, read
from source, inferred; record what actually happens.)

### 6c. Weston as a lease client

1. Use the step-5.4 result. If Weston has no lease option, no `dlm` or lease strings and no `libdlmclient`
   (as on 2026-12-20): record **blocked by the image** (the CM4 wording), with the five greps' output.
2. Optional, only if 5.4 found lease support: start `drm-lease-manager` as in 6b.3 with the `dsi` lease, then Weston
   with `--drm-lease=dsi` (the AGL option name, read from source in `wp5-lease-route-sequence.md` C2; **not observed**
   on this image) and the harness on `hdmi`; judge the KVM picture as in 6b.5.
3. Print `compositor as lease client: blocked by image | tried: <result>`.

## 7. Verdict lines to print

```text
second sink present: yes|no (HDMI-A-1 connected, EDID <n> bytes, besides DSI-1)
weston on DSI-1 first, harness on HDMI-A-1: second master fails yes|no|not tried
harness on HDMI-A-1 first, weston on DSI-1: weston fails yes|no|not tried
lease granted (drm-lease-manager master): HDMI-A-1 yes|no, DSI-1 yes|no
harness on leased outputs: <scenario> PASS|FAIL on HDMI-A-1, <scenario> PASS|FAIL on DSI-1 (a harness stand-in, not a compositor)
KVM picture of HDMI-A-1: judged PASS|FAIL by camera-check.py (<n> shots, stale-frame check <ok|lag>) | not taken
compositor as lease client: blocked by image | tried: <result>
weston restored by S49weston: yes|no (running, process names and parents as found)
board restored: yes|no
```

## 8. Abort and restore

Abort on any of: ssh or console loss, a kernel oops or `dmesg` error from the driver, a hung process, the board
holder state not as expected, a harness that cannot be stopped, or the lease ending. Then:

1. Stop what the session started: `killall drm-harness drm-lease-manager` (and `killall weston` for a hand-started
   Weston), by name, only the processes this session started (check `ps` first). Wait until `drm-holders.sh`
   shows no holder.
2. `/etc/init.d/S49weston start` (it re-runs `tee` to `/var/log/weston.log`); wait a few seconds.
3. **Confirm over ssh:** `ps -o pid,ppid,user,args | grep -E 'weston|tee'` shows `weston`, `weston-keyboard`,
   `weston-desktop-shell` and the `tee`, parent init, as found; `sh $W/drm-holders.sh` shows `weston` on
   `card0`; the debugfs `state` shows CRTC 94 and 141 active again; `tail -n 20 /var/log/weston.log` shows
   `Output 'HDMI-A-1' enabled` and `Output 'DSI-1' enabled`. Pids differ from before; names and parents must
   not. Print `weston restored by S49weston: yes`.
4. If Weston does not come up after two tries: the console resource only, no reboot unless the lease rules allow;
   record "not restored" and report; do not edit any script.

## 9. After the session

1. Remove `$W` (`rm -rf $W`), then `date -u; ls -la /tmp; ps` once to show nothing of the session is left.
2. State after, recorded as a table in the dated page: processes, `drm-holders.sh`, CRTCs and planes (same as 5.6),
   `dmesg` delta, `/tmp` content, "no install, `/etc`, DRM, udev or seat change, no reboot".
3. Redact every fetched file (`sh scripts/redact-session-logs.sh --out $HOST_OUT --host <hostname> --user <login> <fetched dir>`)
   and keep the KVM JPEGs with their judge output. Layout under `$HOST_OUT`: `look-*.txt`, `a1-*.txt`, `a2-*.txt`,
   `b-dlm.log`, `b-harness-*.txt`, `state-*.txt`, `shots/` (+ `pictures.log`), `expect-two-planes.json`,
   `restore.txt`, `sha256.txt`.

## 10. Dated page and checks

Write `docs/observed/ok3572-c-coexistence-<date>.md` in the shape of the CM4 record (Verdict, Probe before, Build and
set-up, Order A1, Order A2, lease run, Verdict lines, State after, What remains), every row tagged observed with the
date. Then, from the repository root:

```sh
sh scripts/check-md-links.sh <page>
sh scripts/check-no-board-secrets.sh -- <page>
sh scripts/check-no-farm-ids.sh <page>
sh scripts/check-non-milestone.sh <page>
```

This page claims nothing about M1, M2 or M3; neither may the dated page.

## 11. Not observed (to date)

Everything in sections 5 to 9: the DSI-1-only Weston start, the two orders of 6a, whether `drmModeCreateLease`
works on this card, the two-lease run, the KVM pictures under the lease, the S49weston restore after this
session, and any Weston lease behaviour.
