# i.MX95 BSP kernel: does it build `CONFIG_RPMSG_TTY`?

Written 2026-11-29. Source reading only; no board was accessed for this note
and nothing here is a hardware result.

The M7 apps `tests/board/imx95_m7` and `tests/board/imx95_m7_engine` announce
an rpmsg endpoint named `rpmsg-tty`. Linux binds that name, and creates the
rpmsg tty device, only if the kernel has `CONFIG_RPMSG_TTY` (built in or as a
module). The board's kernel is NXP 6.6.157-7.8.0 in the Toradex Reference
Multimedia Image 7.8.0. This note asks what the pinned sources say about that.

Tags: **observed** (seen on a device, dated), **read from source** (I read the
cited file at the cited pin in this session), **inferred** (reasoned from the
above, not seen).

## Verdict

**unknown until observed.** *inferred*

- The NXP defconfig builds `RPMSG_TTY` as a module (`=m`). *read from source*
- The Toradex kernel config for the image could **not** be read (§2), so
  whether Toradex keeps that setting is not established.
- No recorded board observation mentions the rpmsg tty driver (§4).
- If the Toradex kernel follows the NXP defconfig, the state would be
  "module present, must be loaded" (or autoloaded, §3). That is a guess about
  a file I did not read, so it is not the verdict.

## 1. NXP `imx_v8_defconfig` (read from source)

Pin: `https://github.com/nxp-imx/linux-imx`, commit
`5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`. The local checkout read on
2026-11-29 has this commit as the peeled target of tag `lf-6.6.52-2.2.2` in its
`packed-refs`; `git ls-remote` on 2026-11-29 shows the same commit as the head
of branch `lf-6.6.y`. This is the **nearest** NXP tag available to me, not the
exact one: the Toradex kernel is 6.6.157, which is later than 6.6.52, and I did
not find an NXP `lf-6.6.157-*` tag (the newest `lf-6.6.*` tags listed on
2026-11-29 were `lf-6.6.52-2.2.x`). Options may differ between 6.6.52 and the
6.6.157 base. *read from source*

File: [`arch/arm64/configs/imx_v8_defconfig`](https://github.com/nxp-imx/linux-imx/blob/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/arch/arm64/configs/imx_v8_defconfig)

| Option | In the defconfig | Line | Tag |
|---|---|---|---|
| `CONFIG_RPMSG_TTY` | `=m` | 993 | read from source |
| `CONFIG_RPMSG_CHAR` | `=m` | 994 | read from source |
| `CONFIG_RPMSG_CTRL` | `=m` | 995 | read from source |
| `CONFIG_IMX_REMOTEPROC` | `=y` | 988 | read from source |
| `CONFIG_RPMSG_VIRTIO` | no line | none | read from source |

`RPMSG_VIRTIO` has no defconfig line because it is selected, not chosen:
`HAVE_IMX_RPMSG` (`drivers/rpmsg/Kconfig`, `default y`, `depends on IMX_MBOX`)
has `select RPMSG_VIRTIO`, and `RPMSG_VIRTIO` selects `RPMSG`, which
`RPMSG_TTY` (`drivers/tty/Kconfig`, `tristate`, `depends on RPMSG`) needs.
So in the NXP tree the virtio rpmsg bus is expected to be on whenever
`IMX_MBOX` is. *read from source* (Kconfig) and *inferred* (the resulting
resolved value, since I did not run `make`).

Related facts read at the same commit:

- [`drivers/tty/rpmsg_tty.c`](https://github.com/nxp-imx/linux-imx/blob/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/drivers/tty/rpmsg_tty.c)
  has an id table with the single name `rpmsg-tty`, and
  `drivers/tty/Makefile` builds it for `CONFIG_RPMSG_TTY`. *read from source*
- NXP's separate
  [`drivers/rpmsg/imx_rpmsg_tty.c`](https://github.com/nxp-imx/linux-imx/blob/5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc/drivers/rpmsg/imx_rpmsg_tty.c)
  (`CONFIG_IMX_RPMSG_TTY`, `default m`, module only) matches
  `rpmsg-virtual-tty-channel-1`, `rpmsg-virtual-tty-channel` and
  `rpmsg-openamp-demo-channel`. It does **not** match `rpmsg-tty`, so it is no
  substitute for `RPMSG_TTY` with the apps' channel name. *read from source*
- `CONFIG_IMX_REMOTEPROC` is `tristate` in `drivers/remoteproc/Kconfig` and
  `=y` in the defconfig, so remoteproc itself is not a module here.
  *read from source*

## 2. Toradex kernel config for image 7.8.0 (not read)

Pins that identify the image's kernel, taken from
[`imx95-m7-memory-map.md`](imx95-m7-memory-map.md) (its sources K, R and N,
read 2026-11-28 by another item; I did not re-read them):

- Kernel `https://git.toradex.com/linux-toradex.git`, branch
  `toradex_6.6-2.2.x-imx`, commit `64f85d65c112c45ceb6c7e0566885afc62b1a551`
  (the `SRCREV_machine` of BSP 7.8.0).
- Layer `https://git.toradex.com/meta-toradex-nxp.git`, commit
  `e0f9a9c3a84fe7f26538092f272db56c3e4770c1`, recipe
  `recipes-kernel/linux/linux-toradex_6.6-2.2.x.bb` (`LINUX_VERSION =
  "6.6.157"`).
- Release manifest `https://git.toradex.com/toradex-manifest.git`, tag
  `7.8.0` = commit `d989ca3a34d834e0829b1ee2ef92822ec32b046e`.

What I could not do on 2026-11-29: the recipe's `KBUILD_DEFCONFIG` /
`SRC_URI` fragments and the kernel's `arch/arm64/configs/` files at those
commits were **not read**. The node's fetch of `git.toradex.com` (clone and
`curl`) was refused, the local `meta-toradex-nxp` directory in the deps cache
is empty (a `.git` only), and the web pages of that host return an anti-bot
page to plain clients (recorded in
[`imx95-verdin-sm-config.md`](imx95-verdin-sm-config.md)). So for the Toradex
kernel the five options are **unknown**, and no line of this note states their
value there. A later reader with access should read, at the pins above:
the recipe's defconfig choice and fragments, then the resolved values of
`RPMSG_TTY`, `RPMSG_CHAR`, `RPMSG_CTRL`, `IMX_REMOTEPROC`, `RPMSG_VIRTIO`.

Inference, not a finding: Toradex's kernel is built from NXP's `lf-6.6.y`
line (the branch name `toradex_6.6-2.2.x-imx` points that way), so the NXP
defconfig is a reasonable first guess, but a distribution may use its own
defconfig and drop or add options. *inferred*

## 3. Module or built in, and autoload

If `RPMSG_TTY` is `=m` as in the NXP defconfig, the rpmsg tty driver is a
module on the root file system and is not in the kernel image. It declares a
module alias for the rpmsg id `rpmsg-tty` (`MODULE_DEVICE_TABLE(rpmsg, ...)`),
so udev would normally load it when the M7's name-service announcement creates
the channel device. That needs the module on the root file system, the
module index, and a running udev. None of this was checked. *inferred*

## 4. Recorded observations in this repository

Searched on 2026-11-29: `docs/imx95-zephyr/**`, `docs/imx95-probe-*.txt`,
`docs/imx95-m7-*.md`.

- No snapshot contains `rpmsg_tty`, the rpmsg tty device, `lsmod`,
  `/proc/config.gz` or a module listing. The only rpmsg-related observation is
  the DT node `rpmsg-lifecycle` (`compatible = nxp,rpmsg-lifecycle`) in
  [`imx95-zephyr/observed-2026-11-27.txt`](imx95-zephyr/observed-2026-11-27.txt),
  **observed 2026-11-27**. It says nothing about the rpmsg tty driver.
- The kernel release string in that snapshot, `6.6.157-7.8.0`, is **observed
  2026-11-27** and matches the image named above.
- [`imx95-m7-console.md`](imx95-m7-console.md) and
  [`imx95-m7-rpmsg-log.md`](imx95-m7-rpmsg-log.md) record the same open
  question and the Linux-side driver names; they hold no board result.

So there is no observed evidence either way. *observed* (absence of evidence
in the files searched, 2026-11-29).

## 5. Fallback if the channel is absent

Not edited here; see [`imx95-m7-rpmsg-log.md`](imx95-m7-rpmsg-log.md) and
[`imx95-m7-console.md`](imx95-m7-console.md) for the full designs.

1. **rpmsg_char / rpmsg_ctrl.** `RPMSG_CHAR` and `RPMSG_CTRL` are `=m` in the
   NXP defconfig (§1), so they have the same unknown state on the Toradex
   kernel. With them, userspace creates an endpoint for the announced channel
   name through the control device and reads and writes it as a character
   device. *inferred* from the Kconfig help text, not tried.
2. **Rename the M7 endpoint** to one of the `imx_rpmsg_tty` names (§1) if that
   module exists but `RPMSG_TTY` does not. This changes the M7 apps, which is
   outside this item. *inferred*
3. **M7 console UART or the remoteproc trace buffer.** Neither depends on the
   rpmsg tty driver. The trace buffer needs a trace entry in the resource
   table. See the two docs above. *inferred*

## 6. Proposed confirming command (not yet run)

One read-only command, to be run in a board session that already exists for
another purpose, changing nothing:

```sh
(zcat /proc/config.gz 2>/dev/null || cat /boot/config-"$(uname -r)" 2>/dev/null) \
  | grep -E '^(# )?CONFIG_(RPMSG_TTY|RPMSG_CHAR|RPMSG_CTRL|IMX_REMOTEPROC|RPMSG_VIRTIO|IMX_RPMSG_TTY)[= ]'
```

Status: **not yet run.** If neither source of the config exists, the fallback
check is `find /lib/modules/"$(uname -r)" -name 'rpmsg_tty*'`, also read-only
and also not yet run. A line `CONFIG_RPMSG_TTY=y` gives "rpmsg-tty available",
`=m` gives "module present, must be loaded", and `is not set` or no line plus
no module file gives "absent".
