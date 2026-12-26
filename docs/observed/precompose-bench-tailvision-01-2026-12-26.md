# precompose-bench on the tailvision unit 01 (Sophgo SG2002, riscv64 C906), observed 2026-12-26

Tags: **observed 2026-12-26**, **inferred**, **not measured**.

**A CPU blend is not hardware composition and never counts toward M1, M2 or M3.**

## Probe

| Item | Value | Tag |
| --- | --- | --- |
| Board date | Sat Dec 26 18:22 UTC 2026 | observed 2026-12-26 |
| Kernel | Linux 5.10.4 PREEMPT, riscv64 | observed 2026-12-26 |
| Devicetree compatible | `cvitek,cv181x` | observed 2026-12-26 |
| /dev/dri | does not exist | observed 2026-12-26 |
| /sys/class/drm | does not exist (no DRM card, so no connector status) | observed 2026-12-26 |
| DRM output | none | observed 2026-12-26 |

The unit is a camera/observation device; this kernel has no DRM driver, so
`drm-harness` has nothing to open. No cross toolchain was built and nothing
was copied to or changed on the board.

## Session

| Item | Value | Tag |
| --- | --- | --- |
| cpufreq governor | not measured: the snapshot shows no cpufreq policy | observed 2026-12-26 |
| Clock | not measured | not measured |
| SoC temperature | 62.6 °C (thermal_zone0, soc_thermal_0), one read-only snapshot before the probe ended | observed 2026-12-26 |
| Dumb-buffer mapping attribute | not measured, no DRM output | not measured |

## Results

Table 1: precompose-bench (blend, heap, shadow): not measured, no DRM output.

| overlay | blend ns/px | heap ns/px | shadow ns/px |
| --- | --- | --- | --- |
| none | not measured | not measured | not measured |

precompose-bench (blend, heap, shadow): not measured, no DRM output. Whether
a shadow buffer plus copy beats the mapped blend on this SoC stays open
(not measured); the board could only be benched with a framebuffer or DRM
driver, which this kernel lacks (inferred from the missing /sys/class/drm).
