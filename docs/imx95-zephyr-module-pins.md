# Zephyr v4.5.0 module pins for the i.MX95 M7 apps

Date of reading: 2026-11-30.

The i.MX95 M7 apps are built against upstream Zephyr v4.5.0. `scripts/prepare-zephyr.sh` fetches
only the modules in its `WEST_MODULES` list (`cmsis cmsis_6 hal_nxp open-amp libmetal`, as printed
by `sh scripts/prepare-zephyr.sh --print-modules`). This table records the revision that Zephyr's
own `west.yml` fixes for each of them.

Source: `west.yml` at the `v4.5.0` tag, read on 2026-11-30 from
<https://raw.githubusercontent.com/zephyrproject-rtos/zephyr/v4.5.0/west.yml>
(read from source). The manifest's default remote is `upstream` with
`url-base: https://github.com/zephyrproject-rtos`, so a project's URL is `url-base` plus its
`repo-path`, or plus its `name` when `repo-path` is absent.

| Module | Revision | Remote URL | Source |
| --- | --- | --- | --- |
| cmsis | `512cc7e895e8491696b61f7ba8066b4a182569b8` | https://github.com/zephyrproject-rtos/cmsis | read from source: `west.yml` at v4.5.0, project `cmsis`, path `modules/hal/cmsis` (2026-11-30) |
| cmsis_6 | `1c1840af7a7e757d6e2fec3ddb0e5ce0dfcc93c8` | https://github.com/zephyrproject-rtos/CMSIS_6 | read from source: `west.yml` at v4.5.0, project `cmsis_6` with `repo-path: CMSIS_6`, path `modules/hal/cmsis_6` (2026-11-30) |
| hal_nxp | `a8b437ef366ff9a6f9bee3377dc189c4d2623f5b` | https://github.com/zephyrproject-rtos/hal_nxp | read from source: `west.yml` at v4.5.0, project `hal_nxp`, path `modules/hal/nxp` (2026-11-30) |
| open-amp | `01032a8a7bdfdd541686f5dfa3671e602b9fcbff` | https://github.com/zephyrproject-rtos/open-amp | read from source: `west.yml` at v4.5.0, project `open-amp`, path `modules/lib/open-amp` (2026-11-30) |
| libmetal | `77237e9748212796a8f93a33689ce935fb9c81c2` | https://github.com/zephyrproject-rtos/libmetal | read from source: `west.yml` at v4.5.0, project `libmetal`, path `modules/hal/libmetal` (2026-11-30) |

Notes:

- These are the manifest's pins. This file does not claim that a given workspace on a build host
  is at these revisions; `west update` with the Zephyr tag checked out produces them.
- Whether each module is needed by a given app is not read here; the list is `WEST_MODULES` as it
  stands in `scripts/prepare-zephyr.sh`.
