# Weston 16.0.2: licence headers of the DRM backend files

Status: read from source (2026-11-29). No legal conclusion is drawn here.
Legal compatibility with this repository's Apache-2.0 licence is left to the
owner; see [wp5-licence-options.md](wp5-licence-options.md), which listed these
headers as unread.

## Source pin

- Repository: `https://gitlab.freedesktop.org/wayland/weston.git`, shallow
  clone (`--depth 1 --branch 16.0.2`), read from source (2026-11-29).
- Commit checked out: `530ae6c769d2fd55ea5157542654810be81a3193`
  (read from source (2026-11-29), `.git/HEAD` of the clone).
- `git ls-remote` lists `refs/tags/16.0.2` as
  `41d888493b03573ee455d3079bef57d8a1502f29`. That is the annotated tag
  object (git warned "is not a commit"); the commit is the one above.

## COPYING

Read from source (2026-11-29): `COPYING` lists five copyright lines
(Kristian Høgsberg 2008-2012, Intel Corporation 2010-2012, Benjamin Franzke
2010-2011, Collabora, Ltd. 2011-2012, Red Hat 2010) and the MIT permission
text, then states: "The above is the version of the MIT "Expat" License used
by X.org".

## libweston/backend-drm: per-licence counts

Read from source (2026-11-29). 15 files match `*.c` / `*.h` in the directory
(`meson.build` is not a C file and was not counted).

| Licence text in the header | Files |
| --- | --- |
| MIT permission text ("Permission is hereby granted, free of charge ...", warranty disclaimer), no SPDX line | 15 |
| Any other licence (GPL, LGPL, Apache, BSD, ...) | 0 |
| No licence header | 0 |

A grep for `SPDX`, `GPL`, `LGPL` and `Licensed` over `libweston/backend-drm`,
`include/libweston/backend-drm.h` and `libweston/meson.build` found no match:
the files carry no SPDX identifier.

By copyright holders named in the header (read from source (2026-11-29)):

| Copyright lines | Files | Which |
| --- | --- | --- |
| Høgsberg 2008-2011, Intel 2011, Collabora 2017-2018, General Electric Company 2017-2018, DisplayLink (UK) 2018 (Collabora's years also include 2024 in `modes.c`) | 10 | `drm.c`, `drm-gbm.c`, `drm-virtual.c`, `drm-internal.h`, `drm-kms-enums.h`, `fb.c`, `kms.c`, `modes.c`, `state-helpers.c`, `state-propose.c` |
| Collabora 2021-2022 only | 1 | `kms-color.c` |
| Collabora 2025-2026 only | 2 | `colorops.c`, `colorops.h` |
| Intel 2012, Red Hat 2010 ("libbacklight" header, authors Matthew Garrett and Tiago Vignatti) | 2 | `libbacklight.c`, `libbacklight.h` |

Wording: the MIT permission text is the same grant in every file. The line
wrapping differs between files (for example `colorops.c` wraps "(including the
/ next paragraph)"; `libbacklight.*` has "(including the next" on one line).
A full word-by-word comparison of the 15 bodies was not done (not measured).

## Lease protocol implementation files

Read from source (2026-11-29): the 16.0.2 tree contains no DRM lease protocol
implementation. A case-insensitive search of the whole checkout (excluding
`.git`) for `drm_lease`, `drm-lease` and `wp_drm_lease` returned no match, and
the only `lease` hits in `libweston/backend-drm/*.c`, `drm-internal.h` and
`include/libweston/backend-drm.h` are `release` (as in `buffer_release`,
`weston_plane_release`). So there are no lease files whose headers could be
counted at this commit.

This differs from what a "Weston built-in lease support" reading might assume
([weston-imx-lease.md](weston-imx-lease.md) and other source reads cover that
question). Whether any other Weston tag or the AGL patches carry lease code is
not read here (not measured); it belongs to the AGL patch read.

## Convention for a newly contributed file

Read from source (2026-11-29), `CONTRIBUTING.md` at 16.0.2, section
"Licensing":

- Weston "is licensed with the intention to be usable anywhere X.org is";
  it moved from MIT X11 to MIT Expat; the two differ in wording, with X11
  having a no-advertising clause that Expat does not.
- "New source code files should specify the MIT Expat license in their
  boilerplate, as part of the copyright statement."
- Review checklist: "The code license is the same MIT licence the project
  generally uses."

So by the written convention a new file in `libweston/backend-drm` would carry
the MIT Expat boilerplate with its own copyright line, as `colorops.c` (2025-2026)
does. The recent files do not use SPDX lines.

## Comparison with this repository (facts only)

- `LICENSE` here is the Apache License, Version 2.0 text; `NOTICE` states
  "This product is licensed under the Apache License, Version 2.0."
- Weston's backend-drm headers state the MIT permission text, and
  `CONTRIBUTING.md` asks new files to state MIT Expat. The two licence texts
  are different texts.
- Whether code under one can be offered under the other, and which licence the
  owner offers the code under, is not decided here. See
  [wp5-licence-options.md](wp5-licence-options.md).
