# Plan

How to do the work from the [2026-12-22 audit](docs/audits/2026-12-22.md).
Items are tracked in [tasks.md](tasks.md). The intended behaviour is under
"Planned changes" in each spec; it takes effect when the code changes.

For each item: move the planned text into the numbered rules, change the code
and tests, then check the item off, all in one change.

## 1. Correct the sequence checks (0.3.1)

- A1: allow Y after Z for harvest and biopsy codes; otherwise warn.
- A2: reset the group at an unknown overflow code.
- Start by transcribing the harvest categories from the Tabular List into
  spec/03. The standards' examples use Y54, Y56, Y58, Y59, Y66, Y67 and Y69,
  which may not be all of them. Biopsy is Y20.
- Done when the audit's 12 worked examples are tests with no findings, and
  `W84.4 Z81.2 Y76.7` still gives a finding.
- Tell users in the release notes: some sequences that exited 1 now exit 0.

## 2. Package and gate the release (0.3.1)

- B1: put licence texts in all four crates.
- B2: run the affected Cargo tests for Markdown, spec, CLI and website changes.
- C1, C2: test the gaps, then raise the coverage floor to 99%.

## 3. Strengthen CI

- B4: add the missing gates, pin actions, commit the benches and fuzz lock files.
- B5: make `bin/test-coverage` use the rustup toolchain.
- Branch protection is a GitHub setting for the maintainer to decide.

## 4. Improve the command line and loader (0.4.0)

- D1 to D6, and B3 once a TRUD release is available.
- D3 changes printed output and D7 changes the API, so they need 0.4.0.

## 5. Improve the website

- E1 to E3 and C3. Text changes go into all 11 locales together.

## Not planned

- Performance work (audit section F): no measured need.
