# cpu-governor-pin.sh

Board-side POSIX sh script that records, pins and always restores the cpufreq
governor around a timing run. It complements the read-only
`cpu-clock-context.sh`. Self-test: `sh scripts/cpu-governor-pin.test.sh`
(fake sysfs tree under `$TMPDIR`).

```
cpu-governor-pin.sh [--sysfs DIR] record
cpu-governor-pin.sh [--sysfs DIR] pin [--governor G] --state FILE
cpu-governor-pin.sh [--sysfs DIR] restore --state FILE
cpu-governor-pin.sh [--sysfs DIR] run [--governor G] --state FILE -- CMD...
```

`DIR` defaults to `/sys`; G defaults to `performance`. `GOVERNOR_SUDO`
(for example `sudo -n`) is prefixed to the `tee` used for every write.

- `record`: per `policy*` prints `GOVERNOR policyN.<key>=<value>` for governor,
  available_governors, min/max/cur freq, cpuinfo min/max and affected_cpus
  (`not available` for a missing file).
- `pin`: saves every policy's governor and min/max to FILE first, then writes G
  to each policy, only if G is in `scaling_available_governors` and the file is
  writable. Otherwise nothing is changed and `PIN not-allowed policyN: <reason>`
  is printed (exit 0, the state file is still valid for `restore`). After each
  write it reads back: `PIN ok policyN=G` or `PIN fail ...` (exit 1, policies
  already written are rolled back).
- `restore`: writes back the saved governor and min/max and reads back:
  `RESTORE ok`, or `RESTORE FAIL <detail>` with a non-zero exit.
- `run`: pin, run CMD, restore from a trap on EXIT, INT, TERM and HUP. The
  restore also runs when CMD fails; the exit status is CMD's (143, 130, 129 for
  TERM, INT, HUP).

The output starts with `# date: <ISO8601>`. These lines are run context, not
metrics: they say what the board was set to during a run and must not be used
as a speed or advantage claim. No serial number or host identity is read.
