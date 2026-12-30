---
name: opcs-rust-maintainer-skill
description: Maintain the opcs-rust workspace - spec-driven rules (spec/ is the source of truth, cite rules as spec/NN rule M), zero dependencies, no unsafe, strict lints, no OPCS-4 release content, the 11-locale website, build/test/clippy/MSRV/coverage commands, and publishing. Use when changing code, specs, site or docs in this repo, reviewing a change, or cutting a release. For using the crate or CLI, see opcs-rust-skill.
---

# opcs-rust-maintainer-skill - changing this repository

Canonical rules: `CLAUDE.md`. Pending work: `tasks.md` (check items off in the change that
completes them). **`spec/` is normative**: change the spec first, then code that cites it.

## Layout

- `opcs/` - facade over the others, by feature (spec/08); no logic.
- `opcs-core/` - the logic: `code.rs` (spec/01), `chapter.rs` + `extended.rs` (spec/02), `sequence.rs`,
  `status.rs`, `laterality.rs` (spec/03), `standards.rs` + `standards_data.rs` (spec/04),
  `classification.rs` (spec/05). Integration tests: one binary, `opcs-core/tests/main.rs`, suites
  in `opcs-core/tests/<name>/mod.rs` (`spec_citations`, `no_panic`, `published_data`, `release_file`).
- `opcs-cli/` - the `opcs` binary (spec/06).
- `opcs-fake/` - synthetic episodes (spec/07).
- `opcs-rust.github.io/` - SvelteKit 3 + Svelte 5 + Lily Design System, 11 locales
  (spec/locale). A content change in one locale goes into every locale.
- `bin/`, `Makefile`, `rust-toolchain.toml` (pinned current stable), workspace
  `rust-version` = stable minus two (move the CI `msrv` job in the same change).
- `Containerfile`, `.containerignore`, `container/` — rootless Podman OCI image
  recipe, supply-chain pins, static ELF verifier, exception register, shared
  Debian `mmdebstrap` recipe, and `container/README.md`
  (`spec/containerization-with-podman`).

## Commands

```sh
make smoke                                  # fast fail-fast local check (docs, scripts, fmt, clippy, unit tests)
make test-changed                           # classify changed files and run affected local checks
make ci-fast                                # full local check pass without coverage, site build, or MSRV
cargo test --all-features
cargo clippy --all-features --all-targets -- -D warnings   # must stay clean
cargo fmt
make ci-minimum-supported-rust-version      # check + test on N-2 and N-1
make container-check                        # static container policy check
make container-build                        # rootless Podman FROM scratch OCI build
make container-test                         # hardened runtime container test suite
make container-independence                 # 4-step offline/no-Docker/no-Google suite
make test-benchmarks                        # Criterion benchmarks (--test mode)
make test-coverage                          # cargo-llvm-cov, 99% line floor
cd opcs-rust.github.io && pnpm install && pnpm run check && pnpm run build
make publish                                # website: subtree split to ../opcs-rust.github.io, push
```

## Ground rules

1. Keep external dependencies out of the published workspace, including dev-dependencies.
   Criterion and libFuzzer live only in the standalone `benches/` and `fuzz/` workspaces.
2. Never commit OPCS-4 release content; tests use tiny hand-written rows.
3. `#![forbid(unsafe_code)]`; public error and rule enums are `#[non_exhaustive]`.
4. No public API panics; output deterministic (`BTreeMap`, ordered findings), except `opcs fake` without `--seed`.
5. Strict workspace lints (no `as`, checked arithmetic, no unwrap outside tests) are deliberate.
6. Renumbering a spec rule means fixing every `spec/NN rule M` citation in the same change.
7. `O` is the overflow letter; use `Code::chapter()`.

## Release

crates.io publishing happens only when the maintainer asks: `opcs-core`, `opcs-fake`, `opcs-cli`, then `opcs`.
If a publish login is missing or fails, stop and report. Pushing the tag builds the binaries for
macOS, Linux and Windows, tests the winget manifests, Chocolatey package (`bin/make-choco`,
spec/08 rule 12), and Scoop manifest (`bin/make-scoop`, spec/08 rule 13), and pushes to
Chocolatey / Scoop when `CHOCOLATEY_API_KEY` / `SCOOP_BUCKET_TOKEN` are configured. After publication, verify all
eight downloaded archives with `bin/check-release VERSION DIR` (spec/08 rule 6) and build the
Homebrew formula and bottles with `bin/make-homebrew VERSION DIR OUT` (spec/08 rule 10). The full
procedure is in `tasks.md`.
