# Evidence: Q7 kill -9 during a galcore display hold, i.MX 8M Nano EVK, 2026-12-25

Raw board outputs of [`../kill-recovery-imx8m-nano-evk-2026-12-25.md`](../kill-recovery-imx8m-nano-evk-2026-12-25.md),
observed 2026-12-25, passed through `scripts/redact-board-log.sh` (no change). The board's work
directory is shown as `<dir>`, the display-guard state file as `/tmp/<state>`, the boot id as its
first 8 hex digits, the per-boot systemd directories in the `/tmp` listings as
`systemd-private-<boot>-...-<rand>`, and the `dma_addr=` / `vaddr=` values of the debugfs
framebuffer dumps as `<addr>`. `kill-run.sh` is the board-side helper that was run (adapted from
`../kill-recovery-armadillo-x2-2026-12-24/kill-run.sh`). `build.txt`, `orphan-release.txt` and this
file were written on the task machine. No screen stills: the KVM was not leased (screen not watched).
Portability evidence only, never M1-M3.
