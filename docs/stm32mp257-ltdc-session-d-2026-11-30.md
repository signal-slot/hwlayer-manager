# STM32MP257F-DK (LTDC): board session D, 2026-11-30

Session D was the retry of the session C pictures
([stm32mp257-ltdc-session-c-2026-11-28.md](stm32mp257-ltdc-session-c-2026-11-28.md)):
Q1 pixel colours, Q6 transforms on planes 34, 42 and 49, NV12 colours on
plane 42 and plane-34 scaling, with the commands of
[stm32mp257-session-c-runbook.md](stm32mp257-session-c-runbook.md). It is
portability evidence only and does not count toward M1, M2 or M3.

**This session has no pictures.** The KVM capture gate failed, so no picture
case was run.

## Tags, clock and conditions

- Tags: `observed 2026-11-30` means seen in this session. `inferred` means
  reasoned from other results.
- Times are host UTC (`date -u`). The board clock is not NTP-synchronised
  (it read 2026-11-29 16:41 UTC at host 2026-11-30 03:08 UTC), so it is not
  used.
- Access: ssh to the board and the board's NanoKVM through its MCP server,
  as leased for this session. The console and reset were not used.

## Gate: KVM capture — observed 2026-11-30

Attempt at 2026-11-30 03:07 host UTC (observed 2026-11-30). The NanoKVM's
MCP server failed to connect when the session started, with:

```
HTTP 404 dialing http://<kvm relay>/p2p/v1/<id>/kvm/<id>/mcp
```

The relay address and ids are left out. A tool search for a screenshot tool
of that server returned no match: no KVM tool (neither `screenshot` nor
`cube_screenshot`) was registered, so no frame could be taken. The NanoKVM's
API key is not on this session's host, so the NanoKVM's own endpoints were
not tried either. `scripts/camera-check.py` was not run, because there was
no frame to give it.

Verdict: capture fails (MCP relay HTTP 404, no screenshot tool registered;
2026-11-30 03:07 host UTC).

This is the same error as in sessions C (2026-11-28) and in every KVM
rehearsal so far, the newest being the fifth, 2026-11-29 05:58 UTC
([docs/observed/stm32mp257-kvm.md](observed/stm32mp257-kvm.md#kvm-rehearsal-2026-11-29-0558-utc-fifth)).
The causes and options are discussed in
[stm32mp257-kvm-404-analysis.md](stm32mp257-kvm-404-analysis.md).

## Part 1: Q1 pixel colours — not run

Because the gate failed, no twoplane binary was built or copied, Weston was
not stopped and no frame was judged.

| Case | Command (from the runbook) | Status |
|---|---|---|
| (a) default `twoplane` | runbook part 1, case (a) | not run, no picture (gate failed 2026-11-30 03:07 UTC) |
| (b) `--swap-z`, first phase | runbook part 1, case (b) | not run, no picture (gate failed 2026-11-30 03:07 UTC) |
| (b) `--swap-z`, second phase | runbook part 1, case (b) | not run, no picture (gate failed 2026-11-30 03:07 UTC) |
| (c) `--plane-alpha 32768` | runbook part 1, case (c) | not run, no picture (gate failed 2026-11-30 03:07 UTC) |

**Q1 verdict: open.**

## Part 2: Q6 transforms, NV12 colours, plane-34 scaling — not run

No plane_commit build or copy, no Weston stop, no TEST_ONLY or commit, no
frame. The planned `,pattern=quadrants` on the N spec and the scale34 case
were not used, because nothing ran.

| Case | Status |
|---|---|
| Q6, plane 34: 0, rotate-180, reflect-x | not run, no picture (gate failed 2026-11-30 03:07 UTC) |
| Q6, plane 42: 0, reflect-x, reflect-y, reflect-x+reflect-y | not run, no picture (gate failed 2026-11-30 03:07 UTC) |
| Q6, plane 49: 0, reflect-x, reflect-y, rotate-180 | not run, no picture (gate failed 2026-11-30 03:07 UTC) |
| NV12 colours on plane 42, 1:1 (COLOR_ENCODING, COLOR_RANGE) | not run, no picture (gate failed 2026-11-30 03:07 UTC) |
| Plane-34 scaling, smaller src upscaled to the mode | not run, no picture (gate failed 2026-11-30 03:07 UTC) |

**Q6, NV12 colour and plane-34 scaling verdicts: open.** COLOR_ENCODING and
COLOR_RANGE were not read, because no NV12 case ran.

## Session D summary

| Question | Result | Tag |
|---|---|---|
| Gate (KVM capture) | capture fails: MCP HTTP 404, 2026-11-30 03:07 host UTC | observed 2026-11-30 |
| Q1 pixel colours | open, not run | observed 2026-11-30 |
| Q6 transforms (planes 34, 42, 49) | open, not run | observed 2026-11-30 |
| NV12 colours, plane 42 | open, not run | observed 2026-11-30 |
| Plane-34 scaling | open, not run | observed 2026-11-30 |

The Stm32Ltdc profile claims get no new picture evidence from this session
(inferred).

## Board state — observed 2026-11-30

Read over ssh, read only, at 2026-11-30 03:08 host UTC:

- `systemctl is-active weston-graphical-session seatd-weston` printed
  `active` and `active`.
- Kernel 6.6.129.
- The board's `/tmp` holds no harness files.

Nothing was stopped, installed, run or changed on the board.

## What a retry needs (inferred)

1. The KVM's MCP server connects (no HTTP 404) and lists a screenshot tool,
   or another capture path is leased to the session.
2. One frame passes `scripts/camera-check.py`.
3. Then parts 1 and 2 run as in the runbook, with `,pattern=quadrants` on the
   N spec and the scale34 case.
