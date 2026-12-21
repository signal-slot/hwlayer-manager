# docs

## Removed material

On 2026-12-21 the raw board evidence under `docs/` was removed from the
repository: the logs, captured command output and pictures in the directories
next to the dated board pages. Removed at the same time were the dated records
that a later record of the same subject replaces, the runbooks of finished
board sessions, unsent drafts and internal process notes.

Commit `3ec4792b` still holds all of them. `git show 3ec4792b:docs/<path>`
prints a file, and `git ls-tree -r --name-only 3ec4792b docs/<directory>/`
lists a directory. Where a page names a removed file, it gives the file's
path, or the path of the directory the file was in, in that form:
`3ec4792b:docs/<path>`.
