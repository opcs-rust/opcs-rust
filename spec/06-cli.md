# 06 — Command-line interface

The `opcs` binary (crate `opcs-cli`) exposes the library on the command
line. Output is plain text, one record per line, and the same every time,
except for `opcs fake` without a seed (rule 7).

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
   `CODE<TAB>(not in release)` and makes the exit status 1. `--release <FILE>`
   is given once, before or after the codes or words. Search results follow
   spec/05 rule 5. Title lookups preserve argument order.
6. Validate the arguments before opening a release file. For `title` and
   `search`, check the `--release` option first, then all requested codes
   or the search query. Invalid requests must not consume release input.
   Validate the entire file before streaming output one record at a time.
   Usage errors (including non-UTF-8 arguments), parse errors, unreadable
   files, empty search queries, and unknown ids print a message to stderr
   and exit 2. `opcs --help` (or `opcs -h`, `opcs help`, no arguments, or
   `--help` or `-h` after a command) prints usage to stdout, and `opcs --version` (or `-V`) prints
   `opcs` and the version; both exit 0. If output cannot be written, such as
   to a full disk, a message goes to stderr and the exit status is 2. A reader
   that closes the pipe early is not a failure. Stop formatting and writing
   records on the first broken pipe, including one reported by a flush.
   Preserve the command's exit status for the whole request, including
   sequencing errors and missing titles beyond the last written record.
   A stdout that was already closed (`>&-`) is tolerated because Rust's
   standard library does not report it.
7. `opcs fake [--count <N>] [--seed <N>]` prints synthetic episodes
   (spec/07), one per line, codes separated by spaces. `N` for `--count` is
   1–10000, default 1. Without `--seed`, each run picks a new random seed, so
   its episodes differ; the same seed always gives the same episodes.
