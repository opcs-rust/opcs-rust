# 05 — Release file

OPCS-4 releases are distributed by NHS England (TRUD). The loader reads a
codes-and-titles text file. **Verify against the actual release you use**:
the format below is what the loader accepts, chosen to be lenient on the
known variations.

1. One record per line: `CODE<TAB>TITLE`. Further tab-separated columns are
   ignored. A missing tab or empty title is an error naming the line.
   Blank lines, a leading UTF-8 BOM, and trailing `\r` are tolerated.
2. A three-character code column is a category heading; four or five
   characters is a code, with or without the dot (spec/01 rule 3).
   Anything else is an error naming the line.
3. A category or code that appears twice is an error.
4. Never commit release content. Tests use tiny hand-written rows only.

Implemented in `opcs-core/src/classification.rs`.

## Planned changes

Not in force until the code changes; see [tasks.md](../tasks.md).

- **Encoding** (B3). The file is UTF-8. A line that is not is an error naming
  the line. Confirm the encoding against a real release first.
- **Byte order mark** (D5, clarifies rule 1). Only one at the start of the file
  is skipped; elsewhere it is an error in the code column.
