# STM32MP257F-DK Q-13: board kernel against the ST kernel recipe (2026-12-14)

Portability evidence only. No M1, M2 or M3 claim. Tags: **observed** (stm32mp257f-dk, 2026-12-14), **read from source**, **inferred**.

Question (Q-13 in [open questions](stm32mp257-open-questions.md)): is the board kernel the same tree as the 6.6 source read for the plane path ([6.6 source diff](stm32mp257-ltdc-source-diff-6.6.md), [CRC source](stm32mp257-ltdc-crc-source.md), [kernel config source](stm32mp257-kernel-config-source.md))?

## 1. Board strings

Read-only over ssh (`cat /proc/version`, `uname -r`, `uname -v`, `/etc/os-release`, `/etc/build`). Nothing was written. The build host in `/proc/version` is a host name and is replaced by `<build-host>`.

| Item | Value | Tag |
|---|---|---|
| `/proc/version` | `Linux version 6.6.129 (oe-user@<build-host>) (aarch64-ostl-linux-gcc (GCC) 13.4.0, GNU ld (GNU Binutils) 2.42.0.20240723) #1 SMP PREEMPT Thu Mar  5 15:03:43 UTC 2026` | observed (stm32mp257f-dk, 2026-12-14) |
| `uname -r` | `6.6.129` | observed (stm32mp257f-dk, 2026-12-14) |
| `uname -v` | `#1 SMP PREEMPT Thu Mar  5 15:03:43 UTC 2026` | observed (stm32mp257f-dk, 2026-12-14) |
| `/etc/os-release` `VERSION_ID` | `5.0.17-openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10` | observed (stm32mp257f-dk, 2026-12-14) |
| `/etc/build` | `MACHINE = stm32mp2`, `DISTRO = openstlinux-weston`, `PREFERRED_PROVIDER_virtual/kernel = linux-stm32mp`, `MANIFESTVERSION = ostl-v26-05-22-v2-0-g558ff9873069bad011534b410fe865d46e3017ff`, `meta-st-stm32mp = v6.2.xml:438ec1ef66b8fca71afe6af869f234353c36127d` | observed (stm32mp257f-dk, 2026-12-14) |

The release string has no local-version suffix (`6.6.129`, not `6.6.129-...`). No git commit hash is embedded in the kernel version string.

## 2. Recipe lines

Source: `STMicroelectronics/meta-st-stm32mp`, tag `openstlinux-6.6-yocto-scarthgap-mpu-v26.06.10`, which `git ls-remote` on 2026-12-14 resolves to commit `49046b2a0ad4dc29117025c94838b9befff86f23` (read from source). Cloned into `$CONNECTED_DEPS_DIR`.

`recipes-kernel/linux/linux-stm32mp_6.6.bb` (read from source):

- line 12: `LINUX_VERSION = "6.6"`
- line 13: `LINUX_SUBVERSION = ".129"`
- line 17: `SRC_URI = "https://cdn.kernel.org/pub/linux/kernel/v6.x/${LINUX_TARNAME};name=kernel"` (kernel.org 6.6.129 tarball)
- line 19: `SRC_URI[kernel.sha256sum] = "caa08f01...448a"`
- line 22: `file://${LINUX_VERSION}/${LINUX_VERSION}${LINUX_SUBVERSION}/0001-v6.6-stm32mp-r3.1.patch` (ST patch on top of the tarball)
- line 25: `LINUX_TARGET = "stm32mp"`
- line 26: `LINUX_RELEASE = "r3.1"`
- line 28: `PV = "${LINUX_VERSION}${LINUX_SUBVERSION}-${LINUX_TARGET}-${LINUX_RELEASE}"` (6.6.129-stm32mp-r3.1)
- line 31: `ARCHIVER_ST_REVISION = "v${LINUX_VERSION}-${LINUX_TARGET}-${LINUX_RELEASE}"` (v6.6-stm32mp-r3.1)
- line 42-43 (`devupstream` class only, not the default build): `SRCREV:class-devupstream = "548f960c059bc4b9165cb69895fd67551f6061ca"`

`recipes-kernel/linux/linux-stm32mp.inc` lines 46, 49, 50: `echo ${KERNEL_LOCALVERSION} > .scmversion`. No `KERNEL_LOCALVERSION` is set in any `.bb`, `.inc` or `.conf` of the tag (grep), so the suffix is empty (inferred from the grep; bitbake variables from other layers were not read).

The source notes pin kernel tree commit `548f960c059bc4b9165cb69895fd67551f6061ca` = tag `v6.6-stm32mp-r3.1` (per [kernel config source](stm32mp257-kernel-config-source.md), `git ls-remote` 2026-11-29; not re-fetched here).

## 3. Match

| Check | Board | Recipe / pinned source | Result |
|---|---|---|---|
| Kernel version | 6.6.129 (observed) | `LINUX_VERSION` + `LINUX_SUBVERSION` = 6.6.129 (read from source) | match |
| Local version suffix | none (observed) | `KERNEL_LOCALVERSION` unset (inferred) | consistent |
| Release | OpenSTLinux `v26.06.10` (observed) | recipe tag `...-v26.06.10`, `r3.1` (read from source) | match |
| Compiler | GCC 13.4.0, `aarch64-ostl-linux` (observed) | scarthgap, `GCCVERSION = 13.%` in `/etc/build` (observed) | consistent |
| Build date | Thu Mar 5 15:03:43 UTC 2026 (observed) | none in the recipe | not comparable |
| Layer commit | `meta-st-stm32mp` `438ec1ef...` (observed, `/etc/build`) | tag resolves to `49046b2a...` | differs, see below |

Layer commit difference: the board's `/etc/build` names `438ec1ef66b8fca71afe6af869f234353c36127d`, and that object is not in the public clone of the tag (`git cat-file` fails). The tag commit is `49046b2a...`. Why they differ is not known. Possible reasons are a manifest that lists an internal commit, or a rebuild after a public rewrite (inferred, not checked). The kernel lines of the recipe at the tag are the only recipe facts used here, so this does not break the kernel match, but it means the recipe text read here is the tag's, not proven to be the one the image was built from.

## 4. Verdict for Q-13 (2026-12-14)

**Same tree, at the level the evidence reaches: the 6.6.129 kernel built by the `linux-stm32mp` recipe of release v26.06.10, which is kernel.org 6.6.129 plus ST patch `0001-v6.6-stm32mp-r3.1.patch`, i.e. ST `v6.6-stm32mp-r3.1`.** The board version, the OpenSTLinux release and the recipe version, release and patch name agree (inferred from agreement of observed and read-from-source facts).

What this does **not** prove:

- The board string carries no git hash, so commit `548f960c...` cannot be shown byte-for-byte on the board. The link between the recipe's default tarball-plus-patch source and the `devupstream` `SRCREV` `548f960c...` is the recipe's `r3.1` naming (read from source) and the ST tag name; whether the tarball+patch tree equals the git tree was not compared.
- The layer commit mismatch in section 3.
- Whether the running kernel image on the card is the one built from this `.bb` is inferred from `/etc/build` and `/proc/version`, not from a build artefact.

Verdict: **same tree (inferred), not byte-verified**. Q-13 can be moved from "exact commit not read from the board" to "board kernel 6.6.129, release v26.06.10 / r3.1, matches the recipe; commit hash not available on the board".
