# 04 — Index of Standards

1. `opcs::standards::STANDARDS` transcribes the 203 entries of the NCCS
   OPCS-4 (2025) "Index of Standards": identifier, title, page. Only these
   citation labels are reproduced, not the standards' text.
2. Identifiers are stored without spaces (`PRule7`); lookup ignores
   whitespace and is case-sensitive.
3. Prefixes: `PRule` rule, `PConvention` convention, `PGCS` general coding
   standard, `PChS`+letter chapter standard, `PCS`+letter coding standard.
4. Every `Rule::standard()` id, other than "Appendix 1", resolves in the
   table (enforced by a test).
5. One un-numbered guidance item in Chapter Y's index ("Fluorescence
   cystoscopy and cystoscopy using photodynamic substance (Y37.1)") has no
   identifier and is omitted.

Implemented in `opcs/src/standards.rs` and `opcs/src/standards_data.rs`.
