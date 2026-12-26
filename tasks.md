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
- [ ] Consider telling NHS England that the NCCS leaves J79 out of the Chapter J
  heading and H07.3 out of the retired codes; the OPCS-4.11 Tabular List has
  both.
- [ ] Try the website with a screen reader. The 2026-12-22 audit ran only
  automated accessibility checks.

## Release procedure

Only publish when asked. Bump the version first, then
publish `opcs-core`, `opcs-fake`, `opcs-cli` and `opcs`, in that order. For a
same-day release, use `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` for every
crate after the first, so Cargo can resolve the new libraries within the two-day
window. Then push the tag `v<version>`, which builds the GitHub release. Next, Homebrew:
download the release's `.tar.gz` files, run
`bin/make-homebrew <version> <dir> <out>`, attach `<out>/bottles/*` to a new
release `opcs-<version>` in `opcs-rust/homebrew-tap`, and only then push
`<out>/opcs.rb` as its `Formula/opcs.rb`. If GitHub
cancels a Mac build because no runner is free, run
`gh run rerun <run-id> --failed`; for 0.4.2 this took almost two hours. The same
workflow tests the winget manifests and keeps them as its `winget` artifact:
submit them to `microsoft/winget-pkgs` as one pull request per version.

## Windows (winget)

- [ ] Get `opcs-rust.opcs` 0.4.0 accepted:
  [microsoft/winget-pkgs#515228](https://github.com/microsoft/winget-pkgs/pull/515228)
  (initial `New-Package` PR; still open on 2026-12-26). The contributor
  licence agreement is signed and Microsoft's automated checks pass
  (`Validation-Completed`, `Azure-Pipeline-Passed`, `Needs-Attention`); a
  winget moderator's approval is next.
- [ ] Once `#515228` is merged, submit 0.5.1, skipping the versions between:
  its verified manifests are the `winget` artifact of the v0.5.1 release run,
  or write them again with `bin/make-winget`.
- [ ] Once it is accepted, check `winget install opcs` on Windows, remove the
  "awaiting Microsoft's review" notes (`git grep 515228`, in every locale),
  and run `make publish`.

## Debian and Ubuntu

- [ ] Publish `../apt` as the public repository `opcs-rust/apt`: create a
  signing key, run `./repository.sh <key-id>`, push, serve `docs/` with
  GitHub Pages, then confirm `sudo apt install opcs`. The local
  package in `../apt` is 0.5.0 (built and tested); bump it to 0.5.1 before
  publishing.

## Ongoing maintenance

- [ ] MSRV: keep `rust-version` and the CI `msrv` job at stable minus two
  as Rust releases.

## Done

- [x] Released 0.5.1 to crates.io, GitHub and the Homebrew tap, verified the
  winget 0.5.1 manifests and multi-arch OCI container bundles in CI, and
  published the website with updated container, CI and npm dependencies
  (2026-12-26).
- [x] Added rootless Podman `FROM scratch` OCI containerization (reproducible
  multi-arch builds, SBOMs, provenance, Trivy/Grype scanning, OpenSSL Ed25519
  signing and offline independence checks) and a repository-wide `shellcheck`
  gate (2026-12-26).
- [x] Released 0.5.0 to crates.io, GitHub and the Homebrew tap, published the
  website, and tested the local Debian packages on Debian and Ubuntu for
  amd64 and arm64 (2026-12-25).
- [x] Addressed the [December 25 audit](docs/audits/2026-12-25.md). Fixed
  release retries and winget checksums, release ordering and category
  lookups, padded keys, Rust toolchain selection and website metadata and
  navigation. Updated the Rust window to 1.99 through 1.101 (2026-12-25).
- [x] Homebrew installs opcs 0.4.3 from bottles, so outdated Command Line Tools
  no longer stop it (2026-12-24).
- [x] Protected `main`, and turned on Dependabot and secret scanning
  (2026-12-24).
- [x] `opcs fake` picks a random seed unless given `--seed`; released as 0.4.3
  (2026-12-24).
- [x] Released 0.4.2 to crates.io, GitHub and the Homebrew tap, published the
  website, and added `CONTRIBUTING.md` (2026-12-24).
- [x] Moved every crate to Rust edition 2024, updated SvelteKit to 3.7.0, and
  turned on private vulnerability reporting for the Homebrew tap (2026-12-24).
- [x] Closed the 2026-12-22 audit: what is left is under "Needs external input",
  and the report is in the Git history (2026-12-24).
- [x] Released 0.4.1 to crates.io, GitHub and the Homebrew tap, and published
  the website with updated dependencies (2026-12-23).
- [x] Replaced Codeberg with Codefloe (`codefloe.com`): `origin` pushes to
  GitHub, GitLab and Codefloe (2026-12-23).
- [x] Repeated the mutation testing: 1 of 352 mutants was missed, now tested.
  Website tests check that translations keep the code and links, and workflows
  no longer keep Git credentials (2026-12-23).
- [x] Install directions for Homebrew, winget and Cargo in the READMEs, the
  agent files and all 11 locales (2026-12-23).
- [x] Added Windows archives to the v0.4.0 release, and submitted the winget
  package (2026-12-23).
- [x] Released 0.4.0 to crates.io, GitHub and the Homebrew tap, and published
  the website (2026-12-23).
- [x] Released 0.3.1 to crates.io, GitHub and the Homebrew tap, and published
  the website (2026-12-23).
- [x] Fixed the 2026-12-22 audit findings, except those listed above:
  sequencing checks, positions from 1, `published_ranges`, loader, CLI,
  licences, CI, hook, tests and website.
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
