# coexistence-summary

`scripts/coexistence-summary.py` turns the outputs of a two-client DRM coexistence run (WP5-07: two harness
instances on drm-lease-manager leases, or a compositor plus a harness) into one stable verdict line per case and
an overall verdict. Python 3, standard library only; run with `-I`. It reads files only and touches no board.
It reads the same record lines as `scripts/harness-summary.py` (`lease`, `output`, `commit`, `modeset`,
`VERDICT`, `error`) but does not import it.

```
python3 -I scripts/coexistence-summary.py \
  --case order1 --client weston=weston.log --client harness=harness.log --dlm dlm.log \
  --case order2 --client hdmi=hdmi.log --client dsi=dsi.log --dlm dlm2.log
```

`--case NAME` opens a case. `--client LABEL=FILE` (repeat per client) and `--dlm FILE` (optional, one) belong to
the case opened last.

## Output

```
CASE <name> <label>=<access>(commits ok=N fail=N errors=<list>) ... dlm=<state> RESULT <verdict>
OVERALL <verdict>
```

- access: `lease` (a `lease route=` record), `master` (an `output` record without a lease, or Weston's
  `Output '...' enabled`), `none`. A Weston log with `using imported DRM device fd` and an enabled output, and no
  `Could not get DRM lease`, is `lease` (see Lessee Weston).
- commits: count of `commit` and `modeset` records; one with `result=` other than `ok` or an `error=` field, or a
  text `commit failed`, counts as fail. `n/a` when no record shows commits (a compositor log, for example).
- errors: `EBUSY`, `EACCES`, `EPERM` (by name, strerror text or `os error 16/13/1`), `MASTER` (a master or
  compositor failure with no errno), `LEASE` (`Could not get DRM lease`), `-` for none.
- dlm: `refused` (`drmModeCreateLease failed`, `Can't fulfill lease request`, `lease refused`; the errno is
  appended), `quiet` (no refusal; drm-lease-manager does not log grants, so this is no proof of a grant),
  `not-given`.

Case verdicts: `COEXIST-SECOND-MASTER-FAILED` if any client shows an access error or the dlm log shows a refusal;
else `COEXIST-INCOMPLETE` if fewer than two clients, a client has access `none`, or a client has a non-PASS
`VERDICT`; else `COEXIST-OK`. Overall: SECOND-MASTER-FAILED if any case is, else INCOMPLETE if any case is, else
OK. So a run that records both start orders overall reads SECOND-MASTER-FAILED when one order was refused; read the
CASE lines for the split (as the CM4 record does).

## Lessee Weston (WP5-07, OK3572-C plan)

A Weston 15.0.x with the AGL drm-lease patches, started as `weston --drm-lease=<name>`, gets its fd from
libdlmclient. Phrases, tag `read from source` (Weston 15.0.0, kms.c `init_kms_caps`, and
`docs/agl-drm-lease-patches-source.md` rows 3-5); **not yet observed on the board**:

- `using imported DRM device fd`: the upstream line `using %s` (device name) with the name the patch gives an
  imported fd. The combination is inferred from those two sources. Fallback prints `using /dev/dri/cardN`.
- `Could not get DRM lease <name>`: the patch's failure log; Weston then opens the card itself.

Classification: imported-fd line plus `Output '...' enabled` gives `access=lease`. `Could not get DRM lease` adds
error token `LEASE` and the client is then `master` if its output came up. Verdict: a case with a `LEASE` token is
`COEXIST-INCOMPLETE` (the lease was not obtained, so no coexistence was tested), unless the fallback also hit an
access error (`EBUSY`, `drmSetMaster failed`, `failed to create compositor`, ...), which gives
`COEXIST-SECOND-MASTER-FAILED` as before. Exit codes are unchanged. Logs without these phrases classify as before.
Whether the run needed the kernel's permission bypass is not judged here.

## Exit codes

0 `COEXIST-OK`, 1 `COEXIST-SECOND-MASTER-FAILED`, 3 `COEXIST-INCOMPLETE`, 2 usage or input error (message on
stderr, starts with `error:`).

## Limits

The log shapes of Weston and drm-lease-manager are matched by phrase, taken from the CM4 record
(`docs/observed/bcm2711-cm4-coexistence-2026-12-08.md`) and Weston's usual `Output '...' enabled`; the Weston
phrases are inferred (the lessee phrases: read from source, see above), not observed on the OK3572-C. Check a new log by eye. The script judges logs, not pictures;
the KVM check of HDMI-A-1 stays with `scripts/camera-check.py`.

## Test

`sh scripts/coexistence-summary.test.sh` (synthetic fixtures in `scripts/coexistence-summary-fixtures/`, no
addresses or host names). Like the other `scripts/*.test.sh` it is run by hand only: `docs/ci.md` says CI does
not run them.
