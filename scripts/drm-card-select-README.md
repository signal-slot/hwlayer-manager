# drm-card-select

`drm-card-select.sh` prints the `/dev/dri/cardN` path of a DRM card chosen by
its driver or by its `by-path` link. Board runs (for example the
Armadillo-X2) use it instead of a fixed `card1`: the card number depends on
probe order and changes between boots.

```sh
sh scripts/drm-card-select.sh --by-path platform-display-subsystem-card
sh scripts/drm-card-select.sh --driver imx-lcdifv3
card=$(sh scripts/drm-card-select.sh --by-path platform-display-subsystem-card) || exit 1
```

Exactly one of the two selectors is required.

- `--by-path NAME`: resolve `/dev/dri/by-path/NAME`; it must be a link to a
  `cardN` node that exists. This is the preferred selector on the X2 (the DRM
  name there is `imx-drm`; the platform device is bound to `imx-lcdifv3`).
- `--driver NAME`: match the basename of the
  `/sys/class/drm/cardN/device/driver` link or, if there is no link, the
  `DRIVER=` line of `/sys/class/drm/cardN/device/uevent`. This is the kernel
  driver bound to the platform device, not the DRM name. Connector entries
  (`cardN-<connector>`) are ignored.
- `--sysfs ROOT`, `--dev ROOT`: replace `/sys` and `/dev` (for the tests).

Exit status: 0 one match (path on stdout), 1 none, 3 more than one (message on
stderr; use `--by-path` instead), 2 usage error.

It only reads and needs POSIX sh, `readlink`, `basename` and `sed`, so it runs
on busybox. Test: `sh scripts/drm-card-select.test.sh` (fake sysfs and dev
trees under `mktemp -d`). `check-all.sh` runs it with the other `*.test.sh`.
