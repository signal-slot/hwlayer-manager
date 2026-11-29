# WP5 upstream activity: libliftoff, drm-lease-manager, meta-agl-drm-lease

Input to the WP5 maintenance and upstream-sequence decisions. It draws **no
conclusion about upstream acceptance**. It holds no names or e-mail addresses
of individuals; committer counts are numbers only.

## Status: libliftoff and drm-lease-manager from clones; meta-agl-drm-lease not obtained

On 2026-11-29 libliftoff and drm-lease-manager were fetched into scratch
repositories (all heads and tags) and their figures read from them. The
commit counts come from `git log` output lines (a later `git rev-list
--count --since='12 months ago'` on drm-lease-manager agreed: 2), branch dates
from `git for-each-ref --sort=-committerdate`. The meta-agl-drm-lease fetch was refused, so that repository has
only the `ls-remote` result (HTTP 403). Everything unread is marked **not
measured**; nothing was estimated.

The `ls-remote` figures are **read from source (2026-11-29)**: the server's
own ref advertisement, no clone needed.

## libliftoff (`https://gitlab.freedesktop.org/emersion/libliftoff.git`)

| Item | Value |
| --- | --- |
| HEAD (`refs/heads/master`) | `c4226a79b7a52f59bb51789b1eda112658609125`, read from source (2026-11-29) |
| HEAD commit date | 2026-08-24, read from source (2026-11-29, clone of `master`) |
| Latest tag | `v0.5.0` (commit `8b08dc1c14fd019cc90ddabe34ad16596b0691f4`, committed 2024-05-28), read from source (2026-11-29). It is the highest by version order and, of the tags checked, the newest by date (`v0.4.1`: 2023-03-05); the other tags' dates were not read |
| Commits on `master`, last 12 months (since 2025-11-29) | 1, read from source (2026-11-29) |
| Commits on `master`, last 24 months (since 2024-11-29) | 12, read from source (2026-11-29) |
| Distinct committers, 12 / 24 months | 1 / 4, read from source (2026-11-29); counted by eye from the committer-address column of `git log`, never written down here |
| Branches on the server (15) | Last commit date per branch, read from source (2026-11-29): `master` 2026-08-24, `ignore-hotspot` 2026-08-22, `bench-count` 2024-05-21, `v0.4` 2023-03-05, `ci-cross-x86` 2023-02-22, `candidates-crtc-mask` 2022-09-08, `init-plane-crtc` 2022-08-19, `zpos-2x-fail` 2021-12-14, `trace` 2021-10-25, `drm-logs-hack` and `primary-plane-special-case` 2021-08-18, `github/fork/subdiff/log` 2020-03-18, `subdiff-log` 2020-03-10, `github/fork/matthoosier-garmin/set-global-drm-properties` 2019-11-08, `basic-props` 2019-10-19. Two branches (`master`, `ignore-hotspot`) have a commit within the last 12 months (since 2025-11-29) |

## drm-lease-manager (`https://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager`)

| Item | Value |
| --- | --- |
| HEAD (`refs/heads/master`) | `68c48758c46d93c8e83abb2fb1ec168fa13d1a53`, read from source (2026-11-29); same commit as the pin in `docs/dlm-aarch64.md` |
| HEAD commit date | 2026-08-28, read from source (2026-11-29, clone) |
| Latest tag | `19.90.0` (also `trout/19.90.0`, `trout_19.90.0`), the tagged commit committed 2024-08-21, read from source (2026-11-29). Highest by version order; other tag dates not read |
| Commits on `master`, last 12 months (since 2025-11-29) | 2, read from source (2026-11-29) |
| Commits on `master`, last 24 months (since 2024-11-29) | 2, read from source (2026-11-29) |
| Distinct committers, 12 / 24 months | 2 / 2, read from source (2026-11-29); counted by eye from `git log` output, never written down here |
| Release branches | `master` plus AGL release-name branches and three `sandbox/...` branches. Last commit date per branch, read from source (2026-11-29): `vimba` 2026-09-02, `master` 2026-08-28, `unagi` 2026-03-30, `trout` 2025-06-20, `salmon` 2025-01-10, `ricefish` 2024-07-01, `quillback` 2024-02-13, `pike` 2023-07-31, `octopus` 2023-02-01, `needlefish` 2022-08-06, `marlin` 2022-06-08, `sandbox/dhobsong/named-lease-and-config` 2022-04-05, `sandbox/dhobsong/multi-conn-lease-wip` 2022-03-16, `lamprey` 2021-07-13, `sandbox/dhobsong/keep-lease-on-disconnect` 2021-03-31. Three branches (`vimba`, `master`, `unagi`) have a commit within the last 12 months (since 2025-11-29) |
| Gerrit changes | The advertisement lists 36 `refs/changes/NN/NNNNN` numbers. Gerrit keeps merged and abandoned changes there too, so this is **not** a count of open reviews; open count not measured |

## meta-agl-drm-lease (`https://gerrit.automotivelinux.org/gerrit/AGL/meta-agl-drm-lease`)

Not fetched. On 2026-11-29 `git ls-remote` of that URL failed with
`HTTP 403` ("The requested URL returned error: 403"), observed 2026-11-29.
The reason behind the 403 is not known: it may be a wrong repository path (the
real project path under `AGL/` was not confirmed) or an access rule on the
server. HEAD, tag, branches, counts: not measured. The path came from the plan
text, not from a repository document; confirm it before retrying.

## Commands used and to run

Run on 2026-11-29 (read from source via the server):

```sh
git ls-remote --heads --tags https://gitlab.freedesktop.org/emersion/libliftoff.git
git ls-remote https://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager
git ls-remote https://gerrit.automotivelinux.org/gerrit/AGL/meta-agl-drm-lease   # HTTP 403
```

To fill the `not measured` cells, from clones in a scratch directory (not run):

```sh
git clone https://gitlab.freedesktop.org/emersion/libliftoff.git libliftoff
git clone https://gerrit.automotivelinux.org/gerrit/src/drm-lease-manager dlm
# then, inside each clone in turn:
git log -1 --format='%H %cs' origin/HEAD
git describe --tags --abbrev=0 origin/HEAD
git for-each-ref --sort=-creatordate --count=1 refs/tags
git rev-list --count --since='12 months ago' origin/HEAD
git rev-list --count --since='24 months ago' origin/HEAD
git log --since='12 months ago' --format=%ce origin/HEAD | sort -u | wc -l
git log --since='24 months ago' --format=%ce origin/HEAD | sort -u | wc -l
git for-each-ref --sort=-committerdate --format='%(refname:short) %(committerdate:short)' refs/remotes/origin
```

Print only the counts of committers, never the list. Tag every figure
`read from source (YYYY-MM-DD)`.
