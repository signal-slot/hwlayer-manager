# AM62P tidss: SYNC_LOST and underflow reporting, and decimation at extreme downscale (source study)

Date of the study: 2026-12-15. Host only; no board was used and nothing here is measured. Every claim is tagged:

- **read from source**: read in the kernel files named in section 0, with `file:line`.
- **inferred**: my conclusion, or general kernel knowledge not read in the tree; a hypothesis for the board session to test.

This page adds to, and does not repeat, [am62p-dss-irq-source.md](am62p-dss-irq-source.md) (register offsets and bits, read from mainline `v6.12`) and [am62p-dss-limits-source.md](am62p-dss-limits-source.md) (plane and scaling limits). Where this tree disagrees with the older page, section 8 says so. Neither page, nor `scripts/am62p-dss-regdump.sh` or `scripts/am62p-dss-regs.py`, was edited.

## 0. Tree, branch, commit

| Item | Value |
| --- | --- |
| Tree | Toradex `linux-toradex`, `https://git.toradex.com/linux-toradex.git` |
| Branch | `toradex_ti-linux-6.6.y` (the Verdin AM62P BSP kernel line, per the Toradex recipe named in [am62p-devmem-kernel-source.md](am62p-devmem-kernel-source.md)) |
| Commit read for the version match | `81fb03d3794671a801d80fa78adfe4fb108af5a8` = `Merge tag 'v6.6.138'`, committer date 2026-05-08; `Makefile` there has `SUBLEVEL = 138` (**read from source**, full-history blobless fetch of the branch) |
| Commit the files were downloaded from | `9764efd3fe8e5f3fa04045919296c102acd7517e` (`Merge tag 'v6.6.163'`, 2026-11-23), the same pin as [am62p-dss-limits-source.md](am62p-dss-limits-source.md) |
| Are the two the same for tidss? | **read from source**: the git blob ids of `tidss_irq.c` `5abc788781f4454b9d81804c53b7dfec53869355`, `tidss_dispc.c` `165957d0771d40aaf57f3c9749598a542f589a4d`, `tidss_crtc.c` `a5a6c7b27174f5d8232659d2fb5e6eb6941f6a25`, `tidss_plane.c` `084c7ef84893bbe201adf89d82cb9f6e666f4438`, `tidss_dispc_regs.h` `13feedfe5d6d20befa8707efea7d90a8aa83c858`, `tidss_irq.h` `dd61f645f66298612888b8325c1493d2384ba53f` are identical at `81fb03d37946`, at `9764efd3fe8e` and at the branch tip. Line numbers below are valid at all three. |
| Match to Torizon 7.6.1 (`6.6.138-7.6.1`) | **inferred**: the version string says `6.6.138`, and the `v6.6.138` merge is the only point of this branch with that sublevel. That the Torizon kernel is built from exactly that commit was not read; tidss was unchanged between 6.6.138 and the tip except that a later tidss commit (`a0a24f75f842`, 2026-07-24, "Drop extra drm_mode_config_reset() call") touches other files than the three read here. |
| Not used | TI `ti-linux-6.6.y` (not needed; the Toradex tree was reachable). |

Files read (Toradex tree, `drivers/gpu/drm/tidss/`): `tidss_irq.c` (138 lines), `tidss_irq.h`, `tidss_dispc.c` (3396), `tidss_crtc.c` (559), `tidss_plane.c`, `tidss_dispc_regs.h` (243). In the rest of this page a bare `file:line` means that file in this directory.

AM62P device data: the DSS binds `dispc_am62p51_feats` (`tidss_dispc.c:415-438`; the `am62p52` variant is `:440-` and has identical scaling limits) with `tidss_am65x_common_regs` (`:418`). The VP/plane count is 2/2, `vid_name = { "vid", "vidl1" }`, `vid_lite = { false, true }` (`:433-436`). Which of the two variants the Verdin board uses: **inferred** from the `ti,am62p51-dss` compatible named in `scripts/am62p-dss-regdump.sh`; not read from the board.

## 1. Which interrupt bits tidss enables

**read from source**, `tidss_irq.c:102-131` (`tidss_irq_install`) builds `tidss->irq_mask` once at probe:

| Event | In the mask? | Where |
| --- | --- | --- |
| VP SYNC_LOST, per CRTC | yes, always | `tidss_irq.c:119` |
| VP FRAME_DONE, per CRTC | yes, always | `tidss_irq.c:121` |
| Plane FIFO UNDERFLOW, per plane | yes, always, for every plane in `tidss->planes` | `tidss_irq.c:124-128` |
| VP VSYNC_EVEN and VSYNC_ODD | only while vblank is enabled on that CRTC | `tidss_irq.c:25-38` (enable), `:40-53` (disable) |
| Write-back and OCP error bits | not enabled | the mask is built only from the three lines above and the vblank pair |

The mask reaches the hardware through `dispc_set_irqenable` (`tidss_irq.c:18-23`, `tidss_dispc.c:1013-`), which for K3 (`DISPC_AM62P51` and `DISPC_AM62P52` are in the case list, `tidss_dispc.c:1017-1025`) calls `dispc_k3_set_irqenable` (`:954-993`). That function:

- clears the status of events about to be enabled (`:963`) and of events being disabled (`:988`);
- writes the raw per-VP enable (`DISPC_VP_IRQENABLE(i)`, `:967` via `dispc_k3_vp_set_irqenable` `:878-884`) and per-plane enable (`DISPC_VID_IRQENABLE(i)`, `:975` via `:894-900`);
- sets the top-level enable bit `BIT(i)` for VP `i` and `BIT(i + 4)` for plane `i` through `DISPC_IRQENABLE_SET` (`:969`, `:977`, `:983`), and the matching bits through `DISPC_IRQENABLE_CLR` (`:986`).

It is re-applied after a runtime resume: `dispc_runtime_resume` ends with `tidss_irq_resume` (`tidss_dispc.c:3018`, `tidss_irq.c:93-100`). **inferred**: the plane-underflow enable is therefore on from the moment the driver is bound, with no action by a test program.

## 2. How each event is reported

The handler is `tidss_irq_handler` (`tidss_irq.c:55-91`, registered with `request_irq` at `:110`). It reads and clears everything with `dispc_read_and_clear_irqstatus` (`:63`) and then dispatches on the packed word:

| Event | Handler branch | What happens | Message text | Ratelimited? |
| --- | --- | --- | --- | --- |
| VP SYNC_LOST | `tidss_irq.c:78-79` | `tidss_crtc_error_irq` (`tidss_crtc.c:80-86`): one log line, **no other action** | `CRTC%u SYNC LOST: (irq %llx)` with the VP number and the packed status word | yes, `dev_err_ratelimited` (`tidss_crtc.c:84`) |
| Plane FIFO underflow | `tidss_irq.c:82-88` | `tidss_plane_error_irq` (`tidss_plane.c:20-26`): one log line, **no other action** | `Plane%u underflow (irq %llx)` with the hardware plane id (0 = `vid`, 1 = `vidl1`) and the packed status word | yes, `dev_err_ratelimited` (`tidss_plane.c:24`) |
| VP FRAME_DONE | `tidss_irq.c:75-76` | `tidss_crtc_framedone_irq` (`tidss_crtc.c:73-78`): `complete(&framedone_completion)`; nothing is logged | none | not applicable |
| VP VSYNC even/odd | `tidss_irq.c:71-73` | `tidss_crtc_vblank_irq` (`tidss_crtc.c:64-71`): vblank and page-flip completion; nothing is logged | none | not applicable |

Details that matter for reading dmesg:

- **No recovery.** **read from source**: nothing in `tidss_irq.c`, `tidss_crtc.c` or `tidss_plane.c` resets the VP, restarts the plane or schedules work on SYNC_LOST or underflow; both functions only call `dev_err_ratelimited`. The only SYNC_LOST-related remedy in the driver is preventive: `tidss_crtc_atomic_disable` switches every layer off before it disables the VP "as a work-around" for the DSS reporting sync lost (`tidss_crtc.c:336-346`).
- **Ratelimit window.** **inferred** (kernel general knowledge; `ratelimit.h` was not read in this tree): `dev_err_ratelimited` uses the default ratelimit state, 10 messages per 5 s per call site, and prints a `... callbacks suppressed` line when it resumes. So the message count in dmesg is not the event count. SYNC_LOST and underflow have separate call sites and separate budgets.
- **The `(irq %llx)` value is the packed driver word, not a register value.** **read from source**, `tidss_irq.h:14-27` (layout comment) and `:34-58` (macros): VP `ch` events sit at `4 + 4*ch + bit` with FRAME_DONE bit 0, VSYNC_EVEN 1, VSYNC_ODD 2, SYNC_LOST 3; plane events sit after the four VP groups, `1*plane + bit` with FIFO_UNDERFLOW bit 0. With the layout comment's "plane0-3 at bits 20-23" (**read from source**; the value of `TIDSS_MAX_PORTS` in `tidss_drv.h` was not read, so the 20 is **inferred** from the comment), the words are:
  - VP0 SYNC_LOST `0x80`, VP1 SYNC_LOST `0x800`;
  - VP0 FRAME_DONE `0x10`, VP1 FRAME_DONE `0x100`;
  - plane 0 (`vid`) underflow `0x100000`, plane 1 (`vidl1`) underflow `0x200000`.
  The word is the whole status of that interrupt (all VPs and planes), so it can carry several bits at once. Do not decode it as a DISPC register.
- **The message does not say which events were dropped.** **read from source**: the status is cleared in the same call that reads it (`tidss_dispc.c:935`, via `dispc_k3_clear_irqstatus` `:903-922`), so a register read after the event usually sees the bit already cleared (the same race as in section 4 of [am62p-dss-irq-source.md](am62p-dss-irq-source.md)).
- **Other `dev_err` text on the same path** (not ratelimited): `Timeout waiting for framedone on crtc %d` (`tidss_crtc.c:350`), printed when the VP disable does not see FRAME_DONE within 500 ms (`:348-349`). It is a consequence of a stalled VP, not itself a SYNC_LOST report.
- **Debug-only text.** The scaling decisions are logged with `dev_dbg` and so are invisible unless dynamic debug is enabled: `"%s: %ux%u decim %ux%u -> %ux%u firinc %u.%03ux%u.%03u taps %u -> %ux%u\n"` (`tidss_dispc.c:1990-1998`), the limit failures `"%s: X-scaling factor %u/%u > %u\n"` (`:1920-1923`), `"... < 1/%u\n"` (`:1933-1937`), `"%s: Too wide input buffer %u > %u\n"` (`:1950-1952`), `"%s: Y-scaling factor ..."` (`:1971-1974`) and `"%s: Lite plane %u can't scale %ux%u!=%ux%u\n"` (`:2193-2197`). Whether the Torizon kernel has `CONFIG_DYNAMIC_DEBUG` is **not measured**.

## 3. Which register bits show the same events

Offsets are from `tidss_am65x_common_regs` (`tidss_dispc.c:116-127`, the table used at `:418`); the older page lists them with `v6.12` provenance, this tree gives the same numbers.

| Register (common region) | Offset | Bit meaning | Source |
| --- | --- | --- | --- |
| `DISPC_IRQSTATUS_RAW` | `0x28` | not used by the driver | `tidss_dispc.c:117` (offset); no reader found in the three files |
| `DISPC_IRQSTATUS` (top level) | `0x2c` | VP `n` at bit `n`; plane `m` at bit `4 + m` (same positions as the enable bits) | offset `:118`; enable positions `:969`, `:977`; cleared by writing back what was read, `:916-917` |
| `DISPC_IRQENABLE_SET` / `_CLR` | `0x30` / `0x40` | same bit positions | `:119-120`, `:983-986` |
| `DISPC_VID_IRQENABLE(m)` | `0x44 + 4*m` | bit 0 = FIFO underflow | `:121`; bit decoded in `dispc_vid_irq_from_raw`, `:700-708` |
| `DISPC_VID_IRQSTATUS(m)` | `0x58 + 4*m` | **bit 0 = FIFO underflow** of plane `m` (`m` = tidss hardware plane id: 0 = `vid`, 1 = `vidl1`) | `:122`, `:700-708`, read at `:854-860` |
| `DISPC_VP_IRQENABLE(n)` | `0x70 + 4*n` | bits 0, 1, 2, 4 as below | `:123`, `:668-697` |
| `DISPC_VP_IRQSTATUS(n)` | `0x7c + 4*n` | bit 0 FRAME_DONE; bit 1 VSYNC_EVEN; bit 2 VSYNC_ODD; **bit 4 SYNC_LOST** | `:124`, `dispc_vp_irq_from_raw` `:668-682`, read at `:838-844` |

Clearing: **read from source**, writing the raw mask clears (`dispc_k3_vp_write_irqstatus` `:846-852`, `dispc_k3_vid_write_irqstatus` `:862-868`, no read-modify-write); that it is write-1-to-clear in hardware stays **inferred**. A plain read does not clear (`:838-860`).

There is no VP-level underflow bit in the driver: underflow is per plane, in `DISPC_VID_IRQSTATUS(m)`, not in the VP register (`:700-708`). The two plane registers are in the `common` region, not in the plane's own `vid`/`vidl1` block, **inferred** from `DISPC_VID_IRQSTATUS(n)` being `REG(...) + n*4` with `REG` the common table (`tidss_dispc_regs.h:65-66`).

## 4. How a scaled plane is set up

All in `dispc_vid_calc_scaling` (`tidss_dispc.c:1866-2028`), called from `dispc_plane_check` (`:2169-2206`) at atomic check and from `dispc_plane_setup` (`:2251`) at commit.

**Limits**, AM62P51 table `tidss_dispc.c:397-413` (AM62P52 `:444-462`, same values): `in_width_max_5tap_rgb = 1280`, `in_width_max_3tap_rgb = 2560`, `in_width_max_5tap_yuv = 2560`, `in_width_max_3tap_yuv = 4096`, `upscale_limit = 16`, `downscale_limit_5tap = 4`, `downscale_limit_3tap = 2`, `xinc_max = 32` (the comment at `:454-460`: pixel inc is at most 255 and equals `1 + (xinc-1)*bpp`, bpp at most 8).

**Which planes can scale.** **read from source**: `vid_lite = { false, true }` (`:436`); a lite plane cannot scale (`dispc_plane_check` returns `-EINVAL`, `:2191-2199`) and `dispc_vid_calc_scaling` returns early for it (`:1903`); `DISPC_VID_SIZE` is not even written for it (`:2296`). So only hardware plane 0 (`vid`) can take the 16x, 40x and 64x pictures. Which DRM plane id that is on the board: **not read** (board session).

**Taps.** **read from source** (`:1906-1914`): the choice is made from the input width only, not from the scale ratio: if `in_w > in_width_max_5tap` the plane uses 3 taps and `downscale_limit = downscale_limit_3tap` (2), otherwise 5 taps and `downscale_limit = downscale_limit_5tap` (4). For RGB the threshold is 1280. The flag is written to `DISPC_VID_ATTRIBUTES` bit 21, commented "VERTICAL 5-TAPS" (`:2047-2049`); HORIZONTAL resize enable is bit 7 and VERTICAL resize enable bit 8 (`:2035-2041`); plane enable is bit 0 (`:2325`). The FIR increments go to `DISPC_VID_FIRH` (`0x5c`) and `DISPC_VID_FIRV` (`0x64`) (`:2069`, `:2076`; offsets `tidss_dispc_regs.h:114`, `:116`) and the coefficient set is chosen from the increment and the tap count by `tidss_get_scale_coefs` (`:2020-2025`; the coefficient tables were not read).

**Upscale limit.** The FIR increment is `0x200000 * in / out` (`dispc_calc_fir_inc`, `:1785-1788`). A factor is refused when `fir_inc < dispc_calc_fir_inc(1, 16)`, i.e. only when out/in is strictly above 16 (`:1919`, `:1970`). **inferred** from the comparison: exactly 16x passes, anything beyond fails at atomic check.

**Decimation** (`xinc`, `yinc`), **read from source**:

- If `fir_xinc >= dispc_calc_fir_inc(downscale_limit, 1)` (the ratio is at or above the tap limit), `xinc = ceil(ceil(in_w / crtc_w) / downscale_limit)` (`:1927-1930`); refused with `-EINVAL` when `xinc > 32` (`:1932-1939`). Then `in_w = src_w / xinc` (`:1941`) and the remaining ratio is recomputed from the reduced `in_w` (`:1964`).
- `while (in_w > in_width_max) { xinc++; in_w = src_w / xinc; }` shrinks a too-wide source further (`:1944-1947`), and `xinc > 32` again fails (`:1949-1954`).
- Vertical is the same formula with the same `downscale_limit` (`:1978-1985`), but **there is no `yinc_max` check**: `yinc` is never compared with 32. **inferred**: the vertical limit is whatever the hardware's row increment field holds, not checked by the driver.
- Arithmetic consequence, **inferred** from the formulas: the largest accepted horizontal downscale is `xinc_max * downscale_limit` = 128x with 5 taps (input width up to 1280 RGB) and 64x with 3 taps (wider input). The log line at `:1933-1937` prints exactly that bound. 64x with a 3-tap plane is at the edge: `xinc = 32`, no margin.
- Worked example, **inferred** (arithmetic on the formulas, not a measurement), RGB input of 1280x720: 40x down to 32x18 gives `xinc = 10`, `yinc = 10`, decimated input 128x72 and a remaining FIR ratio of exactly 4.0; 64x down to 20x11 (or 20x12) gives `xinc = 16` and `yinc = 16`, decimated 80x45 and a FIR ratio near 4. Input 1280 wide stays on 5 taps (not above 1280).

**Does vertical decimation skip lines? Yes, by address stepping.** **read from source**, `dispc_plane_setup`:

- `DISPC_VID_PIXEL_INC` is `pixinc(xinc, cpp)` = `1 + (xinc-1)*cpp` (`:2264-2269`, `pixinc` `:2156-2167`), so the fetch skips `xinc - 1` pixels between fetched pixels;
- `DISPC_VID_ROW_INC` is `pixinc(1 + yinc*fb_width - xinc*in_w, cpp)` (`:2271-2274`), so after each fetched row the address jumps over `yinc - 1` whole rows;
- `DISPC_VID_PICTURE_SIZE` is the decimated size `(in_w - 1) | ((in_h - 1) << 16)` (`:2260-2261`).

Nothing in the driver averages or filters the skipped pixels or rows before the FIR; **the FIR sees only every `xinc`-th pixel of every `yinc`-th line.** **inferred** (hardware behaviour of PIXEL_INC and ROW_INC was not read in the TRM, only the programming): at 40x (decimation 10 per axis) and 64x (16 per axis) the picture is a point sample of the source with the last factor 4 filtered, so fine detail, thin lines and sharp edges alias (moire, dropped one-pixel lines, shimmer between frames if the source changes). That is the expected picture-quality limit, not an error the DSS reports. At 16x up (no decimation, `xinc = yinc = 1`) the whole source is read through the FIR; that is **inferred** to be the clean case.

**Bandwidth effect.** **inferred**: decimation reads fewer pixels per frame, so 40x and 64x down lower the plane's memory bandwidth and underflow is less likely than at 1:1; 16x up reads each source pixel once per 16 output pixels horizontally but the plane still has to emit every output pixel, so the FIFO is fed slowly and drained at the pixel clock. Whether either underflows is **not measured**.

**FIFO thresholds** (what tidss sets to avoid underflow), **read from source** `dispc_k3_plane_init` (`:2397-2446`): per plane `thr_high = size - 1`, `thr_low = size/2` written to `DISPC_VID_BUF_THRESHOLD` (`:2419-2420`, `:2435-2436`), MFLAG thresholds `size*2/3` and `size/3` (`:2422-2423`, `:2437-2438`), PRELOAD `thr_low` (`:2440`), and `DISPC_VID_ATTRIBUTES` bit 19 cleared, comment "Prefech up to PRELOAD value" (`:2442-2444`). The K2G variant sets bit 19 instead (`:2392-2393`). `size` is read from `DISPC_VID_BUF_SIZE_STATUS` bits 15:0 (`:2328-2331`).

## 5. SYNC_LOST: what the driver does and does not do

- **read from source**: SYNC_LOST is enabled for every CRTC from probe (`tidss_irq.c:119`) and only logged (`tidss_crtc.c:80-86`). The VP is not stopped, restarted or reprogrammed. A display that shows a picture after a SYNC_LOST line is therefore consistent with the code; a display that stays dark is not caused by the handler.
- **read from source**: layers are disabled before the VP on a CRTC disable, with the comment that a left-over layer makes the DSS report sync lost when the plane pipeline moves to another VP (`tidss_crtc.c:336-346`). **inferred** (see also the i2097 note in [am62p-dss-irq-source.md](am62p-dss-irq-source.md)): a SYNC_LOST line right after a mode set or a disable is not evidence of a scaling problem.
- **inferred**: because of the enable at probe and the ratelimit, a SYNC_LOST during a scaled scene would show as one or a few `CRTC%u SYNC LOST` lines at the time of the commit, and a burst that persists would show about 10 lines per 5 s.

## 6. Cross-check against the repository scripts (read only)

`scripts/am62p-dss-regdump.sh` (130 lines) and `scripts/am62p-dss-regs.py` (344 lines) were read and not changed.

What they cover:

- `regdump.sh:112` reads `DISPC_VP_IRQSTATUS(n)` in the common region at `0x7c + 4n` (`OFF_COMMON_VP_IRQSTATUS`, `:47`), for n = 0 and 1; this equals `tidss_dispc.c:124` plus `n*4`.
- `regs.py:96-97` names the VP bits 0 FRAMEDONE, 1 VSYNC_EVEN, 2 VSYNC_ODD, 4 SYNC_LOST; this equals `tidss_dispc.c:668-682`.

What they do not cover (gaps for the board session, **read from source** of both scripts):

| Missing | Why it matters here | Where it lives |
| --- | --- | --- |
| `DISPC_VID_IRQSTATUS(m)` at common `0x58 + 4*m`, bit 0 (plane FIFO underflow) | the script reads no plane IRQ register at all, so a dump cannot show a plane underflow; the `--irq` output has only VP bits | `tidss_dispc.c:122`, `:700-708` |
| `DISPC_IRQSTATUS` top level (`0x2c`) with VP bits 0-1 and plane bits 4-5 | shows which block raised the interrupt | `tidss_dispc.c:118`, `:969`, `:977` |
| `DISPC_IRQSTATUS_RAW` (`0x28`) | the only register that may show a status for events whose enable bit is off; not used by the driver | `tidss_dispc.c:117` |
| `DISPC_VP_IRQENABLE(n)` (`0x70`+), `DISPC_VID_IRQENABLE(m)` (`0x44`+), `DISPC_IRQENABLE_SET` | to confirm that SYNC_LOST (VP bit 4) and underflow (VID bit 0) are enabled while tidss is bound | `tidss_dispc.c:121`, `:123`, `:119` |
| Plane scaling registers `DISPC_VID_FIRH`, `FIRV`, `PIXEL_INC`, `ROW_INC`, `PICTURE_SIZE`, `ATTRIBUTES` bits 7, 8, 21 | would show the xinc/yinc and tap choice the driver wrote; the script reads `ATTRIBUTES` (`regdump.sh:116`, offset `0x20`) as a whole word but `regs.py` does not decode bits 7, 8 and 21 (not checked here beyond the IRQ part) | `tidss_dispc_regs.h:104`, `:114`, `:116`, `:143`, `:144`, `:147` |

Bits the decoder does not name (the request for "any bit the decoder does not name"):

- `DISPC_VP_IRQSTATUS(n)` bits 3 and 5..31: `regs.py:96-97` prints them as `bit<N>`; the driver also ignores them (`tidss_dispc.c:668-682` decodes only 0, 1, 2, 4). The TRM meaning is **not read**.
- `DISPC_VID_IRQSTATUS(m)` bits 1..31 and bit 0 itself: not decoded and not read by the scripts; the driver decodes bit 0 only (`:700-708`).
- Top-level `DISPC_IRQSTATUS` bits other than `n` and `4 + m`: not read; the driver ignores them (`:969`, `:977`, `:916-917` clears all).
- Naming trap: `regdump.sh` labels the planes `VID0 = vidl1` and `VID1 = vid` (header, lines 22-25), while tidss's `hw_plane` is 0 = `vid`, 1 = `vidl1` (`tidss_dispc.c:434-436`). A plane IRQ register index `m` and the `Plane%u` in the kernel message use the tidss numbering.

## 7. Open points this study cannot close

- **not measured**: whether the Torizon kernel logs at all the lines above (log level, `CONFIG_DYNAMIC_DEBUG`), and the real ratelimit state.
- **not measured**: whether the AM62P DSS hardware raises FIFO underflow in `DISPC_VID_IRQSTATUS(m)` bit 0 at 40x and 64x, or SYNC_LOST on VP bit 4, with these commits. The source gives only where each would show.
- **not read**: AM62P TRM text for `DISPC_VID_IRQSTATUS`, `DISPC_VP_IRQSTATUS` and `DISPC_IRQSTATUS_RAW`, and for PIXEL_INC and ROW_INC; all bit and decimation meanings above are the Linux driver's reading of them.
- **not read**: `tidss_scale_coefs.c` (which coefficient set a 4.0 FIR ratio picks), `tidss_drv.h` (`TIDSS_MAX_PORTS`).

## 8. Where this tree differs from the older study

[am62p-dss-irq-source.md](am62p-dss-irq-source.md) section 4 (read from mainline `v6.12`, function names only) says `DSS_IRQ_PLANE_FIFO_UNDERFLOW` is **not** in the enable mask and that nothing handles it. In the Toradex 6.6.138 tree it **is** enabled (`tidss_irq.c:124-128`) and handled (`:82-88`), with the message `Plane%u underflow (irq %llx)` (`tidss_plane.c:24`). Which of the two is newer in mainline was not checked. **inferred**: for the Torizon kernel this page's reading applies; the older page's remark that a board session must enable the underflow in `DISPC_VID_IRQENABLE` does not apply while tidss is bound, and the status will usually be cleared by the kernel before a register read.

## What a board session should look for

Run with tidss bound on the A53 (the Linux sessions of plan #453). All patterns are **inferred** from the strings in sections 2 and 3; none was observed.

dmesg patterns (kernel text; the device-name prefix of the line is board specific and not given here). Capture before and after each commit, e.g. `dmesg | grep -E 'SYNC LOST|underflow|framedone'`:

| Pattern | Meaning |
| --- | --- |
| `CRTC[0-9]+ SYNC LOST: \(irq [0-9a-f]+\)` | VP SYNC_LOST (VP bit 4); the number is the hardware VP (0 = `vp1`, 1 = `vp2`). `irq 80` = VP0 alone, `irq 800` = VP1 alone, other values carry more bits |
| `Plane[0-9]+ underflow \(irq [0-9a-f]+\)` | plane FIFO underflow (VID bit 0); `Plane0` = `vid` (the only scalable plane), `Plane1` = `vidl1`. `irq 100000` / `irq 200000` = that plane alone |
| `Timeout waiting for framedone on crtc` | the VP did not finish its last frame within 500 ms on disable |
| `callbacks suppressed` | the ratelimit dropped lines; the counts are lower bounds |
| `tidss_irq_install failed` | the interrupt could not be requested at probe (no events at all) |

Count the matching lines and also note the time of the first one relative to the commit; lines at the instant of a mode set or disable belong to section 5 (disable work-around), not to scaling.

Register bits (read with `scripts/am62p-dss-regdump.sh` plus extra reads, since the script has gaps, section 6; a read does not clear, but tidss clears first, so expect zeros while tidss is bound and read both before and after if possible):

| Register (common region) | Look at |
| --- | --- |
| `DISPC_VP_IRQSTATUS(n)` at offset `0x7c + 4n` | bit 4 SYNC_LOST; bits 0-2 are FRAME_DONE and VSYNC and are normal; any of bits 3, 5..31 is unnamed (report the raw value) |
| `DISPC_VID_IRQSTATUS(m)` at offset `0x58 + 4m`, `m` = 0 for `vid` | bit 0 plane FIFO underflow; other bits unnamed |
| `DISPC_IRQSTATUS` at offset `0x2c` | bit 0 / 1 = VP 0 / 1 pending, bit 4 / 5 = plane `vid` / `vidl1` pending |
| `DISPC_IRQSTATUS_RAW` at offset `0x28` | the only value that may show events past the clear-on-read race; compare with the others |
| `DISPC_VP_IRQENABLE(n)` at `0x70 + 4n` and `DISPC_VID_IRQENABLE(m)` at `0x44 + 4m` | expect VP bits 0 and 4 (and 1, 2 with vblank) and VID bit 0 set, i.e. confirm section 1 on the hardware |
| `vid` block `DISPC_VID_ATTRIBUTES` (`0x20`) | bit 7 horizontal resize, bit 8 vertical resize, bit 21 five taps; expect bit 21 clear only if the source is wider than 1280 |
| `vid` block `DISPC_VID_FIRH` (`0x5c`), `FIRV` (`0x64`), `PIXEL_INC` (`0x210`), `ROW_INC` (`0x21c`), `PICTURE_SIZE` (`0x20c`) | compare with section 4: 40x down should show `PIXEL_INC = 1 + 9*cpp`, `PICTURE_SIZE` the decimated size, and FIR increments near `0x800000` (ratio 4.0 is `0x200000 * 4`) for the 1280x720 example; **inferred** values |

Reading the picture: at 40x and 64x down expect aliased, point-sampled content (section 4); judge it against that expectation with `scripts/camera-check.py`, and record SYNC_LOST/underflow lines as separate facts from the picture. If neither dmesg nor the registers show an event and the picture is stable, say so as **observed**; do not infer "no underflow" from a clean-looking image alone.

## Draft rows for the later fold-in (not applied)

These are text only; `docs/platform-capabilities.md`, `docs/open-issues.md` and the matrix are not edited by this item.

- platform-capabilities, scaling row: "AM62P tidss: only `vid` scales (`vidl1` is lite); 16x up accepted, down to 128x (5 taps, width <= 1280) or 64x (3 taps) by decimation `xinc` <= 32; vertical decimation skips lines (ROW_INC), no yinc check. Read from source, Toradex 6.6.138, commit `81fb03d37946`; observed: not measured."
- platform-capabilities, error reporting row: "`CRTC%u SYNC LOST: (irq %llx)` and `Plane%u underflow (irq %llx)`, both `dev_err_ratelimited`, log only, no recovery; both bits enabled from probe. Read from source."
- open-issues: "`scripts/am62p-dss-regdump.sh` does not read plane IRQ status (`DISPC_VID_IRQSTATUS`), the top-level status, RAW or any enable register; underflow cannot be seen in a register dump." Not applied.
