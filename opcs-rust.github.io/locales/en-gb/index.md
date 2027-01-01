# OPCS-4 for Rust

Parse, place, and check UK procedure codes with a zero-dependency Rust crate.

OPCS-4, the OPCS Classification of Interventions and Procedures, is the UK clinical coding standard used across the NHS to record operations, procedures, and interventions for hospital reporting, service planning, and funding. The `opcs` crate parses and validates OPCS-4 codes, places them in their chapters, and checks coded sequences against the National Clinical Coding Standards.

## Code only

This project ships no OPCS-4 classification content. NHS England publishes the Tabular List and the code titles: download a release from TRUD under its own terms, and load it with `Classification::from_reader`.

## Features

- **Codes:** parse `H22.9`, `H229`, and categories such as `H22`, with typed errors; read `.8` (other specified) and `.9` (unspecified).
- **Chapters:** all 24 chapters, their published ranges, and the chapter that owns each overflow `O` category. See [Chapters](chapters/).
- **Sequencing checks:** check an episode's codes against the rules below, with each finding citing its standard.
- **Standards:** all 171 identifiers in the Index of Standards of the National Clinical Coding Standards OPCS-4 (2026).
- **Release loader:** load code titles from your own OPCS-4 release file.
- **Safe by design:** zero dependencies, no `unsafe` code, and no panics on any input.

## Sequencing checks

| Standard | Check |
|---|---|
| `PRule 7` | Chapter Y and Z codes are only ever coded in a secondary position. |
| `PGCS14` | For the same procedure, Y must precede Z. The checker warns when Y follows Z in a group. Harvest and biopsy codes start a new Y–Z sequence. |
| `PGCS16` | A “conversion from” code (`.0`) never comes first. |
| `PRule 5` | Only the principal category may use .8 or .9. |
| `PRule 6` | Retired codes and categories must not be used. |
| `Appendix 1` | Paused mesh procedures are flagged for confirmation with the responsible consultant. |
| `PCSZ2` | No Z94 laterality code in addition to Chapter K (Heart) procedures. |

## Quick start

Version 0.6.2 targets OPCS-4.11. Version 0.1.0 targets OPCS-4.10.

```sh
cargo add opcs
```

```rust
use opcs::{check_sequence_str, Chapter, Code, Rule};

// O29 is an overflow category of Chapter W.
let code: Code = "O29.1".parse()?;
assert_eq!(code.chapter(), Some(Chapter::W));

// A laterality code must never come first (PRule 7).
let findings = check_sequence_str(&["Z94.2", "M10.4"]).map_err(|(_, e)| e)?;
assert_eq!(findings[0].rule, Rule::SubsidiaryInPrimaryPosition);
```

## Install the command line

Install the `opcs` command with a package manager, or download it from the [releases page](https://github.com/opcs-rust/opcs-rust/releases).

```sh
brew install opcs-rust/tap/opcs   # macOS and Linux
winget install opcs               # Windows
choco install opcs                # Windows
cargo install opcs-cli            # any platform, with Rust
```

On Debian or Ubuntu (amd64 and arm64), install from the [apt repository](https://github.com/opcs-rust/apt):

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

The winget package is [awaiting Microsoft's review](https://github.com/microsoft/winget-pkgs/pull/515228). Until it is accepted, use Chocolatey or the Windows archive from the releases page.

## Fake data and the command line

The `opcs` crate re-exports its logic from `opcs-core`. The `fake` feature adds synthetic episodes for tests and demonstrations; their codes may not exist in any release. The `opcs` command comes from `opcs-cli`.

```sh
cargo add opcs --features fake
opcs fake --count 3 --seed 42
```

## Learn more

- [Source code on GitHub](https://github.com/opcs-rust/opcs-rust)
- [Project specification](https://github.com/opcs-rust/opcs-rust/blob/main/spec/README.md)
- [National Clinical Coding Standards OPCS-4 (2026), NHS England (PDF)](https://classbrowser.nhs.uk/ref_books/OPCS-4.11_NCCS-2026.pdf)
