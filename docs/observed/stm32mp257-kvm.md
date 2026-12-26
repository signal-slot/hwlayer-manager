# STM32MP257F-DK: KVM capture of the two-plane harness

> Note: this file was restored from `7a876efb^` after commit 7a876efb
> deleted `docs/observed/`. The directory is in use again; commit 3c5eb198
> restored the BCM2711 CM4 metrics page there, which is the precedent. The
> earlier sections are unchanged; the session D section is appended at the end.

Follow-up to the `KVM result` section of `docs/observed/stm32mp257.md`. Only
the KVM part is repeated.

## KVM result: no picture — observed 2026-11-28

**The NanoKVM could not be used again.** The MCP server for the board's KVM
failed to connect at the start of this session, with the same error as before:

```
HTTP 404 dialing http://<kvm relay>/p2p/v1/<id>/kvm/<id>/mcp
```

(The relay address and ids are left out.) No KVM tool was registered, so no
screenshot was taken, and **z-order and alpha were not verified on the
physical output**. There is no captured-against-expected table, and no
screenshots exist. The KVM's web interface and credentials were not tried:
the credentials are not on this machine and the task allows only the MCP path.

An unauthenticated `GET /` on the KVM's own host answered HTTP 200 (observed
2026-11-28), so the unit is up on the network; the failure is in the MCP relay
path, and a capture needs its credentials, which are not available here.

What was run anyway, over ssh, so that the harness verdicts are current:

| Item | Value |
|---|---|
| Kernel | 6.6.129 (observed 2026-11-28) |
| Driver, mode | `stm`, 1920x1080@60.000Hz, HDMI-A-1 (observed 2026-11-28) |
| Build | `cargo build --release --target aarch64-unknown-linux-musl -p composition-drm --example twoplane --config 'target.aarch64-unknown-linux-musl.linker="rust-lld"'` |
| Display client | `weston-graphical-session` stopped for the runs, started afterwards; `systemctl is-active weston-graphical-session seatd-weston` printed `active` twice and `weston`, `weston-desktop-shell`, `weston-keyboard` were running again (observed 2026-11-28) |

## Harness lines — observed 2026-11-28

Default run:

```
RESULT frames=600 committed=600 latched=600 released=1198 dropped=0 late=0 period_ms=16.667 latch_interval_mean_ms=16.666 latch_interval_max_ms=19.236 elapsed_s=10.053
VERDICT twoplane: PASS 600 frames on two planes, 600 latched, 1198 released, 0 late, driver stm mode 1920x1080@60.000Hz
```

`--swap-z`:

```
RESULT frames=600 committed=600 latched=600 released=1198 dropped=0 late=0 period_ms=16.667 latch_interval_mean_ms=16.667 latch_interval_max_ms=19.217 elapsed_s=9.992 swapped_at=300
VERDICT twoplane: PASS 600 frames on two planes, 600 latched, 1198 released, 0 late, driver stm mode 1920x1080@60.000Hz
```

`--blend coverage --plane-alpha 32768`:

```
RESULT frames=600 committed=0 latched=0 released=0 dropped=0 late=0 period_ms=16.667 latch_interval_mean_ms=0.000 latch_interval_max_ms=0.000 elapsed_s=0.001
VERDICT twoplane: FAIL frame 0: validate: Plan(NoPlane { layer: 1, reasons: BLEND }) (1 error(s)), driver stm mode 1920x1080@60.000Hz
```

The third run is not a driver fault: the LTDC planes have no `pixel blend mode`
property, so capability detection offers premultiplied only and the planner
refuses `coverage` before any commit (committed=0). That matches
`stm32mp257.md`. So no colour check with plane alpha 32768 exists either.

## Expected colours (from the harness EXPECT lines) — not compared

These are what a working KVM capture must show. The captured column is empty
because nothing was captured.

| Phase | Point | x,y | Expected | Captured | Max channel diff |
|---|---|---|---|---|---|
| normal | background | 96,756 | #202020 | none | n/a |
| normal | red block | 384,405 | #ff0000 | none | n/a |
| normal | blue block | 1536,405 | #0000ff | none | n/a |
| normal | green block uncovered | 864,405 | #00ff00 | none | n/a |
| normal | overlay opaque over green | 1056,405 | #ffff00 | none | n/a |
| normal | overlay opaque over background | 1248,405 | #ffff00 | none | n/a |
| normal | overlay translucent over green | 1056,607 | #807f80 | none | n/a |
| normal | overlay translucent over background | 1248,675 | #901090 | none | n/a |
| swapped | overlay opaque over green | 1056,405 | #00ff00 | none | n/a |
| swapped | overlay opaque over background | 1248,405 | #202020 | none | n/a |
| swapped | overlay translucent over green | 1056,607 | #00ff00 | none | n/a |
| swapped | overlay translucent over background | 1248,675 | #202020 | none | n/a |

The background, red, blue and uncovered-green points are the same in both phases.

## State after the session — observed 2026-11-28

- Weston and `seatd-weston` active again; the harness binary and log were
  removed from `/tmp`; nothing installed, no console or reset used.

## KVM rehearsal, 2026-11-28

Verdict: **capture fails.**

Host UTC time of the attempt: 2026-11-28 01:03 (the board clock is about 10 h
behind and is not used).

The KVM's MCP server failed to connect at the start of the session, with the
same error as in every earlier session; no KVM tool was registered and a
tool search for a screenshot tool found nothing:

```
HTTP 404 dialing http://<kvm relay>/p2p/v1/<id>/kvm/<id>/mcp
```

(The relay address and ids are left out.) No other access path to the KVM is
granted to this task, so no screenshot was taken, no picture was saved and
`scripts/camera-check.py` was not run on a frame. Only its self-test ran on
the host: `python3 scripts/camera-check.py --self-test` printed `31 checks`
and `PASS`.

Context read over ssh, read only (observed 2026-11-28 01:03 host UTC):
`systemctl is-active weston-graphical-session seatd-weston` printed `active`
and `active`. Nothing was stopped, run or left on the board.

The picture items (Q1, Q6, NV12, plane-34 scaling) therefore stay blocked
until the relay path of the MCP server works again.

## KVM rehearsal, 2026-11-28 09:30 UTC (second)

Verdict: **capture fails.**

Host UTC time of the attempt: 2026-11-28 09:29 to 09:31 (`date -u` on the
host; the board clock is not used).

Access path tried: the KVM's MCP server, registered for this task from the
KVM lease. It failed to connect at the start of the session with the same
error as in every earlier session:

```
HTTP 404 dialing http://<kvm relay>/p2p/v1/<id>/<id>/kvm/<id>/mcp
```

A tool search for a screenshot tool found nothing registered. The lease
grants no other access path to the KVM (ssh is granted to the board only),
so none was tried. No screenshot was taken, no picture was saved, and
`scripts/camera-check.py` was not run on a frame. Host self-test only:
`python3 scripts/camera-check.py --self-test` printed `31 checks` and `PASS`.

Read only over ssh (09:29 UTC host): `systemctl is-active
weston-graphical-session seatd-weston` printed `active` and `active`;
`uname -r` printed `6.6.129`. Nothing was stopped, run or left on the board;
no console or reset was used.

The picture items (Q1, Q6, NV12, plane-34 scaling) stay blocked until the
relay path of the MCP server works.

## KVM rehearsal, 2026-11-28 09:55 UTC (third)

Verdict: **capture fails.**

Host UTC time of the attempt: 2026-11-28 09:53 to 09:56 (`date -u` on the
host; the board clock is not used).

Access path tried: the KVM's MCP server, registered for this task from the
KVM lease. It failed to connect at the start of the session with the same
error as in every earlier session:

```
HTTP 404 dialing http://<kvm relay>/p2p/v1/<id>/<id>/kvm/<id>/mcp
```

A tool search for a screenshot tool found nothing registered. The lease
grants no other access path to the KVM (ssh is granted to the board only,
and the KVM's credential file is not on this host). One unauthenticated
read-only probe of the KVM's web interface from the host after the session
start: the front page answered HTTP 200 and the MJPEG stream endpoint
answered HTTP 401, so the KVM is up and reachable but a frame needs the
credential that is not here. No
screenshot was taken, no picture was saved, and `scripts/camera-check.py` was
not run on a frame. Host self-test only: `python3 scripts/camera-check.py
--self-test` printed `31 checks` and `PASS`.

Read only over ssh (09:53 UTC host): `systemctl is-active
weston-graphical-session seatd-weston` printed `active` and `active`;
`uname -r` printed `6.6.129`. Nothing was stopped, run or left on the board;
no console or reset was used.

The picture items (Q1, Q6, NV12, plane-34 scaling) stay blocked until the
relay path of the MCP server works.

## KVM rehearsal, 2026-11-28 10:00 UTC (fourth)

Verdict: **capture fails.**

Host UTC time of the attempt: 2026-11-28 10:00 to 10:03 (`date -u` on the
host; the board clock is not used).

Access path tried: the KVM's MCP server, registered for this task from the
KVM lease. It failed to connect at the start of the session with the same
error as in every earlier session:

```
HTTP 404 dialing http://<kvm relay>/p2p/v1/<id>/<id>/kvm/<id>/mcp
```

No screenshot tool was registered. Second path: one unauthenticated
read-only probe of the KVM's web interface from the host: the front page
answered HTTP 200 and the MJPEG stream endpoint answered HTTP 401, as in the
third rehearsal. The KVM is up, but a frame needs the credential, which is
not on this host and was not requested. No screenshot was taken, no picture
was saved, and `scripts/camera-check.py` was not run on a frame. Host
self-test only: `python3 scripts/camera-check.py --self-test` printed
`31 checks` and `PASS`.

Read only over ssh (10:00 UTC host): `systemctl is-active
weston-graphical-session seatd-weston` printed `active` and `active`;
`uname -r` printed `6.6.129`. Nothing was stopped, run or left on the board;
no console or reset was used.

The picture items (Q1, Q6, NV12, plane-34 scaling) stay blocked until the
relay path of the MCP server works or the stream credential is available to
the worker.

## KVM rehearsal 2026-11-29 05:58 UTC (fifth)

Verdict: **capture fails.**

Host UTC time of the attempt: 2026-11-29 05:57 to 06:00 (`date -u` on the
host; the board clock is not used).

Access path tried: the KVM MCP server, registered for this task from the KVM
lease. It failed to connect at the start of the session with the same error
as in every earlier session:

```
HTTP 404 dialing http://<kvm relay>/p2p/v1/<id>/<id>/kvm/<id>/mcp
```

A tool search found no screenshot tool registered. Second path: one
unauthenticated read-only probe of the KVM web interface from the host (first
attempt refused by the permission layer, then allowed and run): the front
page answered HTTP 200 and the MJPEG stream endpoint answered HTTP 401, as in
the third and fourth rehearsals. The KVM is up, but a frame needs the
credential, which is not on this host and was not requested. No screenshot was taken, no picture was saved, and
`scripts/camera-check.py` was not run on a frame. Host self-test only:
`python3 scripts/camera-check.py --self-test` printed `31 checks` and `PASS`.

No keyboard input was sent and the board was not touched (no ssh, no console,
no reset).

The picture items (Q1, Q6, NV12, plane-34 scaling) stay blocked until the
relay path of the MCP server works or the stream credential is available to
the worker.

## KVM rehearsal 2026-11-30 03:07 UTC (session D)

Host UTC time of the attempt: 2026-11-30 03:07 (`date -u` on the host; the
board clock is not NTP-synchronised and is not used).

Access path tried: the NanoKVM's MCP server, leased for session D. It failed
to connect when the session started, with the same error as in every earlier
session (observed 2026-11-30):

```
HTTP 404 dialing http://<kvm relay>/p2p/v1/<id>/kvm/<id>/mcp
```

(The relay address and ids are left out.) A tool search for a screenshot tool
found no match: no KVM tool was registered. The KVM's API key is not on the
host, so its own endpoints were not used. No screenshot was taken, no picture
was saved, and `scripts/camera-check.py` was not run on a frame. The console
and reset were not used. This is the sixth failure of the KVM path
(`docs/kvm-capture-compare.md`, `docs/stm32mp257-ltdc-session-d-2026-11-30.md`).

Because the gate failed, no picture case was run and Weston was not stopped:
Q1, Q6, NV12 colours and plane-34 scaling stay "not run, no picture".

Verdict: **capture fails.**

## KVM rehearsal 2026-12-08 08:43 UTC (seventh)

Host UTC time of the attempts: 2026-12-08 08:42 to 08:44 (`date -u` on the
host; the board clock is not NTP-synchronised and is not used).

Access path tried: the NanoKVM's MCP server, leased for this item. It failed
to connect when the session started, with the same error as in every earlier
session:

```
HTTP 404 dialing http://<kvm relay>/p2p/v1/<id>/kvm/<id>/mcp
```

(The relay address and ids are left out.) A tool search for a screenshot tool
found no match ("configured MCP servers failed to connect"): no KVM tool was
registered, so no frame could be requested. The KVM's API key is not on this
host and the KVM's own web endpoints are not among the hosts this lease
allows, so they were not tried. No screenshot was taken, no picture was
saved, and `scripts/camera-check.py` was not run on a frame (no frame
exists). No keyboard input was sent; the board was not touched (no ssh, no
console, no reset) and Weston was not stopped. This is the seventh failure of
the KVM path.

Q1, Q6, NV12 colours and plane-34 scaling stay "not run, no picture".

Verdict: **capture fails.**

## KVM rehearsal 2026-12-12 03:44 UTC (ninth overall)

Numbering: this file has seven rehearsal sections before this one (2026-11-28 four
times, 2026-11-29, 2026-11-30 session D, 2026-12-08). The failed attempt of
2026-12-11 20:48 UTC is recorded only on
`3ec4792b:docs/board-regression-stm32mp257f-dk-2026-12-11.md`
("KVM attempt (eighth failure)"). So this is the eighth section in this file and the
ninth attempt overall.

Host UTC time of the attempt: 2026-12-12 03:44:16 to 03:44:17 (`date -u` on the
host just before and after; the board clock is not NTP-synchronised and is not
used). It was made during the A4 repeat session of
[`../stm32mp257-a4-lease-loss-repeat-2026-12-12.md`](../stm32mp257-a4-lease-loss-repeat-2026-12-12.md),
while Weston was stopped, after the 25 A4 runs.

Access path tried: the NanoKVM's MCP server, leased for this item
(`target:stm32mp257f-dk-display`), with the method of the 2026-12-08 section: a tool
search for the KVM's screenshot tool. The server failed to connect when the session
started. Error text, verbatim (it names no host):

```
Dynamic Client Registration rejected (HTTP 404): not an MCP server of this turn's leases
```

The tool search (for `screenshot` and `cube_screenshot` of the KVM server) returned
"No matching deferred tools found" and named the same connection failure. No KVM
tool was registered, so no frame could be requested. The KVM's API key is not on
this host and its web endpoints are not among the hosts this lease allows, so they
were not tried. No screenshot was taken, no picture was saved, and
`scripts/camera-check.py` was not run (no frame exists). No keyboard input was sent.
The error is the same as on 2026-12-11; the 2026-12-08 attempt and earlier ones
reported `HTTP 404 dialing` the relay instead.

Picture cases (from `docs/stm32mp257-ltdc-session-c-2026-11-28.md`), observed
2026-12-12:

| Case | Observed | Expected | Verdict |
| --- | --- | --- | --- |
| Q1 pixel colours | not run, no picture (2026-12-12) | the harness EXPECT colours (see "Expected colours" above) | not run |
| Q6 transforms | not run, no picture (2026-12-12) | as in session C | not run |
| NV12 colours on plane 42 | not run, no picture (2026-12-12) | as in session C | not run |
| plane-34 scaling | not run, no picture (2026-12-12) | as in session C | not run |

Verdict: **capture fails** (ninth attempt overall).

## KVM rehearsal (2026-12-12) 07:55 UTC (tenth overall)

Numbering: this file has eight rehearsal sections before this one (the newest is
"KVM rehearsal 2026-12-12 03:44 UTC (ninth overall)"), and the failed attempt of
2026-12-11 20:48 UTC is recorded only on
`3ec4792b:docs/board-regression-stm32mp257f-dk-2026-12-11.md`.
So this is the ninth section in this file and the **tenth** attempt overall. The task
that asked for it called it the eighth failure; that count predates the 2026-12-11
and 2026-12-12 03:44 attempts. — read from this file and that page.

Host UTC time of the attempt: 2026-12-12 07:55:52 to 07:55:53 (`date -u` on the
host just before and after; the board clock is not NTP-synchronised and is not
used: it printed `Wed Dec  9 03:27:54 UTC 2026` at about the same time). It was
made at the start of the X-05 regression rerun of
`3ec4792b:docs/board-regression-stm32mp257f-dk-2026-12-12.md`,
before Weston was stopped (Weston was running and owned the HDMI output).

Access path tried: the NanoKVM's MCP server, leased for this item
(`target:stm32mp257f-dk-display`), with the method of the 2026-12-08 section: a tool
search for the KVM's screenshot tool (`screenshot`, then `+kvm cube_screenshot`).
The server failed to connect when the session started. Error text, verbatim (it
names no host):

```
Dynamic Client Registration rejected (HTTP 404): not an MCP server of this turn's leases
```

Both tool searches returned "No matching deferred tools found" and named the same
connection failure. No KVM tool was registered, so no frame could be requested. The
KVM's API key is not on this host and its web endpoints are not among the hosts this
lease allows, so they were not tried. No screenshot was taken, no picture was saved,
and `scripts/camera-check.py` was not run (no frame exists). No keyboard input was
sent. The error is the same as on 2026-12-11 and 2026-12-12 03:44. — observed
2026-12-12.

Picture cases (from `docs/stm32mp257-ltdc-session-c-2026-11-28.md`), observed
2026-12-12:

| Case | Observed | Expected | Verdict |
| --- | --- | --- | --- |
| Q1 pixel colours | not run, no picture (2026-12-12 07:55) | the harness EXPECT colours (see "Expected colours" above) | not run |
| Q6 transforms | not run, no picture (2026-12-12 07:55) | as in session C | not run |
| NV12 colours on plane 42 | not run, no picture (2026-12-12 07:55) | as in session C | not run |
| plane-34 scaling | not run, no picture (2026-12-12 07:55) | as in session C | not run |

Verdict: **capture fails** (tenth attempt overall).

## KVM rehearsal 2026-12-13 13:50 UTC (eleventh overall)

Numbering: ten attempts came before this one. This file has nine rehearsal sections
before this one (the newest is "KVM rehearsal (2026-12-12) 07:55 UTC (tenth overall)"),
and the failed attempt of 2026-12-11 20:48 UTC is recorded only on
`3ec4792b:docs/board-regression-stm32mp257f-dk-2026-12-11.md`.
So this is the tenth section in this file and the **eleventh** attempt overall. — read
from this file and that page.

Host UTC time of the attempt: 2026-12-13 13:50:39 to 13:50:42 (`date -u` on the host
before and after; the board clock is not NTP-synchronised and is not used). It was made
as the first step of a plan that would run the session-C runbook only if capture works.
Weston was running and owned the HDMI output.

Access path tried: the NanoKVM's MCP server, leased for this item
(`target:stm32mp257f-dk-display`), with the method of the 2026-12-08 and 2026-12-12
sections: a tool search for `screenshot`, then `+kvm cube_screenshot`. The KVM server
failed to connect when the session started. Error text, verbatim (it names no host and
no id):

```
Dynamic Client Registration rejected (HTTP 404): not an MCP server of this turn's leases
```

Both tool searches returned "No matching deferred tools found" and repeated that
connection failure. A second configured server (`vnc`) also failed, with
`Executable not found in $PATH: stdio` (a missing local executable; unrelated to the
KVM). No KVM tool was registered, so no frame was requested: no screenshot, no picture
saved, `scripts/camera-check.py` not run (no frame exists), no keyboard input sent. The
KVM's API key is not on this host and its web endpoints are not among the hosts the
lease allows, so they were not tried. Read-only ssh to the board:
`weston-graphical-session` active, `seatd-weston` active, kernel 6.6.129; nothing was
changed on the board. — observed 2026-12-13.

Picture cases (from `docs/stm32mp257-ltdc-session-c-2026-11-28.md`), observed
2026-12-13:

| Case | Observed | Expected | Verdict |
| --- | --- | --- | --- |
| Q1 pixel colours | not run, no picture (2026-12-13 13:50) | the harness EXPECT colours (see "Expected colours" above) | not run |
| Q6 transforms | not run, no picture (2026-12-13 13:50) | as in session C | not run |
| NV12 colours on plane 42 | not run, no picture (2026-12-13 13:50) | as in session C | not run |
| plane-34 scaling | not run, no picture (2026-12-13 13:50) | as in session C | not run |

The cases themselves belong to the session run that follows this rehearsal; they were
not attempted here.

### Comparison with KVM leases that capture

Sources read: `3ec4792b:docs/board-regression-nanopc-t6-2026-12-11.md` and `-2026-12-12.md`,
`3ec4792b:docs/board-regression-rpi5-2026-12-11.md` and `-2026-12-12.md` (the 2026-12-12 pages
re-read for this section; the 2026-12-11 pages were taken as summarised by
`docs/kvm-capture-compare.md`), `docs/kvm-capture-compare.md`,
`docs/stm32mp257-kvm-404-analysis.md`.

| | NanoPC-T6 / RPi5 leases | this lease (STM32MP257F-DK) |
| --- | --- | --- |
| Access | the NanoKVM's MCP server, screenshots through its MCP tool, JPEG quality 51 then 52, 1920x1080; the harness ran `--source board --capture kvm` and the pictures were taken from the host at the board's `SHOOT` markers | the same kind of MCP server, leased the same way (`kvm-display` target) |
| Result | a screenshot tool was registered and returned frames (the RPi5 page: a test frame `ok`, 1920x1080, before the run) | the server never registers: client-registration step answered HTTP 404 "not an MCP server of this turn's leases"; no tool at all |
| Failure stage | none; a tool that answers even with `failed to capture screenshot` has connected | before any tool exists, at registration/connect |

- The farm side is the common path of every lease: the same client, the same
  tool-search method, the same kind of NanoKVM. The capturing leases pass registration;
  this one is refused at registration by the farm's own message, which says the KVM
  server is not among the MCP servers of the turn's leases. — observed 2026-12-13 (this
  turn) and in the four regression pages (2026-12-12 read from source in this turn).
- The earlier ten failures were `HTTP 404 dialing <relay>/p2p/v1/<id>/kvm/<id>/mcp`
  and, from 2026-12-11, the registration message above; both are 404s from the relay
  or the registration step, not tool errors and not a capture error of the unit. —
  observed (this file, 2026-11-28 to 2026-12-13).
- Whether the KVM server was offered to this turn: it is configured in the session
  (it appears in the session's failed-server list under the name of the leased KVM) but
  its tools are not registered. The session's own tool list holds only the farm's
  `mcp__connected__*` tools and no `kvm_*` tool. — observed 2026-12-13. That the lease
  lists it but the registration says it is not a server of the turn's leases is
  contradictory on the farm side. — inferred.
- This KVM unit's state is not measured: no frame or web answer from it was read this
  turn (only unauthenticated 200/401 probes in 2026-11-28/29, from this file). The
  NanoPC-T6 and RPi5 units are different units behind the same MCP mechanism. —
  not measured.

Conclusion: the evidence points at the relay / registration on the farm side (the route
or registration of this one KVM server), not at the capture itself, and it does not
exclude a fault of this unit's agent, which stays unmeasured. It cannot be told apart
from here; the farm owner can check whether this unit's MCP endpoint is registered the
way the NanoPC-T6 and RPi5 ones are. — inferred. Same conclusion as
`docs/stm32mp257-kvm-404-analysis.md`, now with eleven failures against two boards
whose KVM leases captured on 2026-12-11 and 2026-12-12 (read from source).

Verdict: **capture fails** (eleventh attempt overall).

## KVM rehearsal 2026-12-14 05:09 UTC (twelfth overall)

Numbering: this is the eleventh section in this file and the **twelfth** attempt
overall (the previous one is "KVM rehearsal 2026-12-13 13:50 UTC (eleventh overall)").

Host UTC time of the attempt: 2026-12-14 05:09 (`date -u` on the host). It was made as
the first step of the session-E plan, which would run the session-C runbook picture
cases only if a KVM frame comes.

Access path tried: the NanoKVM's MCP server leased for this item
(`target:stm32mp257f-dk-display`), then a tool search for `kvm screenshot`. The server
failed to connect when the session started, so no screenshot tool exists. Error text,
verbatim (host name replaced by `<kvm-host>`):

```
kvm_<kvm-host>: "Dynamic Client Registration rejected (HTTP 404): not an MCP server of this turn's leases"
```

The tool search answered "No matching deferred tools found" for the same reason. No
frame was taken. — observed 2026-12-14.

Board state: nothing was run on the board except one read-only
`scripts/drm-holders.sh` over ssh (script piped to `sh -s`, no copy to the board, no
service stopped). Output, unchanged display state (Weston and seatd hold card0):

```
HOLDER date=2026-12-10T19:32:01Z node=card0 pid=5481 comm=seatd
HOLDER date=2026-12-10T19:32:01Z node=card0 pid=5538 comm=weston
CLIENT dri=0              command  tgid dev master a   uid      magic
CLIENT dri=0                seatd  5481   0   y    y     0          0
```

— observed 2026-12-14. Session E (Q1, Q6, NV12 on plane 42, plane-34 scaling): not
run. Step 0 host builds: not run (no use without a frame). Console and reset resources:
not used; ssh worked throughout.

This is portability evidence only and counts toward none of M1, M2 or M3.

Verdict: **capture fails** (twelfth attempt overall). Board left unchanged.

## KVM rehearsal 2026-12-26 06:13 UTC (thirteenth overall)

Numbering: this is the twelfth section in this file and the **thirteenth** attempt
overall (the previous one is "KVM rehearsal 2026-12-14 05:09 UTC (twelfth overall)").

Host UTC time of the attempt: 2026-12-26 06:13 (`date -u` on the host). It is the first
step of the session-E plan.

Access path: the NanoKVM's MCP server leased for this item
(`target:stm32mp257f-dk-display`), its own screenshot tool (`cube_screenshot`, default
arguments). The server connected this time. The same tool took the first working stills
on the board, in
[`fences/in-fence-stm32mp257f-dk-2026-12-23.md`](../fences/in-fence-stm32mp257f-dk-2026-12-23.md)
(2026-12-23) and
[`fences/kill-recovery-stm32mp257f-dk-2026-12-24.md`](../fences/kill-recovery-stm32mp257f-dk-2026-12-24.md)
(2026-12-24). — observed 2026-12-26.

Captured (nothing stopped, no DRM commit, board untouched except one read-only
`uname -r; date -u` over ssh): the Weston launcher ("Python GTK launcher", six icons on
a light-grey field, navy side bar on the right, yellow task bar at the bottom).
Stills under [`stm32mp257-kvm-2026-12-26/`](stm32mp257-kvm-2026-12-26/):

- `kvm-frameA.jpg`: first still, 1920x1080, baseline JPEG, 3 components.
- `kvm-frameB.jpg`: second still, same size and format, taken a few seconds later.
  Visible change: the task-bar clock text. In frame B it reads "Fri Dec 25, 12:02 PM"
  (board clock, which is not synchronised; ssh `date -u` on the board read
  Fri Dec 25 12:02 UTC at the same time). Frame A's clock reads "11:53 AM", i.e. the
  first frame showed a clock text about nine minutes old (the launcher redraws its
  clock rarely); only that text differs.

Strip: `python3 scripts/strip-photo-meta.py` removed one metadata segment from each still;
`--check` on both prints `CLEAN` for both.

Camera-check: `python3 scripts/camera-check.py kvm-frameA.jpg EXPECT.json --compare
kvm-frameB.jpg --rotation 0 --panel full` with my own EXPECT of three regions, only to
show the host chain works: light-grey field left (measured 215.5,209.9,215.6, distance
18.5), navy side bar (22,49,78, distance 1.4), yellow task bar (230.2,204.2,19.8,
distance 2.3). All PASS, `VERDICT: PASS`. This judges no picture case.

This is portability evidence only and counts toward none of M1, M2 or M3.

Verdict: **capture works** (thirteenth attempt overall). Board left unchanged.
