# KVM capture outcomes across the farm's boards (X-05)

> Note, 2026-12-21: the superseded or internal pages that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Written 2026-11-29, refreshed 2026-12-08. **Host-only desk comparison.** It reads the repository's own records and takes no new
measurement and no device access. Tags: **read from source** (a repository file says it, with its date) and
**inferred** (a conclusion drawn here, not observed). Nothing here is a board measurement. It counts toward none
of M1, M2 or M3. No relay address, id or board address is written here; the records leave them out too.

Sources: `docs/observed/stm32mp257-kvm.md` (seven `## KVM rehearsal` sections, 2026-11-28 to 2026-12-08 08:43 UTC, each ending with a Verdict line), the KVM rows of `docs/platform-capabilities.md` (STM32MP257 section), the other board pages (formerly `docs/observed`) that mention a
KVM, `scripts/camera-check-README.md`, `docs/open-issues.md` X-05. [`stm32mp257-kvm-404-analysis.md`](stm32mp257-kvm-404-analysis.md)
(written 2026-11-29, host-only) covers the STM32MP257 rows below up to the 2026-12-08 08:43 UTC rehearsal (row 12 of the analysis): it counts eleven attempts with the MCP server, all failing with HTTP 404 and no tool, plus the two unauthenticated 2026-11-29 web probes (`stm32mp257-kvm-alt-capture-2026-11-29.md` and `stm32mp257-kvm-mjpeg-2026-11-29.md`, both deleted from the working tree and readable with `git show 7a876efb^:docs/observed/<name>`), and the seven `## KVM rehearsal` sections of `docs/observed/stm32mp257-kvm.md` (restored to the working tree; the analysis was first written when only five of them existed, and the earlier version of that analysis counted seven attempts, before the 02:03 retry, the fifth rehearsal, session D and the 2026-12-08 rehearsal); no frame ever, the cause is
**inferred** (the relay has no route for the MCP path, a wrong id or path, or a stopped MCP agent; the records cannot
choose), and the board, the checker and the unit's web server are excluded as causes.

## 1. Outcomes per board

"Frame read by camera-check" means the repository records a KVM frame judged by `scripts/camera-check.py` (not only its
self-test). All dates are the dates in the cited files.

| Board | Date of attempt | Capture verdict | Failure mode | camera-check read a frame | Source file (date in it) |
| --- | --- | --- | --- | --- | --- |
| Raspberry Pi 5 (BCM2712, vc4), NanoKVM Lite on HDMI-A-1 | 2026-11-28 | worked: 1920x1080 JPEG, console baseline and harness patterns | none for capture. Stale frames: the first one or two screenshots after a picture change showed the old picture, so take three and use the last | yes: PASS rows for A1-A5 pictures; early stale frames FAIL as expected | `docs/platform-capabilities.md` (BCM2712 section) (baseline, 2026-11-28); `docs/platform-capabilities.md` (BCM2712 section) and `docs/platform-capabilities.md` (BCM2712 section) (colour samples by a scratch script, 2026-11-28); `docs/linux-board-scenarios.md` (A1-A5 picture verdicts, 2026-11-28) |
| Raspberry Pi 5, second-output and coexistence sessions | 2026-11-28 | worked for HDMI-A-1 (tty1 console picture) | none | not run: no engine picture existed to judge | `docs/platform-capabilities.md` (BCM2712 section) (2026-11-28) |
| reTerminal CM4 (BCM2711, HVS5), NanoKVM on HDMI-A-1 | 2026-11-28 | worked after the HDMI mode was forced to 1920x1080 for the session; failed on the console | `failed to capture screenshot` at the fbcon console mode 640x480@75, before, after and on a re-probe (13:19 UTC); a stale frame in the first one to three screenshots after a run started | yes: z-order and alpha runs PASS with `--rotation 0`; a 5b-vs-5a cross-check FAILs on the overlap region only, as designed | `docs/platform-capabilities.md` (BCM2711 section) (2026-11-28); `docs/platform-capabilities.md` (BCM2711 section) (2026-11-28, HDMI picture while two clients ran) |
| reTerminal CM4, earlier topology page | 2026-11-28 | "no KVM exists for this board" | no capture path at that time | no | `docs/platform-capabilities.md` (BCM2711 section) (2026-11-28; superseded by the glass page, same day) |
| FriendlyElec NanoPC-T6 (RK3588), HDMI-A-1 | 2026-11-27 | worked | stale pictures (still the console) for the first one or two; picture lag 10-20 s | yes: A1, A2, A3 pictures PASS; two stale pictures FAIL; A4, A5 not applicable | `docs/linux-board-scenarios.md` (run 2026-11-27) |
| Armadillo-X2 (i.MX8M Plus) | 2026-11-28 | no attempt | no KVM leased for that item (its sink EDID is the NanoKVM Lite's, inferred from wiring) | no | `docs/imx8mp-x2-board.md` (2026-11-28) |
| STM32MP257F-DK, session A and B | 2026-11-27 | fails | KVM MCP server did not connect; HTTP 404 from its relay; no screenshot tool registered | no | `docs/stm32mp257-ltdc-session-2026-11-28.md` (sessions A, B at 2026-11-27); `docs/platform-capabilities.md` (STM32MP257 section) (KVM result) |
| STM32MP257F-DK, session C gate | 2026-11-28, 01:37 and 01:51 host UTC; retry 02:03 | fails | same HTTP 404 | no | `docs/stm32mp257-ltdc-session-c-2026-11-28.md`; `docs/stm32mp257-ltdc-session-2026-11-28.md` (session C section) |
| STM32MP257F-DK, topology survey | 2026-11-28 | fails (not tried another way) | HTTP 404 on the MCP endpoint; the credentials live on another node, so no other route was open | no | `docs/platform-capabilities.md` (STM32MP257 section) ("KVM baseline", 2026-11-28) |
| STM32MP257F-DK, rehearsal 1 | 2026-11-28 01:03 UTC | fails | HTTP 404; no tool registered; only `camera-check.py --self-test` ran (31 checks, PASS) | no (self-test only) | `docs/observed/stm32mp257-kvm.md` (section `## KVM rehearsal, 2026-11-28`, observed 2026-11-28) |
| STM32MP257F-DK, rehearsal 2 | 2026-11-28 09:30 UTC | fails | HTTP 404; no tool registered; no other path granted | no (self-test only) | `docs/observed/stm32mp257-kvm.md` (section `## KVM rehearsal, 2026-11-28 09:30 UTC (second)`, observed 2026-11-28) |
| STM32MP257F-DK, rehearsal 3 | 2026-11-28 09:55 UTC | fails | HTTP 404 from the MCP relay. One unauthenticated host probe: the KVM's front page answered 200, its MJPEG stream endpoint 401 | no (self-test only) | `docs/observed/stm32mp257-kvm.md` (section `## KVM rehearsal, 2026-11-28 09:55 UTC (third)`, observed 2026-11-28) |
| STM32MP257F-DK, rehearsal 4 | 2026-11-28 10:00 UTC | fails | same as rehearsal 3: HTTP 404, front page 200, stream 401 | no (self-test only) | `docs/observed/stm32mp257-kvm.md` (section `## KVM rehearsal, 2026-11-28 10:00 UTC (fourth)`, observed 2026-11-28) |
| STM32MP257F-DK, rehearsal 5 | 2026-11-29 05:58 UTC (host UTC 05:57 to 06:00) | fails | HTTP 404 from the MCP relay; no tool registered. One unauthenticated host probe: front page 200, MJPEG stream endpoint 401; the stream needs a credential the worker does not have and did not request | no (self-test only: 31 checks, PASS) | `docs/observed/stm32mp257-kvm.md` (section `## KVM rehearsal 2026-11-29 05:58 UTC (fifth)`, observed 2026-11-29) |
| STM32MP257F-DK, session D gate (sixth failure, same status) | 2026-11-30 03:07 UTC host time | fails | HTTP 404 from the MCP relay at connect time; no screenshot tool registered; observed 2026-11-30. Relay address and ids left out | no: every picture case not run, no picture | `docs/stm32mp257-ltdc-session-d-2026-11-30.md` (gate section, observed 2026-11-30) |
| STM32MP257F-DK, rehearsal of 2026-12-08 (seventh rehearsal; newest attempt) | 2026-12-08 08:43 UTC (host UTC 08:42 to 08:44) | fails | same HTTP 404 from the MCP relay at connect time; no screenshot tool registered. The unit's own web endpoints were not tried: they are not among the hosts the lease allows and its API key is not on the host. Relay address and ids left out | no: `scripts/camera-check.py` not run, no frame exists; every picture case stays not run | `docs/observed/stm32mp257-kvm.md` (section `## KVM rehearsal 2026-12-08 08:43 UTC (seventh)`, observed 2026-12-08) |
| STM32MP257F-DK, A1-A6 scenario run | 2026-11-28 | not observed for every row | KVM MCP server again failed to connect; hook only logged | no | `docs/stm32mp257-board-scenarios.md` and `docs/stm32mp257-board-scenarios-2026-11-28-trace.md` (2026-11-28) |

Not in the table: boards with no KVM recorded at all (AM62P, i.MX95, Zephyr targets) are outside this comparison.
`docs/observed/stm32mp257-kvm.md` now holds seven `## KVM rehearsal` sections; the fifth (2026-11-29 05:58 UTC) was the newest when `docs/platform-capabilities.md` (STM32MP257 section) recorded five rehearsals, and session D and the 2026-12-08 rehearsal came after it. Session D (2026-11-30 03:07 UTC) is a sixth STM32MP257 failure with the same HTTP 404 status (observed 2026-11-30; `docs/stm32mp257-ltdc-session-d-2026-11-30.md`). In the analysis's row count (ten MCP attempts) it is row 11 of the analysis table (the "sixth" here counts the failure rows of the table above, not the analysis rows). The rehearsal of 2026-12-08 08:43 UTC (`docs/observed/stm32mp257-kvm.md`, the seventh rehearsal) is a seventh STM32MP257 failure with the same status; in the analysis it is row 12, the eleventh MCP attempt (the analysis's count is eleven).

What `scripts/camera-check-README.md` says (read from source): its "Using a KVM capture instead of a camera" section
is "a procedure, not a result"; it records that no KVM frame from the STM32MP257F-DK has been checked, and the capture
there did not work. `docs/open-issues.md` X-05 says the checker exists for M1 and is not yet generic across
boards or part of any regression run. The table's pass rows show the checker has been used on KVM frames of three
other boards (Pi 5, CM4, NanoPC-T6), so the "not generic" part of X-05 is about the missing regression run, not
about KVM frames (inferred from the table).

## 2. Where the STM32MP257 differs from the boards where capture worked

All items are **inferred** unless marked otherwise; none was measured here.

1. **The failure is before the picture (read from source).** On the STM32MP257 the failure is the MCP relay's HTTP 404
   at connect time, in every session from 2026-11-27 to 2026-11-28. No screenshot tool was ever registered. On the Pi 5, CM4 and
   NanoPC-T6, the records show a screenshot tool that returned frames or the message `failed to capture screenshot`. A
   tool that answers with a capture error is a tool that connected. So the difference is the access path to the KVM, not
   the HDMI signal.
2. **The KVM unit and the HDMI signal are probably fine (inferred).** On the STM32MP257 the sink EDID is named
   "NanoKVM" and Weston scans out 1920x1080 on an active CRTC (`docs/platform-capabilities.md` (STM32MP257 section), 2026-11-28). The
   unit's front page answered 200 from the host. Only the stream endpoint needed a credential (401). The Pi 5 and CM4
   needed a capturable mode (the CM4's 640x480@75 console failed), but the STM32MP257 was already at 1920x1080@60.
   So the CM4 failure mode (unsupported mode) does not explain the STM32MP257.
3. **Credential and node placement (read from source, then inferred).** `docs/platform-capabilities.md` (STM32MP257 section) says the
   KVM's credentials live on another node, and later rehearsals say the credential file is not on the worker's host and the
   lease grants ssh to the board only. The other boards' records do not mention such a limit, and show pictures taken from
   the host in step with hook markers (`linux-board-scenarios-2026-11-28.md`). Inferred cause: for the boards where
   capture worked, the worker could reach the KVM's capture endpoint with a credential it held. For the STM32MP257 it could
   not.
4. **A relay path, not a direct one (inferred).** The 404 comes from a `p2p` relay URL path (`.../kvm/<id>/mcp`). A
   404 from a relay usually means the relay has no registered upstream for that id. A stale or unregistered KVM
   registration for this one unit would give exactly this and would leave the unit itself up. No record says the other boards go
   through the same relay form, so this cause is a guess to check, not a finding.
5. **Different KVM unit, same model (read from source).** The Pi 5, CM4 and i.MX8M Plus records name a NanoKVM Lite. The
   STM32MP257 records say only "NanoKVM". Whether it is the same hardware or firmware is not recorded. No
   other board's record shows its stream endpoint, so the units cannot be compared on that point.
6. **Not a board-side cause (inferred).** The harness runs, DRM state and Weston all worked on the STM32MP257 over ssh in
   the same sessions, and the board reports the sink as connected. Nothing on the board side was changed between
   a failing and a working state, because no working state exists for this unit.

## 3. What would settle it

These are for the planner, not done here:

- One STM32MP257 rehearsal that records whether the MCP server registers at the start of the session. If it does, the
  verdict can leave "capture fails" at last. If it still returns 404, the relay registration of that one KVM is the
  likely owner (cause 4).
- Compare, from the farm side, how the working boards' KVM tools are registered against the STM32MP257's. That is a
  farm-configuration read, not a repository read, so it is not done here.
- A second route that needs only a credential the worker can hold (the stream endpoint's 401 shows one exists). It
  needs the owner's decision, since a credential must not go into files.
- Until then, the CRC route (`docs/stm32mp257-ltdc-crc-source.md`) is the picture-free substitute for the Q1, Q6, NV12 and
  scaling items. It does not replace a picture (X-05's "picture alone cannot exclude a flattened buffer" works the other
  way as well).

## 4. Caveats

- The Pi 5 colour tables are from a scratch script outside the repository (`bcm2712.md`), not `camera-check.py`. Only the
  `linux-board-scenarios.md` rows and the CM4 glass page record `camera-check.py` verdicts.
- The NanoPC-T6 run does not record the `--rotation` value used (`linux-board-scenarios.md`).
- `docs/platform-capabilities.md` (BCM2711 section) says no KVM exists for the CM4, while the same-day glass page used one on
  HDMI-A-1. The two are reconciled here as "the glass page is later" (inferred from the pages' content, not their time).
- `docs/imx8mp-x2-board.md` has a template line `VERDICT: PASS (camera-check on the KVM picture)` in a transcript example,
  but also says no KVM was leased, so the i.MX8M Plus is counted as no attempt.
