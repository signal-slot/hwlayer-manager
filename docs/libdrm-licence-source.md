# libdrm licence for the aarch64 libdrm + libliftoff board binary (source read)

Written 2026-11-29. It answers `docs/wp5-04-crosscheck-plan.md` §5 item 4: may a libliftoff build for the board be made, given libliftoff's MIT notice and the licence of the libdrm it is linked with. It reads notices only. **Every conclusion is marked inferred and none is legal advice.** `NOTICE`, `docs/third-party-licences.md` and `scripts/check-*.sh` are not edited; the rows they would need are given as text in §5.

Tags: **read from source (date)** = read in a file of the checked-out tree on that date. **recorded (doc, date)** = taken from an earlier doc, not re-read. **inferred** = a conclusion.

## 1. What is built

The real-device mode of `tools/liftoff-crosscheck` statically links libliftoff and libdrm into one aarch64 executable. The binary is copied to `/tmp` on a board and run there. It is never committed and never shipped.

## 2. Sources read

| Item | Value | Tag |
| --- | --- | --- |
| libdrm tree | the checkout of `https://gitlab.freedesktop.org/mesa/libdrm.git` in the project dependency cache; `.git/HEAD` is `25dec5b91fe4d2638787d033a0b22b6c1dc145e0` | read from source (2026-11-29) |
| libdrm version at that commit | `meson.build:29`: `version : '2.4.123'` | read from source (2026-11-29) |
| libdrm release tag | `libdrm-2.4.123` points at that commit (commit "build: bump version to 2.4.123") | recorded (`docs/dlm-aarch64.md`, 2026-11-28). The cached checkout has no tag refs, so the tag name was **not** re-resolved here; the commit id and the `meson.build` version above are what was read |
| libliftoff tree | the cached checkout, `.git/HEAD` is `c4226a79b7a52f59bb51789b1eda112658609125` (`c4226a7`) | read from source (2026-11-29) |
| libliftoff `LICENSE` | "MIT License", "Copyright (c) 2019 Simon Ser", the standard MIT permission and warranty text | read from source (2026-11-29) |

**Build pin (read from source, 2026-11-30, at the repository tip 9d1a328):** the default cross build of `tools/liftoff-crosscheck/build-liftoff-aarch64.sh` sets `LIBDRM_TAG=libdrm-2.4.123` and `LIBDRM_COMMIT=25dec5b91fe4d2638787d033a0b22b6c1dc145e0` (lines 40-44), the same commit as above, and checks the checkout against it, so §2 and §3 apply to that build. Only `--native` on a board may use the board's own libdrm instead (pkg-config, `LIBDRM_CFLAGS`/`LIBDRM_LIBS`, read in the script's header, lines 18-20): that build has no pinned version, §2 and §3 do not cover it, and the board report must then record the package version (`pkg-config --modversion libdrm`, which the script logs). The pin is also the release of the AGL drm-lease-manager build (`docs/dlm-aarch64.md`). The object files left by an earlier real-driver build in the cache list the same five libdrm sources as §3 (`xf86drm.o`, `xf86drmHash.o`, `xf86drmMode.o`, `xf86drmRandom.o`, `xf86drmSL.o`), read from source (2026-11-29, directory listing).

## 3. libdrm licences at the tag (read from source, 2026-11-29)

- **No top-level licence file.** The tree root at that commit has no `LICENSE`, `COPYING` or `AUTHORS` file, and `README.rst` has no line with "licen" or "copyright". The licence is stated per file.
- **Project-level declaration:** `meson.build:30` says `license : 'MIT'` (the same file's header at lines 1-17 is an MIT notice, "Copyright © 2017-2018 Intel Corporation").
- **No SPDX lines** in `xf86drm.c`, `xf86drmMode.c`, `xf86drmHash.c` or `xf86drmRandom.c` (grep count 0 each).
- **No copyleft text.** A search of the linked sources and headers for "GNU General", "GPL", "Apache License" and "BSD" matched only `__FreeBSD__`/`__NetBSD__`/`__OpenBSD__` preprocessor lines.

Each file below carries its own MIT/X11-style permission notice (the text "Permission is hereby granted, free of charge, to any person obtaining a copy of this software ... The above copyright notice and this permission notice [(including the next paragraph)] shall be included in all copies or substantial portions of the Software ... THE SOFTWARE IS PROVIDED \"AS IS\""):

| File | Compiled into the binary | Copyright lines (as written) |
| --- | --- | --- |
| `xf86drm.c:9-32` | yes (library source) | Precision Insight, Inc. (1999); VA Linux Systems, Inc. (2000) |
| `xf86drmMode.c:11-32` | yes | Tungsten Graphics, Inc.; Dave Airlie; Jakob Bornecrantz (all 2007-2008) |
| `xf86drmHash.c:4-24` | yes | Precision Insight, Inc. (1999) |
| `xf86drmRandom.c:4-24` | yes | Precision Insight, Inc. (1999) |
| `xf86drmSL.c:4-24` | yes | Precision Insight, Inc. (1999) |
| `xf86drm.h:9-20…` | header, in the binary through inlined code and macros | Precision Insight (1999, 2000); VA Linux (2000) |
| `xf86drmMode.h:12-29…` | header | Tungsten Graphics; Dave Airlie; Jakob Bornecrantz (2007-2008) |
| `include/drm/drm.h:11-22…` | header | Precision Insight (1999); VA Linux (2000) |
| `include/drm/drm_mode.h:2-21…` | header | Dave Airlie, Jakob Bornecrantz (2007); Red Hat (2008); Tungsten Graphics; Intel Corporation (2007-2008) |
| `include/drm/drm_fourcc.h:2-11…` | header | Intel Corporation (2011) |
| `libdrm_lists.h:3-22…` | internal header | Tungsten Graphics, Inc., Bismarck, ND (2006); wording says "sub license" |
| `util_math.h:2-17…` | internal header | Advanced Micro Devices, Inc. (2014) |
| `xf86atomic.h:2-18…` | internal header | Intel Corporation (2009) |
| `libsync.h:3-9…` | header, used if the sync helpers are included | Collabora Ltd. (2015-2016); Google, Inc. (2012) |

Differences in wording among them: `xf86drmMode.c` and `xf86drmMode.h` say "shall be included in all copies or substantial portions", the others "(including the next paragraph)". Both are the same permission with the same condition (keep the notice). Not every header's notice was read in full (the `…` rows were read for the first lines, the copyright holders and the start of the permission text); the other files of the tree that the board binary does not compile (GPU drivers `amdgpu/`, `intel/`, `radeon/` and the rest) were **not read**.

## 4. What a statically linked binary needs

### 4.1 Not distributed (copied to a board's `/tmp`, run, deleted; never committed)

- **Inferred:** The MIT permission text grants the right "to use, copy, modify, merge, publish, distribute, sublicense, and/or sell". Its only condition is that the notice be included "in all copies or substantial portions of the Software". Running a build on a board for a test is use. Copying it between the project's own machines is not a handover to another party. So the notice condition has nothing to bite on, and **no notice must be shipped**, for libdrm or for libliftoff (MIT, `LICENSE` above). Building libliftoff for the board against this libdrm is allowed by the notices.
- **Inferred:** No licence read here has a source-offer, network-use or relinking clause, so static linking adds no obligation beyond the notice condition above.
- Housekeeping that costs nothing (**inferred** as good practice, not a requirement): keep the cached source trees (they carry the notices) next to the build record, and keep the binary out of git. `NOTICE` says "This repository does not include third-party source code", which stays true as long as neither the binary nor the sources are committed.

### 4.2 If it were distributed (binary handed to another party, attached to a release, put in an image, or committed)

- **Inferred:** Each copy of the binary needs the copyright notice and permission text of every MIT component whose code is in it: libliftoff (Simon Ser) and the libdrm files in §3 that were compiled in. The binary is a "substantial portion" of those sources, so the condition applies. For a binary this is normally met by a licence file or an about screen that travels with it, not by a header in the ELF.
- **Inferred:** Because libdrm has several copyright holders and no single licence file, the notices to reproduce are the ones in the five compiled `.c` files plus the headers that contributed code (macros, inline functions, structures) — in practice all rows of §3 whose files were included. Quoting each distinct copyright line once, with one copy of the permission text, is a reading of the text, not something a source says.
- **Inferred:** The notices in the project's own text stay Apache-2.0 for the project's code; this binary mixes Apache-2.0 (the engine crates, if linked) with MIT code. MIT is compatible with redistribution under Apache-2.0 terms for the combined work as long as the MIT notices are kept; `docs/third-party-licences.md` §2 already states the same view for the `drm*` crates.
- If **sources** are shipped (a vendored libdrm or libliftoff tree, a tarball): the source files already carry their notices, so keep them unedited and add libliftoff's `LICENSE` file, which is a separate file in that tree. No notice would need to be added beyond the rows in §5.
- Nothing here needs a copyleft offer: no GPL/LGPL text was found in the compiled files (§3).

## 5. Rows `NOTICE` and `docs/third-party-licences` would need (text only, not applied)

Needed **only** if the binary or its sources were ever shipped. Today none applies (§4.1), and `docs/third-party-licences.md` §3.2 and §3.4 already record libdrm and libliftoff as inputs. Rows are written as proposals for a later item that owns those files.

### 5.1 `NOTICE` (append, if a binary ships)

```
This distribution includes, statically linked in the aarch64 board
binary, software under the MIT licence:

  libliftoff (https://gitlab.freedesktop.org/emersion/libliftoff),
    Copyright (c) 2019 Simon Ser
  libdrm 2.4.123 (https://gitlab.freedesktop.org/mesa/libdrm),
    Copyright 1999, 2000 Precision Insight, Inc. and VA Linux Systems, Inc.
    Copyright (c) 2007-2008 Tungsten Graphics, Inc., Dave Airlie and
      Jakob Bornecrantz
    and the other holders named in the headers of the libdrm files
    that were compiled in

The MIT permission notices of these files are in
THIRD-PARTY-NOTICES/libdrm-2.4.123.txt and
THIRD-PARTY-NOTICES/libliftoff-MIT.txt.
```

The file paths in the last paragraph are placeholders; the owner picks the layout. A shipped copy needs the texts of §3 (libdrm, all distinct copyright lines and one permission text) and of libliftoff's `LICENSE`.

Also, if sources ship, the sentence "This repository does not include third-party source code." in `NOTICE` would become false and would need rewording.

### 5.2 `docs/third-party-licences.md`

| Row to change | Change |
| --- | --- |
| §3.2 libdrm, "Basis" | Replace "the headers of the other source files were not read one by one" with a pointer to this note, which read the headers of the five compiled `.c` files and the listed headers (2026-11-29). Add that the tree has no top-level licence file |
| §3.2 libdrm, "Fit" | Add "also statically linked, with libliftoff, into the real-device cross-check binary (`tools/liftoff-crosscheck`); not distributed, no notice shipped (inferred, `docs/libdrm-licence-source.md` §4.1)" |
| §3.4 libliftoff, "Licence" / "Fit" | Add: "statically linked into the same binary; MIT, `LICENSE` read 2026-11-29 at `c4226a7`; keep the MIT notice if the binary is shipped" |
| new row in §2-style "How" tables or §3 | "Real-device cross-check binary (aarch64): libliftoff `c4226a7` + libdrm 2.4.123, MIT + MIT, built locally, copied to board `/tmp`, **not distributed**" |
| §4 "not read" list | Replace "libdrm: only the files named above were read" by the files in §3 of this note; keep "GPU driver directories of libdrm: not read" |

### 5.3 `scripts/check-*.sh`

The NOTICE-coverage gate (`scripts/check-*.sh`, from the earlier item "check that NOTICE covers every component in docs/third-party-licences") would need to be told, if it matches rows by name, that the §5.2 new row is "not distributed" and so needs no `NOTICE` line. Not read or changed here.

## 6. Not decided here

- Whether an aarch64 binary is ever distributed (SoW and owner decision).
- Which libdrm release the owner wants for the board; 2.4.123 is what is pinned and read. A different tag has to be re-read, because per-file headers may change between releases.
- Whether the owner wants a combined third-party notices file for a release.
