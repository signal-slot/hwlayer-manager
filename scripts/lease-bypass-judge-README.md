# lease-bypass-judge

> Note, 2026-12-21: the raw logs, captures and pictures that this page names without a link were removed from the repository. They remain in the git history: `git show 3ec4792b:<path>` prints one.

Does a DRM coexistence run depend on the kernel's DRM permission bypass? The
OK3572-C vendor kernel carries `CONFIG_DRM_IGNORE_IOTCL_PERMIT=y` (observed
2026-12-20, `docs/observed/ok3572-c-coexistence-2026-12-20.md`), so on that
board a client that is **not** DRM master can still create a lease and still
modeset. A session log cannot show that from the picture alone; this tool
turns the debugfs `clients` tables of a session into one verdict line.

    python3 -I scripts/lease-bypass-judge.py [--role COMMAND=ROLE]... [FILE|-]...

**The verdict is inferred from the snapshot plus upstream semantics, not from
a test of the kernel.** It is a reading of one instant of `clients` against
what upstream would have refused. Nothing here runs an ioctl, and nothing here
proves that a kernel without the bypass would fail.

## What the `master` column means (read from source)

Pinned: tag `v6.18` of `torvalds/linux`, commit
`7d0a66e4bb9081d75c82ec4957c50034cb0ea449`, read 2026-12-20 from
`https://raw.githubusercontent.com/torvalds/linux/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/drivers/gpu/drm/<file>`.
Local copies with the line counts and SHA-256 below (section *Pin*).

| # | Statement | Where |
|---|-----------|-------|
| S1 | The `master` column of `clients` is `drm_is_current_master(priv)`, printed as `y`/`n`. It says nothing about leases directly. | `drm_debugfs.c:98`, printed at `:107-117` (`:111`), table header `:82-91`, function `drm_clients_info` `:75` |
| S2 | `drm_is_current_master` is true when the file `is_master` **and** `drm_lease_owner(fpriv->master) == dev->master`. `drm_lease_owner` walks `lessor` up to the top of the lease tree. So a **lessee prints `y`**, because its lessor chain ends at the device master. | `drm_auth.c:64-70` (the test at `:69`), `drm_is_current_master` `:82-92`; `drm_lease.c:74-78` |
| S3 | A lessee file is built with `lessee_priv->master = lessee; lessee_priv->is_master = 1;`, so a lease fd created by `DRM_IOCTL_MODE_CREATE_LEASE` is a current master from the start. | `drm_lease.c:560-563` |
| S4 | Every ioctl that creates, lists or revokes a lease, and every modesetting ioctl, is flagged `DRM_MASTER`. | `drm_ioctl.c`: `CREATE_LEASE` `:724`, `LIST_LESSEES` `:725`, `GET_LEASE` `:726`, `REVOKE_LEASE` `:727`, `MODE_ATOMIC` `:694`, `MODE_SETCRTC` `:667`, `MODE_PAGE_FLIP` `:686` |
| S5 | `DRM_MASTER` is refused with `-EACCES` unless `drm_is_current_master(file_priv)`. This is the one check `CONFIG_DRM_IGNORE_IOTCL_PERMIT` removes. | `drm_ioctl.c:592-614`, the `DRM_MASTER` test at `:603-606` |

Together: upstream, **the only clients that may create a lease or modeset are
the device master and the lessees of that master** — which is exactly what the
`master` column prints as `y` (S1, S2, S3, S5). A client on the card that
prints `n` while doing one of those things could only have done it because the
kernel let a non-master through.

## The verdict

Roles are given by the caller with `--role COMMAND=ROLE`:

| Role | Means | Decides the verdict |
|---|---|---|
| `lessor` | the process that creates the leases (`drm-lease-manager`) | yes |
| `lessee` | a process holding a lease fd | yes |
| `master` | the process meant to own the card and modeset it (a compositor driving `card0` directly) | yes |
| `other` | anything else (a render-only client, a helper) | no |

Per snapshot:

| Verdict | Condition | `reason=` |
|---|---|---|
| `NEEDED` | a labelled `lessor`, `lessee` or `master` row prints `master=n` | `lessor-not-master`, `lessee-not-master`, `modeset-client-not-master` (the first offending row, in table order) |
| `NOT-NEEDED` | at least one labelled row and every labelled row prints `master=y` | `all-labelled-clients-master` |
| `UNKNOWN` | the table has no rows | `no-clients` |
| | rows exist but no label matched one | `no-role-labels` |
| | no `clients` table in any input | `no-clients-tables` |

The overall line takes the worst verdict over all snapshots, `NEEDED` over
`UNKNOWN` over `NOT-NEEDED`, and reports the reason of the first snapshot with
that verdict.

Exit codes: **0** `NOT-NEEDED`, **1** `NEEDED`, **3** `UNKNOWN`, **2** usage
(bad `--role`, no input, unreadable file).

## Output

    SNAPSHOT name=<file>#<i> section=<title> clients=<n> labelled=<n> master-y=<n> master-n=<n> verdict=<V> reason=<slug> detail=<list>
    BYPASS <V> reason=<slug> detail=<list> snapshots=<n> needed=<n> unknown=<n> not-needed=<n> labels-unused=<list>

One `SNAPSHOT` line per `clients` table found, in the order printed; empty
fields print as `-`. `name=` is the input's base name and a 1-based index.
`section=` is the marker directly above the header (`clients` when there is
none). `detail=` lists the offending rows as `comm(tgid)`.
`labels-unused=` lists `--role` labels that matched no row, which catches a
typo or a process that never opened the card.

## Input

A snapshot is a debugfs `clients` table: a header line whose first token is
`command` and that also carries `tgid` and `master`, followed by rows with the
same number of whitespace-separated fields. The columns are found by name from
the header, so a kernel that also prints `name` and `id` parses as well as one
that prints the seven columns of the OK3572-C captures. The `dev`, `a`
(authenticated) and `uid` columns are read but do not affect the verdict.

Three shapes are accepted, because the session logs carry all three:

- the raw table (`cat /sys/kernel/debug/dri/0/clients`);
- a `=== clients` section of a drm-lease-state-snapshot dump;
- a `--- clients` section of a session log such as
  `docs/observed/ok3572-c-coexistence-2026-12-20/session/case-a-order2.txt`.

A file may hold several tables; each becomes one `SNAPSHOT` line. A line such
as `CLIENT dri=0   command  tgid dev master ...` (the holders section of a
state dump) is **not** a snapshot and is skipped: its first token is not
`command`.

With no `FILE` argument, or with `-`, the input comes from stdin.

A `--role` label matches the `command` column exactly, or, when the row is 15
characters long, as a prefix of the label: `comm` is cut to 15 characters, so
the row `drm-lease-manag` is matched by the label `drm-lease-manager`.

## What the verdict does not say

- **It cannot see drawing.** A `clients` table lists open files, not which one
  submitted a frame. The tool trusts the caller's role labels for "this
  process is meant to modeset or to hold a lease". Label a process `other` and
  it never decides anything.
- **A lessor at `master=n` has one innocent explanation**: it created its
  leases while master and dropped master afterwards. The tool does not
  distinguish that from the bypass, and reports `NEEDED` anyway (inferred).
  The same goes for a lessee at `n`, whose lease owner could have stopped
  being the device master. Both shapes mean "this run is not the shape
  upstream allows", which is what the coming session has to know.
- **`NOT-NEEDED` is weak.** It says every labelled client is a current master,
  so no bypass was needed *for those clients at that instant*. It is not a
  test of a kernel without the bypass.
- **It says nothing about the board.** The kernel that produced a snapshot may
  or may not carry `CONFIG_DRM_IGNORE_IOTCL_PERMIT`; the tool infers what the
  snapshot would have meant on an upstream kernel.

## Fixtures

`scripts/lease-bypass-judge-fixtures/`, all redacted synthetic copies shaped
like the 2026-12-20 captures (process names and column layout are real, pids
and timestamps are not, and no address or host name appears):

| Fixture | Shape | Verdict |
|---|---|---|
| `case-a-lessor-not-master.clients` | the bare table of `case-a-order1-lease-state.txt`: weston `y`, drm-lease-manag `n`, drm-harness `y` | `NEEDED` `lessor-not-master` |
| `case-a-modeset-client-not-master.clients` | two `--- clients` sections of `case-a-order2.txt`: a modesetting weston at `n` beside a master harness | `NEEDED` `modeset-client-not-master` |
| `case-b-proper-lease.clients` | a `=== clients` section of `case-b-start.txt`: the lessor and two lessees, all `y`; a holders section that must not be read as a second table | `NOT-NEEDED` |
| `dlm-weston-lessee-harness-lessee.clients` | **synthetic, not observed**: the shape the coming lessee session is expected to have, a Weston that is a real lessee at `y` | `NOT-NEEDED` |
| `clients-with-name-and-id-column.clients` | a newer kernel's header with `name` and `id` columns | `NOT-NEEDED` |
| `clients-empty.clients` | a header with no rows | `UNKNOWN` `no-clients` |

Run `sh scripts/lease-bypass-judge.test.sh`; it checks each fixture's exit
code, its `BYPASS` line, and the exact `SNAPSHOT` lines.

## Pin

Read from source, 2026-12-20, tag `v6.18` commit
`7d0a66e4bb9081d75c82ec4957c50034cb0ea449` of `torvalds/linux`, files under
`drivers/gpu/drm/`:

| File | Lines | SHA-256 |
|---|---|---|
| `drm_auth.c` | 450 | `cd7fe742cd880dda62b19073c97e9199f23197df02a82518bc9914f139933970` |
| `drm_debugfs.c` | 876 | `5dc15f65047b3cc6d49de6761c89afd98196d9f38341334da199c434b1bbfff3` |
| `drm_ioctl.c` | 939 | `d64d3ab72e919ba17edb14febdc8b60b43cfa24c54a175e76e8772ecf7244f7c` |
| `drm_lease.c` | 733 | `74e3674d35c456764e8fe848e8f01f3e5e24a05889b6b909f1d09412e6b28685` |

The lease model the tool relies on is described in the kernel's own comment at
`drm_lease.c:21-66`: an *owner* is a master with `lessor == NULL` and is the
one `dev->master` points at; a *lessee* leases from one lessor and is not
allowed to lease on.