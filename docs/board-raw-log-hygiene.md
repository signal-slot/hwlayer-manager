# Raw board logs: what carries addresses, host names or serials

Evidence tag: **read from source** for the two checker descriptions (read
from `scripts/check-no-board-secrets.sh` and `scripts/check-no-farm-ids.sh`
at commit d0eab38) and **inferred** for the per-output lists (from how the
usual Linux tools print; no board was queried for this page).
Written 2026-11-29.

This page says nothing about M1, M2 or M3. It concerns only the non-milestone
board figures of SoW §10 (open issue X-04) and the raw logs a metrics session
commits under `docs/observed/<soc>-metrics-<date>/`.

Project rule: no board addresses, host names, serials, UART paths or
credentials in any file or commit. Every value below is written as a
placeholder (`<host>`, `<ip>`, `<mac>`, `<serial>`, `<tty>`); never paste a
real one into this page or into an example.

## What the two checks catch (read from source)

### `scripts/check-no-board-secrets.sh`

Scans only the **added lines** of `git diff BASE...HEAD` and every line of the
commit messages in `BASE..HEAD`. Existing content is not scanned. Excluded
paths: itself, its test, `check-no-farm-ids.sh` and `scripts/testdata/`.
A line containing the marker `secrets-ok` is ignored.

| kind | what matches |
|---|---|
| ipv4 | any dotted quad. Lines containing the loopback or unspecified address are skipped **as a whole line**; `Cargo.lock` and `vendor/` are skipped |
| tty | a tty device node under the device directory, and the serial by-id directory. A name followed directly by `<`, `$` or `{` is a placeholder and passes; the rpmsg tty node passes |
| mac | six hex pairs with one separator, `:` or `-` |
| serial | the word serial (also "serial number", "serial_no") followed within four non-alphanumeric characters by exactly 8 digits that end the token |
| hostname | the Toradex default form `<family>-<soc>-<8 digits>` for verdin, colibri, apalis, aquila, smarc |
| user@host | `<user>@<host>` with a host starting with a letter, minus a list of benign shapes (placeholders, mode strings such as `WxH@Hz`, hex pins, a few public mailing-list domains) |
| ssh-key | a PEM private-key header |
| secret | `password`, `passwd`, `token`, `secret` or `api_key`, then `=`, then a value not starting with `$`, `<` or `{` |

It also has an opt-in `--c7` mode that greps added lines of chosen paths for
dotted quads, tty device paths, `password` and `@<domain>.`.

### `scripts/check-no-farm-ids.sh`

Scans **every tracked file** (`git grep -I`, so text only) except itself,
`Cargo.lock` and `scripts/testdata`. It reports a match unless an allowlist
entry blanks it and nothing else matches on the rest of the line.

| kind | what matches |
|---|---|
| IPv4 | dotted quad. Allowlisted: loopback and unspecified, the three RFC 5737 documentation ranges, a few version strings that look like addresses |
| .ts.net | any `<name>.ts.net` |
| serial/UART path | the ttyUSB and ttyACM device nodes under the device directory (with a number or any non-placeholder suffix), and the serial by-id and by-path directories. Placeholders `<n>`, `$N`, `${N}` pass |
| user@host ssh target | `ssh ... <user>@<host>`, or any `<user>@<name>.<tld>` outside a path |
| MAC | six hex pairs separated by `:` only |
| credential | `password`, `passwd` or `token`, then `=` or `:`, then a value of three or more characters not starting with `$ < { (` |

The same `secrets-ok` marker skips a line.

## Board outputs a metrics session captures

For each output: what may carry an identifier, and which check would notice.
"Neither" means the text would be committed unseen.

| output | may carry | caught? |
|---|---|---|
| `uname -a` | the node name `<host>` as the second field | neither, unless the name is the Toradex form with an 8-digit serial |
| `/proc/cpuinfo` | a `Serial` line (16 hex digits on Raspberry Pi), `Model` text | neither (the serial check wants exactly 8 digits as a whole token; hex serials slip through) |
| `/proc/device-tree/serial-number` | the same board serial, no newline | neither |
| `hostname`, `/etc/hostname`, `hostnamectl` | `<host>`, machine id, boot id | neither |
| `dmesg`, `journalctl -k` | NIC MAC `<mac>`, an SoC unique id, the mmc CID line, USB device serial strings, SD card name and serial, DHCP-assigned `<ip>`, host name set by systemd | MAC with colons or dashes and any dotted quad yes; mmc CID, USB serials, SoC ids, hex serials no |
| `/sys/block/mmcblk*/device/{cid,serial}` | the card or eMMC serial and CID | neither |
| shell prompt in a pasted or `script`-recorded session | `<user>@<host>:<dir>` | board-secrets yes if the host starts with a letter; farm-ids only on an ssh line or when the host has a dot-suffix; a host starting with a digit passes both |
| `ip a`, `ip r`, `ip neigh`, `ifconfig`, `nmcli`, `resolvectl` | `<ip>`, `<mac>`, gateway, DNS, IPv6 addresses and link-local suffixes derived from the MAC, wifi SSID | IPv4 and colon MAC yes; IPv6, bare 12-hex MACs, SSIDs no |
| `ssh -v`, `scp`, `rsync` output, shell history | `<user>@<host>`, `<ip>`, key fingerprints, `Warning: Permanently added '<host>'` | partly; fingerprints and bare host names no |
| `modetest`, `drm_info`, `kmsprint`, `edid-decode` | the EDID block: monitor name, a monitor serial `<serial>`, manufacture week and year; hex dumps of the EDID | neither (EDID serials are hex or text and rarely 8 digits after the word serial) |
| a by-id listing of serial adapters, `stty -F <tty>`, `dmesg` lines naming a console | a UART device node `<tty>`, the USB-serial adapter serial inside a by-id name | both catch the ttyUSB, ttyACM and by-id forms; board-secrets also catches other tty node names; farm-ids does not catch ttyS or ttyAMA nodes, nor a bare tty name without the device directory |
| `systemctl status`, `ps`, `ss -tlnp`, `lsof -i` | host name in the header, listening addresses, user names, paths under home | IPv4 only |
| `env`, `printenv`, `/proc/<pid>/environ` | `SSH_CONNECTION` (client and server `<ip>`), `SSH_TTY`, `HOSTNAME`, `USER`, tokens in variables | IPv4 and `token=` forms only |
| `/etc/os-release`, `uname -r`, `lsmod`, `lsb_release` | build host and user inside `uname -v` of some kernels (`<user>@<buildhost>` in the kernel version string) | board-secrets if the build host starts with a letter |
| m2scene stderr and CETRACE logs | normally none; the DRM device path (`/dev/dri/card<n>`) and connector names are not identifiers. A wrapper that echoes its own command line may add `<user>@<host>` or an address | depends on the wrapper |
| proc-sample output | PID, process name, RSS and CPU ticks; none | n/a |
| KVM or camera pictures (PNG, JPG) | a visible console prompt, login banner, IP in a status bar, EDID-based monitor name | **neither**: both skip binary content |

## What the checks do not catch

- **Anything that is not a dotted quad, a colon or dash MAC, or an 8-digit
  serial after the word serial.** That leaves hex serials (Raspberry Pi
  `Serial`, device-tree serial-number, mmc CID, EDID serial, USB serials),
  UUIDs, machine id and boot id.
- **Bare host names.** Neither check knows what a host name is; only the
  Toradex default form with an 8-digit serial is recognised. `uname -a` and a
  prompt without `@` pass.
- **IPv6**, and MACs written as 12 hex digits or `xxxx.xxxx.xxxx`. farm-ids
  also does not catch a dash-separated MAC at all.
- **Whole-line allowlists.** board-secrets skips every line that contains the
  loopback or unspecified address, so a second address on that line is not
  seen. The `ip` output of an interface with a real address and a loopback
  entry on separate lines is fine, but a tool that prints both on one line
  hides the real one.
- **Binary and compressed files**: pictures, `.gz`, `.xz`, `.tar` bundles.
  board-secrets sees only "binary files differ"; farm-ids skips them.
- **Untracked files and history.** farm-ids reads tracked files at the
  working tree; board-secrets reads only what this branch adds. A value
  removed in a later commit is still in the history.
- **Paths that look like a placeholder.** A name directly followed by `<`,
  `$` or `{` passes the tty check, so a real path that was edited carelessly
  into a `<...` form is the author's responsibility.
- **A line with `secrets-ok`** is skipped by both; never add it to raw logs.
- **Credentials that do not follow the `key=value` form**, for example a
  token on its own line or a URL with embedded user and secret.
- **Context a reader can combine.** A model string, a mode and a connector
  name are not identifiers on their own, but a unique EDID or an unusual
  attached-panel name can identify a bench. The checks cannot judge that.

## What to keep instead

Keep what the figures need and nothing more.

| instead of | keep |
|---|---|
| `uname -a` | `uname -srm` (kernel name, release, machine; no node name) |
| `cat /proc/cpuinfo` | `grep -E '^(Model name|Hardware|CPU part|Features)' /proc/cpuinfo`, or only the `Model` line from the device tree model file; never `Serial` |
| full `dmesg` | a filtered one: `dmesg \| grep -Ei 'drm\|vc4\|ltdc\|panel\|hdmi\|mode\|fb'` and then read it before committing; exclude lines with `mmc`, `usb`, `eth`, `wlan`, `dhcp`, `serial`, `MAC` |
| prompts and shell transcripts | the command lines only, written by hand as `$ <cmd>`, never a recorded session |
| `ip a`, `ip r` | nothing; the figures do not depend on the network. If the link matters, state "link up" in prose |
| `ssh`/`scp` output | nothing; write the command as `ssh <board> <cmd>` |
| `modetest` or `drm_info` full output | the connector status, the selected mode line (`<w>x<h>`, refresh in Hz), plane list with formats and properties; cut the EDID blob, `EDID` property hex, and the monitor name and serial lines |
| `env` | the few variables the run set, by name |
| KVM picture | only the cropped panel area; check the original for a prompt or status bar before committing, and keep the picture out of the repo if it shows one |
| compressed bundles | the plain-text logs only |

Per-session habits that avoid the problem:

1. Capture into a temporary directory first; copy into
   `docs/observed/<soc>-metrics-<date>/` only the files the page cites.
2. Write the kernel line with `uname -srm` and the driver, mode and refresh
   from the DRM tools, so the page never needs the full outputs.
3. Before `git add`, read each file once with `less`, searching for the
   words `serial`, `mac`, `addr`, `host`, `id`, `uuid`, `ssid`, `@`, `tty`.
4. Run `sh scripts/check-no-board-secrets.sh` and
   `sh scripts/check-no-farm-ids.sh`, then treat a clean pass as "no known
   pattern", not as "safe": the table above lists what passes silently.
5. Write the page text with placeholders (`<host>`, `<ip>`, `<mac>`,
   `<serial>`, `<tty>`); do not write the real value even in a note about
   having removed it.

## Gaps for follow-up (not done here)

- Neither check knows hex serials or bare host names; closing that would
  change the checkers, which this page does not do.
- No redaction script is provided; the recommendation is to keep less, not
  to rewrite raw output.
