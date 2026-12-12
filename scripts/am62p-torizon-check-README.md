# am62p-torizon-check

`am62p-torizon-check.sh` checks over ssh, read-only, that a Verdin AM62P is
running Torizon. Run it at the end of a board session to confirm the board is
back on its Torizon boot chain, and put the output in
`docs/m3-am62p-report.md`.

```sh
AM62P_SSH_DEST=<destination from the lease> sh scripts/am62p-torizon-check.sh
sh scripts/am62p-torizon-check.sh <destination>
```

Reboot proof: read `/proc/sys/kernel/random/boot_id` on the board before the
run, then pass it afterwards:

```sh
sh scripts/am62p-torizon-check.sh --boot-id-before <boot_id read before> <destination>
```

The check always prints `BOOT_ID` and `PROC_UPTIME` (seconds since boot, from
`/proc/uptime`; busybox-safe, no `uptime -s`). With `--boot-id-before`, an
equal boot id gives `TORIZON NOT-UP same boot id, no reboot happened` (exit
1), and an unreadable one `TORIZON NOT-UP boot id unreadable`. A different id
leaves the verdict to the usual checks. The id is compared on the host and
never sent to the board. Without the option, output and verdicts are as
before, plus the two lines. Quote `PROC_UPTIME` in the report next to the
two ids: a small value confirms a fresh boot.

The destination comes from the lease (argument or `AM62P_SSH_DEST`); it is
never stored in a file and never printed. `SSH` overrides the ssh command
(default `ssh`; the script adds `-o BatchMode=yes -o ConnectTimeout=10`).

One ssh connection runs only read-only commands: `date -u`, the ID, NAME,
VERSION_ID, PRETTY_NAME and VARIANT fields of `/etc/os-release`, `uname -r`,
`uptime`, `ostree admin status` (if present), `systemctl is-system-running`
and the name, state and firmware of each `/sys/class/remoteproc/remoteproc*`.
It writes nothing on the board and needs no root.

Output is `KEY value` lines (`DATE`, `OS_*`, `KERNEL`, `UPTIME`, `OSTREE`,
`SYSTEMD`, `REMOTEPROC`), then exactly one verdict line:

- `TORIZON UP`: os-release names Torizon and systemd reports `running` or
  `degraded`. Exit status 0.
- `TORIZON NOT-UP <reason>`: anything else (ssh failure, other OS, system
  still starting, incomplete answer). Exit status 1; 2 for a usage error.

A remote line that starts with `TORIZON ` is shown as `REMOTE-TORIZON ...`,
so only the script's own line starts with `TORIZON `. IPv4, IPv6 and MAC
addresses in remote lines are replaced by `<ip>`, `<ip6>` and `<mac>`, and host
names by `<redacted>`. Host names are recognised by shape: the word after
`host`/`hostname`, `user@host`, dotted names with an alphabetic last label,
and names ending in a dash and four or more digits. The `DATE`, `KERNEL`,
`BOOT_ID` and `PROC_UPTIME` lines are exempt from the host-name rules (the
boot id must stay comparable). Lines mentioning a serial number are removed.
A bare host name with no such shape (for example `box7` without a `host`
word before it) cannot be recognised and is not redacted; the remote
commands themselves print no host name.

## Test

```sh
sh scripts/am62p-torizon-check.test.sh
sh scripts/am62p-torizon-check-fake-ssh.test.sh
sh scripts/am62p-torizon-check-extra.test.sh
```

The test uses a fake ssh and covers the UP and degraded cases, a non-Torizon
os-release, a failing ssh, a missing destination, scrubbing, and that the
destination never appears in the output. `scripts/check-all.sh` has an
explicit list of script tests and does not pick this one up; run it by hand.
