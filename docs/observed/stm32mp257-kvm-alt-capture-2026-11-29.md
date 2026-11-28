# STM32MP257F-DK: direct capture probe of the NanoKVM — 2026-11-29

Probe of the NanoKVM's own HTTP endpoints, without the MCP relay that
returned HTTP 404 in earlier sessions (`docs/observed/stm32mp257-kvm.md`).
Read-only: no keyboard or mouse input, no KVM setting changed, no ssh to the
board.

## Times (host UTC)

| Event | Time |
|---|---|
| Task start | 2026-11-28T21:09Z (host clock, observed; the plan's date is 2026-11-29) |
| First two probe attempts refused by the tool permission layer | shortly after |
| Probe run, all five endpoints, two tries each, `--max-time 10` | 21:14:43 to 21:14:44 (same host clock) |

## Results (observed, unauthenticated, no credentials sent)

| Endpoint kind | Generic path | Status | Content type | Size (bytes) |
|---|---|---|---|---|
| Web UI root | `/` | 200 (both tries) | text/html | 1012 |
| MJPEG stream of the web UI | `/api/stream/mjpeg` | 401 (both tries) | application/json | 14 |
| Snapshot, PiKVM/ustreamer style | `/api/streamer/snapshot` | 404 (both tries) | text/plain | 18 |
| Snapshot, short path | `/snapshot` | 404 (both tries) | text/plain | 18 |
| Authenticated API liveness | `/api/vm/info` | 401 (both tries) | application/json | 14 |

The paths come from the public NanoKVM web API as remembered; they were not
checked against its documentation. No frame arrived, so no image was saved and
`scripts/camera-check.py` was not run. The 401 replies show the stream and API
exist but need a login token; no token is available on this machine and none
was requested (that would be a login, outside this read-only probe). The two
snapshot paths do not exist on this firmware.

Verdict: capture fails

The verdict is for unauthenticated access only: it does not show that an
authenticated capture would fail.

## Command shape to try next

```
curl -s --max-time 10 -o frame.jpg \
  -w 'status=%{http_code} type=%{content_type} size=%{size_download}\n' \
  "http://<kvm-address>/api/stream/mjpeg"
python3 -I scripts/camera-check.py --panel full frame.jpg EXPECT.json
```

This is untested: it returned HTTP 401 without a token, so no shape worked in this session. The MJPEG stream never
ends, so `--max-time 10` cuts it and the saved file may hold a partial frame
that must be trimmed to the first JPEG. The NanoKVM web API normally needs a
login token, which is not available on this machine.
