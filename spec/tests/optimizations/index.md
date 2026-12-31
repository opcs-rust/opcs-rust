# Local CI and Testing Optimizations

Normative specification for the cheap-first local verification runner, change classifier, `cargo-nextest` profiles, and 3-mirror `pre-push` hook deduplication in `opcs-rust`.

## Goals

1. **Cheap-first fail-fast smoke loop (`bin/ci-local --smoke`):** run formatting, doc, and script self-tests before invoking `cargo clippy` and `cargo nextest` library unit tests, stopping on the first failure (`--keep-going` overrides).
2. **Change-aware narrowing (`bin/ci-changes` + `bin/ci-local --changed`):** classify changed files into `rust`, `crates`, `docs`, `site`, `scripts`, `ci`, `benches`, and `fuzz`. Script-only and CI-only edits, and documents that no test reads, skip Cargo completely (`rust=false`, `crates=""`, `cross=false`). Other docs-only and site-only edits run only the tests that read those files (`cross=true`). When only `opcs-cli/` changes, Cargo runs only `-p opcs-cli -p opcs` (the facade re-exports the CLI); when `opcs/`, `opcs-core/`, `opcs-fake/`, or root Cargo/toolchain configuration changes, Cargo runs the whole workspace.
3. **Clean-room reproducibility:** `bin/ci-local` strips `kache` compiler/test wrappers and `kache/shims` from `PATH` by default (`CI_KEEP_CACHE=1` opts back in) and clears git hook local env vars (ignoring personal and system Git config when querying `--local-env-vars`) so nested temp-repo tests remain isolated. Set compiler wrapper overrides to empty strings so Cargo cannot restore a cache from user configuration. Coverage, benchmarks, and MSRV checks always disable compiler wrappers.
4. **3-mirror `pre-push` deduplication:** `origin` pushes to three remotes (GitHub, GitLab, Codefloe). `.githooks/pre-push` writes a SHA-256 fingerprint of `(mode, scope, pushed commits, HEAD, working-tree diff, status)` to `$(git rev-parse --git-dir)/ci-local-pre-push.stamp` so mirrors 2 and 3 reuse the verified result without repeating the gate run.
5. **Preserve all safety and quality guards:** `-D warnings`, `overflow-checks = true` in `[profile.release]`, `retries = 0` in all nextest profiles, and all workspace clippy lints remain strict.

## Profiles and configuration

### `Cargo.toml`

Existing workspace profiles are preserved unchanged:

- `[profile.dev]`: `debug = "line-tables-only"`, `split-debuginfo = "unpacked"`, `[profile.dev.package."*"] debug = false`
- `[profile.mutants]`: `inherits = "test"`, `debug = "none"`, `incremental = false`
- `[profile.release]`: `overflow-checks = true`

### `.config/nextest.toml`

| Profile | `fail-fast` | `retries` | `slow-timeout` | Status levels |
| --- | --- | --- | --- | --- |
| `default` | `false` | `0` | `60s` | nextest default |
| `ci` | `false` | `0` | `60s` | nextest default |
| `smoke` | `true` | `0` | — | `status-level = "fail"`, `final-status-level = "slow"` |

Plain `--smoke` runs library tests. With `--changed`, Rust edits run unit,
integration and documentation tests for the selected packages even in
smoke mode. When `CARGO_NEXTEST=0` is set or `cargo-nextest` is unavailable,
use `cargo test --lib` for plain smoke and `cargo test` for the selected
packages in the other modes.

## Change classification (`bin/ci-changes`)

Include staged, unstaged and untracked paths. An explicit base adds the
changes from that commit to HEAD. Without a base, use the last commit
when the working tree is clean and HEAD has a parent. Errors listing or
classifying paths must fail the run, including with `--list`.

`bin/ci-changes [--stdin | --base REF] [--format=env|human]` reads paths from git unquoted (non-ASCII names included) and lists both sides of a rename, then classifies them into:

- `rust`: `true` for `opcs/*` (non-Markdown), `opcs-core/*` (non-Markdown), `opcs-fake/*` (non-Markdown), `opcs-cli/*` (non-Markdown), `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `.config/*`, or unknown paths. `false` for docs-only, site-only, scripts-only, CI-only, benches-only, and fuzz-only changes.
- `crates`: `"-p opcs-core -p opcs-fake -p opcs-cli -p opcs"` when `opcs/`, `opcs-core/`, `opcs-fake/`, or root workspace files change; `"-p opcs-cli -p opcs"` when only `opcs-cli/` changes; `""` when `rust=false`.
- `cross`: `true` for files that the doctests or `opcs-core/tests` read: crate `*.md`, `README.md`, `CLAUDE.md`, `tasks.md`, `spec/*`, `skills/*`, `opcs-cli/*`, and the website's `src/` and `locales/`.
- `docs`: `true` for `*.md`, `spec/*`, `skills/*`, `container/*.md`, `llms.txt`, `llms.json`, `LICENSE*` (root and crates), `LICENSES/*`, `.gitignore`.
- `packages`: `true` for Rust edits, root or crate licence files, crate
  Markdown and `.gitignore`. Unrelated documentation changes skip Cargo's
  package listing.
- `site`: `true` for `opcs-rust.github.io/*`.
- `scripts`: `true` for `bin/*`, `.githooks/*`, `Makefile`, `Containerfile`, `.containerignore`, `container/*` (non-Markdown).
- `ci`: `true` for `.github/*`.
- `benches`: `true` for `benches/*`.
- `fuzz`: `true` for `fuzz/*`.

## Deferred CI matrix

| Gate / Job | `--smoke` (default) | `--changed` | `--fast` | `--full` | GitHub Actions CI |
| --- | --- | --- | --- | --- | --- |
| `docs-check` (`bin/check-docs`, Markdown hygiene) | yes | when `docs`/`scripts`/`ci` | yes | yes | `scripts` |
| `container-check` (`bin/check-container`, container policy) | yes | when `scripts`/`ci` | yes | yes | `scripts` |
| `shell-check` (`bin/check-shell`, `shellcheck` lint) | yes | when `scripts`/`ci` | yes | yes | `scripts` |
| `test-ci-local` (script + hook self-tests) | yes | when `scripts`/`ci` | yes | yes | `scripts` |
| `rust-fmt` (`cargo fmt --all -- --check`) | yes | when `rust=true` | yes | yes | `test` |
| `rust-clippy` (`cargo clippy ... --all-targets -- -D warnings`) | yes | when `rust=true` | yes | yes | `test` |
| `rust-test-smoke` (`nextest --profile smoke`) | `--lib` | unit, integration and doctests when `rust=true` (`--smoke`) | — | — | — |
| `rust-test` (`nextest --profile ci` + `cargo test --doc`) | deferred | when `rust=true` (`--fast`/`--full`) | yes | yes | `test`, `windows` (`cargo test --all`) |
| `rust-doc` (`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`) | deferred | when `rust=true` (`--fast`/`--full`) | yes | yes | `test` |
| `cross-test` (`opcs-core` integration tests + doctests) | deferred | when `cross=true`, unless the whole workspace is tested | in `rust-test` | in `rust-test` | `test` |
| `packages-check` (`bin/check-packages`, licence texts) | deferred | when `packages=true` | yes | yes | `test` |
| `benches-check` (`benches`: `cargo check --all-targets --locked`) | deferred | when `benches=true` | yes | yes | `tools` |
| `fuzz-check` (`fuzz`: `cargo check --all-targets --locked`) | deferred | when `fuzz=true` | yes | yes | `tools` |
| `site-check` (`opcs-rust.github.io`: `pnpm run check`, `pnpm run test`) | deferred | when `site=true` | yes | yes | `site` |
| `site-build` (`opcs-rust.github.io`: `pnpm run build`) | deferred | when `site=true` (`--full`) | deferred | yes | `site` |
| `rust-coverage` (`bin/test-coverage`, 99% line floor) | deferred | when `rust=true` (`--full`) | deferred | yes | `test` |
| `rust-msrv` (`bin/make-ci-minimum-supported-rust-version`, N-2/N-1) | deferred | when `rust=true` (`--full`) | deferred | yes | `msrv` (`1.99`, `1.100`) |
| `make test-benchmarks` (`bin/test-benchmarks`, Criterion `--test`) | manual | — | manual | manual | — |

The benchmarks and fuzz targets are compiled in CI but run by hand, before a
release (`tasks.md`). CI also runs `bin/test-container-gates` on macOS, whose
bash 3.2 runs the release workflow's steps there.

Cargo gates pass `--all-features`, so the facade's optional crates are checked.
The script self-tests check that the workspace MSRV is two minor versions
behind the stable compiler pinned in `rust-toolchain.toml` and that the
GitHub Actions `msrv` matrix tests N-2 and N-1 (spec/08 rule 9).
With rustup available, local Rust gates, script self-tests, coverage and
`make test-benchmarks` use the toolchain pinned in `rust-toolchain.toml`.
The benchmark, coverage and MSRV scripts disable compiler wrappers;
`make test-benchmarks` forwards filters to Criterion after `--test`.
The MSRV gate selects N-2 and N-1 in turn
and prints each selected compiler version. For every selection, put the
toolchain's executables first on `PATH` and set `RUSTC` and `RUSTDOC` for
Cargo's child processes. A standalone Rust installation or inherited
compiler setting must not override the selection. Listing gates needs
no toolchain. MSRV checks must fail if workspace discovery fails or
omits the repository's root workspace.

The `opcs-core` integration tests (`spec_citations`, `published_data`, `no_panic`) read files across `spec/`, `opcs-rust.github.io/`, and `skills/`. For a change to those inputs, `--changed` runs them in the workspace suite or in `cross-test`. Plain `--smoke` defers them.

GitHub Actions are pinned to commit hashes.

## Pre-push hook (`.githooks/pre-push`)

Install once per clone with `bin/install-hooks` (or `make install-hooks`), which sets `git config core.hooksPath .githooks`.

- The hook uses Bash with `pipefail` to stream the binary diff into the
  fingerprint. If Git or the checksum command fails, stop before reading
  or writing a stamp. Without a SHA-256 tool, run the gates without caching.
- `CI_PRE_PUSH_MODE`: `smoke` (default), `changed`, `fast`, `full`, or `off`. When `changed` finds no single base for the push (a new branch with no `origin/main` merge base, an unknown remote commit, or refs with different bases), it runs `--fast` instead of narrowing.
- The gates check the current checkout. The hook warns when a pushed commit is not `HEAD` or when there are uncommitted changes.
- `CI_PRE_PUSH_NO_CACHE=1`: bypasses the stamp cache and runs the selected gate suite.
- `CI_PRE_PUSH_DRY_RUN=1`: prints whether the hook would run or skip from cache without executing `bin/ci-local` or writing the stamp.
- `CI_PRE_PUSH_STAMP`: overrides the stamp path (defaults to `$(git rev-parse --git-dir)/ci-local-pre-push.stamp`).

## Measured timings

These are a historical record from when the runner was added (December 2026),
not current figures. The suites have grown since: on 30 December 2026 the
script self-tests took 17 s in CI, and there were 39 unit tests.

Measured with `/usr/bin/time -p` on Apple Silicon (`aarch64-apple-darwin`, Rust `1.100.1`, `cargo-nextest 0.9.149`, Node `26.8.1`) with a warm target directory.

### Baseline (before)

| Command | Environment | `real` (s) | `user` (s) | `sys` (s) | Scope |
| --- | --- | --- | --- | --- | --- |
| `cargo fmt --all -- --check` | `kache` active | 0.07 | 0.04 | 0.01 | Workspace formatting |
| `cargo clippy --workspace --all-targets -- -D warnings` | `kache` active | 0.15 | 0.08 | 0.03 | Workspace lints |
| `cargo test --workspace` | `kache` active | 0.52 | 0.40 | 0.20 | 25 unit + 13 integration + 2 doctests |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean-room (no `kache`) | 0.34 | 0.09 | 0.06 | Workspace lints |
| `cargo test --workspace` | clean-room (no `kache`) | 0.92 | 0.38 | 0.38 | 25 unit + 13 integration + 2 doctests |
| `cargo nextest run --workspace --lib` | clean-room (no `kache`) | 0.20 | 0.16 | 0.11 | 25 unit tests |
| `cargo nextest run --workspace` | clean-room (no `kache`) | 0.22 | 0.32 | 0.17 | 38 tests across 4 binaries (no doctests) |
| `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace` | clean-room (no `kache`) | 0.67 | 0.22 | 0.16 | Workspace rustdoc |
| `cd benches && cargo check --all-targets` | clean-room (no `kache`) | 0.48 | 0.16 | 0.08 | Standalone benchmark crate |
| `cd fuzz && cargo check --all-targets` | clean-room (no `kache`) | 0.33 | 0.13 | 0.07 | Standalone fuzz targets |
| `cd opcs-rust.github.io && pnpm run check` | clean-room | 2.55 | 2.56 | 0.41 | `svelte-kit sync` + `svelte-check` |
| `cd opcs-rust.github.io && pnpm run build` | clean-room | 3.59 | 3.31 | 0.98 | Static adapter build |

### After (`bin/ci-local`, clean-room)

| Command | `real` (s) | `user` (s) | `sys` (s) | Scope |
| --- | --- | --- | --- | --- |
| `bin/test-ci-local` | 1.18 | 0.49 | 0.54 | Classifier, `--list`, docs-only zero-Cargo skip, 3-mirror stamp deduplication |
| `bin/ci-local --smoke` (`nextest`) | 1.96 | 0.90 | 0.87 | `docs-check`, `test-ci-local`, `rust-fmt`, `rust-clippy`, `rust-test-smoke` (25 unit tests) |
| `CARGO_NEXTEST=0 bin/ci-local --smoke` | 1.66 | 0.74 | 0.72 | Same gates using `cargo test --lib` fallback |
| `bin/ci-local --changed` (Rust + scripts) | 1.83 | 0.92 | 0.88 | Narrowed smoke gates for changed areas |
| `bin/ci-local --fast` | 5.00 | 4.00 | 1.77 | Adds full `nextest --profile ci`, doctests, rustdoc, benches/fuzz, and `site-check` |

## Verification requirements

Disable pre-push stamp reuse whenever untracked, non-ignored inputs exist. Missing ShellCheck, Rust, Python 3 or OpenSSL fails the corresponding local and CI gate.
