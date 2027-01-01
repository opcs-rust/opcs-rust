# opcs-rust

Rust workspace for OPCS-4, the UK OPCS Classification of Interventions and
Procedures.

| Path | What |
|---|---|
| [`opcs/`](opcs) | The `opcs` crate: a facade over the crates below, by feature |
| [`opcs-core/`](opcs-core) | All the OPCS-4 logic |
| [`opcs-cli/`](opcs-cli) | The `opcs` command-line tool |
| [`opcs-fake/`](opcs-fake) | Synthetic episodes for tests and demonstrations |
| [`spec/`](spec) | Distillation of the National Clinical Coding Standards OPCS-4 (2026) |
| [`opcs-rust.github.io/`](opcs-rust.github.io) | Website (SvelteKit + Lily Design System, GitHub Pages) |

Version 0.6.2 targets OPCS-4.11. Version 0.1.0 targets OPCS-4.10.
Loading titles from another edition does not change the rules.

## Install

The `opcs` command:

```sh
brew install opcs-rust/tap/opcs   # macOS and Linux
winget install opcs               # Windows
choco install opcs                # Windows
cargo install opcs-cli            # any platform, with Rust
```

On Debian or Ubuntu (amd64 and arm64), install from the
[apt repository](https://github.com/opcs-rust/apt):

```sh
(
  set -e
  key=$(mktemp)
  trap 'rm -f "$key"' EXIT
  curl -fsSL https://opcs-rust.github.io/apt/opcs-archive-keyring.gpg -o "$key"
  echo "1aca580c99dd89b45fde9fb3adbd85852506b1c8d70f0cb80db3a5a684e9eca3  $key" | sha256sum -c -
  sudo install -m 0644 "$key" /usr/share/keyrings/opcs-archive-keyring.gpg
  echo "deb [signed-by=/usr/share/keyrings/opcs-archive-keyring.gpg] https://opcs-rust.github.io/apt stable main" |
    sudo tee /etc/apt/sources.list.d/opcs.list
  sudo apt update
  sudo apt install opcs
)
```

Archives for macOS, Linux and Windows are also on the
[releases page](https://github.com/opcs-rust/opcs-rust/releases).

The winget package is [awaiting Microsoft's review](https://github.com/microsoft/winget-pkgs/pull/515228).
Until it is accepted, use Chocolatey or the Windows archive.

With rootless Podman, build and run the minimal `FROM scratch` OCI image
(see [container/README.md](container/README.md)):

```sh
make container-build
make container-test
bin/container run parse H22.9 O29.1
```

The Rust library: `cargo add opcs`.

## The `opcs` crate

OPCS-4 — the OPCS Classification of Interventions and Procedures — is the UK
clinical coding standard used across the NHS to record operations,
procedures, and interventions. This crate implements its structural rules
as set out in the *National Clinical Coding Standards OPCS-4 (2026)*.

- **Codes:** parse and validate `H22.9` / `H229` / `H22`, and read `.8`
  (other specified) and `.9` (unspecified).
- **Chapters:** the 24 chapters, their published ranges, and the chapter
  each overflow `O` category belongs to.
- **Sequencing checks:** Chapter Y/Z codes never primary (PRule 7), a warning
  if Y follows Z in a group unless a harvest or biopsy code starts a new
  sequence (PGCS14), retired codes (PRule 6), paused mesh procedures (Appendix 1),
  no Z94 laterality with Chapter K (PCSZ2), no residual .8 or .9 on
  extended categories (PRule 5), and no "conversion from" code first
  (PGCS16).
- **Standards index:** all 171 NCCS identifiers with title and page, for
  citation.
- **Release loader:** load code titles from your own OPCS-4 release file.

No dependencies outside this workspace, `#![forbid(unsafe_code)]`, no panics
on any input. Add `--features fake`, `cli`, or `full` for the other crates
([spec/08](spec/08-crates.md)).

```rust
use opcs::{check_sequence_str, Chapter, Code, Laterality};

let code: Code = "O29.1".parse()?;
assert_eq!(code.chapter(), Some(Chapter::W)); // overflow category of Chapter W

// Arthroscopic acromioplasty, right shoulder (NCCS PCSZ2 example).
let findings = check_sequence_str(&["O29.1", "Y76.7", "W84.4", "Z81.2", "Z94.2"])
    .map_err(|(_, e)| e)?;
assert!(findings.is_empty());

assert_eq!(Laterality::from_code("Z94.2".parse()?), Some(Laterality::Right));
# Ok::<(), opcs::ParseError>(())
```

## Content and licensing

This crate contains **code only**: no OPCS-4 Tabular List or Alphabetical
Index. Obtain the classification from NHS England (TRUD) under its own
terms and load it with `Classification::from_reader`. Chapter titles,
published ranges, retired/paused code lists, and the Index of Standards
labels are transcribed from the NCCS OPCS-4 (2026), © NHS England, for
interoperability and citation. Category relationships and the F, J
and N ranges come from the OPCS-4.11 Tabular List (© NHS England).

This is an independent work, not affiliated with or endorsed by NHS England.

## Develop

```sh
cargo test --all-features
cargo clippy --all-features --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version   # Rust N-2 and N-1
make test-benchmarks                     # Criterion benchmarks (--test mode)
make test-coverage                       # cargo-llvm-cov, 99% line floor
```

The optional development packages have separate Cargo workspaces. Run
benchmarks with Criterion or exercise the parsers with `cargo-fuzz` and
nightly Rust. Use only synthetic input for fuzzing.

```sh
cargo bench --manifest-path benches/Cargo.toml
cargo +nightly fuzz run code -- -runs=10000
cargo +nightly fuzz run category -- -runs=10000
cargo +nightly fuzz run classification -- -runs=10000
```

To contribute, see [CONTRIBUTING.md](CONTRIBUTING.md).
Agents: see [llms.txt](llms.txt) and [skills/](skills).

## License

Code: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR
OGL-UK-3.0 OR CC-BY-SA-4.0`, your choice — see [LICENSE.md](LICENSE.md).
The website is Apache-2.0.
