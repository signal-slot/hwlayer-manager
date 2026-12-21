# Evidence for docs/observed/ok3572-c-2026-12-12.md

Redacted raw outputs (`scripts/redact-board-log.sh`) of the read-only first
session on the OK3572-C, observed 2026-12-12. Page:
[`../ok3572-c-2026-12-12.md`](../ok3572-c-2026-12-12.md).

| File | What |
| --- | --- |
| `3ec4792b:docs/observed/ok3572-c-2026-12-12/sys.txt` | `/etc/os-release`, `uname -a` |
| `3ec4792b:docs/observed/ok3572-c-2026-12-12/config.txt` | selected `/proc/config.gz` keys |
| `3ec4792b:docs/observed/ok3572-c-2026-12-12/drm-sysfs.txt` | debugfs mount, `sw_sync` node, `/dev/dri`, card driver, connector `status`, `lsmod` |
| `3ec4792b:docs/observed/ok3572-c-2026-12-12/display.txt` | `display-guard.sh detect` and the display processes |
| `fence-caps.txt` | `drm-harness fence-caps` and its exit code |
| `3ec4792b:docs/observed/ok3572-c-2026-12-12/probe.txt` | the probe example, summary form, and its exit code |
| `3ec4792b:docs/observed/ok3572-c-2026-12-12/probe-raw.log` | the probe example with `--raw` (connectors, CRTCs, planes, properties) |
