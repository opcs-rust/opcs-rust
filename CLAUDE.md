# CLAUDE.md

Rust workspace for OPCS-4 (UK OPCS Classification of Interventions and
Procedures): code parsing, chapters and overflow categories, sequencing
checks from the National Clinical Coding Standards OPCS-4 (2026), the
Index of Standards, and a release-file loader. Plus the website.

## Commands

- Build: `cargo build`
- Smoke checks (default pre-push gate): `make smoke` or `bin/ci-local --smoke`
- Changed-only checks: `make test-changed` or `bin/ci-local --changed`
- Fast full local checks: `make ci-fast` or `bin/ci-local --fast`
- Script & hook self-tests: `make test-ci-local` or `bin/test-ci-local`
- Install git hooks (3-mirror deduplicated pre-push): `make install-hooks` or `bin/install-hooks`
- Test: `cargo test --all-features` (or `cargo nextest run --all-features`)
- Lint (must stay clean): `cargo clippy --all-features --all-targets -- -D warnings`
- Format: `cargo fmt`
- Integration tests: one binary, `opcs-core/tests/main.rs`; add a suite as
  `opcs-core/tests/<name>/mod.rs`. `spec_citations` checks every
  `spec/NN rule M` citation resolves — renumbering a rule means updating
  its citations in the same change.
- Website: `cd opcs-rust.github.io && pnpm install && pnpm run dev`
- MSRV (N-2 and N-1): `make ci-minimum-supported-rust-version`
- Benchmarks (Criterion test mode): `make test-benchmarks`
- Coverage (cargo-llvm-cov, 99% line floor): `make test-coverage`
- Licence texts in every crate package: `bin/check-packages`; Markdown
  hygiene: `bin/check-docs`
- Winget manifests for a release: `bin/make-winget` (spec/08 rule 8)
- Chocolatey package source for a release: `bin/make-choco` (spec/08 rule 12)
- Scoop manifest for a release: `bin/make-scoop` (spec/08 rule 13)
- Check all eight downloaded archives with `bin/check-release VERSION DIR`
  (spec/08 rule 6). Build the Homebrew formula and bottles with
  `bin/make-homebrew VERSION DIR OUT` (spec/08 rule 10). Both commands
  need the published `SHA256SUMS` in `DIR`.
- Debian and Ubuntu apt package and repository: `../apt` (`opcs-rust/apt`,
  spec/08 rule 11)
- Containers (rootless Podman, `FROM scratch`): `make container-check`,
  `make container-build`, `make container-test`, `make container-independence`
  (`bin/container`, `container/README.md`)
- Website tests: `cd opcs-rust.github.io && pnpm run test`
- Publish the website: `make publish` (git subtree split of
  `opcs-rust.github.io/` fast-forwarded into the sibling export repo
  `../opcs-rust.github.io`, then pushed).

## GitHub

- `main` is protected: changes arrive by pull request, and the `CI passed` job
  must succeed. Add every new CI job to that job's `needs`. The GitLab and
  Codefloe mirrors aren't protected, so a direct `git push origin main` would be
  refused by GitHub but accepted by them.
- Dependabot opens monthly update pull requests (`.github/dependabot.yml`).

## Layout

Every crate is a top-level directory.

- `opcs/` — facade, no logic: re-exports `opcs-core`; features `fake`,
  `cli`, `full` add the other crates (spec/08).
- `opcs-core/` — the logic. `code.rs` (spec/01), `chapter.rs` + `extended.rs` (spec/02),
  `sequence.rs` + `status.rs` + `laterality.rs` (spec/03),
  `standards.rs` + `standards_data.rs` (spec/04), `classification.rs`
  (spec/05).
- `opcs-cli/` — the `opcs` binary (spec/06): `parse`, `check`, `chapters`,
  `standard`, `title`/`search` against a release file, `fake`. Run with
  `cargo run -p opcs-cli -- <command> [args...]`.
- `opcs-fake/` — synthetic coded episodes (spec/07), behind `opcs fake`.
- `skills/` — agent skills (user, maintainer); `llms.txt`/`llms.json` —
  agent-readable project map. Keep them in step with spec and CLI.
- `Containerfile`, `.containerignore`, `container/` — rootless Podman OCI
  image recipe, supply-chain pins, static ELF verifier, exception register,
  shared Debian `mmdebstrap` recipe, and `container/README.md`
  (`spec/containerization-with-podman`).
- `spec/` — distillation of the NCCS OPCS-4 (2026). Normative here.
- `opcs-rust.github.io/` — SvelteKit 3 + Svelte 5 + Lily Design System site,
  static via adapter-static, deployed to GitHub Pages. Translated into 11
  locales: content in `opcs-rust.github.io/locales/<code>/`, chrome in
  `src/lib/i18n.ts`; see `spec/locale/index.md`. A content change in one
  locale must be made in every locale (same `.locale-peer-id`).

Pending work lives in `tasks.md`; check items off in the same change that
completes them.

## Rules that matter here

1. **Spec-driven:** behaviour changes start in `spec/*.md`; code cites the
   spec file. Cite rules as `spec/NN rule M`.
2. **Zero external dependencies** in the published workspace, including
   dev-dependencies. Keep `fuzz/` and `benches/` as standalone workspaces.
3. **Never commit OPCS-4 release content** (Tabular List titles, index).
   Tests use tiny hand-written rows only.
4. **No `unsafe`**: `#![forbid(unsafe_code)]` at every crate root.
5. Public error enums and rule enums carry `#[non_exhaustive]`.
6. No public API panics on any input its types allow.
7. Output is deterministic: maps are `BTreeMap`, findings are ordered.
   Only `opcs fake` without `--seed` varies (spec/06 rule 7).
8. The strict workspace lints (no `as`, no unchecked arithmetic, no
   saturation, no unwrap outside tests) are deliberate; don't relax them.

## Gotchas

- `O` is the overflow letter, not a chapter: an `Onn` category belongs to
  L, W, Y, or Z by number (spec/02 rule 3). Use `Code::chapter()`, never
  the letter, to decide anything chapter-based.
- Facts transcribed from NCCS 2026 describe OPCS-4.11. Update the specs first
  when moving to a later edition.
