# STM32MP257F-DK: why the KVM capture fails (HTTP 404), and what is left

Date of writing: 2026-11-29; refreshed 2026-11-30 for the fifth rehearsal and the two 2026-11-29 capture notes. Host-only analysis of the repository's own records. **No device or network was touched.** Tags: **observed** only for what [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) (or another cited observed file) records, with its date; everything else is **inferred**. The relay address, the ids and any host names are left out, as in the records.

## 1. Every attempt

Attempts 1 to 6 are on 2026-11-28, attempt 0 is from the session of 2026-11-27, and attempts 7 to 9 are from 2026-11-29 (the alt-capture note's own clock is still 2026-11-28, see its row). Times are host UTC where the records give them. "Rehearsal n" is the n-th `## KVM rehearsal` section of the KVM file (it has five).

| # | When | Path tried | Result | Source |
|---|---|---|---|---|
| 0 | session of 2026-11-27 | KVM's MCP server | failed to connect, HTTP 404 from the relay; no screenshot | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc) "KVM result" (observed 2026-11-27); the KVM file calls the 2026-11-28 error "the same as before" |
| 1 | 2026-11-28 01:03 | MCP server; tool search for a screenshot tool | HTTP 404, no KVM tool registered, tool search found nothing | KVM file, "KVM rehearsal, 2026-11-28" (observed 2026-11-28) |
| 2 | 2026-11-28 01:37 | MCP server (session C gate) | same 404, no tool | [`stm32mp257-ltdc-session-c-2026-11-28.md`](stm32mp257-ltdc-session-c-2026-11-28.md) (observed 2026-11-28) |
| 3 | 2026-11-28 01:51 | MCP server (session C part 2) | same 404, no tool | same file (observed 2026-11-28) |
| 4 | 2026-11-28 09:29 to 09:31 | MCP server registered from the KVM lease (rehearsal 2) | same 404, no tool | KVM file, "second" (observed 2026-11-28) |
| 5 | 2026-11-28 09:53 to 09:56 | MCP server; then one unauthenticated read-only probe of the KVM web interface (rehearsal 3) | 404; front page HTTP 200, MJPEG stream endpoint HTTP 401 | KVM file, "third" (observed 2026-11-28) |
| 6 | 2026-11-28 10:00 to 10:03 | MCP server; same web probe (rehearsal 4) | 404; front page 200, MJPEG stream 401 | KVM file, "fourth" (observed 2026-11-28) |
| 7 | 2026-11-28 21:14:43 to 21:14:44 on that note's host clock (task start 21:09; the note says the plan's date is 2026-11-29) | No MCP. Direct unauthenticated probe of five NanoKVM web endpoints, two tries each, no credential sent | Web root 200; MJPEG stream 401; API liveness 401; two snapshot-style paths 404 (this firmware lacks them). No frame, no image, `camera-check.py` not run. Verdict "capture fails", for unauthenticated access only | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc), alt-capture note |
| 8 | 2026-11-29 05:57 to 06:00 (section title 05:58) | MCP server; same unauthenticated web probe (rehearsal 5) | 404, no tool; front page 200, MJPEG stream 401. No keyboard input, no ssh, no console, no reset | KVM file, "fifth" (observed 2026-11-29) |
| 9 | 2026-11-29 09:23 | Authenticated MJPEG capture. The worker looked for a web credential first | None found. The lease names one credential file, an API key for the MCP relay, which is not a login for the KVM's web API. No login and no request were sent, so nothing reached the KVM. Verdict "authenticated capture not available (no credentials on this node)" | [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc), MJPEG note |

The KVM file also records an earlier unauthenticated `GET /` on the KVM host that answered HTTP 200, and that the KVM's web interface and credentials were not tried in the first session because the credentials are not on the worker (observed 2026-11-28).

Count: ten rows (0 to 9). Eight are MCP connect failures with HTTP 404 (rows 0 to 6 and 8; the earlier count of seven stopped at row 6). Row 7 never used MCP. Row 9 sent no request at all. Rows 5, 6, 7 and 8 reached the KVM's web server without a credential. **No attempt ever produced a frame.** The four 2026-11-28 rehearsal sections read over ssh that `weston-graphical-session` and `seatd-weston` were `active` (rehearsals 2 to 4 also `uname -r` 6.6.129); the fifth did not touch the board (observed 2026-11-28 and 2026-11-29). `python3 scripts/camera-check.py --self-test` printed `31 checks` and `PASS` on the host in all five rehearsals, so the checker is not the blocker (observed).

## 2. What the attempts have in common

- The failure is at connect time, before any tool is registered: the client gets an HTTP 404 for the MCP URL, so it never learns which tools the server offers (observed 2026-11-28).
- The URL has the shape `/p2p/v1/<id>/.../kvm/<id>/mcp`. The recorded shape differs: attempts 0 to 3 are written `<id>/kvm/<id>`, attempts 4 to 6 and 8 `<id>/<id>/kvm/<id>` (observed 2026-11-28 and 2026-11-29, as written in the records). Whether the difference is real or only an editing change in the redaction is **not known** (inferred).
- The KVM unit is up and answers on its own web interface (HTTP 200), so power, network and its web server are fine (observed 2026-11-28).
- Other NanoKVM boards have pictures in their records: the NanoKVM Lite on the BCM2712 board ([`docs/platform-capabilities.md` (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), "KVM capture", observed 2026-11-28), the CM4 HDMI output ([`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal), observed 2026-11-28) and the RK3588 baseline ([`docs/platform-capabilities.md` (RK3588 section)](platform-capabilities.md#rockchip-rk3588-vop2-nanopc-t6), "KVM baseline"). Those files do not record the MCP URL or how the tool was registered, so a comparison of routes is **not possible from the repository**; only the outcome is recorded (inferred).
- Time does not help: MCP failures span 2026-11-28 01:03 to 2026-11-29 06:00 host UTC, in several task sessions (inferred from the separate rehearsals; the records do not say how many leases they used).
- **The web path is closed by a credential, not by the unit** (newest finding). The stream and API endpoints answer 401 in rows 5 to 8, and row 9 records that the lease gives the worker no web login: its only named credential is the relay's API key, and using it as a web password or guessing logins was not done. So an authenticated MJPEG capture was never attempted against the KVM, and its outcome is unknown (observed 2026-11-29). The 401 shows only that the endpoints exist and want a token; that a token would yield a frame is **inferred**.

## 3. Hypotheses and their evidence

All rows are **inferred**; the evidence column cites what is observed.

| # | Hypothesis | For | Against / unknown |
|---|---|---|---|
| H1 | **The relay has no route for this KVM** (stale registration, or the unit's tunnel to the relay is down while its web server is up). A relay answers 404 for an unknown path. | The unit answers locally (200) but the relay path fails, stable over ten hours (observed 2026-11-28). The KVM file itself says the failure is in the MCP relay path. | The records cannot show the relay's side. Other boards' KVMs work, so the relay is not down as a whole. |
| H2 | **The device name or id in the MCP URL is wrong** for this KVM (for example an id of an earlier lease, or a changed path layout). | Two URL shapes appear in the records (section 2). A 404, not a 401 or a connection error, fits a path that does not exist. | The shapes may differ only in redaction. The lease generates the URL, so a stale id would be a farm-side fault, not visible here. Row 8 repeats the longer `<id>/<id>/kvm/<id>` shape and the same 404, so no URL change between rows 4 and 8 helped. |
| H3 | **The capture tool is not offered while the KVM is leased**, or the endpoint is exclusive to one holder. | Attempts 4 to 6 say the server was "registered for this task from the KVM lease". | Attempts 0 to 3 failed too. A server that was never reachable does not match "hidden while leased"; that would give a connected server with fewer tools, not a failed connect. |
| H4 | **The relay path for the MCP transport differs from what the client expects** (for example another path for the same server), so `/mcp` is 404. | A 404 on exactly the `/mcp` suffix is what a path or transport mismatch looks like. | Other boards' KVMs work in this farm, so the client is probably fine; the records do not say if those use the same relay generation. |
| H5 | **The MCP agent on the unit is stopped or not enabled** while its web server runs. | The web interface answers while MCP does not. | The 401 on the stream endpoint shows the capture side of the web server runs and wants authentication; it says nothing about the MCP agent. |
| H6 | **A board or repository fault.** | None: the board, the checker and the harness behaved (section 1). | Excluded as a cause. |

The records rule out a host capture-tool problem (self-test passes), a board problem (Weston and seatd active), an unreachable unit (200) and a one-off glitch (eight 404s over two days). They cannot choose among H1, H2, H4 and H5; that needs the relay's and the unit's side, which this repository cannot see.

One limit for later, once a capture works: other boards' records warn that KVM pictures lag the output and that the first screenshots after a change are stale ([`docs/platform-capabilities.md` (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), "KVM caveat", observed 2026-11-28; [`camera-check-boards.md`](camera-check-boards.md) section 3).

## 4. What an operator should check

This repository cannot change relay configuration; these are requests, ordered by how fast they separate the hypotheses (inferred).

1. **Compare the registered MCP URL of the STM32MP257 KVM with the URL of a KVM that works** (the BCM2712 or RK3588 one): number and order of id segments (H2), path suffix (H4).
2. **Check on the relay whether the unit is registered and online** and whether a route for this KVM's id exists (H1). A 404 in the relay's access log for the times in section 1 names the path it did not find.
3. **Check the MCP agent on the unit** (running, enabled, same version as the working units) (H5).
4. **Check whether the lease makes the endpoint exclusive** (H3): connect once from the holder with no other client, then with another.
5. **Say which credential path is intended for the worker.** The MJPEG stream answers 401 without a credential (observed 2026-11-28 and 2026-11-29), and the lease provides only the relay key, not a web login (observed 2026-11-29). If the web path is to be a fallback, the credential must be given through the farm's own channel, never written into the repository.
6. After any change, the cheapest proof is the A1 rehearsal of the KVM file: connect, find a screenshot tool, take one frame, run `scripts/camera-check.py` on it, and record a dated verdict there.

## 5. Picture-free alternatives

None of these shows the physical cable output, so none can close the "z-order and alpha on the glass" question.

- **CRC readout.** The driver reports one 32-bit CRC per frame of the whole output through DRM debugfs, which can compare two compositions without a picture; see [`stm32mp257-ltdc-crc-source.md`](stm32mp257-ltdc-crc-source.md) (read from source). Still open there: the CRC hook bodies are marked "to re-read", and whether the debugfs files exist on the board has not been observed. A CRC shows that two commits give equal or different pixels, not what the colours are (inferred).
- **Writeback.** The board has no writeback connector (observed 2026-11-27, [`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc)), so the route used on the BCM2712 and CM4 boards is **not available**. Those notes also warn that writeback shows another CRTC's composition, not the cable output ([`docs/platform-capabilities.md` (BCM2712 section)](platform-capabilities.md#broadcom-bcm2712-hvs-raspberry-pi-5), observed 2026-11-28; [`docs/platform-capabilities.md` (BCM2711 section)](platform-capabilities.md#broadcom-bcm2711-vc4-hvs-cm4--reterminal)).
- **Kernel state and harness accounting** (already held): atomic state, latch counts and underrun counters of sessions A and B ([`docs/platform-capabilities.md` (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc)), and the host baselines read from source ([`stm32mp257-ltdc-transform-source.md`](stm32mp257-ltdc-transform-source.md), [`stm32mp257-ltdc-yuv-source.md`](stm32mp257-ltdc-yuv-source.md)). They show that planes were accepted and flipped, not which colours reached the sink.
- **A camera at a panel** is the other physical route in this project ([`camera-check-boards.md`](camera-check-boards.md)); the DK's HDMI sink is the NanoKVM, so it would need a separate display. Nothing in the records provides one (inferred).

## 6. Verdict

The picture path for the STM32MP257F-DK is **blocked outside this repository** (observed 2026-11-28 and 2026-11-29: eight MCP 404s with one error, an unauthenticated web probe that stops at 401, one capture attempt that could not start for lack of a credential, and none with a frame). The likeliest causes are a route or URL problem on the relay (H1, H2, H4) or a stopped MCP agent on the unit (H5); the records cannot choose among them. Independently of the relay, the web fallback needs a web credential that the worker does not have (observed 2026-11-29), so fixing either the relay route or the credential hand-off would unblock capture; neither is in this repository. Until an operator reports a working route and a fresh A1 rehearsal records "capture works", the picture items stay "not run, no picture", and the CRC route is the best remaining pixel evidence.
