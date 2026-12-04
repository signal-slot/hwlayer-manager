# STM32MP257F-DK (LTDC): CRC session, 2026-11-30 (not run: write not approved)

This session was meant to use the DRM debugfs CRC of the LTDC CRTC as a
pixel check that needs no picture. The cases were Q1, Q6 on planes 34, 42
and 49, NV12 on plane 42 and plane-34 scaling, following
[stm32mp257-ltdc-crc-runbook.md](stm32mp257-ltdc-crc-runbook.md). It is
portability evidence only. It counts toward neither M1, M2 nor M3.

**No CRC was read and no case was run.** The read-only precondition check C0
passed. The run then stopped at the runbook's debugfs gate, open row O1. A
CRC readout needs one write of `auto` to `crc/control`, and opening
`crc/data` turns the LTDC CRC on. The runbook (section 0), the CRC note
([stm32mp257-ltdc-crc-source.md](stm32mp257-ltdc-crc-source.md), "Possible
board use") and the session C runbook ("no debugfs write") all need the
owner's approval before that write. No approval was on record for this run.
Weston was not stopped and nothing was copied to the board.

## Tags, clock and conditions

- Tags: `observed 2026-11-30` means seen in this session. `inferred` means
  reasoned from other notes.
- Times are host UTC (`date -u`). The board clock is not NTP-synchronised. At
  host 2026-11-30 07:41:51 UTC the board read `Sun Nov 29 21:14:05 UTC 2026`,
  about 10 h 28 min behind (observed 2026-11-30). The board clock is not used.
- Access: ssh only, read commands only. The console and the KVM were not
  used. `crc/control` was not written, `crc/data` was not opened, debugfs was
  not mounted (it was already mounted), and no board configuration was
  changed.
- Repository commit: `f2d7749bb08d6c6978bbe1a2caa9f5f415229a49`.

## C0, precondition check (observed 2026-11-30, host 07:41:51 UTC)

The command (`<board>` is the ssh target):

```sh
ssh <board> -- 'id -u; uname -r; mount | grep -c debugfs; ls /sys/kernel/debug/dri/;
  ls -l /sys/kernel/debug/dri/*/crtc-*/crc/; wc -c < /sys/kernel/debug/dri/0/crtc-0/crc/control;
  systemctl is-active weston-graphical-session seatd-weston; date -u'
```

Output:

```
0
6.6.129
1
0
total 0
-rw-r--r-- 1 root root 0 Jan  3  2000 control
-r--r--r-- 1 root root 0 Jan  3  2000 data
0
active
active
Sun Nov 29 21:14:05 UTC 2026
```

| Check | Result | Tag |
| --- | --- | --- |
| uid 0 | yes | observed 2026-11-30 |
| Kernel | `6.6.129`, the same as the CRC probe of 2026-11-28 ([docs/platform-capabilities.md (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc)) | observed 2026-11-30 |
| debugfs mounted | yes (1 mount line) | observed 2026-11-30 |
| `dri/` entries | only `0`. The probe of 2026-11-28 also listed `HDMI-A-1` at this level; this session did not look into the difference | observed 2026-11-30 |
| `crtc-0/crc/control` and `crtc-0/crc/data` | both present; `control` reads 0 bytes | observed 2026-11-30 |
| `caps.crc` set | yes, because the files exist only when both CRC hooks are registered (CRC note, section 4) | inferred |
| Weston and seatd before and after | `active`, `active` (never stopped) | observed 2026-11-30 |

So C0 shows that the CRC files are **usable as far as a read-only check can
tell**. Whether they deliver stable values was not tested, because that needs
the write.

## Verdict per case (2026-11-30)

| Case | Runbook section | Readings | Verdict |
| --- | --- | --- | --- |
| Q1c twoplane default (control) | 2 | none | not run: O1 approval absent |
| Q1a twoplane `--swap-z`, normal and swapped phase | 2 | none | not run: O1 approval absent |
| Q1b twoplane `--plane-alpha 32768` | 2 | none | not run: O1 approval absent |
| Q6 plane 34: `rotation=180`, `reflect-x` | 3 | none | not run: O1 approval absent |
| Q6 plane 42: `reflect-x`, `reflect-y`, `reflect-x+reflect-y` | 3 | none | not run: O1 approval absent |
| Q6 plane 49: `reflect-x`, `reflect-y` | 3 | none | not run: O1 approval absent |
| NV12 on plane 42, per COLOR_ENCODING and COLOR_RANGE | 4 | none; property values not read | not run: O1 approval absent |
| Plane-34 scaling (`src=960x540` and `1280x720` against unscaled) | 5 | none | not run: O1 approval absent |

**Limit, even once the run is done.** A CRC can only show that two outputs are
"the same as" or "differ from" each other. It never shows a colour, an
orientation without a reference, the NV12 matrix, or the scaler's quality.
This file makes no colour or picture claim (inferred, CRC note section 5).

## What a resumed run needs

- The owner's yes or no on O1: one write of `auto` to
  `/sys/kernel/debug/dri/0/crtc-0/crc/control` and opening `crc/data`, inside
  the Weston-stopped window. Closing `crc/data` calls `set_crc_source(NULL)`,
  which switches the CRC off again (read from source, CRC note section 2).
  The stored source string `auto` stays in the DRM core until it is
  overwritten (inferred from the same section).
- With a yes, start at runbook section 1 (C0 has already passed on this kernel)
  and write a new dated session file.

## Related

- [stm32mp257-ltdc-crc-runbook.md](stm32mp257-ltdc-crc-runbook.md)
- [stm32mp257-ltdc-crc-source.md](stm32mp257-ltdc-crc-source.md)
- [docs/platform-capabilities.md (STM32MP257 section)](platform-capabilities.md#stm32mp257-ltdc)
- [stm32mp257-session-c-runbook.md](stm32mp257-session-c-runbook.md)
- [stm32mp257-ltdc-session-d-2026-11-30.md](stm32mp257-ltdc-session-d-2026-11-30.md)
