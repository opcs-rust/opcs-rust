# 01 — Code structure

Source: NCCS OPCS-4 (2026), PRule 4 "Category and code structure".

1. A **category** is three characters: a letter then two digits (`H22`). A
   **code** is four characters: a letter then three digits, written with a
   dot before the last digit (`H22.9`). Code assignment must always be made
   at four-character level (PRule 4), so only codes appear in a coded
   sequence.
2. The letter is one of the 24 chapter letters (A–H, J–N, P–Z) or the
   overflow letter `O` (PRule 5). `I` is never used. Letters are
   upper case; parsing does not case-fold or trim.
3. A code may be read without its dot (`H229`), the form some release
   files use; it is always displayed with the dot.
4. Every character after the letter (other than the dot) is an ASCII digit.
   Validate length first, then characters from left to right.
   Error messages count characters from 1; `ParseError::Digit::position` is
   zero-based.
5. Subdivision `.8` is the residual "Other specified" subcategory and
   `.9` is "Unspecified" (PRule 4). These are syntactic facts about the
   digit; whether a given category has them is a release-file question.
6. `Ord` on `Category` and `Code` compares canonical text lexically for
   compatibility. Release iteration and search use OPCS-4.11 Tabular List
   order. Each chapter has its own numbered categories then its overflow
   categories in number order (spec/02 rule 3), with
   [Y90](https://classbrowser.nhs.uk/OPCS-4.11/volume1-p2-9.html#Y90)
   after O48. Overflow categories with no known chapter sort last in number
   order. Within each category subdivisions run from 1 to 9, then 0, as in
   [W38](https://classbrowser.nhs.uk/OPCS-4.11/volume1-p2-8.html#W38).

Implemented in `opcs-core/src/code.rs` and `opcs-core/src/classification.rs`.
