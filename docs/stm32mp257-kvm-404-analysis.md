# STM32MP257F-DK: why the KVM capture fails (HTTP 404), and what is left

Written 2026-11-29, refreshed 2026-12-07. Host-only analysis of the repository's own records. **No device or network was touched.** Tags: **observed** only for what a cited file in the repository records, with its date; **from deleted note** for details that were recorded only in notes that are now deleted from the working tree (see below); everything else is **inferred**. The relay address, the ids and any host names are left out, as in the records.

**Sources.** In the working tree: [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (the "KVM" and "KVM, rehearsals" rows and the note before them, which carries the 2026-11-30 session D attempt and a summary of the 2026-11-29 probe), [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md), [`stm32mp257-ltdc-session-2026-11-28.md`](stm32mp257-ltdc-session-2026-11-28.md), [`stm32mp257-ltdc-session-d-2026-11-30.md`](stm32mp257-ltdc-session-d-2026-11-30.md) and [`kvm-capture-compare.md`](kvm-capture-compare.md). Deleted from the working tree by commit `7a876efb` ("docs/observed deleted"), and read here from git history at its parent (`git show 7a876efb^:<path>`): `docs/observed/stm32mp257-kvm.md` (its `## KVM rehearsal` sections), `docs/observed/stm32mp257-kvm-alt-capture-2026-11-29.md` and `docs/observed/stm32mp257-kvm-mjpeg-2026-11-29.md`. Details taken only from those are tagged **from deleted note**; the platform-capabilities section summarises them but not the exact times.

## 1. Every attempt

Times are host UTC where the records give them. The board clock is not NTP-synchronised and is not used.

| # | When | Path tried | Result | Source |
|---|---|---|---|---|
| 0 | session of 2026-11-27 | KVM's MCP server | failed to connect, HTTP 404 from the relay; no screenshot | `docs/platform-capabilities.md` (STM32MP257 section) "KVM" row (observed 2026-11-27) |
| 1 | 2026-11-28 01:03 | MCP server; tool search for a screenshot tool | HTTP 404, no KVM tool registered, tool search found nothing | first `## KVM rehearsal` section (from deleted note, observed 2026-11-28); the platform-capabilities row lists 01:03 |
| 2 | 2026-11-28 01:37 | MCP server (session C gate) | same 404, no tool | `stm32mp257-ltdc-session-c-2026-11-28.md` (observed 2026-11-28) |
| 3 | 2026-11-28 01:51 | MCP server (session C part 2) | same 404, no tool | same file (observed 2026-11-28) |
| 4 | 2026-11-28 02:03 | retry of the capture "from another host" | same 404, no screenshot tool | `stm32mp257-ltdc-session-2026-11-28.md`, session C timeline (observed 2026-11-28) |
| 5 | 2026-11-28 09:29 to 09:31 | MCP server registered from the KVM lease | same 404, no tool | second `## KVM rehearsal` section (from deleted note); platform-capabilities row lists 09:30 |
| 6 | 2026-11-28 09:53 to 09:56 | MCP server; then one unauthenticated read-only probe of the KVM web interface | 404; front page HTTP 200, MJPEG stream endpoint HTTP 401 | third section (from deleted note); the row lists 09:55 |
| 7 | 2026-11-28 10:00 to 10:03 | MCP server; same web probe | 404; front page 200, MJPEG stream 401 | fourth section (from deleted note); the row lists 10:00 |
| 8 | 2026-11-28 21:09 task start; probe run 21:14:43 to 21:14:44 (host clock; the note says the plan's date is 2026-11-29) | no MCP: unauthenticated GETs of five endpoints of the unit's own web interface, two tries each, no credential sent | `/` 200; stream path 401; API liveness path 401; two snapshot paths 404 (the paths were "as remembered", not checked against documentation); no frame | `stm32mp257-kvm-alt-capture-2026-11-29.md`, deleted (from deleted note); summarised in the platform-capabilities "KVM, rehearsals" row (observed 2026-11-29) |
| 9 | 2026-11-29 05:57 to 06:00 | MCP server; same web probe | 404; front page 200, MJPEG stream 401; no tool | fifth `## KVM rehearsal` section (from deleted note); the row lists 05:58; [`kvm-capture-compare.md`](kvm-capture-compare.md) rehearsal 5 |
| 10 | 2026-11-29 09:23 | no request: look for web-login credentials in the lease and environment, to try an authenticated MJPEG read | none found; login, stream GET and `camera-check.py` "not run" | `stm32mp257-kvm-mjpeg-2026-11-29.md`, deleted (from deleted note) |
| 11 | 2026-11-30 03:07 | MCP server (session D gate) | same 404, no screenshot tool; the unit's own endpoints were not tried because the API key is not on that host | `stm32mp257-ltdc-session-d-2026-11-30.md` (observed 2026-11-30) |

**Count.** Ten attempts with the MCP server (rows 0 to 5, 6, 7, 9 and 11), all failing with HTTP 404 and no tool. Besides them, rows 6, 7 and 9 each added one unauthenticated web probe (front page 200, stream 401), row 8 was a five-endpoint web probe without any MCP try, and row 10 was a credential search that sent nothing to the KVM, so it is not an attempt. The earlier version of this file counted seven (rows 0 to 3, 5 to 7 here); it predates the 02:03 retry (row 4, which the session file records), the fifth rehearsal (row 9) and session D (row 11).

The `## KVM rehearsal` sections of the deleted `stm32mp257-kvm.md` are five (rows 1, 5, 6, 7, 9), matching [`kvm-capture-compare.md`](kvm-capture-compare.md) ("five `## KVM rehearsal` sections"). Rows 2, 3, 4 and 11 are from session files, row 0 from the "KVM" row, rows 8 and 10 from the two 2026-11-29 notes.

**Newest finding (from deleted note, observed 2026-11-29; the lease statement is the note's).** The authenticated MJPEG route is closed from this worker: the lease names one credential file for the KVM, an API key for the MCP relay, and no web username or password; using the relay key as a web password or guessing vendor logins would be credential guessing, so no login was sent and no image exists. Its verdict: "authenticated capture not available (no credentials on this node)". This agrees with the 401 of the unauthenticated stream. It does **not** show that an authenticated capture would work (the notes say the same, inferred), and it says nothing about the MCP 404. Session D (row 11) then repeated the 404 and also did not try the unit's own endpoints for lack of the key.

**No attempt ever produced a frame** (observed 2026-11-28, 2026-11-29 and 2026-11-30; this is also what the platform-capabilities section states: "No picture was captured in any session"). Each 2026-11-28 rehearsal (rows 1, 5, 6, 7) also read over ssh that `weston-graphical-session` and `seatd-weston` were `active`, and rows 5 to 7 that the kernel was 6.6.129, so the board side was up and unchanged (from deleted note, observed 2026-11-28). The fifth rehearsal (row 9) did not touch the board (from deleted note). `python3 scripts/camera-check.py --self-test` printed `31 checks` and `PASS` on the host in rehearsals 1, 5, 6, 7 and 9 (from deleted note), so the checker is not the blocker.

**Not in this list (inferred).** Newer records than 2026-11-30 03:07 are not in the files read; this list stops there. A later attempt would add a row.

## 2. What the attempts have in common

- The failure is at connect time, before any tool is registered: the client gets an HTTP 404 for the MCP URL, so it never learns which tools the server offers (observed 2026-11-28).
- The URL has the shape `/p2p/v1/<id>/.../kvm/<id>/mcp`. The recorded shape differs: rows 1 to 3 and 11 are written `<id>/kvm/<id>`, rows 5 to 7 and 9 `<id>/<id>/kvm/<id>` (as written in the records; rows 1 and 5 to 9 from deleted notes, row 4 gives no URL). Whether the difference is real or only an editing change in the redaction is **not known** (inferred).
- The KVM unit is up and answers on its own web interface (HTTP 200), so power, network and its web server are fine (from deleted note, observed 2026-11-28 and 2026-11-29).
- Other NanoKVM boards have pictures in their records: the NanoKVM Lite on the BCM2712 board ([`docs/platform-capabilities.md` (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), "KVM capture", observed 2026-11-28), the CM4 HDMI output ([`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal), observed 2026-11-28) and the RK3588 baseline ([`docs/platform-capabilities.md` (RK3588 section)](platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6), "KVM baseline"). Those files do not record the MCP URL or how the tool was registered, so a comparison of routes is **not possible from the repository**; only the outcome is recorded (inferred).
- Time does not help: failures span 2026-11-27 to 2026-11-30 03:07 host UTC, in several task sessions (inferred from the separate rehearsals; the records do not say how many leases they used).

## 3. Hypotheses and their evidence

All rows are **inferred**; the evidence column cites what is observed.

| # | Hypothesis | For | Against / unknown |
|---|---|---|---|
| H1 | **The relay has no route for this KVM** (stale registration, or the unit's tunnel to the relay is down while its web server is up). A relay answers 404 for an unknown path. | The unit answers locally (200) but the relay path fails, stable from 2026-11-28 01:03 to 2026-11-30 03:07 for the MCP path, and the unit's front page answering 200 on 2026-11-28 and 2026-11-29 (observed). The rehearsal notes say the failure is in the MCP relay path. | The records cannot show the relay's side. Other boards' KVMs work, so the relay is not down as a whole. |
| H2 | **The device name or id in the MCP URL is wrong** for this KVM (for example an id of an earlier lease, or a changed path layout). | Two URL shapes appear in the records (section 2). A 404, not a 401 or a connection error, fits a path that does not exist. | The shapes may differ only in redaction. The lease generates the URL, so a stale id would be a farm-side fault, not visible here. |
| H3 | **The capture tool is not offered while the KVM is leased**, or the endpoint is exclusive to one holder. | Rows 5 to 7 and 9 say the server was "registered for this task from the KVM lease". | Rows 0 to 4 failed too. A server that was never reachable does not match "hidden while leased"; that would give a connected server with fewer tools, not a failed connect. |
| H4 | **The relay path for the MCP transport differs from what the client expects** (for example another path for the same server), so `/mcp` is 404. | A 404 on exactly the `/mcp` suffix is what a path or transport mismatch looks like. | Other boards' KVMs work in this farm, so the client is probably fine; the records do not say if those use the same relay generation. |
| H5 | **The MCP agent on the unit is stopped or not enabled** while its web server runs. | The web interface answers while MCP does not. | The 401 on the stream endpoint shows the capture side of the web server runs and wants authentication; it says nothing about the MCP agent. |
| H6 | **A board or repository fault.** | None: the board, the checker and the harness behaved (section 1). | Excluded as a cause. |

The records rule out a host capture-tool problem (self-test passes), a board problem (Weston and seatd active), an unreachable unit (200) and a one-off glitch (ten MCP failures over four days). They cannot choose among H1, H2, H4 and H5; that needs the relay's and the unit's side, which this repository cannot see.

One limit for later, once a capture works: other boards' records warn that KVM pictures lag the output and that the first screenshots after a change are stale ([`docs/platform-capabilities.md` (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), "KVM caveat", observed 2026-11-28; [`camera-check-boards.md`](camera-check-boards.md) section 3).

## 4. What an operator should check

This repository cannot change relay configuration; these are requests, ordered by how fast they separate the hypotheses (inferred).

1. **Compare the registered MCP URL of the STM32MP257 KVM with the URL of a KVM that works** (the BCM2712 or RK3588 one): number and order of id segments (H2), path suffix (H4).
2. **Check on the relay whether the unit is registered and online** and whether a route for this KVM's id exists (H1). A 404 in the relay's access log for the times in section 1 names the path it did not find.
3. **Check the MCP agent on the unit** (running, enabled, same version as the working units) (H5).
4. **Check whether the lease makes the endpoint exclusive** (H3): connect once from the holder with no other client, then with another.
5. **Say which credential path is intended for the worker.** The MJPEG stream answers 401 without a credential (from deleted note, observed 2026-11-28 and 2026-11-29; the lease names only the relay API key, from deleted note). If the web path is to be a fallback, the credential must be given through the farm's own channel, never written into the repository.
6. After any change, the cheapest proof is the A1 rehearsal of the KVM section of `docs/platform-capabilities.md` (the old `stm32mp257-kvm.md` is deleted): connect, find a screenshot tool, take one frame, run `scripts/camera-check.py` on it, and record a dated verdict there.

## 5. Picture-free alternatives

None of these shows the physical cable output, so none can close the "z-order and alpha on the glass" question.

- **CRC readout.** The driver reports one 32-bit CRC per frame of the whole output through DRM debugfs, which can compare two compositions without a picture; see [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) (read from source). Still open there: the CRC hook bodies are marked "to re-read", and whether the debugfs files exist on the board has not been observed. A CRC shows that two commits give equal or different pixels, not what the colours are (inferred).
- **Writeback.** The board has no writeback connector (observed 2026-11-27, [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc)), so the route used on the BCM2712 and CM4 boards is **not available**. Those notes also warn that writeback shows another CRTC's composition, not the cable output ([`docs/platform-capabilities.md` (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), observed 2026-11-28; [`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)).
- **Kernel state and harness accounting** (already held): atomic state, latch counts and underrun counters of sessions A and B ([`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc)), and the host baselines read from source ([`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md), [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md)). They show that planes were accepted and flipped, not which colours reached the sink.
- **A camera at a panel** is the other physical route in this project ([`camera-check-boards.md`](camera-check-boards.md)); the DK's HDMI sink is the NanoKVM, so it would need a separate display. Nothing in the records provides one (inferred).

## 6. Verdict

The picture path for the STM32MP257F-DK is **blocked outside this repository** (observed 2026-11-27 to 2026-11-30: ten MCP failures with one error, none with a frame; the credential search of 2026-11-29 found no web credential, from deleted note). The likeliest causes are a route or URL problem on the relay (H1, H2, H4) or a stopped MCP agent on the unit (H5); the records cannot choose among them. Until an operator reports a working route and a fresh A1 rehearsal records "capture works", the picture items stay "not run, no picture", and the CRC route is the best remaining pixel evidence.
