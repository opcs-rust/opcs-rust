# Tasks

Pending work for the opcs-rust workspace. Check items off in the same change
that completes them.

## Handoff for 29 December 2026

Resume on `review/release-file-check`. The local commits from `6231294`
onward include the Orca table fixes, website translations and navigation,
release checks, local CI fixes, CLI input and pipe handling, and the
follow-up review fixes (Git hook env-var isolation when personal Git config
is unreadable, standalone MSRV wrapper disabling and pinned `rustc` in
`bin/test-ci-local`, narrow-viewport picker tooltip wrapping, and synced
agent skills). Local `main` is at `3c6bd6e`. The review branch has not been
pushed.

MSRV is already aligned with stable minus two: current stable Rust is
`1.101.0` (`rust-toolchain.toml`), N-1 is `1.100`, and `rust-version` is
`1.99` (`Cargo.toml`, `benches/Cargo.toml`, `.github/workflows/ci.yml`).

At `44715c8`, all 15 gates in `bin/ci-local --full` passed. The run covered
63 Rust tests and six doctests with 99.52% line coverage. Only
`release_file::check_trud` was skipped. All eight Criterion cases also
passed separately.

- [ ] Review `git diff main...review/release-file-check`. When authorized,
  push the branch and open a PR against protected `main`. Wait for
  `CI passed` before merging. The branch already includes
  `review/orca-navigation`.
- [ ] After merge and publication approval, export the website from clean,
  updated `main` with `make publish`. Verify the localized menus, table
  navigation and 404 chapter links on the live site.
- For the [0.6.0 handoff](#060-handoff), keep the existing tag at
  `8f65985`. The new CLI fixes belong to a future release. The signed
  workflow still needs both signing settings and explicit publication
  approval. The local rehearsal used a stand-in publisher. Hosted cold
  restores and Windows installation remain unverified for this release.
- [External review](#needs-external-input) and [winget approval](#windows-winget)
  remain open. The [NHS clarification draft](docs/audits/2026-12-28-nccs.md)
  is unsent.

## Needs external input

- [ ] **Verify the release-file loader against a real OPCS-4 release.**
  Obtain OPCS-4.11 (effective 1 April 2026) from NHS England
  [TRUD](https://isd.digital.nhs.uk/trud/users/guest/filters/61/categories/1/items/119/releases)
  (needs an account). [Run the local check](CONTRIBUTING.md#check-a-local-release-file)
  on the unmodified Codes and Titles TXT file. Confirm the file matches
  spec/05-release-file.md: tab-separated, code with or without the dot,
  3-character rows as category headings. Fix spec/05 first if it differs.
  Never commit the file (`.gitignore` blocks `/data/` and `OPCS4*.txt`).
- [ ] **Native-speaker review of the website translations**, especially the
  Welsh (cy-gb, cy-001) and Hindi (hi-in, hi-001) medical terms, plus
  zh-cn/zh-001 and ar-eg/ar-001. Content: `opcs-rust.github.io/locales/`;
  UI chrome: `opcs-rust.github.io/src/lib/i18n.ts`; JSON-LD descriptions and
  FAQ: `opcs-rust.github.io/src/lib/schema.ts`. See spec/locale/index.md.

## Review of Claude-coauthored changes, 12–26 December 2026

- [x] Pin the CLI output for seeds 0 and 42 in `fake_rule_7`. Replacing
  every supplied seed with 42 now fails this test (regression in `87e7fb8`).
- [x] Review `0fc70a0` against NCCS 2026 pp. 43–50. PGCS14 requires Y
  before Z for the same intervention. Keep a warning and exit 0 when
  the intervention is ambiguous. Test harvest, biopsy and ordinary
  ordering separately (spec/03 rule 2).
- [x] Restore the [December 22 audit](docs/audits/2026-12-22.md) from
  `ac63e2a^` alongside the follow-up tasks below.
- [x] Fix retries that could replace published files or miss absent archives,
  and reject malformed winget digests. Both issues from `a7bdc4b` were
  fixed in `2286a25` (2026-12-25).

## [December 26 audit](docs/audits/2026-12-26.md)

### P0 (completed 2026-12-27, covered by `bin/test-container-gates`)

- [x] A. Require successful native and container builds on every release
  platform before publishing the GitHub release.
- [x] B. Fail independence checks on scanner errors or blocked findings,
  including a failed SBOM scan followed by a clean image scan.
- [x] C. Propagate Podman build and offline cache failures for every tag
  and platform before tagging or assembling a manifest.

### P1

The release workflow needs the `CONTAINER_SIGNING_KEY` secret and the
independent `CONTAINER_SIGNING_PUBLIC_KEY` variable. Cold restoration runs
on fresh hosted runners. See [container verification](container/README.md).

- [x] D. Derive the SBOM from the binary's actual dependencies and require
  scanner evidence for static libraries, including with Grype.
- [x] E. Capture provenance at build time and reject mismatched archives.
- [x] F. Test restoration in empty storage with a separately trusted key.
- [x] G. Require release signing, retain both OCI bundles and periodically
  rescan the published digests.
- [x] H. Verify the Debian package inventory and execute the advertised
  runtime smoke test in the real recipe.
- [x] I. Report missing ELF, signing, scanner and ShellCheck prerequisites
  as skips or failures and require them in CI.

### P2

- [x] Bound release loader memory and stream validated CLI output.
- [x] Invalidate cached pre-push results when untracked inputs change.
- [x] Check producer exit status in the container pipe-close test.
- [x] Align parser diagnostic precedence with its API documentation.
- [x] Reject impossible exception expiry dates.
- [x] Check untracked site files and the export branch before publishing.

## 0.6.0 handoff

- [x] Replace Rust's bundled musl 1.2.5 in both Linux builds. Alpine
  1.2.6-r3 includes fixes for CVE-2025-26519 and CVE-2026-40200.
  Both offline OCI scans checked all five components with zero findings
  and no exceptions. The earlier affected revisions still fail the gate.
- [ ] Configure the independently controlled Ed25519 signing key in
  `CONTAINER_SIGNING_KEY` and the trusted public key in
  `CONTAINER_SIGNING_PUBLIC_KEY` as described in [container/README.md](container/README.md).
  Both repository and inherited Actions settings were absent on 28 December.
- [x] Require all six native archives and both OCI bundles before publishing.
  Test each missing or empty archive and exclude stale versions.
- [x] Use the tested tag commit for every build and cold restore. Recheck
  the remote tag before publication and retries. On 29 December a local
  rehearsal selected `8f65985` for `v0.6.0` and kept the newer publisher
  checkout. Tests cover moved and missing tags and a same-named branch.
- [x] Before packaging and after winget installation, check the binary's
  version against the release tag and require successful exit codes from
  the version, parse and fake commands. Test native command failures even
  when the CLI prints the expected text.
- [x] Recheck all eight downloads after publication and on retries. Stop
  before writing winget manifests if the files or checksums differ.
- [x] Check the four Homebrew inputs against the release manifest before
  extraction. On 28 December the macOS rebuild reproduced all four
  published 0.5.1 bottles and the [tap formula](https://github.com/opcs-rust/homebrew-tap/blob/c784768/Formula/opcs.rb)
  byte for byte. Two offline builds on Debian also matched each other.
- [x] Reject Homebrew inputs that leave a broken link or a directory at
  `bin/opcs`. Read back the executable from each compressed bottle before
  generating the formula. On 29 December, all four rebuilt 0.5.1 bottles
  still matched the published files byte for byte.
- [ ] Complete the signed GitHub release for `v0.6.0` after key setup.
  [Run 52038592773](https://github.com/opcs-rust/opcs-rust/actions/runs/52038592773)
  failed both signing jobs and cancelled the Apple Silicon build. The tag
  already exists at `8f65985`. It predates the eight-archive check. Once
  the checks are on main and publication is requested, use
  `gh workflow run release.yml --ref main -f tag=v0.6.0` for this tag.
  This builds the tagged code with the publisher from main.
  Verify both fresh-runner restores and the signed bundles on the release.
  Publish and verify Homebrew bottles and the tap formula, then confirm
  the weekly rescan retrieves both published digests. The
  [28 December maintenance run](https://github.com/opcs-rust/opcs-rust/actions/runs/52338775381)
  rebuilt successfully. Both rescans failed because the latest GitHub
  release, `v0.5.1`, has no OCI bundles.

## Release procedure

Only publish when asked. Bump the version first, then
publish `opcs-core`, `opcs-fake`, `opcs-cli` and `opcs`, in that order. For a
same-day release, use `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` for every
crate after the first, so Cargo can resolve the new libraries within the two-day
window. Then push the tag `v<version>`, which builds the GitHub release.

After publication, download all eight archives and `SHA256SUMS` into a fresh
directory and check them before making Homebrew bottles. For example,

```sh
version=0.6.0
gh release download "v$version" --dir "target/dist-$version" &&
  bin/check-release "$version" "target/dist-$version" &&
  bin/make-homebrew "$version" "target/dist-$version" "target/homebrew-$version"
```

The offline check compares the downloaded files with the published
checksums. [Verify the OCI signatures](container/README.md) separately
using the independently trusted key.

Attach `target/homebrew-<version>/bottles/*` to a new
release `opcs-<version>` in `opcs-rust/homebrew-tap`, and only then push
`target/homebrew-<version>/opcs.rb` as its `Formula/opcs.rb`. If GitHub
cancels a Mac build because no runner is free, run
`gh run rerun <run-id> --failed`; for 0.4.2 this took almost two hours. Next,
Debian and Ubuntu: in `../apt`, set `version` and the crate `sha256` in
`build.sh`, run `./build.sh && ./test.sh`, run
`./repository.sh 82BF111F447042D14B08AF68D2724C1A0E3153FD`, then commit and push
`opcs-rust/apt`. The same
workflow tests the winget manifests and keeps them as its `winget` artifact:
submit them to `microsoft/winget-pkgs` as one pull request per version.

## Windows (winget)

- [ ] Get `opcs-rust.opcs` 0.4.0 accepted:
  [microsoft/winget-pkgs#515228](https://github.com/microsoft/winget-pkgs/pull/515228)
  (initial `New-Package` PR, still open on 2026-12-29). The contributor
  licence agreement is signed and Microsoft's automated checks pass
  (`Validation-Completed`, `Azure-Pipeline-Passed`, `Needs-Attention`); a
  winget moderator's approval is next.
- [ ] Once `#515228` is merged and the signed 0.6.0 release is live, submit
  its verified `winget` artifact, skipping intermediate versions.
- [ ] Once it is accepted, check `winget install opcs` on Windows, remove the
  "awaiting Microsoft's review" notes (`git grep 515228`, in every locale),
  and run `make publish`.

## Debian and Ubuntu

- [x] Publish `../apt` as the public repository `opcs-rust/apt`: bumped to
  0.6.0, signed with OpenPGP key `82BF111F447042D14B08AF68D2724C1A0E3153FD`,
  pushed `docs/`, enabled GitHub Pages at `https://opcs-rust.github.io/apt`,
  and verified `apt install opcs` on Debian and Ubuntu for `amd64` and `arm64`
  (2026-12-28).
- [x] Verify the live keyring, both Release signatures, package indexes and
  downloads for both architectures (2026-12-28). Check the keyring digest
  before installation in every example. When the exported keyring changes,
  update the digest in spec/08 rule 11 and the examples together.
- [x] Merged [#24](https://github.com/opcs-rust/opcs-rust/pull/24) at
  `3c6bd6e` and [published the website](https://github.com/opcs-rust/opcs-rust.github.io/actions/runs/52375790728)
  at `00b0cd5` on 2026-12-28. Verified the live keyring and agent map,
  then checked the install command, sitemaps and chapter navigation on
  the root page and all 11 localized home pages in Chromium.
- [x] Check GitLab and Codefloe after the blocked-account report. Both
  advertised `main` at `0a89ff6` and accepted a no-op push dry run on
  2026-12-28. Neither advertised `apt-package`.
- [x] Fast-forwarded both mirrors after #24 merged. Verified GitHub,
  GitLab and Codefloe all served `main` at `3c6bd6e` on 2026-12-28.

## Ongoing maintenance

- [x] Run Criterion tests with the pinned compiler and the same wrapper
  settings as coverage. Cargo's trace confirmed rustc 1.101.0 on 29 December.
  All eight benchmark cases passed, including a run with inherited wrappers.
- [x] Run integration tests and doctests for Rust edits in `make test-changed`.
  On 29 December, both Cargo and nextest caught a deliberately failing
  integration test in an isolated checkout. Stop on Git or MSRV workspace
  discovery errors and require the root workspace in both MSRV runs.
- [x] Check the workspace MSRV and CI test matrix against the pinned Rust
  toolchain in `bin/test-ci-local`.
- [x] Select the compiler and rustdoc alongside Cargo in local CI. With
  Homebrew first on PATH, the old Rust 1.99 check used rustc 1.100.1.
  On 29 December, Cargo reported the intended compiler and rustdoc on
  1.99.1, 1.100.1 and 1.101.0. Both minimum-version runs passed.
- [ ] MSRV: keep `rust-version` and the CI `msrv` job at stable minus two
  as Rust releases.

## Done

- [x] Stop output on the first broken pipe, including a failed flush.
  Verified that a missing final title still causes exit 1 when the reader
  has already closed the pipe. Other write errors still cause exit 2.

- [x] Validate title codes and search words before reading a release.
  On 29 December both invalid requests exited 2 with stdin still open
  and no release data supplied.

- [x] Require the exact website subtree commit before publishing. Verified
  initial export, repeat publication and fast-forward with local Git remotes
  on 29 December. An extra commit on the export branch now stops the push.

- [x] Stop pre-push cache lookups on Git or checksum errors. Without
  a SHA-256 tool, run the selected checks without storing a stamp.

- [x] Derive the package licence checklist from `Cargo.toml`. Tested a
  missing BSD text in an isolated checkout on 29 December. All four
  packages failed the check until the file was restored. Unrelated
  documentation edits now skip the Cargo package listing.

- [x] Translate the theme and text-size choices in all five languages,
  keep header menus and enlarged text within narrow screens, and preserve
  the locale of the Chapters link on 404 pages. On 29 December, Chromium
  and WebKit passed checks on the root and all 11 locales at 320–1280 CSS
  pixels and up to 200% text. WebKit used the site's fallback share menu.
  Native-speaker review remains open.

- [x] Add an offline, opt-in check for release row formats and counts
  without printing any titles. Tested with synthetic rows only.

- [x] Rechecked the Chapter J range and H07.3 against NCCS 2026 v13.1
  and the OPCS-4.11 Tabular List. Recommend asking NHS England for
  clarification. [Evidence and unsent draft](docs/audits/2026-12-28-nccs.md).

- [x] [Tested with Orca and Chromium](docs/audits/2026-12-28.md) and added
  row headers to chapter, sequencing and crate tables. The rendered site
  tests also compare the visible chapters with JSON-LD in all 11 locales.

- [x] Published `opcs-rust/apt` (0.6.0, `amd64` and `arm64`, linked with
  Alpine's patched musl, signed with OpenPGP key
  `82BF111F447042D14B08AF68D2724C1A0E3153FD`), served via GitHub Pages at
  `https://opcs-rust.github.io/apt`, and documented apt installation across
  the spec, READMEs, agent maps, skill, and all 11 locales (2026-12-28).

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
