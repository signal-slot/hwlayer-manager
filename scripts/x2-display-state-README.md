# x2-display-state.sh

Read-only before/after display-state record for Armadillo-X2 board sessions
(Atmark Armadillo Base OS; podman containers, no display manager seen on
2026-11-28). Modelled on `am62p-state-snapshot.sh`. Run it on the board.

```sh
sh x2-display-state.sh snapshot before.txt
# ... board run ...
sh x2-display-state.sh snapshot after.txt
sh x2-display-state.sh compare before.txt after.txt   # exit 0 SAME, 1 DIFFERENT
```

## Record lines (sorted, one per line)

| prefix | content |
| --- | --- |
| `unit NAME active` | active units matching `display-manager\|weston\|gdm\|lightdm\|sddm\|seatd` |
| `container NAME STATE` | running podman containers: name and first word of the status (`Up`) |
| `dri /dev/dri/N COMM` | process name holding a DRI node (`fuser`, else a `/proc/*/fd` scan); pids are not recorded |
| `kernel REL`, `boot ID` | kernel release and boot id (a reboot shows as a difference) |
| `info uptime-seconds N` | informational; ignored by `compare` |

A missing tool is recorded as `unit systemctl unavailable`,
`container podman unavailable` or `dri unavailable`, so a record taken without
a tool differs from one taken with it.

`compare` prints `only-before: LINE` / `only-after: LINE` for each difference,
then `SAME` or `DIFFERENT`.

## Guarantees

- Only reads; never stops or starts anything; writes only the given FILE.
- The host name, IPs and serials are not recorded.
- `--root DIR` reads `/proc` and `/dev/dri` below DIR (for tests). Tools come
  from `PATH`.

Test: `sh scripts/x2-display-state.test.sh`.
