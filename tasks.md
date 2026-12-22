# Tasks

Pending work for the opcs-rust workspace. Check items off in the same change
that completes them.

## Needs external input

- [ ] **Verify the release-file loader against a real OPCS-4 release.**
  Download the current OPCS-4 release (4.11, spring 2026) from NHS England
  [TRUD](https://isd.digital.nhs.uk/trud/user/guest/group/0/pack/1/subpack/119/releases)
  (needs an account). Confirm the codes-and-titles file matches
  spec/05-release-file.md: tab-separated, code with or without the dot,
  3-character rows as category headings. Fix spec/05 first if it differs.
  Never commit the file (`.gitignore` blocks `/data/` and `OPCS4*.txt`).
- [ ] **Native-speaker review of the website translations**, especially the
  Welsh (cy-gb, cy-001) and Hindi (hi-in, hi-001) medical terms, plus
  zh-cn/zh-001 and ar-eg/ar-001. Content: `opcs-rust.github.io/locales/`;
  UI chrome: `opcs-rust.github.io/src/lib/i18n.ts`; JSON-LD descriptions and
  FAQ: `opcs-rust.github.io/src/lib/schema.ts`. See spec/locale/index.md.

## Audit 2026-12-22

From [docs/audits/2026-12-22.md](docs/audits/2026-12-22.md); order and approach
in [plan.md](plan.md).

- [ ] **A1. Stop reporting valid harvest and biopsy sequences as errors**
  (spec/03 rule 2). Add the 12 worked examples as tests.
- [ ] **A2. Reset the group at an unknown overflow code** (spec/03 rule 6).
- [ ] B1. Include licence texts in all four published crates (spec/08).
- [ ] B2. Run the affected Cargo tests when Markdown, specs, the CLI or the
  website change (spec/tests/optimizations).
- [ ] B3. Name the line when a release file is not UTF-8 (spec/05). See also
  the TRUD check above.
- [ ] B4. CI: add rustdoc, script self-tests, docs check, benches, fuzz and
  Rust N-1; pin actions to commit hashes; commit the benches and fuzz
  `Cargo.lock`. Decide on branch protection for `main`.
- [ ] B5. Make `bin/test-coverage` use the rustup toolchain.
- [ ] C1. Cover `opcs-fake` fully, then raise the coverage floor to 99%.
- [ ] C2. Test `Code::is_subsidiary`, `Classification::contains` and
  `is_empty` directly, and one fixed `opcs-fake` output.
- [ ] C3. Test the website's Markdown renderer and locale peer lookup.
- [ ] D1. Exit 2 when output cannot be written, except a broken pipe (spec/06).
- [ ] D2. Add `--version` and per-command `--help`; accept `--release`
  anywhere (spec/06).
- [ ] D3. Print positions from 1 (spec/03; next minor release).
- [ ] D4. Make `opcs standard "Appendix 1"` work (spec/04).
- [ ] D5. Strip only a leading byte order mark (spec/05 rule 1).
- [ ] D6. Bound the redraws in `Faker::episode` (spec/07).
- [ ] D7. Drop the `Option` from `Chapter::published_ranges` (next minor
  release).
- [ ] E1. Website: canonical, `hreflang` and Open Graph tags; name the sitemap
  in `robots.txt` (spec/locale).
- [ ] E2. Website: a real meta description in every locale (spec/locale).
- [ ] E3. Website: a 404 page.

## Release procedure

Only publish when asked. Bump the version first, then
publish `opcs-core`, `opcs-fake`, `opcs-cli` and `opcs`, in that order. For a
same-day release, use `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` for every
crate after the first, so Cargo can resolve the new libraries within the two-day
window. Then push the tag `v<version>`, which builds the GitHub release, and
put its URLs and checksums in `../homebrew-tap/Formula/opcs.rb`.

## Debian and Ubuntu

- [ ] Publish `../apt` as the public repository `opcs-rust/apt`: create a
  signing key, run `./repository.sh <key-id>`, push, serve `docs/` with
  GitHub Pages, then confirm `sudo apt install opcs`. The package is 0.3.0.

## Mirrors

- [ ] Create `opcs-rust/opcs-rust` on Codeberg, or drop that push URL from
  `origin`; pushes to it fail.

## Ongoing maintenance

- [ ] MSRV: keep `rust-version` and the CI `msrv` job at stable minus two
  as Rust releases.

## Done

- [x] `brew install opcs-rust/tap/opcs` installs the prebuilt 0.3.0 binary;
  the tap's Test workflow passes on macOS and Linux (2026-12-22).
- [x] Published `opcs-core`, `opcs-fake`, `opcs-cli` and `opcs` 0.3.0 to
  crates.io, and the website (2026-12-22).
- [x] Split `opcs` into `opcs-core` (the logic) and a facade with `fake`,
  `cli` and `full` features; `opcs-cli` is also a library (spec/08).
- [x] `opcs-fake` crate and the `opcs fake` command (spec/07, spec/06 rule 7).
- [x] Published `opcs` 0.2.2 and `opcs-cli` 0.2.2 to crates.io (2026-12-20).
- [x] Published `opcs` 0.2.1 and `opcs-cli` 0.2.1 to crates.io (2026-12-15).
- [x] Published `opcs` 0.2.0 and `opcs-cli` 0.2.0 to crates.io (2026-12-15).
- [x] Updated to NCCS OPCS-4 (2026) v13.1 and OPCS-4.11 across the specs,
  library, CLI, website and all 11 locales. The index has 171 standards.
- [x] Filled the Chapter F range (F01–F67) and verified Chapter N against
  the OPCS-4.11 Tabular List.
- [x] Checked both directions of all 131 principal/extended category pairs
  and implemented PRule 5 (spec/02 rule 4 and spec/03 rule 7).
- [x] Added the 95% line coverage gate to CI and raised coverage of
  `classification.rs` and `code.rs` to 100%.
- [x] Added standalone fuzz targets for both parsers and the release loader.
- [x] Added a standalone Criterion package in `benches/`. The published
  workspace has no external dependencies.
- [x] Published `opcs` 0.1.0 and `opcs-cli` 0.1.0 to crates.io (2026-12-10).
- [x] `bin/make-ci-minimum-supported-rust-version` and `bin/test-coverage`
  with Makefile targets; root `llms.txt`/`llms.json`; `skills/`.
- [x] `opcs` crate: codes, chapters and overflow categories, sequencing
  checks, standards index, release loader (spec/01-05).
- [x] `opcs-cli`: the `opcs` binary (spec/06).
- [x] Spec-citation test and a no-panic parser test.
- [x] Website at https://opcs-rust.github.io, in 11 locales, published via
  git subtree to the sibling repo `opcs-rust/opcs-rust.github.io`
  (spec/monorepo-github-pages).
