# Board regression rerun: reTerminal (CM4, BCM2711, vc4), HDMI-A-1, KVM failed a third time (nothing run), observed 2026-12-14

This was to be the third X-05 board regression run on the Seeed reTerminal.
Step 1 is one KVM test picture of HDMI-A-1. **The KVM refused again**, so by the
item's rule nothing else was run: no harness copy, no regression, no service
change. The board stays as found. Earlier pages:
[`board-regression-reterminal-2026-12-11.md`](board-regression-reterminal-2026-12-11.md),
[`board-regression-reterminal-2026-12-12.md`](board-regression-reterminal-2026-12-12.md).

## Portability evidence only

This is portability evidence (SoW §5.4, §10). It counts toward none of
M1, M2 or M3, and no row of this page satisfies an acceptance condition of them.

This session never counts toward M1, M2 or M3.

Commit this session was planned against: `7da5d14a`.

Tags: **observed 2026-12-14** (seen in this session), **not run**.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| Tested commit | `7da5d14a` (tip of `main` this item started from; tree clean) | observed 2026-12-14 |
| Kernel | `6.12.47+rpt-rpi-v8` (`uname -r` on the board) | observed 2026-12-14 |
| Capture | KVM screenshot tool of the leased NanoKVM, HDMI-A-1 | observed 2026-12-14 |

## KVM test picture

Time (host UTC): 2026-12-14T05:09Z (board `date -u` 2026-12-14T05:09:37Z). The
KVM's MCP server did not connect at session start, so no screenshot tool
existed to call. Verbatim error (the tool reply was cut off by the harness at
the end shown; the KVM host name is replaced by `<kvm-host>`):

```
(502): "Error POSTing to endpoint: { kind : internal , message : NanoKVM <kvm-host> request failed: over HTTPS: error sending request: client error (Connect): tcp connect error: Connection refused (os err…"
```

Same failure as 2026-12-11 and 2026-12-12 (502 "Connection refused"). Frame
size: none. observed 2026-12-14.

## A1-A6

| Row | Log | Picture | Trace | camera-check |
| --- | --- | --- | --- | --- |
| A1 | not run (not measured) | not run (not measured) | not run (not measured) | not run |
| A2 | not run (not measured) | not run (not measured) | not run (not measured) | not run |
| A3 | not run (not measured) | not run (not measured) | not run (not measured) | not run |
| A4 | not run (not measured) | not run (not measured) | not run (not measured) | not run |
| A5 | not run (not measured) | not run (not measured) | not run (not measured) | not run |
| A6 | not run (not measured) | not run (not measured) | not run (not measured) | not run |

Every leg is not run; no figure was measured, so there is no comparison with
2026-12-12. No baseline and no raw directory exist for this date.

## Display state (read-only record)

`sh scripts/drm-holders.sh` piped over ssh, once, observed 2026-12-14:

```
HOLDER none
# note: 162 process fd directories not readable (same user or root needed to see them)
CLIENT dri=0              command  tgid dev master a   uid      magic
CLIENT dri=1              command  tgid dev master a   uid      magic
CLIENT dri=128              command  tgid dev master a   uid      magic
CLIENT dri=fec00000.v3d              command  tgid dev master a   uid      magic
CLIENT dri=gpu              command  tgid dev master a   uid      magic
```

No DRM holder; no service was stopped or started by this session, so the state
before and after is the same by construction (not re-run).
