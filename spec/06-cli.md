# 06 — Command-line interface

The `opcs` binary (crate `opcs-cli`) exposes the library on the command
line. Output is plain text, one record per line, deterministic.

1. `opcs parse <CODE>...` prints, per code: canonical form, category,
   chapter letter and title (or `unknown chapter`), and `other specified`
   / `unspecified` for `.8` / `.9`. Any unparsable code is an error.
2. `opcs check <CODE>...` runs `check_sequence` (spec/03) on the codes in
   order and prints each finding's `Display` line. Exit status is 1 when
   any finding is an error, else 0 (warnings alone exit 0).
3. `opcs chapters` prints the 24 chapters: letter, title, and published
   ranges (spec/02), tab-separated.
4. `opcs standard <ID>` prints a standard's id, title, and page (spec/04);
   an unknown id is an error.
5. `opcs title --release <FILE> <CODE>...` and
   `opcs search --release <FILE> <WORDS>...` load a release file (spec/05)
   and print `CODE<TAB>TITLE` lines; a code absent from the release prints
   `CODE<TAB>(not in release)` and makes the exit status 1.
6. Usage errors (including non-UTF-8 arguments), parse errors, unreadable
   files, empty search queries, and unknown ids print a message to stderr
   and exit 2. `opcs --help` (or no arguments) prints
   usage to stdout and exits 0.
7. `opcs fake [--count <N>] [--seed <N>]` prints synthetic episodes
   (spec/07), one per line, codes separated by spaces. `N` for `--count` is
   1–10000, default 1; the seed defaults to 0.

## Planned changes

Not in force until the code changes; see [tasks.md](../tasks.md).

- **Write failures** (D1, amends rule 6). If output cannot be written, print a
  message to stderr and exit 2. A broken pipe is not a failure.
- **Version and help** (D2). `opcs --version` prints the name and version.
  `--help` after any command prints usage. Both exit 0.
- **Option order** (D2, amends rule 5). `--release <FILE>` may come before or
  after the codes or words, once.
