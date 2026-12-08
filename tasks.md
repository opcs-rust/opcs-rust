# Tasks

Pending work for the opcs-rust workspace. Check items off in the same change
that completes them.

## Needs external input

- [ ] **Verify the release-file loader against a real OPCS-4 release.**
  Download the current OPCS-4 release (4.11, spring 2026) from NHS England
  TRUD (needs an account). Confirm the codes-and-titles file matches
  spec/05-release-file.md: tab-separated, code with or without the dot,
  3-character rows as category headings. Fix spec/05 first if it differs.
  Never commit the file (`.gitignore` blocks `/data/` and `OPCS4*.txt`).
- [ ] **Principal/extended categories (PRule 5).** Only the principal
  category's `.8`/`.9` may be used. Needs the principal→extended mapping
  from the Tabular List notes (e.g. E02→E07, K57→K62), which release files
  do not carry. Decide on a data source, then add it per spec/02 rule 4.
- [ ] **Native-speaker review of the website translations**, especially the
  Welsh (cy-gb, cy-001) and Hindi (hi-in, hi-001) medical terms, plus
  zh-cn/zh-001 and ar-eg/ar-001. Content: `opcs-rust.github.io/locales/`;
  UI chrome: `opcs-rust.github.io/src/lib/i18n.ts`. See spec/locale/index.md.

## Updates

- [ ] **Update to NCCS OPCS-4 (2026) / OPCS-4.11.** Everything transcribed
  is from the 2025 standards (OPCS-4.10): chapter ranges (spec/02), retired
  and paused codes (spec/03 rules 3-4), and the 203-entry Index of Standards
  (spec/04). Update the spec, then the code, then the site's
  `src/lib/chapters.ts` and every locale's chapters topic.
- [ ] **Chapter F (Mouth) ranges.** Not printed in the NCCS 2025, so
  `Chapter::F.published_ranges()` is `None`. Fill from the Tabular List.

## Release

- [ ] **Publish `opcs` and `opcs-cli` to crates.io** (only when asked;
  outward-facing). Publish `opcs` first; `opcs-cli` depends on it.

## Hardening (optional)

- [ ] Line-coverage check (cargo-llvm-cov), as in snomed-rust.
- [ ] Fuzz targets for `Code::parse`, `Category::parse`, and
  `Classification::from_reader` in a `fuzz/` package outside the workspace.
- [ ] MSRV: keep `rust-version` and the CI `msrv` job at stable minus two
  as Rust releases.

## Done

- [x] `opcs` crate: codes, chapters and overflow categories, sequencing
  checks, standards index, release loader (spec/01-05).
- [x] `opcs-cli`: the `opcs` binary (spec/06).
- [x] Spec-citation test and a no-panic parser test.
- [x] Website at https://opcs-rust.github.io, in 11 locales, published via
  git subtree to the sibling repo `opcs-rust/opcs-rust.github.io`
  (spec/monorepo-github-pages).
