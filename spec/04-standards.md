# 04 — Index of Standards

1. `opcs::standards::STANDARDS` transcribes the 171 identified standards of the NCCS
   OPCS-4 (2026) "Index of Standards": identifier, title, page. Only these
   citation labels are reproduced, not the standards' text.
2. Identifiers are stored without spaces (`PRule7`); lookup ignores
   whitespace and is case-sensitive.
3. Prefixes: `PRule` rule, `PConvention` convention, `PGCS` general coding
   standard, `PChS`+letter chapter standard, `PCS`+letter coding standard.
4. Every `Rule::standard()` id, other than "Appendix 1", resolves in the
   table (enforced by a test).
5. Follow the printed Index of Standards (pp. 219–224) in publication order.
   Omit section headings and the appendix, which have no standard identifier.

Implemented in `opcs-core/src/standards.rs` and `opcs-core/src/standards_data.rs`.

## Planned changes

Not in force until the code changes; see [tasks.md](../tasks.md).

- **Appendix 1** (D4, amends rule 4). Looking up `Appendix 1` gives its title
  and page, so every id a finding cites can be looked up. It is not one of the
  171 identified standards.
