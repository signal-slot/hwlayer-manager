# Evidence: Q7 kill -9 during a galcore display hold, Armadillo-X2, 2026-12-24

Raw board outputs of [`../kill-recovery-armadillo-x2-2026-12-24.md`](../kill-recovery-armadillo-x2-2026-12-24.md),
passed through `scripts/redact-board-log.sh`. The board's work directory is shown as `<dir>`, the
display-guard state file as `/tmp/<state>`. `kill-run.sh` is the board-side helper that was run.
`build.txt`, `orphan-release.txt` and this file were written on the task machine. The KVM stills in
`kvm/` were stripped with `scripts/strip-photo-meta.py` (`--check`: `CLEAN`). Stills of the fbcon
console are not committed (it shows the board's boot log).
