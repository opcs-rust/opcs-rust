# AGENTS.md

Agent entry point for `opcs-rust`. See [CLAUDE.md](CLAUDE.md) for the full contributor rules, workspace layout, and domain gotchas, and [spec/README.md](spec/README.md) for the normative specifications.

## Local verification

- `make smoke` (`bin/ci-local --smoke`): fast fail-fast check (`docs-check`, `bin/test-ci-local`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --profile smoke --lib`).
- `make test-changed` (`bin/ci-local --changed`): classifies changed files via `bin/ci-changes` and, for docs-only or site-only changes, runs only the Cargo tests that read those files.
- `make ci-fast` (`bin/ci-local --fast`): adds full `nextest --profile ci`, doctests, rustdoc (`-D warnings`), `benches`/`fuzz` checks, and `opcs-rust.github.io` check.
- `make test-benchmarks` (`bin/test-benchmarks`): runs all Criterion benchmarks in `benches/` in `--test` mode.
- `make test-coverage` (`bin/test-coverage`): runs `cargo-llvm-cov` with a 99% line coverage floor.
- `make ci-minimum-supported-rust-version` (`bin/make-ci-minimum-supported-rust-version`): checks and tests on Rust N-2 and N-1.
- `make container-check` / `make container-build` / `make container-test` / `make container-independence` (`bin/check-container`, `bin/container`): rootless Podman OCI build, hardened runtime tests, scanning, signing, and offline independence suite (see [container/README.md](container/README.md)).
- `make install-hooks` (`bin/install-hooks`): enables `.githooks/pre-push` with 3-mirror stamp deduplication (`CI_PRE_PUSH_MODE=smoke|changed|fast|full|off`).

Details and deferred CI matrix: [spec/tests/optimizations/index.md](spec/tests/optimizations/index.md).

## Non-negotiable rules

1. Spec-first (`spec/` is normative; keep `spec/NN rule M` citations valid).
2. Zero external dependencies in the published workspace (`opcs`, `opcs-core`, `opcs-fake`, `opcs-cli`).
3. `#![forbid(unsafe_code)]`, strict clippy lints (`-D warnings`, checked arithmetic), and `overflow-checks = true` in release profiles.
4. Never commit OPCS-4 release content; never use `git add -A` or force-push.
