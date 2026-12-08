# 03 — Sequencing and usage checks

Source: NCCS OPCS-4 (2025). `check_sequence` reads an episode's codes in
recorded order. Each code from Chapters A–X opens a **group**; the Y and Z
codes after it belong to that group (PConvention 2, PChSZ1). Findings are
ordered by position, then by rule number below.

1. **Subsidiary codes are never primary** (PRule 7, PChSZ1) — error. A
   Chapter Y or Z code (overflow categories included) in position 0.
2. **Y before Z** (PGCS14) — error. Within one group, a Chapter Y code
   after a Chapter Z code.
3. **Retired codes** (PRule 6) — error. G80.2, L99.1, M06.4, M16.4, M28.1,
   M28.2, M28.3, P15.3, X15.3, and every code in categories R03, X63, X64.
4. **Paused procedures** (Appendix 1) — warning. M53.3, M53.6, M57.1,
   P23.6, P23.7, P24.6, Q54.6: valid, but the coder should confirm with the
   responsible consultant.
5. **No laterality on Chapter K** (PCSZ2, PChSK2) — error. A Z94 code in a
   group opened by a Chapter K code. Laterality codes used in the
   standards' examples: Z94.1 bilateral, Z94.2 right, Z94.3 left.
6. **Unknown overflow category** (PRule 5) — warning. An `O` code no
   chapter lists (spec/02 rule 3); rules 1, 2 and 5 cannot place it.

Out of scope (needs clinical judgement or Tabular List notes): whether a
site or laterality code was *required* (PCSZ1, PCSZ2 first paragraph),
paired-code notes, includes/excludes notes, and principal/extended
categories (spec/02 rule 4).

Implemented in `opcs/src/sequence.rs`, `opcs/src/status.rs`,
`opcs/src/laterality.rs`.
