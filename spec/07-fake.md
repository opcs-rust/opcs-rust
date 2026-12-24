# 07 — Fake data

Synthetic OPCS-4 coded episodes for tests and demonstrations, from crate
`opcs-fake`. Project behaviour, not part of the NCCS.

1. Fake codes are structurally plausible: the category is drawn from the
   published ranges (spec/02 rule 2) and the subdivision is 1–9. No release
   content is used, so a code **may not exist** in any OPCS-4 release, and an
   episode carries no clinical meaning. Never use it as coded clinical data.
2. An episode is one or two groups. Each group is a Chapter A–X code, then
   optionally a Chapter Y code, then optionally a Chapter Z site code (never
   category Z94), then optionally a laterality code (Z94.1–Z94.3, never on
   Chapter K). Drawing always ends: after 1000 rejected draws an optional code
   is left out, and A01.1 stands in for the Chapter A–X code.
3. Every episode passes `check_sequence` (spec/03) with no findings, errors
   or warnings.
4. The seed decides the output: the same seed gives the same episodes in the
   same order within one version of the crate. The crate never reads the clock,
   the environment, or the operating system's random source; the `opcs` command
   picks a random seed when it is given none (spec/06 rule 7). The generator is
   not cryptographic. A test holds the expected episodes for one seed, so a
   change to the output is noticed.
5. `opcs-fake` depends only on `opcs-core` (no external crates).

Implemented in `opcs-fake/src/lib.rs`.
