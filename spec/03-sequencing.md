# 03 — Sequencing and usage checks

Source: NCCS OPCS-4 (2026). `check_sequence` reads an episode's codes in
recorded order. Each code from Chapters A–X opens a **group**; the Y and Z
codes after it belong to that group (PConvention 2, PChSZ1). Findings are
ordered by position, then by rule number below. Printed findings count
positions from 1; `Finding::index` is zero-based.

1. **Subsidiary codes are never primary** (PRule 7, PChSZ1) — error. A
   Chapter Y or Z code (overflow categories included) in first position.
2. **Y before Z** (PGCS14) — warning. Within one group, a Chapter Y code
   after a Chapter Z code. A harvest code (Y54–Y67, Y69, Y83) or a biopsy
   code (Y20, Y23) is not a finding: PGCS12 and the PGCS10 examples put it
   after the first site, with its own site and laterality, so it starts a new
   Y-then-Z run in the group. Other codes are a warning, not an error, because
   the sequence does not say which procedure a Chapter Y code belongs to.
   [NCCS 2026, pp. 43–50](https://classbrowser.nhs.uk/ref_books/OPCS-4.11_NCCS-2026.pdf)
   requires Y before Z for the same intervention. The warning expresses
   uncertainty about that association. Exit 0 alone cannot certify compliance.
3. **Retired codes** (PRule 6, pp. 24–25) — error. E63.2, E63.3, E63.4,
   G80.2, G80.3, H05.2, H06.1, H06.3, H06.5, H07.3, H07.5, H08.2, H08.3,
   H08.6, H09.6, H10.1, H10.6, H11.6, H30.3, H30.4, H30.5, H44.3, L74.1,
   L99.1, M06.4, M10.5, M11.2, M11.3, M16.4, M21.1, M28.1, M28.2, M28.3,
   M30.4, P15.3, Q35.4, Q36.2, R40.2, T46.1, X15.3, X35.1, Y76.1, Y76.2,
   Y76.3, Y76.4, Y76.6, and every code in categories H68, H69, H70, J17, J53,
   J74, M27, R03, X63, X64.
4. **Paused procedures** (Appendix 1) — warning. M53.3, M53.6, M57.1,
   P23.6, P23.7, P24.6, Q54.6: valid, but the coder should confirm with the
   responsible consultant.
5. **No laterality on Chapter K** (PCSZ2, PChSK2) — error. A Z94 code in a
   group opened by a Chapter K code. Laterality codes used in the
   standards' examples: Z94.1 bilateral, Z94.2 right, Z94.3 left.
6. **Unknown overflow category** (PRule 5) — warning. An `O` code no
   chapter lists (spec/02 rule 3); rules 1, 2 and 5 cannot place it. It ends
   the current group, and rules 2 and 5 report nothing until a code from
   Chapters A–X opens another.
7. **Residual subdivision on an extended category** (PRule 5) — error.
   Reject `.8` and `.9` on every extended category in spec/02 rule 4.
   This check is independent of chapter, position and release membership.
8. **"Conversion from" code first** (PGCS16) — error. A `.0` code in first
   position. Subdivision `.0` always means "conversion from" and must follow the
   "conversion to" code.

The NCCS list for rule 3 omits H07.3, which the
[OPCS-4.11 Tabular List](https://classbrowser.nhs.uk/OPCS-4.11/volume1-p2-3.html#H07)
marks as retired. The other retired codes are in both. The harvest and biopsy
categories in rule 2 and the meaning of `.0` in rule 8 were checked against
the whole Tabular List.

Out of scope (needs clinical judgement or Tabular List notes): whether a
site or laterality code was *required* (PCSZ1, PCSZ2 first paragraph),
whether a "conversion from" code has the right partner (PGCS16 allows noted
exceptions), paired-code notes, and includes/excludes notes.

Implemented in `opcs-core/src/sequence.rs`, `opcs-core/src/status.rs`,
`opcs-core/src/laterality.rs`.
