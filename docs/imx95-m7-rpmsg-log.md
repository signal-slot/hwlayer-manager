# i.MX95 M7: taking the Zephyr log over rpmsg / trace buffer (design note)

Status: design note, written 2026-11-28; Section 0a added 2026-11-29 to
match the repository tip. No board was accessed for this note or for that
update. Nothing here is a hardware result. Statements about scripts and apps
cite `file:line` at the tip and are **read from source** (repository files,
read 2026-11-29). Update 2026-11-30: Section 0 and the tags now record that
the vring kick path was read in a pinned NXP Linux tree (Section 4); no new
finding was added and no source was re-fetched.

Purpose: a later board run starts a Zephyr image on the i.MX95 Cortex-M7
through Linux remoteproc (`imx_rproc`) on the Verdin iMX95 (Reference
Multimedia Image 7.8.0, NXP kernel 6.6.157-7.8.0) and must capture its log.
This note compares the M7 UART with two rpmsg-era alternatives and says what
the image and the Linux side would need.

Tags used for every finding:

- **read from source**: I read the cited file in the cited checkout in this
  session.
- **recorded observation**: copied from the dated, read-only board snapshot
  already in the repository
  ([`imx95-zephyr/observed-2026-11-27.txt`](imx95-zephyr/observed-2026-11-27.txt),
  taken 2026-11-27); not re-observed here.
- **inferred**: derived from the above or from general remoteproc/OpenAMP
  behaviour that I did **not** read. Linux statements about the mailbox
  (`tx`/`rx`/`rxdb`) and vring kick path are **read from source** in the
  pinned NXP tree of Section 4 (see Section 0); every other Linux-side
  statement stays inferred, except that the mailbox and vring kick statements
  are also **read from source** in the Toradex 6.6.157 tree (Section 0).
  Inferred items must be confirmed on the board before they are relied on.

## 0a. What exists in the repository (read from source, 2026-11-29)

- `scripts/imx95-m7-log.sh SECS OUTFILE` (usage at
  `scripts/imx95-m7-log.sh:6-8`): reads the first `ttyRPMSG*` found under
  `DEV_ROOT` with `cat` for SECS seconds (`:40-61`), then appends every
  `remoteproc/*/trace*` file under debugfs, each after a
  `# remoteproc trace: <dir>/<file>` line (`:63-67`). The output starts with
  `# date: YYYY-MM-DD` (`:51`). OUTFILE must be under `/tmp` without `..`
  (`:30-34`). It loads no module and changes no setting (`:12-13`). It only
  **reads** the tty: it never writes to it.
- Exit codes of that script (`scripts/imx95-m7-log.sh:18`, `:24`, `:28`,
  `:31`, `:33`, `:48`): `0` ok, `1` no `ttyRPMSG*` found, `2` usage or refused
  path. With no tty it stops with `1` **before** reading any trace file, so
  trace-only runs (Section 2, decision 4) cannot be captured by this script
  at the tip.
- `scripts/imx95-m7-rproc.sh --log FILE` (`:14`): runs `cat FILE` in the
  background from before `start` (`:282-285`) until after `--run-secs`, then
  prints it with a `log: ` prefix (`:300-303`). FILE is any path the caller
  names (an rpmsg tty or a file); the script does not look for a tty itself
  and does not read the remoteproc trace buffer. Exit codes
  (`scripts/imx95-m7-rproc.sh:18-19`): `0` ok and restored, `1` failure
  (restore still attempted), `2` usage, `3` refused (core not offline), `4`
  restore failed. It writes only the remoteproc `firmware` and `state` files
  and the `firmware_class` `path` parameter (`:21-22`).
- Apps under `tests/board/`:
  - `imx95_m7` enables rpmsg/OpenAMP, in the board file
    `boards/imx95_evk_mimx9596_m7.conf:9-16` (`CONFIG_OPENAMP`,
    `CONFIG_OPENAMP_RSC_TABLE`, `..._NUM_RPMSG_BUFF=8`,
    `CONFIG_HWLM_RPMSG=y`), not in `prj.conf` (`prj.conf:3-4` says so). It
    sets no `CONFIG_RAM_CONSOLE` anywhere under `tests/board/imx95_m7*`, so it
    produces no `trace0` entry. The endpoint name defaults to `rpmsg-tty`
    (`Kconfig:18-20`).
  - `imx95_m7` **needs a host write first**: it answers every message from
    Linux with the report (`Kconfig:13-16`, `src/main.c:10-12`,
    `src/main.c:270-276`) and the callback is its only sender
    (`src/main.c:276-300`). A reader that never writes to `<dev>/ttyRPMSG*`
    gets no report over rpmsg; the report still goes to the UART
    (`src/main.c:8-9`).
  - `imx95_m7_scmi_probe`: no resource table, no rpmsg; UART only
    (`README.md:154`, overlay comment `boards/imx95_evk_mimx9596_m7.overlay:11`).
  - `imx95_m7_engine`: `prj.conf` has no rpmsg or OpenAMP option (console
    UART only, `prj.conf:1-2`). `imx95_m7_scanout`: no rpmsg option in its
    `prj.conf` or `boards/`.
- **Not present at the tip**: a helper that writes to and reads from the rpmsg
  tty (no such file in `scripts/`), and any app option that sends the log
  unprompted. Until one exists, `imx95-m7-log.sh` against `imx95_m7` yields
  an empty tty part unless something else writes to the tty first. A hand
  `echo` to the tty is what the Zephyr sample's README shows (Section 3), not
  something a repository script does.

## 0. Sources and what could not be read

| Source | Pin | Used for |
|---|---|---|
| Zephyr, `https://github.com/zephyrproject-rtos/zephyr` | commit `e53873cbd0ef45d63ef9ded1a45d10717e7c71d7` (tree `VERSION` 4.5.99; `git describe --tags` in the local workspace checkout gives `v4.5.0-5218-ge53873cbd0e`, i.e. 5218 commits after tag `v4.5.0`; read 2026-11-28) | `samples/subsys/ipc/openamp_rsc_table/**`, `subsys/ipc/open-amp/{resource_table.c,resource_table.h,Kconfig}`, `drivers/console/Kconfig`, `subsys/shell/backends/Kconfig.backends`, `boards/nxp/imx95_evk/**` |
| Repository snapshot `docs/imx95-zephyr/observed-2026-11-27.txt` | this repository, commit `4e7b888` | device-tree and remoteproc state of the Verdin iMX95 |
| Repository `scripts/imx95-m7-rproc.sh` | this repository, commit `4e7b888` (re-read at the tip, Section 0a) | load, stop and restore procedure |

Linux source read (2026-11-30 update; details and cited lines in Section 4
and [imx95-m7-mu.md](imx95-m7-mu.md) section 3.3): NXP `linux-imx` tag
`lf-6.6.52-2.2.2`, commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`,
`drivers/remoteproc/imx_rproc.c` (and the mailbox driver cited there), for the
vring kick path only, with Zephyr `v4.5.0` (commit
`41d10b59730406bbab4ca9f1fbbe9e96aafb4966`) for the M7 side. These statements
are **read from source** at that pin, not for the Toradex tree.

Toradex kernel pin (read 2026-12-07, item rpmsglog-k-pin): Toradex
`linux-toradex`, `https://git.toradex.com/linux-toradex.git`, branch
`toradex_6.6-2.2.x-imx`, commit `64f85d65c112c45ceb6c7e0566885afc62b1a551`
(committer date 2026-09-25; top `Makefile` gives 6.6.157). This is the
`SRCREV_machine` of BSP 7.8.0 recorded in
[imx95-m7-memory-map.md](imx95-m7-memory-map.md) (rows K, N and 4 of its
pin table; no Toradex release tag exists, so the pin goes through the layer
recipe, and that this commit is the running `6.6.157-7.8.0` kernel is
**inferred** from the version string). Fetched with
`git fetch --depth 1 --filter=blob:none` of that commit over HTTPS, then
`git show`; cgit's `plain/` URLs answered with a bot-check page and the
GitHub mirror paths returned 404. Blobs: `drivers/remoteproc/imx_rproc.c`
`b08b495b11413aa14723a5fcf250257bfac9851c`, `drivers/mailbox/imx-mailbox.c`
`f7e3eb5bfe48a0310bc07f85914cc5cc1d268e55`. Cited below as `file:line@TDX`.

Difference from the NXP pin (both files diffed 2026-12-07 against
`lf-6.6.52-2.2.2`): `imx-mailbox.c` differs only by a `skip_suspend_flag`
in the suspend/resume path (`imx-mailbox.c:122,1089,1208,1232@TDX`), not in
the tx/rx/rxdb handling. `imx_rproc.c` differs in the i.MX8QM/QXP TCM
table, a NULL-table guard in `imx_rproc_elf_find_loaded_rsc_table` (`:707-710@TDX`),
SCU-API attach logic and stop-on-remove for SCU API (all not the i.MX95 path).
The kick, mailbox request and rx callback code, and the i.MX95 M7 table and
SMC start, are identical.

Read since (recorded in [`imx95-m7-rproc-load.md`](imx95-m7-rproc-load.md),
not re-read for this note): `drivers/remoteproc/remoteproc_core.c` and
`remoteproc_debugfs.c` at the same pinned Toradex commit
`64f85d65c112c45ceb6c7e0566885afc62b1a551`
(`https://git.toradex.com/linux-toradex.git`), blobs
`1e4bae2786dbe264b7fffda0a98edd2df679d3ae` and
`b86c1d09c70c0f46a809419c989297c4d2d31e9b`, **read from source**, 2026-12-08;
see the trace-path paragraph around lines 218-245 of that note (`trace0`
creation, per-read `rproc_da_to_va()`, debugfs mode). The firmware search
path (`firmware_class.path`) lives in
`drivers/base/firmware_loader/main.c`, not in `remoteproc_core.c`: that note's
Sources row L2 and the table around lines 156-157 record it, **read from
source** at mainline `v6.6` (`ffc253263a1375a65fa6c9f62a893e9767fbebfa`), not
at the Toradex commit.

Not read: `drivers/rpmsg/*`, `drivers/tty/rpmsg_tty.c`,
the defconfig, and the Zephyr commit's presence on the upstream remote. Every
Linux-side statement below that Section 4 does not mark **read from source**
is therefore still **inferred**. The Zephyr commit in the table is known only
from the local checkout; whether it is an ancestor of upstream `main` was not
verified.

## 1. Why consider rpmsg / trace instead of the UART

- **inferred** The Verdin iMX95 M7 console UART is probably not the UART
  Linux uses; whether it is routed to a header on the Mallow carrier is the
  concern of the BSP study item (`verdin-m7-bsp`), not this note. A log path
  that needs no extra wire lets the board run use the ssh session alone.
- **inferred** The remoteproc trace buffer and rpmsg both reach the same ssh
  session that starts the core, so the run can interleave start, log and stop
  with one clock.
- The UART stays the fallback and the only log if the core crashes before the
  resource table is parsed, because the table is read by Linux *before* the
  core starts (inferred, standard remoteproc order: `rproc_fw_boot` parses
  the table, then boots).

Recommendation (**inferred**): enable both. The trace buffer
(Section 2) as the primary, zero-protocol, post-mortem log; rpmsg
(Sections 3-4) only if a live or bidirectional channel is wanted.

## 2. Resource table and trace buffer

### What upstream Zephyr already provides (read from source)

`subsys/ipc/open-amp/resource_table.h` and `resource_table.c` at the pinned
commit define a Linux-compatible table in a section named `.resource_table`:

- header `ver = 1` followed by an offset array;
- **vdev entry** (when `CONFIG_OPENAMP_RSC_TABLE_NUM_RPMSG_BUFF > 0`): one
  `RSC_VDEV` of id `VIRTIO_ID_RPMSG`, feature bit 1 (rpmsg name-service
  announce), two vrings, `da = -1` ("allocated by Master processor",
  i.e. Linux fills them), alignment `CONFIG_OPENAMP_VRING_ALIGNMENT`
  (default 16), vring notify ids `CONFIG_OPENAMP_RSC_TABLE_IPM_RX_ID`
  (default 0, host to remote) and `..._IPM_TX_ID` (default 1, remote to
  host), each with `NUM_RPMSG_BUFF` entries;
- **trace entry** (when `CONFIG_RAM_CONSOLE` is set): `RSC_TRACE` named
  `"Zephyr_log"`, device address = the RAM console buffer, length
  `CONFIG_RAM_CONSOLE_BUFFER_SIZE`. With `CONFIG_RAM_CONSOLE_BUFFER_SECTION`
  the address is the `reg` of the `zephyr,ram-console` chosen node and a
  `BUILD_ASSERT` requires it to fit in 32 bits; otherwise it is the address of
  the `ram_console_buf` symbol (default 1024 bytes, wraps).
- `CONFIG_OPENAMP_COPY_RSC_TABLE` copies the table to the `zephyr,ipc_rsc_table`
  node; the Kconfig help says it is **not needed when remoteproc loads the
  firmware and controls placement of `.resource_table`**.

The sample's board file
`samples/subsys/ipc/openamp_rsc_table/boards/imx95_evk_mimx9596_m7.{conf,overlay}`
enables `CONFIG_OPENAMP_RSC_TABLE`, `CONFIG_OPENAMP_COPY_RSC_TABLE`,
`CONFIG_OPENAMP_RSC_TABLE_NUM_RPMSG_BUFF=8`, `CONFIG_SHELL_BACKEND_RPMSG`
and `CONFIG_LOG_MODE_MINIMAL`; it does **not** enable `CONFIG_RAM_CONSOLE`,
so the sample as shipped has no trace entry (read from source).

### What Linux then does (inferred)

Linux `rproc_handle_trace()` (`remoteproc_core.c`, **read from source**
2026-12-08 at the pinned Toradex commit `64f85d65c112c45ceb6c7e0566885afc62b1a551`,
equal byte-for-byte to mainline `v6.6`; recorded in
[`imx95-m7-rproc-load.md`](imx95-m7-rproc-load.md), not re-read here) turns each `RSC_TRACE` entry into a debugfs file
`/sys/kernel/debug/remoteproc/remoteproc<N>/trace<k>`; the first trace entry
is `trace0`. It does not translate or reject the address at boot: it stores
`da` and `len` and creates the file; translation happens per read through
`rproc_da_to_va`, and an untranslatable address makes the read report "not
available" rather than removing `trace0` (**read from source**, 2026-12-08,
pinned Toradex commit `64f85d65c112c45ceb6c7e0566885afc62b1a551`, as recorded
in [`imx95-m7-rproc-load.md`](imx95-m7-rproc-load.md)). Only a truncated entry
or non-zero reserved bytes is rejected (`-EINVAL`); a table-less ELF simply
has no `trace0`.
The read is a plain copy of `len` bytes from the buffer, with no read pointer:
a wrapped Zephyr RAM console shows its raw ring, start in the middle. The
index `<N>` is dynamic: the snapshot has the M7 as `imx-rproc`
(**recorded observation**, 2026-11-27, `remoteproc1`, with a `neutron-rproc`
at `remoteproc0`), so select it by its `name` file, never by number.

### Design decisions (inferred)

1. Put the RAM console in a region Linux maps. The snapshot shows the
   `remoteproc-cm7` node with seven `memory-region` phandles
   (**recorded observation**); reserved-memory children visible are
   `vdev0vring0` (size 0x8000), `vdev0vring1` (0x8000), `vdev1vring0`
   (0x8000), `vdev1vring1` (0x8000), `vdevbuffer` (0x100000) and
   `rsc-table` (0x1000), plus a `memory@80000000` of 0x01000000 bytes.
   Which phandle is which, and which regions are in the M7's list, was not
   resolved in the snapshot. Safest placement (inferred): a
   `zephyr,ram-console` node inside the `vdevbuffer` region above the
   rpmsg buffers, or in the region the ELF itself loads into, once the
   `verdin-m7-bsp` study fixes the M7 memory map.
2. Keep the buffer small (1-4 KiB) and use `CONFIG_RAM_CONSOLE_BUFFER_SECTION`
   so the address is a constant; it avoids relying on the symbol address
   matching the Linux view.
3. Cache: the M7 buffer lives in memory Linux reads through a non-cached or
   `no-map` mapping (the snapshot shows `no-map` on the vring and
   `rsc-table` regions, **recorded observation**). The Zephyr side must
   write the buffer through a non-cacheable MPU region or clean it
   explicitly; the sample sets `CONFIG_OPENAMP_WITH_DCACHE=y` for the shared
   memory (read from source). Inferred: the RAM console needs the same.
4. A trace entry is independent of the vdev entry. The M7 can start with the
   table containing only the trace entry
   (`CONFIG_OPENAMP_RSC_TABLE_NUM_RPMSG_BUFF=0`), which removes the MU,
   vrings and rpmsg driver from the first run's risk.

## 3. Zephyr rpmsg support for the M7 (read from source)

- Board `imx95_evk/mimx9596/m7` exists (variants plain, `ddr`, `flash`
  under `boards/nxp/imx95_evk/`); the sample overlay targets the plain M7
  board, not a Verdin board. A Verdin M7 board definition is not upstream
  (inferred from the directory listing at the pinned commit: only the EVK is
  present); the overlay and conf would be reused as an application overlay on
  the EVK board; `tests/board/imx95_m7/boards/imx95_evk_mimx9596_m7.{conf,overlay}`
  does this (Section 0a).
- Sample `samples/subsys/ipc/openamp_rsc_table` is the remote side of the
  Linux rpmsg client sample and the Linux `rpmsg_tty` driver; its README
  says so and shows `cat <dev>/ttyRPMSG0` and `echo ... ><dev>/ttyRPMSG0`.
  `CONFIG_SHELL_BACKEND_RPMSG` (in `subsys/shell/backends/Kconfig.backends`)
  also puts the Zephyr shell on an rpmsg endpoint.
- The overlay (read from source):
  - `zephyr,ipc_shm = &shmem` with `shmem` = `mmio-sram` at `0x88000000`,
    size `0x500000`;
  - `zephyr,ipc_rsc_table = &rsc_table` = `mmio-sram` at `0x88220000`,
    size `0x100`;
  - `zephyr,ipc = &mailbox0`, a `zephyr,mbox-ipm` with
    `mboxes = <&mu7 1>, <&mu7 1>` ("tx", "rx"), `&mu7` enabled;
  - `CONFIG_ARM_SCMI=y`, `CONFIG_CLOCK_CONTROL=y`, `CONFIG_MBOX_INIT_PRIORITY=0`.
- The addresses match the snapshot's reserved-memory (vdev0 vring0 at
  `0x88000000`, rsc-table at `0x88220000`; **recorded observation**), so
  the sample was written for the same layout the Toradex DT reserves
  (inferred: both follow NXP's imx95 remoteproc layout). The `rsc_table`
  size of 0x100 in the overlay is smaller than the DT's 0x1000; a build
  assertion (`BUILD_ASSERT(sizeof(struct fw_resource_table) <= RSC_TABLE_SIZE)`
  when `COPY_RSC_TABLE` is on) guards it (read from source).
- Open point: `CONFIG_OPENAMP_RSC_TABLE_IPM_RX_ID`/`TX_ID` default to 0/1,
  which are also the vring ids Linux kicks (`vqid << 16` data on `tx`, read
  from source at the NXP tag `lf-6.6.52-2.2.2`, commit
  `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`, Section 4); the DT mailbox
  indices (below) agree with `<&mu7 1>` on both Zephyr entries (see
  [imx95-m7-mu.md](imx95-m7-mu.md)). The Toradex 6.6.157 `imx_rproc.c` does
  the same (**read from source**: `imx_rproc.c:661-663@TDX`, 2026-12-07).

## 4. Linux side

### Module / driver availability (not read; inferred)

- `imx_rproc` is evidently present (**recorded observation**: `imx-rproc is
  available` in dmesg, a `remoteproc-cm7` platform device with compatible
  `fsl,imx95-cm7`).
- Whether `CONFIG_RPMSG_CHAR`, `CONFIG_RPMSG_TTY`, `CONFIG_RPMSG_CTRL`,
  `CONFIG_RPMSG_VIRTIO`, `CONFIG_RPMSG_NS` and `CONFIG_DEBUG_FS` are
  built in, modular or off in the 7.8.0 image is **unknown**. A `rpmsg-lifecycle`
  node (`nxp,rpmsg-lifecycle`) is present (**recorded observation**), which
  suggests NXP's rpmsg stack is built; that is not proof of
  `rpmsg_char`/`rpmsg_tty`. The board run should read `/proc/config.gz`
  (if present), `lsmod` and `ls /dev/rpmsg* <dev>/ttyRPMSG*` read-only
  first. If neither driver exists, rpmsg is out and the trace buffer (needing
  only `imx_rproc` and debugfs) is the log path.
- `trace0` additionally needs debugfs mounted at `/sys/kernel/debug`
  (inferred; unverified on 7.8.0).

### Which driver to prefer (inferred)

- **`rpmsg_tty`**: Zephyr's sample announces a `rpmsg-tty` channel and Linux
  creates `<dev>/ttyRPMSGn`; plain `cat` reads the log. Best for a one-way log
  plus occasional commands. Requires `CONFIG_RPMSG_TTY`.
- **`rpmsg_char`** (`/dev/rpmsg_ctrlN`, `/dev/rpmsgN`): needs a small program
  to create endpoints; more flexible, more work. Not recommended for the
  first run.
- Zephyr's name-service announcement selects the Linux driver: the channel
  name decides which driver binds (inferred, standard rpmsg bus behaviour).

### Reserved-memory and mailbox nodes (recorded observation unless noted)

- Reserved-memory children (sizes in bytes): `vdev0vring0@88000000` 0x8000,
  `vdev0vring1@88008000` 0x8000, `vdev1vring0@88010000` 0x8000,
  `vdev1vring1@88018000` 0x8000, `vdevbuffer@88020000` 0x100000
  (`shared-dma-pool`, `no-map`), `rsc-table@88220000` 0x1000 (`no-map`).
  Two vdev pairs are reserved; the Zephyr resource table defines one vdev,
  so the second pair stays unused.
- `remoteproc-cm7` mailboxes: `mbox-names = "tx", "rx", "rxdb"`, all on one
  MU instance with indices 1, 1 and 1 and types 0, 1 and 3. This matches
  the sample overlay's `<&mu7 1>` for both directions (read from source),
  and a vring kick from the M7 arrives as a 4-byte data message on the
  `rx` channel (index 1), not on `rxdb` (**read from source** at the NXP
  tag and commit cited below; see [imx95-m7-mu.md](imx95-m7-mu.md) section 3.3 for the
  cited lines). `imx_rproc.c` at the NXP `linux-imx` tag `lf-6.6.52-2.2.2`
  (commit `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`) requests only `tx`
  and `rx` and kicks Linux-to-M7 with `vqid << 16` as data on `tx`; Zephyr
  `v4.5.0` (commit `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`) sends the
  M7-to-Linux kick through `ipm_send(dev, 0, id, &id, 4)` in
  `samples/subsys/ipc/openamp_rsc_table`, which `drivers/mbox/mbox_nxp_imx_mu.c`
  turns into a TR1 write, not a GenInt doorbell. The `rxdb` entry
  (`&mu7 3 1`) is therefore unused by that pairing. That the Toradex
  6.6.157 `imx_rproc.c` and `imx-mailbox.c` behave the same is **read from
  source** at the Toradex pin (Section 0): `imx_rproc.c:906,911`
  (`mbox_request_channel_byname` for `"tx"` and `"rx"` only), `:661-663`
  (`mmsg = vqid << 16`, `mbox_send_message` on `tx_ch`), `:870-875`
  (`imx_rproc_rx_callback` ignores the payload and queues the work that calls
  `rproc_vq_interrupt` for every notify id, `:850-868`); `imx-mailbox.c:231-243`
  (TX type writes the data word), `:274-283` (RX type reads RR and delivers it),
  `:285-292` (RXDB type is a separate doorbell path), all `@TDX`, 2026-12-07.
  Also read there: the i.MX95 M7 is started by SMC, not by MMIO
  (`imx_rproc.c:389-393,418-424@TDX`, `compatible = "fsl,imx95-cm7"` at `:1353`),
  with address table `:130-139` (TCM code `0x203C0000`, TCM sys `0x20400000`,
  DDR `0x80000000`, 0x50000000). That the running 6.6.157-7.8.0 image was built
  from this commit stays **inferred**.
- Nothing in the Linux DT needs to change for either path if the table
  addresses fit the existing reserved regions; the whole recipe is
  therefore expected to be doable without a DT change (inferred; the
  snapshot shows the nodes enabled, state `offline`).

## 5. Minimal recipe (write only under /tmp; nothing is run here)

Every step is for the later board item (`m7-run`); it assumes the host-built
ELF with the resource table described in Section 2 exists and no other item
holds the board.

1. Read-only checks (no writes): note `name`, `state`, `firmware` of the M7
   remoteproc (found by `name`), the value of
   `/sys/module/firmware_class/parameters/path`, whether debugfs is mounted,
   which of `/dev/rpmsg*`, `<dev>/ttyRPMSG*` exist, `/proc/config.gz`
   contents for the options in Section 4, and that Weston is active.
2. Copy the ELF to a new directory under `/tmp` on the board.
3. Use `scripts/imx95-m7-rproc.sh` (it writes only the remoteproc
   `firmware`, `state` and the `firmware_class` path parameter, and restores
   them; header at `scripts/imx95-m7-rproc.sh:21-22`) to point the firmware search path at the `/tmp`
   directory, set the firmware name, and start the core.
4. Log capture, in this order of preference:
   a. `cat` the debugfs `trace0` file for the M7 remoteproc, repeatedly, with
      a host-side timestamp per read (no script does this at the tip;
      `imx95-m7-log.sh` reads trace files only after finding a tty, Section 0a);
   b. if `rpmsg_tty` exists: `scripts/imx95-m7-log.sh` or
      `imx95-m7-rproc.sh --log` reads the tty into a file under `/tmp`; for
      `imx95_m7` something must write to the tty first, and no helper does
      (Section 0a);
   c. M7 UART, if wired, as the cross-check (separate item).
5. Stop the core through the script; confirm state `offline`.

### Restore list (inferred; mirrors what the script restores)

- remoteproc `state`: `offline` (as found);
- remoteproc `firmware`: the original name (the snapshot shows
  `rproc-imx-rproc-fw`, **recorded observation**);
- `firmware_class` `path`: the original value (empty in the snapshot);
- kill the background `cat`, delete the `/tmp` directory and capture files
  after copying them to the host;
- if a kernel module (for example `rpmsg_tty`) had to be loaded with
  `modprobe`, `rmmod` it; loading a module writes nothing to the rootfs but
  changes runtime state, so list it in the report. If the module is not
  already available, stop: installing it would break the "no packages / write
  only under /tmp" rule;
- confirm Weston is still active and that the M7 `state` and the firmware
  name read back as at the start. Never start or stop Weston.

## 6. Risks and open items

1. Linux-side facts are only partly read from source.
   - **Read from source** (NXP `linux-imx` tag `lf-6.6.52-2.2.2`, commit
     `5a0a5e71d2bd130577c7330cbb3764c68ebcb3dc`; Zephyr `v4.5.0`, commit
     `41d10b59730406bbab4ca9f1fbbe9e96aafb4966`; details in Section 4 and
     [imx95-m7-mu.md](imx95-m7-mu.md) section 3.3): `imx_rproc` requests
     only the `tx` and `rx` mailboxes and kicks Linux-to-M7 with
     `vqid << 16` as data on `tx`; the Zephyr sample's M7-to-Linux kick is a
     data message on channel 1, which arrives on Linux's `rx` (index 1), not
     on `rxdb`. The DT mailbox indices (1, 1, 1) and the overlay's
     `<&mu7 1>` agree. This replaces the earlier "inferred" reading that the
     M7 kick arrives on `rxdb`.
   - **Read from source** (Toradex `linux-toradex` commit
     `64f85d65c112c45ceb6c7e0566885afc62b1a551`, 6.6.157, Section 0; read
     2026-12-07): `imx_rproc.c` and `imx-mailbox.c` behave as the NXP 6.6.52
     pin for the tx/rx mailbox request, the `vqid << 16` kick and the rx
     path (Section 4 has the lines). The only differences are listed in
     Section 0 and none touch that path.
   - **Read from source** (2026-12-08, Toradex commit
     `64f85d65c112c45ceb6c7e0566885afc62b1a551`; recorded in
     [`imx95-m7-rproc-load.md`](imx95-m7-rproc-load.md)): `remoteproc_core.c`
     and `remoteproc_debugfs.c` there, and the `trace0` creation path; the
     core file equals mainline `v6.6`.
   - **Inferred, not read**: that the running 6.6.157-7.8.0 image was built
     from that commit; the Section 4 rpmsg drivers and defconfig for that
     kernel. No board run has confirmed any of this.
2. The Zephyr overlay is for the EVK memory map; the Verdin M7 memory map and
   which regions the `remoteproc-cm7` node lists must be matched in
   `verdin-m7-bsp` and `m7-app`. If the RAM-console region is not mapped by
   `imx_rproc`, `trace0` is still created but its read reports "not
   available" (Section 2); `trace0` is absent only when the firmware has no
   trace entry, and the core itself can still start.
3. A first run should use the trace-only table (vdev entries off) to
   separate "core boots" from "MU and vrings work", and only then enable
   rpmsg.
4. `CONFIG_LOG_MODE_MINIMAL` in the sample drops formatted log output; a
   run that wants the engine's trace lines (`trace-format`) needs deferred or
   immediate logging with `CONFIG_LOG_BACKEND_RAM`-style or
   `RAM_CONSOLE` output, chosen in the app, not in this note.
5. Timing claims from log timestamps are not measured here; this path adds
   an unmeasured delay, so scanout latency must not be measured through it.
