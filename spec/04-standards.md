# 04 — Index of Standards

1. `opcs::standards::STANDARDS` transcribes the 171 identified standards of the NCCS
   OPCS-4 (2026) "Index of Standards": identifier, title, page. Only these
   citation labels are reproduced, not the standards' text.
2. Identifiers are stored without spaces (`PRule7`); lookup ignores
   whitespace and is case-sensitive.
3. Prefixes: `PRule` rule, `PConvention` convention, `PGCS` general coding
   standard, `PChS`+letter chapter standard, `PCS`+letter coding standard.
4. Every `Rule::standard()` id can be looked up (enforced by a test).
   "Appendix 1", which has no standard identifier, is `APPENDIX_1`: lookup
   finds it, but it is not one of the 171 standards in the table.
5. Follow the printed Index of Standards (pp. 219–224) in publication order.
   Omit section headings and the appendix, which have no standard identifier.

Implemented in `opcs-core/src/standards.rs` and `opcs-core/src/standards_data.rs`.
