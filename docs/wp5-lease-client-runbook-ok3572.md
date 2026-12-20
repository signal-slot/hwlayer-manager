# WP5-07 on the OK3572-C with Weston as a drm-lease-manager lessee: board-session runbook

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

Placeholders: `<board>` is the ssh destination the farm lease gives for the run. `$W` is a fresh board directory
under `/tmp` made in step 3 (`mktemp -d`). `$P` is the private prefix of the patched Weston **inside** `$W`.
`<date>` is the UTC date of the session. `<hostname>` is whatever the board calls itself. `$HOST_OUT` is
`docs/observed/ok3572-c-coexistence-<date>/` (with a `-b` suffix on the directory and the page, i.e.
`ok3572-c-coexistence-2026-12-20-b`, if `<date>` is 2026-12-20). `<weston-tag>` is the Weston 15.0.x tag the
needs note names. `<prefix-tar>` is the host build output of the weston-lease-build item. No address, host name,
user, serial path, credential or farm id goes into any file, log or commit.

## 0. Preconditions and what is known going in

| Fact | Tag | Source |
|---|---|---|
| The board's factory Weston `14.0.2` has no lease client; the AGL patches do not apply to it. The case needs a Weston 15.0.x with the AGL patches, built on the host | read from source (docs); observed 2026-12-20 for the image | [`weston-14.0.2-lease-client-source.md`](weston-14.0.2-lease-client-source.md), [`observed/ok3572-c-coexistence-2026-12-20/preflight.md`](observed/ok3572-c-coexistence-2026-12-20/preflight.md) |
| Buildroot ships neither `libdlmclient` nor the daemon, so the lessee is "blocked by the image, not in principle": both come from the private prefix | read from source | [`buildroot-weston-lease-source.md`](buildroot-weston-lease-source.md) |
| AGL patch 0002 adds `--drm-lease=<name>` to Weston's DRM backend loader; the name is the dlm lease name; the fd goes through `libdlmclient` into `config.device_fd` and is imported by `import_drm_device_fd()` | read from source (2026-11-29) | [`agl-drm-lease-patches-source.md`](agl-drm-lease-patches-source.md) rows 5, 8, 12 |
| The launcher is bypassed for the imported fd (row 13). **A wrong or unobtainable lease name does not stop Weston: `device_fd` stays below 0 and Weston falls back to the normal device search, i.e. opens `card0` itself** (row 14). A NULL lease may read an uninitialised fd (row 15); fd 0 counts as "not set" (row 16) | read from source (2026-11-29); consequence inferred | same note |
| The patches have no revoke handler and never call `release_drm_lease()`; the lease ends when Weston exits (rows 18, 19) | read from source (2026-11-29) | same note |
| The patches in the AGL layer target Weston 13.0.x; Weston 15.0.x needs a port or a tag the needs note names | read from source (row 22); the 15.0.x tag is in the needs note | `agl-weston15-lease-build-source.md` if landed (this runbook does not repeat it) |
| `agl-compositor` is a second lease client of the same shape (`--drm-lease=<name>`); it is not the compositor of this runbook | read from source (2026-11-30) | [`agl-compositor-lease-source.md`](agl-compositor-lease-source.md) |
| dlm: `--config PATH` (not `-c`), `-u` needs an argument (`-u 1`) with the device **last**; sockets at `$DLM_RUNTIME_PATH/<lease name>` plus `.lock`; the compiled-in default dir is a build-host path, so always set `DLM_RUNTIME_PATH`; no access control (anyone who can connect gets the lease) | read from source | [`dlm-aarch64.md`](dlm-aarch64.md), [`dlm-service-config-source.md`](dlm-service-config-source.md) |
| dlm with `-v` printed nothing in every run on this board; grants are seen from the clients | observed 2026-12-20 | [`observed/ok3572-c-coexistence-2026-12-20.md`](observed/ok3572-c-coexistence-2026-12-20.md) |
| With dlm first and alone on `card0`: dlm master `y`; both harness lessees master `y`; HDMI-A-1 and DSI-1 leases granted; a DSI-1-only factory Weston 14.0.2 started **as a non-master that opened `card0` itself** and drove vp1 alongside the leases | observed 2026-12-20 | page above, cases b1 to b4 |
| The board kernel has `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y`; a non-master client could create a lease and modeset. So the 12-20 coexistence depends on the bypass until a run shows otherwise | observed 2026-12-20 (config); dependence of the run observed 2026-12-20 for the non-master Weston | page above (Verdict) |
| The KVM on HDMI-A-1 works but lagged 4 to 9 minutes on 2026-12-19 and 2026-12-20; one shot is not trustworthy | observed 2026-12-19, 2026-12-20 | [`board-regression-ok3572-c-2026-12-19.md`](board-regression-ok3572-c-2026-12-19.md), page above |
| Plane split of 2026-12-20: HDMI-A-1 (CRTC 94) planes 59, 184, 149; DSI-1 (CRTC 141, 1024x600) planes 106, 203, 167 | observed 2026-12-20 | `observed/ok3572-c-coexistence-2026-12-20/session/board/dlm.toml` |
| Weston logs `DRM: does not support atomic modesetting` on this card; its effect on a lease fd | observed 2026-12-20 (log line); effect not observed | preflight page |

Go/no-go before the board is touched (host): the weston-lease-build item has produced `<prefix-tar>` for
aarch64 and the `file` output of `weston` and `libdlmclient.so` says aarch64 (proposal). If its note says the
image's libraries (libc, libdrm, libwayland, libinput, libxkbcommon, pixman) cannot run it, **do not touch the
board**: write the dated page as "blocked by the image" with that note's reason (proposal, matching the
2026-12-08 CM4 wording). Library versions come from the needs note, not from this runbook.

## 1. Differences from the plan #473 runbook

| Step in #473 | Here | Tag |
|---|---|---|
| 6a: DSI-1-only Weston on `card0` with a `mode=off` config for HDMI-A-1 | Not needed. The lease holds DSI-1 only, so Weston never sees HDMI-A-1. A private `--config` is still used, for the shell and keyboard settings | inferred (a lease fd exposes only its connector, per `dlm-aarch64.md`); not observed for Weston |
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
6. Library versions on the board for the prefix's needs: `ls -l /usr/lib/libdrm.so* /usr/lib/libwayland-*.so*
   /usr/lib/libpixman-1.so* /usr/lib/libinput.so* /usr/lib/libxkbcommon.so*` and `/lib/ld-*`, `/usr/lib/libc.so*`
   (or whatever the image has); compare with the needs note. A mismatch the note called a blocker: stop here and
   take the "blocked by the image" outcome.
7. Board state record: copy `state.sh` from `observed/ok3572-c-coexistence-2026-12-20/session/board/state.sh` and run
   `sh state.sh $W` after step 3 (date, processes, connectors, debugfs summary, `clients`, holders, `/tmp`,
   dmesg line count). Keep it as `$HOST_OUT/state-before.txt`.
8. Plane reach: `cat /sys/kernel/debug/dri/0/state` and, if needed, `probe /dev/dri/card0`. The 12-20 split
   (section 0) is reused; re-check it is still valid (planes 59, 184, 149 reach CRTC 94; 106, 203, 167 reach
   CRTC 141). A plane in both leases is a stop.
9. `dmesg | wc -l` and `dmesg | tail -n 5` as the baseline; `cat /sys/module/drm/parameters/debug` (read only).

## 3. Stage

Host first (proposal): `python3 scripts/scenario-expect.py --scenario two-planes --width 1920 --height 1080 >
$HOST_OUT/expect-two-planes.json`; the harness and dlm built as in #473 section 3 (`scripts/cross-aarch64.sh
--locked -p composition-drm-harness --bin drm-harness`, `scripts/build-dlm-aarch64.sh <deps>`; read
`dlm-aarch64.md`). The Weston prefix tarball `<prefix-tar>` comes from the weston-lease-build item.

Board:

```sh
W=$(ssh <board> -- 'mktemp -d /tmp/lc.XXXXXX')      # proposal; keep $W for every later step
scp drm-harness drm-lease-manager scripts/drm-holders.sh state.sh dlm.toml weston-lease.ini <prefix-tar> <board>:$W/
ssh <board> -- "mkdir -p $W/dlm $W/xdg && chmod 700 $W/xdg && cd $W && tar xf <prefix-tar-name>"
```

Record the sha256 of each file staged (not the paths). The unpacked prefix is `$P` (expected layout, to be
checked against the build note: `$P/bin/weston`, `$P/lib/`, `$P/lib/libweston-15/`, the shared `libdlmclient`).
`$W/xdg` is Weston's `XDG_RUNTIME_DIR` (the 12-20 sessions used the same arrangement, observed 2026-12-20).

`dlm.toml` (observed 2026-12-20 for the plane ids; the lease names are free):

```toml
[[lease]]
name = "hdmi"
connectors = ["HDMI-A-1"]

[[lease]]
name = "dsi"
connectors = ["DSI-1"]

[HDMI-A-1]
planes = [59, 184, 149]

[DSI-1]
planes = [106, 203, 167]
```

`weston-lease.ini` (proposal; **not observed** to be accepted by Weston 15.0.x; it is the 12-20
`weston-dsi.ini` without the `[output] mode=off` stanza, since HDMI-A-1 is not visible):

```ini
[core]
backend=drm-backend.so
renderer=pixman
require-input=false
require-outputs=none
idle-time=0
repaint-window=-1

[shell]
panel-position=none
locking=false
startup-animation=none

[keyboard]
vt-switching=false
```

(`renderer=pixman` is the `[core]` key in Weston 14 and later; whether 15.0.x spells it this way is to be read from
the weston-lease-build note; the command line `--renderer=pixman` is the alternative. proposal.)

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

Environment and command (all **proposal**, **not observed**; names from the AGL note rows 5, 8, 12):

```sh
env LD_LIBRARY_PATH=$P/lib:$P/lib/libweston-15:$LD_LIBRARY_PATH \
    XDG_RUNTIME_DIR=$W/xdg \
    DLM_RUNTIME_PATH=$W/dlm \
    $P/bin/weston --drm-lease=dsi --config=$W/weston-lease.ini --renderer=pixman \
        --log=$W/weston-lease.log > $W/weston.out 2>&1 &
```

| Option or variable | Why | Tag |
|---|---|---|
| `--drm-lease=dsi` | the lease name in `dlm.toml`; it is **the** option the AGL patch adds | read from source (2026-11-29), rows 5, 8 |
| `DLM_RUNTIME_PATH=$W/dlm` | `libdlmclient` finds the socket the same way the harness does; without it the client looks in the build host's compiled-in dir and the lease fails | read from source, `dlm-aarch64.md` |
| `LD_LIBRARY_PATH` | the prefix libraries; also the shared `libdlmclient` (the host build must ship it shared; a static-only one would be linked in) | proposal |
| `XDG_RUNTIME_DIR=$W/xdg` | Weston refuses to start without one; the board's own Weston runs with its own; a private one avoids touching `/run` | proposal; the 12-20 Weston runs used the same private directory (observed 2026-12-20) |
| `--config=$W/weston-lease.ini` | keeps `/etc/xdg/weston/weston.ini` untouched; pixman and `require-input=false` (no input needed to show a picture) | proposal |
| `--renderer=pixman` | the plan allows pixman only; the DRM-lease patch does not change the renderer | proposal |
| seat/launcher | **See below.** The AGL note says the imported fd bypasses the launcher, but the compositor creates its launcher before the backend is loaded (row 13) | read from source; effect not observed |
| `--log=$W/weston-lease.log` | log kept in `$W`, not `/var/log` | proposal |
| root, no `--tty`/`--seat` | the factory Weston is started as root with no seat option (observed 2026-12-20); a seatless run must not need `seatd`, which the board lacks (observed 2026-12-19, 2026-12-20: no seatd script) | proposal |

**Launcher and seat question (not observed).** Weston 15 may try `libseat` (needs `seatd`, `logind` or the
builtin backend) or the direct launcher (needs root and, in some builds, a TTY). The needs note decides which
launchers the build includes. Proposal, in this order, each tried only if the previous one fails before any
`Output ... enabled`:

1. As above (root, the build's default launcher). If the log says `Trying direct launcher...` that is the
   direct launcher, as on 2026-12-20 (observed 2026-12-20, the factory Weston).
2. `LIBSEAT_BACKEND=builtin` in the environment, where the build has libseat's builtin backend (read from the
   needs note; builtin needs root and takes over VT/seat by itself, **which is DRM/seat configuration of the
   node's session and must not be altered persistently**: nothing is written, only a process env var).
3. `--no-launcher`-style options are not read from source for 15.0.x. **Do not** start `seatd`, edit any seat
   or udev file, or use `loginctl`. If options 1 and 2 fail, record "blocked by the launcher/seat on this image"
   with the log lines and go to 13.

What to look for in `weston-lease.log` (all **not observed**; the exact strings are to be taken from the build):

- the lease path: no `Could not get DRM lease <name>` (read from source, row 4), then the backend's device line
  naming the **imported DRM device fd** (the device name string of the `drm_backend_update_kms_device` call, row 3),
  then `Output 'DSI-1' enabled`; no `HDMI-A-1` line. That is the lessee path.
- **fall-through path (row 14):** `Could not get DRM lease dsi`, then `Trying ...launcher...`, `using /dev/dri/card0`
  (as in the 12-20 runs) and, under the bypass, outputs on **both** connectors or DSI-1 as a non-master. Weston
  is then **not** a lessee; the run does not count as the lessee case.

Detect the fall-through with three checks together (proposal):

1. the log lines above (`imported DRM device fd` vs `using /dev/dri/card0`);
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

When Weston is up as a lessee: the DSI-1 panel shows the Weston desktop. There is no camera on DSI-1, so this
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

While both run: `clients`, `drm-holders.sh`, debugfs `state` (CRTC 94 planes from the harness; CRTC 141 from
Weston), `dmesg` tail. Save as `$HOST_OUT/during-*.txt`.

## 7. Verdict lines

Print with `scripts/coexistence-summary.py` (one `--case` per start order; here only one order was run:
**dlm first, then Weston, then the harness**), for example:

```sh
python3 scripts/coexistence-summary.py --case lessee-dlm-first \
    --client weston=$HOST_OUT/weston-lease.log --client harness=$HOST_OUT/harness-hdmi.log \
    --dlm $HOST_OUT/dlm.log
```

Caveat (read from source, `scripts/coexistence-summary.py`): any Weston log with `Output '...' enabled` is
classed `access=master`, so a Weston on a lease is labelled wrongly. The coexistence-summary-lessee item of the
plan changes this to `access=lease`. **Do not trust the Weston `access=` label until that has landed**; if it has
not, print the line anyway, say in the page that the Weston label is `master` for the reason above, and take the
true access from the `clients` table and the log lines of step 5. proposal.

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

1. Stop what the session started, **by name or pid, only those**: `kill <weston pid>`, then the harness
   (`killall drm-harness`), then dlm (`killall drm-lease-manager`). Check `ps` first; the patched Weston is
   `$P/bin/weston`, the factory one `/usr/bin/weston` (not running at this point). Wait until `clients` is
   empty and `drm-holders.sh` shows no holder. Sockets in `$W/dlm` are removed by dlm on exit; check.
2. `rm -rf $W` (the prefix, binaries, sockets, logs, the xdg dir). `ls -la /tmp` must show nothing of the session.
   Fetch what is wanted (logs, `state-*.txt`, shots) **before** this and redact it with
   `scripts/redact-session-logs.sh --out $HOST_OUT --host <hostname> --user <login> <dir>`.
3. `ssh <board> -- '/etc/init.d/S49weston start'` (it re-runs `tee /var/log/weston.log`); wait 5 s.
4. **Confirm over ssh that Weston is running** (do not skip):
   - `ps -o pid,ppid,user,args | grep -E 'weston|tee'` shows `weston`, `weston-keyboard`, `weston-desktop-shell`
     and the `tee`, with parents as found in step 2.3 (names and parents, not pids);
   - `drm-holders.sh` (copied back temporarily, or from a copy kept off `$W`) shows `weston` on `card0`;
     `clients` shows `weston` master `y` only;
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
  `weston.out`, `harness-hdmi.log`, `during-*.txt`, `shots/` with `pictures.log` and the judge output,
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

Everything in sections 2 to 10: the patched Weston on this board, whether it starts on a lease fd, the launcher
and seat route, the lessee log line, DSI-1 output, the HDMI-A-1 pictures under a lessee Weston, the KVM lag on
the run day, the bypass-dependence result, the `S49weston` restore after this session, and any Weston 15.0.x
lease behaviour on the vendor kernel.
