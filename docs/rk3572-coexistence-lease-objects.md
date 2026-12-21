# OK3572-C: DRM objects a lease needs, per output, and a draft two-lease config

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Item `rk3572-lease-objects` of the WP5-07 coexistence plan (portability evidence only). **Host-only desk work: no board was accessed for this page.** Every id below is copied from a dated record in this repository; nothing was read from a board today. This page claims nothing about M1, M2 or M3.

Tags: **observed DATE (record)** = copied from that record, taken on that date; **read from source** = read from the named file; **inferred**; **not measured**.

## 1. Records used

| Short name | Record | Date |
| --- | --- | --- |
| R-12-12 | [`observed/ok3572-c-2026-12-12.md`](observed/ok3572-c-2026-12-12.md) and its `probe-raw.log` | 2026-12-12 |
| R-12-14 | [`rk3572-vop2-session-2026-12-14.md`](rk3572-vop2-session-2026-12-14.md) and its `probe-raw.txt`, `kernel-log-session.txt` | 2026-12-14 |
| R-12-13 | [`liftoff-board-ok3572-c-2026-12-13.md`](liftoff-board-ok3572-c-2026-12-13.md) | 2026-12-13 |
| R-12-15 | [`liftoff-board-ok3572-c-2026-12-15-afbc-comp.md`](liftoff-board-ok3572-c-2026-12-15-afbc-comp.md) | 2026-12-15 |
| R-12-19 | [`board-regression-ok3572-c-2026-12-19.md`](board-regression-ok3572-c-2026-12-19.md) | 2026-12-19 |
| R-12-20 | `observed/ok3572-c-coexistence-2026-12-20/preflight.md` | 2026-12-20 |
| Source | [`rk3572-display-source.md`](rk3572-display-source.md) | read from source |
| DLM | [`dlm-service-config-source.md`](dlm-service-config-source.md) §3-5 (daemon commit `68c48758c46d`, [`dlm-aarch64.md`](dlm-aarch64.md)) | read from source, 2026-11-29 |

The device is `/dev/dri/card0`, driver `rockchip` 4.0.0, 2 connectors that matter plus a writeback connector, 2 CRTCs, 3 encoders, 8 planes (observed 2026-12-12, R-12-12; the same counts in R-12-14 `probe-raw.txt`, observed 2026-12-14).

## 2. Object tables

`possible_crtcs` is a bit mask over CRTC **index**: bit 0 = CRTC 94 (`video_port0`), bit 1 = CRTC 141 (`video_port1`) (observed 2026-12-14, R-12-14 `probe-raw.txt`: `possible crtcs 0b1 (94)`, `0b10 (141)`).

### 2.1 HDMI-A-1 (CRTC 94)

| Object | Id | possible_crtcs | Type | Tag |
| --- | --- | --- | --- | --- |
| Connector `HDMI-A-1` | 230 | n/a | HDMI-A | observed 2026-12-12 (R-12-12); same id observed 2026-12-14 (R-12-14), 2026-12-19 (R-12-19), 2026-12-20 (R-12-20). It was `disconnected` on 2026-12-12 and `connected` (KVM as sink) from 2026-12-13 on |
| Encoder | 229 (`TMDS-229`) | `0b1` (94) | n/a | observed 2026-12-12 (R-12-12 `probe-raw.log`); name observed 2026-12-14 (R-12-14 `kernel-log-session.txt`). Current encoder: none on 2026-12-12 |
| CRTC | 94 (`video_port0`) | n/a | `PORT_ID` 0 | observed 2026-12-12 (R-12-12), 2026-12-13 (R-12-13), 2026-12-14 (R-12-14) |
| Plane | 59 (Esmart0, name inferred) | `0b1` (94) | Primary | observed 2026-12-14 (R-12-14 `probe-raw.txt`) |
| Plane | 184 | `0b1` (94) | Overlay | observed 2026-12-14 (R-12-14) |
| Plane | 77 | `0b1` (94) | Cursor | observed 2026-12-14 (R-12-14) |
| Plane | 149 | `0b11` (94 141) | Overlay, shared | observed 2026-12-14 (R-12-14) |
| Plane | 167 | `0b11` (94 141) | Overlay, shared | observed 2026-12-14 (R-12-14) |

R-12-13 observed 2026-12-13 five planes on CRTC 94 (primary 59, overlays 149, 167, 184, cursor 77), and R-12-15 observed 2026-12-15 the same ids. R-12-14 observed 2026-12-14 the 5-layer case accepted by `TEST_ONLY` on CRTC 94.

### 2.2 DSI-1 (CRTC 141)

| Object | Id | possible_crtcs | Type | Tag |
| --- | --- | --- | --- | --- |
| Connector `DSI-1` | 257 | n/a | DSI | observed 2026-12-12 (R-12-12: connected, 1 mode 1024x600 @ 56.059 Hz); observed 2026-12-13 (R-12-13), 2026-12-19 (R-12-19), 2026-12-20 (R-12-20) |
| Encoder | 256 | `0b10` (141) | n/a | observed 2026-12-12 (R-12-12 `probe-raw.log`, current encoder 256); encoder name/type: not measured (no record prints it) |
| CRTC | 141 (`video_port1`) | n/a | `PORT_ID` 1 | observed 2026-12-12 (R-12-12), 2026-12-14 (R-12-14 `probe-raw.txt`, `PORT_ID` 1) |
| Plane | 106 | `0b10` (141) | Primary | observed 2026-12-14 (R-12-14) |
| Plane | 203 | `0b10` (141) | Overlay | observed 2026-12-14 (R-12-14) |
| Plane | 124 | `0b10` (141) | Cursor | observed 2026-12-14 (R-12-14) |
| Plane | 149, 167 | `0b11` | Overlay, shared | see 2.1 |

The 2026-12-12 `probe.txt` prints `outputs 0b1` for the planes of CRTC 141 because the harness's output index is 0 there; that is an output mask, not `possible_crtcs`. The `possible_crtcs` values are those of `probe-raw` (observed 2026-12-12 and 2026-12-14, both agree).

### 2.3 Not leased

| Object | Id | Tag |
| --- | --- | --- |
| Connector `Writeback-1` | 227, CRTCs 94 and 141 | observed 2026-12-14 (R-12-14 §Writeback) |
| Encoder `Virtual-222` | 222 | observed 2026-12-14 (R-12-14 `kernel-log-session.txt`) |

Whether encoder 222 is the third encoder of the "3 encoders" count: inferred (229, 256, 222). Its `possible_crtcs`: not measured.

### 2.4 State of the display when the ids were taken

- Observed 2026-12-12 (R-12-12): HDMI-A-1 disconnected, CRTC 94 inactive, CRTC 141 active, driven by the factory Weston.
- Observed 2026-12-19 and 2026-12-20 (R-12-19, R-12-20): both connectors connected; the factory Weston (mirror mode) drives both, CRTC 94 and CRTC 141. The ids were the same in every record from 2026-12-12 to 2026-12-20, across several Weston restarts. Whether they survive a **reboot** or a kernel change: not measured (the records do not compare across a boot; see section 5).
- The 2026-12-19 and 2026-12-20 records print connector and CRTC ids for HDMI-A-1/DSI-1; the plane ids in those two records were not re-listed beyond plane 59 (R-12-20) (inferred from what the two pages quote). The plane table therefore rests on 2026-12-12 and 2026-12-14.

## 3. How the daemon would use these (read from source, 2026-11-29, DLM)

- One lease per `[[lease]]` table; the lease `name` is the socket file name (DLM §5).
- CRTC choice per connector: the CRTC the connector's encoder drives now, else the first free one in the encoder's `possible_crtcs` (DLM §4 step 2). Encoder 229 allows only CRTC 94 and encoder 256 only CRTC 141 (observed, section 2), so the choice is forced to 94 and 141 (inferred).
- Planes: with an explicit `planes` list, a plane is kept when its `possible_crtcs` includes the chosen CRTC (DLM §4 step 3). An unknown id fails the whole lease. Without a list, shared overlays (149, 167) would never be leased, and primary/cursor planes need `-u` (DLM §4, last bullet; whether a list alone reaches the primary without `-u`: not decided in DLM §9).
- Disjoint sets are the config's job; the daemon has no overlap check (DLM §4).

## 4. Draft config (not run, not tested on a board)

```toml
# Draft for the OK3572-C, card0. Ids from the records in section 2;
# re-read them on the day (section 5). Two leases, disjoint plane sets.

[[lease]]
name = "hdmi"
connectors = ["HDMI-A-1"]

[[lease]]
name = "dsi"
connectors = ["DSI-1"]

[HDMI-A-1]
optional = false
# CRTC 94: primary 59, overlay 184, cursor 77, shared overlay 149
planes = [59, 184, 77, 149]

[DSI-1]
optional = false
# CRTC 141: primary 106, overlay 203, cursor 124, shared overlay 167
planes = [106, 203, 124, 167]
```

- The two sets are disjoint: {59, 77, 149, 184} and {106, 124, 167, 203}; together they are all 8 planes of the device (inferred from section 2). The shared overlays are split one each (149 to HDMI-A-1, 167 to DSI-1); that choice is arbitrary (inferred).
- Start line (inferred from DLM §2): `drm-lease-manager --config PATH -u 1 /dev/dri/card0` with `DLM_RUNTIME_PATH` set to a writable directory that exists, long form `--config`, `-u` with its dummy argument before the device path. Whether `-u` is needed for the lists above is not decided (DLM §9); the CM4 coexistence record used it. Add `-t` only if lease transfer is wanted.
- If the file is unreadable or malformed the daemon falls back silently to default leases (DLM §3).

### Expected sockets (read from source, DLM §5; not run)

| Lease | Socket | Lock file |
| --- | --- | --- |
| `hdmi` | `<DLM_RUNTIME_PATH>/hdmi` | `<DLM_RUNTIME_PATH>/hdmi.lock` |
| `dsi` | `<DLM_RUNTIME_PATH>/dsi` | `<DLM_RUNTIME_PATH>/dsi.lock` |

The harness would connect with `--source dlm --lease hdmi` and `--lease dsi` (same method as the CM4 record, observed 2026-11-28 per DLM §7). If the config silently fails, the sockets would be `card0-HDMI-A-1`, `card0-DSI-1` and possibly one for `Writeback-1` (DLM §5; `card0` because the node minor is 0, inferred from the device being `card0`); a startup log or a directory listing tells which case happened.

Another daemon, or the factory Weston, holding DRM master makes `drmModeCreateLease` fail with `Permission denied` (observed 2026-11-28 on the CM4, per DLM §6). Weston is DRM master of `card0` on this image (observed 2026-12-20, R-12-20), so it must be stopped before the daemon starts (inferred).

## 5. Re-read on the board on the day (inferred)

Ids are assigned by the kernel at DRM init; the records show them stable across Weston restarts only. Re-read, with the repository's probe (`probe --raw`) on `card0`, before writing the final file:

1. connector ids 230 and 257 and their names `HDMI-A-1`, `DSI-1`;
2. encoder ids 229 and 256 and their `possible_crtcs`;
3. CRTC ids 94 and 141 and their order (bit 0 and bit 1);
4. all 8 plane ids with type and `possible_crtcs` (59, 77, 106, 124, 149, 167, 184, 203);
5. the connector status of HDMI-A-1 (it was `disconnected` on 2026-12-12 and needs the KVM as sink);
6. the node minor of `card0` (for the default lease names).

If any value differs, the plane lists above must be rebuilt from the new `possible_crtcs`, keeping the two sets disjoint.

## 6. Not measured

- Encoder 256's name/type and encoder 222's `possible_crtcs`.
- Stability of any id across a reboot or kernel change.
- Whether the daemon, run on this board, accepts the lists, needs `-u`, or can lease the cursor planes: nothing was run.
- Whether a lease of a shared overlay on one CRTC conflicts with the other CRTC's use of the same plane when the other CRTC is leased too: not measured (the sets here avoid the question).
