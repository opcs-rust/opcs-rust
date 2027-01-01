# Changelog

Notable changes to the `opcs` crates, newest first. All four crates share one
version. While it is `0.x`, a minor release may break compatibility.

## 0.6.2 (2027-01-01)

- Linux builds use Alpine musl 1.2.6-r5, which fixes OVE-20261229-0001 in
  `getifaddrs` and `if_nameindex`. `opcs` does no networking. Alpine no longer
  serves r3, which 0.6.1 links.
- `opcs --help` lists `opcs help`.

## 0.6.1 (2026-12-30)

- `opcs title` and `opcs search` report invalid codes or empty queries
  before opening the release file, so invalid requests no longer wait for
  input from a pipe.
- When a reader closes the output pipe, the CLI stops writing records.
  `title` and `check` still return exit status 1 for missing codes or
  sequencing errors anywhere in the request.

## 0.6.0 (2026-12-27)

- The loader now rejects input over 16 MiB or physical lines over 1 MiB
  excluding LF. Callers can match `LoadError::TooLarge` for the line number.
- The CLI validates input before streaming output. Parsing checks length
  first and then reports the first invalid character from left to right.
- Linux builds use the patched Alpine musl 1.2.6-r3 static library. Container
  builds record their actual dependencies, provenance and scan coverage.
- Publication requires successful platform checks, signed OCI bundles and
  restoration with an independently configured verification key.

## 0.5.1 (2026-12-26)

### Added

- Rootless Podman `FROM scratch` OCI container recipe (`Containerfile`,
  `bin/container`, `bin/check-container` and `container/`), with reproducible
  `linux/amd64` and `linux/arm64` builds, CycloneDX SBOMs, SLSA provenance,
  Trivy and Grype vulnerability scanning, OpenSSL Ed25519 signing, portable
  `.oci.tar` release bundles and an offline independence suite.
- `bin/check-shell` to check every POSIX shell script with `shellcheck` in CI.

## 0.5.0 (2026-12-25)

- The minimum Rust version is now 1.99, up from 1.98.
- Release iterators and `opcs search` follow Tabular List order, including
  overflow categories, Y90 and subdivision zero. Sorting `Code` and `Category`
  directly still uses lexical order. `codes_in` now looks up a single range.
- Release files with whitespace around a category or code now produce an
  error naming the line. Remove padding from the first column before loading.

## 0.4.3 (2026-12-24)

### Fixed

- `opcs fake` prints new episodes on each run. It used to print the same ones
  every time unless you gave `--seed`. For the old output, use `--seed 0`.

## 0.4.2 (2026-12-24)

The crates now use Rust edition 2024. Their API, behaviour and minimum Rust
version (1.98) are unchanged.

## 0.4.1 (2026-12-23)

The code is unchanged: this release updates the pages on crates.io.

- `opcs-cli` and `opcs` say how to install the command with Homebrew and winget.
- `opcs-cli` and `opcs-fake` say that they ship no classification content and are
  not affiliated with NHS England.

## 0.4.0 (2026-12-23)

### Added

- Prebuilt `opcs` binaries for Windows, on x64 and arm64.

### Changed

- **Breaking:** `Chapter::published_ranges` returns the slice itself, not an
  `Option`, because every chapter has ranges.
- Printed findings and parse errors count positions from 1. `Finding::index` and
  `ParseError::Digit::position` are still zero-based.

## 0.3.1 (2026-12-23)

### Changed

- `check_sequence` accepts a harvest or biopsy code after a site code, as PGCS12
  and PGCS10 require. Some sequences for which `opcs check` exited 1 now exit 0.
- Any other Chapter Y code after a Chapter Z code is now a warning, not an error,
  so on its own it no longer makes `opcs check` exit 1.
- An unknown overflow code ends the current group, so it no longer causes errors
  on the codes after it.
- H07.3 is reported as retired.
- A "conversion from" code (`.0`) in first position is an error (PGCS16):
  `Rule::ConversionFromInPrimaryPosition`.
- The Chapter J range is J01–J79. The episodes `opcs-fake` produces for a given
  seed have changed as a result.
- A release file that is not UTF-8 gives `LoadError::NotUtf8` with the line
  number, not `LoadError::Io`. Only a byte order mark at the start of the file is
  skipped.
- `opcs` exits 2 when it cannot write its output.

### Added

- `opcs --version`, and `--help` after any command.
- `--release <FILE>` may come after the codes or words.
- `standards::APPENDIX_1`, which `opcs standard "Appendix 1"` finds.
- The licence texts, in every published crate.

### Fixed

- Generating a fake episode always ends.
- The website no longer redirects `/` and `/chapters`, or adds an extra history
  entry on every page.

## 0.3.0 (2026-12-22)

- Split `opcs` into `opcs-core` (the logic) and a facade with the features
  `fake`, `cli` and `full`. `opcs-cli` is also a library.
- Added `opcs-fake` and the `opcs fake` command.

## 0.2.0 to 0.2.2 (2026-12-15 to 2026-12-20)

- Updated to OPCS-4.11 and the NCCS OPCS-4 (2026).
- Added the check for `.8` and `.9` on extended categories (PRule 5).

## 0.1.0 (2026-12-10)

- First release, for OPCS-4.10.
