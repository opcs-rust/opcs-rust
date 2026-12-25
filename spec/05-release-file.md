# 05 — Release file

OPCS-4 releases are distributed by NHS England (TRUD). The loader reads a
codes-and-titles text file. **Verify against the actual release you use**:
the format below is what the loader accepts, chosen to be lenient on the
known variations.

1. One record per line: `CODE<TAB>TITLE`. Further tab-separated columns are
   ignored. A missing tab or empty title is an error naming the line.
   Blank lines, a UTF-8 BOM at the start of the file, and trailing `\r` are
   tolerated. The text is UTF-8; a line that is not is an error naming the
   line.
2. A three-character code column is a category heading; four or five
   characters is a code, with or without the dot (spec/01 rule 3).
   The code column must be unpadded. Leading or trailing whitespace in
   that column and any other malformed key are errors naming the line.
3. A category or code that appears twice is an error.
4. Never commit release content. Tests use tiny hand-written rows only.
5. `categories`, `codes`, `codes_in` and `search` use the publication order
   in spec/01 rule 6, regardless of the input row order.

Implemented in `opcs-core/src/classification.rs`.
