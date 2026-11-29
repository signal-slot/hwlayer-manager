# check-md-links.sh

Checks relative links and `#anchor` fragments in the repository's Markdown
files. POSIX `sh`, needs `find`, `awk`, `sed`, `grep`, `tr`, `mktemp`. It does
not need git and does not touch the network.

    sh scripts/check-md-links.sh            # default paths
    sh scripts/check-md-links.sh docs       # only these paths
    sh scripts/check-md-links.sh README.md docs/glossary.md

Run it from the repository root: paths, and the default list, are relative to
the current directory.

## Arguments

The only arguments are `PATH...`, each a file or a directory. There are no
options; anything starting with `-` (for example `--bogus`) prints
`usage: <script> [PATH...]` to stderr and exits 2. A path that does not exist
prints `<script>: no such path: <path>` and exits 2.

With no argument the default paths are `README.md`, `CONTRIBUTING.md`,
`SoW.md`, `docs`, `scripts`, `tests` and `zephyr-drivers`; those that do not
exist are left out. If none exists the script exits 0 without output.

## Which files are scanned

Every `*.md` file under the given paths, found with `find` (a file path is
scanned if it ends in `.md`). Any directory named `testdata` is skipped, since
the test fixtures contain deliberately broken links. Untracked files are
scanned too.

## What counts as a link

- Inline links `[text](target)`, including `<target with spaces>` and a
  trailing `"title"`. Several links on one line are all checked.
- Skipped: targets with a scheme (`http:`, `https:`, `mailto:`, anything
  matching `letters:`), empty targets, links inside fenced code blocks
  (`` ``` `` or `~~~`) and inline code spans.
- Not checked: reference definitions (`[label]: target`) and bare URLs.
- A `?query` is dropped and `%20` is read as a space. A target is resolved
  relative to the directory of the file that holds it. A target may be a file
  or a directory; it only has to exist. A target starting with `/` is not
  taken from the repository root, it is looked up as given joined to the
  file's directory.

## Anchors

A pure `#anchor` link is checked against the headings of the same file.
`file.md#anchor` is checked against the target when it is a `.md` file;
fragments into other file types or directories are not checked. The fragment
is lowercased and must match a heading slug exactly. Headings inside fenced
code blocks are ignored. Slugs are the GitHub ones:

1. strip leading and trailing `#`s;
2. remove backticks, the `(url)` part of links and square brackets;
3. lowercase;
4. delete everything except letters, digits, spaces, `_` and `-`;
5. turn spaces into `-`;
6. a repeated slug gets `-1`, `-2`, … on the later ones.

Example: `## Hello, World! (v2)` gives `hello-world-v2`.

## Output and exit codes

One line per broken link, in file order, printed after the whole scan:

    path/file.md:12: missing target ../nothere.md
    path/file.md:30: missing anchor other.md#no-such-heading

| exit | meaning |
|---|---|
| 0 | every link resolves (no output) |
| 1 | at least one `missing target` or `missing anchor` line was printed |
| 2 | unknown option or a path that does not exist, or no temporary file |

A missing target is reported without also checking its anchor.

## Self-test

    sh scripts/check-md-links.test.sh

Runs the script on the fixtures in `scripts/testdata/check-md-links/` (good
tree, missing file, bad anchor, same-file anchor, code fences, external URLs,
duplicate headings, unknown option, missing path, several paths) and prints
`all tests passed` on success, exit 0; any failure prints a `FAIL` line and
exits 1.

## Status

Not yet wired into `scripts/check-all.sh`; run it by hand. On the tip this
README was written against (2026-11-29) the default run exits 0.
