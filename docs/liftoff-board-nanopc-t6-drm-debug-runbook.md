# NanoPC-T6 (RK3588, VOP2): drm.debug capture-and-restore runbook for the L-d `EINVAL`

**This is a step list for a later board session. Nothing in it was run for this page** (host only, written 2026-12-15). It claims no result, no M1, M2 or M3 milestone, and is portability evidence only. Values quoted from earlier pages carry their own date and tag.

**Question the session answers.** Lead L-d ([`liftoff-harness-leads-status.md`](liftoff-harness-leads-status.md) row L-d): why does the kernel refuse the `TEST_ONLY` atomic commit of AFBC composition buffer on Cluster 33 (plane 33) plus four Esmart planes (57, 63, 69, 75) with `EINVAL` and no `dmesg` line? The refusal was seen on frames 14 and 34 of the AFBC comp run ([`liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md`](liftoff-board-nanopc-t6-2026-12-15-afbc-comp.md) §5, observed (nanopc-t6, 2026-12-15)). With `drm.debug` at `0` the kernel prints nothing for it, so the session raises the mask for the refused frames only and puts it back.

**Prior art reused.**
- [`rk3588-vop2-session-2026-12-14.md`](rk3588-vop2-session-2026-12-14.md) §2.2 already did this reversibly on this board: read `0`, wrote `0x16`, wrote `0` back and read `0`; the kernel console log level was 7, so the debug lines went to the log buffer only (observed 2026-12-14). Its excerpt shows the `[CRTC:81:video_port0] atomic driver check failed` / `failed: -22` pair for the five-plane refusal, and §2.3 reads the cause from source.
- [`rk3588-afbc-cursor-preflight-2026-12-14.md`](rk3588-afbc-cursor-preflight-2026-12-14.md) read `/sys/module/drm/parameters/debug` as `0` at start and end, never written, and shows debugfs is mounted and readable as uid 0 (observed (nanopc-t6, 2026-12-14)).
- The source of the refusal at the kernel version of the board is read in [`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md) and §2.3 of the session page above. The page `liftoff-vop2-afbc-five-plane-source.md` was not on the tip when this runbook was written, so it is not cited; add it if it has landed.

## 0. Rules for the session

- Board: the NanoPC-T6 that plan item `nanopc-t6-afbc-nosparse` holds, **only**. Not the second NanoPC-T6, not its console, power or KVM.
- Everything is `TEST_ONLY` (`scripts/liftoff-board-run.sh` sends `DRM_MODE_ATOMIC_TEST_ONLY` on every commit and runs under `scripts/display-guard.sh`). Nothing is committed to the display. No reboot, no module load, no kernel command-line change.
- The login comes from `BOARD_SSH` in the environment. Never write it, an address or a host name into an output; pass every fetched file through `scripts/redact-board-log.sh` and run `scripts/check-no-board-secrets.sh` on the artifact directory before committing.
- Run as root on the board (as the earlier pages did), so no `BOARD_SUDO`.

## 1. Debug mask (read from source)

`/sys/module/drm/parameters/debug` is a bitmask; each `DRM_UT_*` category is one bit, in enum order (read from source: `include/drm/drm_print.h` at stable tag `v6.18.55`, enum `drm_debug_category`, lines 101-141, fetched 2026-12-15):

| Bit | Mask | Category | Used for |
| --- | --- | --- | --- |
| 0 | `0x01` | `DRM_UT_CORE` | generic drm code |
| 1 | `0x02` | `DRM_UT_DRIVER` | vendor-specific driver part |
| 2 | `0x04` | `DRM_UT_KMS` | modesetting code |
| 3 | `0x08` | `DRM_UT_PRIME` | prime |
| 4 | `0x10` | `DRM_UT_ATOMIC` | atomic code (`drm_atomic_check_only`, zpos normalisation, helper check failures) |
| 5 | `0x20` | `DRM_UT_VBL` | vblank (very verbose) |
| 6 | `0x40` | `DRM_UT_STATE` | verbose atomic state dumps |
| 7 | `0x80` | `DRM_UT_LEASE` | lease |
| 8 | `0x100` | `DRM_UT_DP` | DP |
| 9 | `0x200` | `DRM_UT_DRMRES` | managed resources |

Mask for this session: **`0x16` = `DRIVER | KMS | ATOMIC`** (0x02 + 0x04 + 0x10 = 22). It logs the atomic check and the KMS plane/CRTC checks, and it is the value that worked on this board on 2026-12-14 (session page §2.2). If it shows nothing for the refused frame, do a second pass with `0x56` (add `STATE`, 0x40, which dumps the full atomic state of the request); do not add `VBL` (0x20), it floods the ring. Each pass restores before the next (§4, §6).

## 2. Variables and the restore, set up before anything is changed

The restore is a shell `trap` on the host, installed **before** the mask is written, so it also runs when a step fails, when a command is interrupted (Ctrl-C, `TERM`) or when the script exits for any reason. Put the steps in one script (kept in the artifact directory as `session.sh`, no login in it):

```sh
#!/bin/bash
set -u
: "${BOARD_SSH:?BOARD_SSH is not set}"          # never printed or stored
OUT=docs/liftoff-board-nanopc-t6-<DATE>-drm-debug   # artifact directory of the session page
MASK=${MASK:-0x16}
PARAM=/sys/module/drm/parameters/debug
mkdir -p "$OUT"
b() { ssh "$BOARD_SSH" -- "$1"; }

OLD=
restore() {                                     # idempotent; safe to call twice
    [ -n "$OLD" ] || return 0
    b "echo $OLD > $PARAM" 
    NOW=$(b "cat $PARAM" | tr -d '\r')
    echo "DRM-DEBUG-RESTORED want=$OLD read=$NOW" | tee -a "$OUT/debug-param.txt"
    [ "$NOW" = "$OLD" ] || echo "DRM-DEBUG-RESTORE-FAILED" | tee -a "$OUT/debug-param.txt"
}
trap 'restore' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP
```

Note that `read` returns the decimal text the kernel prints (the `0x16` written reads back as `22`); compare like with like: save `OLD` as the text read from the file and write that text back (`0` reads back as `0`). If the saved value is not `0`, the same text is written back unchanged, and the read-back must equal it.

**Second line of defence, board side.** If the ssh link itself dies, the host trap cannot reach the board. Before writing the mask, start a detached timer on the board that restores the saved value by itself after 15 minutes, and cancel it after the verified restore (§6):

```sh
b "nohup sh -c 'sleep 900; echo $OLD > $PARAM' >/dev/null 2>&1 & echo \$! > /tmp/drm-debug-restore.pid"
```

(The board path `/tmp/drm-debug-restore.pid` holds only a process id; remove it at the end.)

## 3. Read and record the current value (before any write)

```sh
OLD=$(b "cat $PARAM" | tr -d '\r')
echo "DRM-DEBUG-OLD $OLD" | tee "$OUT/debug-param.txt"
b "cat /proc/sys/kernel/printk" | tee -a "$OUT/debug-param.txt"   # console log level (first number)
b "uname -r; dmesg | wc -l"     | tee -a "$OUT/debug-param.txt"
```

Expected from earlier pages (not yet seen on this run): `0` (observed (nanopc-t6, 2026-12-14)); console level 7 and kernel `6.18.55-current-rockchip64` (observed (nanopc-t6, 2026-12-14/15)). Record whatever is read. **If `OLD` is empty (the read failed), stop: nothing was changed and nothing needs restoring.** If the console log level (first number of `printk`) is 8 or higher, the debug lines (level 7) would go to the console too; then do not proceed without lowering nothing: stop and report, because touching `printk` is outside this runbook.

## 4. Set the mask, mark the log

Only after §3 and after the board-side timer of §2 are in place:

```sh
b "echo $MASK > $PARAM"
echo "DRM-DEBUG-SET $(b "cat $PARAM" | tr -d '\r')" | tee -a "$OUT/debug-param.txt"
MARK="L-d-drm-debug-$(date -u +%Y%m%dT%H%M%SZ)"
b "echo $MARK > /dev/kmsg"                      # a marker line, not a clear
echo "mark $MARK" >> "$OUT/debug-param.txt"
```

Mark rather than clear: `dmesg -C` would destroy the board's earlier log (other pages cite its line counts). The marker line is the cut: everything after it belongs to this run. Record `b "dmesg | wc -l"` right after the marker, for the page. The ring can wrap (it did on 2026-12-14, session page §2.2), so the capture of §6 must follow the run closely, and the run is kept small (§5).

## 5. Run only the refused frames, `TEST_ONLY`

Frames 14 (`combo-5-layers`) and 34 (`combo-8-layers-beyond-planes`) are the ones whose libliftoff trials add Esmart 57 next to Cluster 33 and Esmart 63, 69, 75 (afbc-comp page §5, observed (nanopc-t6, 2026-12-15)). Make a trimmed frame copy on the host, as the afbc-comp page did for its verbose run (`verbose-afbc/`): the header, both directives and the topology and buffers of the composition copy, then frame 14 and frame 34 unchanged with their comments. The frame variant to use is the one the board item runs: `scripts/liftoff-frame-variant.sh --comp --comp-modifier <MODIFIER>` on `tools/liftoff-crosscheck/frames/board/nanopc-t6-rk3588.xcheck`, with the modifier that has no SPARSE bit for the rerun, or `0x0800000000000041` to reproduce 2026-12-15. On the 2026-12-15 copy the header is lines 1-306, frame 14 is lines 379-386 and frame 34 is lines 497-507; **those line numbers are for that copy only: re-derive them for the new copy** (`grep -n` the frame names) and check the trimmed file lists exactly two frames. Keep the name `<…>-f14-f34.xcheck` in `$OUT`.

Run it under the guard with the runner; the runner calls `scripts/display-guard.sh` itself (stop before, restore after), and prints `restore: ok` and `run: ok` on success:

```sh
BOARD_SSH="$BOARD_SSH" scripts/liftoff-board-run.sh \
    --bin-dir "$BIN" --frames "$OUT/<…>-f14-f34.xcheck" \
    --device /dev/dri/card0 --iterations 1 --out "$OUT/run-f14-f34" \
    > "$OUT/script-stdout.txt" 2> "$OUT/script-stderr.txt"
echo $? > "$OUT/script-exit.txt"
```

`--iterations 1` keeps the number of refused commits, and so the log volume, small (the runner's timing loop is not needed here; the 2026-12-15 runs used 100). Add `--display-unit NAME` only if the pre-run state shows an active display unit (it showed none on 2026-12-15). If the runner exits non-zero the failure path below still applies: capture and restore both run.

## 6. Capture, restore, verify

Capture first, restore second, so the capture is not lost when the restore fails, and capture even after a failed run:

```sh
b "dmesg" > "$OUT/dmesg-full.raw" 2>&1
sh scripts/redact-board-log.sh < "$OUT/dmesg-full.raw" > "$OUT/dmesg-full.txt" && rm "$OUT/dmesg-full.raw"
# the part after the marker
awk -v m="$MARK" 'f{print} index($0,m){f=1}' "$OUT/dmesg-full.txt" > "$OUT/dmesg-after-mark.txt"
wc -l < "$OUT/dmesg-after-mark.txt" | tee -a "$OUT/debug-param.txt"

# RESTORE AND VERIFY (explicit step; the EXIT trap repeats it if anything above failed)
restore
b "kill \$(cat /tmp/drm-debug-restore.pid) 2>/dev/null; rm -f /tmp/drm-debug-restore.pid"
b "cat $PARAM"      # must equal OLD
```

**Verify:** the line `DRM-DEBUG-RESTORED want=<OLD> read=<same>` must be in `debug-param.txt`, with no `DRM-DEBUG-RESTORE-FAILED` line. A mismatch is a failed session: retry the write once by hand, read it back again, and say in the page that the restore needed a second try. Also record the runner's `restore: ok` and the display-guard line (`DISPLAY-GUARD none` or `restored <unit> active`), and a final `b "systemctl is-active getty@tty1"` plus `fuser /dev/dri/*` (no process), as the earlier pages' `display-restore.txt` did.

**Failure path.** If any step from §4 on fails (ssh error, runner non-zero, missing `dmesg`, Ctrl-C), the `EXIT` trap runs `restore`, which writes `OLD` back and reads it back. If the host process is killed hard (`KILL`) or the link is down, the board-side timer of §2 restores after 15 minutes at the latest; in that case reconnect, read the parameter and write it down. A session that cannot show `OLD` read back is not finished: report it as open on the page.

## 7. What to grep for in the capture

Run on `dmesg-after-mark.txt` (nothing below was seen on this run; the shape is from the 2026-12-14 excerpt, observed 2026-12-14, and from the source pages):

| Grep | Meaning |
| --- | --- |
| `drm_atomic_check_only` | start of each request (`checking <ptr>`) and its end (`atomic driver check for <ptr> failed: -22`) |
| `normalized zpos` | the planes the request put on the CRTC, with zpos 0..N; count them: five active planes is the refused shape |
| `atomic driver check failed` | helper-level failure; `[PLANE:<id>:<name>]` would mean a plane check refused, `[CRTC:81:video_port0]` means the CRTC check refused (session page §2.2-2.3: the CRTC line, no plane line) |
| `failed: -22` | the `-EINVAL` returned to userspace |
| `PLANE:33`, `Cluster0-win0`, `Esmart` | which windows are in the refused request (names in the session page §1) |
| `vop2`, `rockchip`, `afbc` (case-insensitive) | any VOP2 driver line; on 2026-12-14 none named a reason, because the layer-count check prints nothing (read from source, session page §2.3) |
| `modifier`, `format` | plane-level format/modifier rejections (these would come from `atomic_check` of one plane, with a `[PLANE:` failure line) |

Compare the two frames' request against the same call for a request that passes (an earlier frame of the same file, if the capture holds one; with only frames 14 and 34 there is none, so the accepted trials of libliftoff's own search appear in the same capture as `checking` lines without a `failed` line). The read-from-source expectation to compare against is [`rk3588-vop2-afbc-source-2026-12-14.md`](rk3588-vop2-afbc-source-2026-12-14.md) and session page §2.3: `vop2_crtc_atomic_check` refuses when `nplanes > vp->nlayers` and prints nothing for it. If the capture shows the `[CRTC:81:video_port0]` pair and no `[PLANE:` line, that matches the layer-budget reading (inferred, as on 2026-12-14); if it shows a `[PLANE:` failure instead, the cause is in that plane's check, and the page says so.

## 8. Page checklist for the board session

The session page `docs/liftoff-board-nanopc-t6-<date>.md` states: the old value read, the mask written and read back, the marker, the frame file and modifier used, the runner's `run: ok` / `restore: ok` lines and exit code, the matching lines of §7 (quoted, pointers replaced by `<ptr>`), the restored value read back, and, tagged as such, what is observed, what is read from source and what is inferred. No M1, M2 or M3 claim. No address, host name or farm identifier in the page or in `$OUT`.
