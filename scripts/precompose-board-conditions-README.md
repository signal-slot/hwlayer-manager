# precompose-board-conditions.sh

Records and controls the CPU conditions around a `drm-harness precompose-bench`
run on a board. POSIX sh; runs under dash and busybox ash; uses only `cat`,
`printf`, `date`, `sleep`, `grep` and shell builtins.

    precompose-board-conditions.sh snapshot
    precompose-board-conditions.sh pin <cpu> <statefile>
    precompose-board-conditions.sh restore <statefile>
    precompose-board-conditions.sh sample <cpu> <interval-seconds> <outfile>

## What it reads

Under `/sys` (or `$PBC_SYSFS`, used by the self-test):

- `devices/system/cpu/cpufreq/policy*/`: `related_cpus`, `scaling_governor`,
  `scaling_available_governors`, `scaling_cur_freq`, `cpuinfo_cur_freq` (only if
  readable; it is often root-only), `scaling_min_freq`, `scaling_max_freq`.
- `class/thermal/thermal_zone*/`: `type`, `temp` (millidegrees C).
- `date -u`.

`snapshot` prints one `key=value` line each (`policy0.scaling_governor=...`,
`thermal_zone0.temp=...`); a file that cannot be read prints `NA`. It never reads
or prints the hostname, machine-id, serials or addresses.

## What it changes

Only `scaling_governor` of the one policy that covers `<cpu>`, and only with
`pin` and `restore`. `pin` first writes `policy=<dir>` and `governor=<current>`
to `<statefile>`, then writes `performance` if it is in
`scaling_available_governors` and the write takes effect. It prints
`PIN performance` or `PIN skipped <reason>` and exits 0 either way. `restore`
writes the saved governor back, reads it again and prints `RESTORE <gov> ok`, or
`RESTORE failed` with exit 1. Run `restore` after the bench even when `pin`
skipped (it is then a no-op that confirms the governor).

`sample` appends `<epoch> <cur_freq> <temp of every zone>` per interval to
`<outfile>` until killed (`NA` for a missing value). It writes nothing to sysfs.

## What it never touches

No frequency limits (`scaling_min/max_freq`, `scaling_setspeed`), no other
policy, no thermal trip points or cooling devices, no hotplug, no devfreq, no
file outside `<statefile>` and `<outfile>`.

## Test

`sh scripts/precompose-board-conditions.test.sh` builds a fake sysfs tree under
`${TMPDIR}`. The read-only cases need a non-root user (root ignores file modes)
and are skipped as root.
