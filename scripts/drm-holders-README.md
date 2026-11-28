# drm-holders.sh

Read-only list of processes that hold DRM nodes (`/dev/dri/card*`,
`/dev/dri/renderD*`) open. It sends no signals, writes nothing and needs no
root. It belongs to the board-side figures work, which is outside the
milestones and says nothing about M1, M2 or M3.

```sh
sh scripts/drm-holders.sh [--proc DIR] [--debugfs DIR]
```

Output lines:

- `HOLDER date=<ISO8601> node=<cardN|renderDN> pid=<pid> comm=<comm>`: one per
  process and node.
- `HOLDER none`: nothing holds a node.
- `CLIENT dri=<n> <row>`: rows of `/sys/kernel/debug/dri/<n>/clients`
  (readable only as root with debugfs mounted); the `master` column is `y` for
  the DRM master.
- `# note: ...`: what could not be read (other users' `/proc/<pid>/fd`,
  debugfs).

`--proc` and `--debugfs` point at fake trees; `scripts/drm-holders.test.sh`
uses them and never reads the real `/dev/dri`.

## When m2scene exits 2

m2scene exits 2 when it cannot become DRM master. The session must not stop
the holder. Instead:

1. Run `sh scripts/drm-holders.sh` right after the failure and keep the output
   in the raw-log directory next to the m2scene log.
2. If it shows only `# note:` lines and no holder, other users' processes are
   invisible without root; say so.
3. Report in the observed page: m2scene exited 2, the `HOLDER` lines (`comm`
   and `pid` only; no host names or addresses), and that nothing was stopped.
   A `CLIENT` row with master `y` names the master.
4. Do not retry by stopping the compositor. Mark the board as "not measured:
   DRM master held".

Test: `sh scripts/drm-holders.test.sh`.
