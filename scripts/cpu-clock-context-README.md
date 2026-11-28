# cpu-clock-context.sh

Prints the CPU frequency governor, current CPU frequencies and SoC
temperatures as dated lines, to record next to a board run.

**These lines are context for a run, not metrics.** They are not figures of
SoW §10 and say nothing about M1, M2 or M3. They help explain CPU-time and
frame-timing figures (a `powersave` governor or a hot SoC changes them).
Each line is a single sample taken when the script runs, not an average.

## Usage

    sh scripts/cpu-clock-context.sh [--sysfs DIR]

`--sysfs DIR` replaces `/sys` (used by the test). Run it before and after a
run and keep both outputs with the raw logs.

## Output

    # date: 2026-11-28T12:00:00Z
    CONTEXT cpu0.governor=schedutil
    CONTEXT cpu0.cur_freq_kHz=1500000
    CONTEXT cpu0.min_freq_kHz=600000
    CONTEXT cpu0.max_freq_kHz=2400000
    CONTEXT thermal.cpu-thermal.temp_mC=48000

Sources, all read-only: `devices/system/cpu/cpu*/cpufreq/` files
`scaling_governor`, `scaling_cur_freq`, `cpuinfo_min_freq`,
`cpuinfo_max_freq`, and `class/thermal/thermal_zone*/` files `type` and
`temp`. A missing file gives `CONTEXT <key>=not available`; the exit status
is still 0. A zone without a `type` file is keyed by its directory name.
Nothing is written to sysfs, the governor is never changed, and no serial
number or host identity is read.

## Test

    sh scripts/cpu-clock-context.test.sh
