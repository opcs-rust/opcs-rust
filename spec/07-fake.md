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
   Chapter K).
3. Every episode passes `check_sequence` (spec/03) with no findings, errors
   or warnings.
4. The seed decides the output: the same seed gives the same episodes in the
   same order within one version of the crate. Nothing reads the clock, the
   environment, or the operating system's random source. The generator is
   not cryptographic.
5. `opcs-fake` depends only on `opcs-core` (no external crates).

Implemented in `opcs-fake/src/lib.rs`.

## Planned changes

Not in force until the code changes; see [tasks.md](../tasks.md).

- **Bounded drawing** (D6). Generating an episode always ends: after a fixed
  number of rejected draws, use a known valid code or leave out the optional one.
- **Fixed output** (C2, supports rule 4). A test holds the expected episodes for
  one seed, so a change to the generator is noticed.
