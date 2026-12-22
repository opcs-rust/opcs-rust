# 03 — Sequencing and usage checks

Source: NCCS OPCS-4 (2026). `check_sequence` reads an episode's codes in
recorded order. Each code from Chapters A–X opens a **group**; the Y and Z
codes after it belong to that group (PConvention 2, PChSZ1). Findings are
ordered by position, then by rule number below.

1. **Subsidiary codes are never primary** (PRule 7, PChSZ1) — error. A
   Chapter Y or Z code (overflow categories included) in position 0.
2. **Y before Z** (PGCS14) — error. Within one group, a Chapter Y code
   after a Chapter Z code.
3. **Retired codes** (PRule 6, pp. 24–25) — error. E63.2, E63.3, E63.4,
   G80.2, G80.3, H05.2, H06.1, H06.3, H06.5, H07.5, H08.2, H08.3, H08.6,
   H09.6, H10.1, H10.6, H11.6, H30.3, H30.4, H30.5, H44.3, L74.1, L99.1,
   M06.4, M10.5, M11.2, M11.3, M16.4, M21.1, M28.1, M28.2, M28.3, M30.4,
   P15.3, Q35.4, Q36.2, R40.2, T46.1, X15.3, X35.1, Y76.1, Y76.2, Y76.3,
   Y76.4, Y76.6, and every code in categories H68, H69, H70, J17, J53, J74,
   M27, R03, X63, X64.
4. **Paused procedures** (Appendix 1) — warning. M53.3, M53.6, M57.1,
   P23.6, P23.7, P24.6, Q54.6: valid, but the coder should confirm with the
   responsible consultant.
5. **No laterality on Chapter K** (PCSZ2, PChSK2) — error. A Z94 code in a
   group opened by a Chapter K code. Laterality codes used in the
   standards' examples: Z94.1 bilateral, Z94.2 right, Z94.3 left.
6. **Unknown overflow category** (PRule 5) — warning. An `O` code no
   chapter lists (spec/02 rule 3); rules 1, 2 and 5 cannot place it.
7. **Residual subdivision on an extended category** (PRule 5) — error.
   Reject `.8` and `.9` on every extended category in spec/02 rule 4.
   This check is independent of chapter, position and release membership.

Out of scope (needs clinical judgement or Tabular List notes): whether a
site or laterality code was *required* (PCSZ1, PCSZ2 first paragraph),
paired-code notes, and includes/excludes notes.

Implemented in `opcs-core/src/sequence.rs`, `opcs-core/src/status.rs`,
`opcs-core/src/laterality.rs`.

## Planned changes

Not in force until the code changes; see [tasks.md](../tasks.md).

- **Y after Z** (A1, amends rule 2). PGCS12 puts a harvest code, with its own
  site and laterality, after the graft site; the PGCS10 examples do the same
  for a biopsy (Y20). Such a code starts a new Y-then-Z run in the group and is
  not a finding, whether or not a Z code follows it. Any other Y code after a Z
  code becomes a warning. List the harvest categories here, from the Tabular
  List, before implementing.
- **Unknown overflow category** (A2, amends rule 6). The code ends the current
  group. Rules 2 and 5 then report nothing until a code from Chapters A–X opens
  another group.
- **Positions** (D3). Printed findings count from 1. `Finding::index` stays
  zero-based.
