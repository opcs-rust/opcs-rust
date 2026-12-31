---
name: opcs-rust-skill
description: Help someone use opcs-rust, a zero-dependency Rust workspace for OPCS-4 (UK OPCS Classification of Interventions and Procedures) - parse and validate codes, find a code's chapter (including overflow O categories), run NCCS 2026 sequencing checks, look up Index of Standards entries, and load titles from their own release file, via the `opcs` crate or the `opcs` binary. Use when a task involves OPCS-4 procedure codes in Rust. Not for changing this repository - see opcs-rust-maintainer-skill.
---

# opcs-rust-skill - using the opcs crate and CLI

Version 0.6.1, MSRV 1.99, no external dependencies, no `unsafe`, no panics on any input.
It ships **no OPCS-4 content** (Tabular List, Alphabetical Index): get the release from
NHS England TRUD under its own terms and load it at run time. Facts it does carry (chapter
titles and ranges, retired/paused codes, the 171-entry Index of Standards) are transcribed
from the NCCS OPCS-4 (2026) and the OPCS-4.11 Tabular List. The
0.1.0 crates implement the 2025 edition.

## Library (`opcs` crate)

`opcs` re-exports `opcs-core`. Features `fake` (`opcs::fake`), `cli` (`opcs::cli`) and `full`
add the other crates; none is on by default.

```rust
use opcs::{check_sequence_str, Chapter, Code, Laterality};

let code: Code = "O29.1".parse()?;              // also "O291"; "O29" parses as a Category
assert_eq!(code.chapter(), Some(Chapter::W));   // O is overflow, not a chapter
let findings = check_sequence_str(&["O29.1", "Y76.7", "W84.4", "Z81.2", "Z94.2"])
    .map_err(|(_, e)| e)?;
assert!(findings.is_empty());
assert_eq!(Laterality::from_code("Z94.2".parse()?), Some(Laterality::Right));
# Ok::<(), opcs::ParseError>(())
```

- Always decide chapter questions with `Code::chapter()`, never the first letter.
- `check_sequence` returns ordered findings (errors and warnings) citing the NCCS rule
  (PRule 5, PRule 6, PRule 7, PGCS14, PGCS16, PCSZ2, Appendix 1).
- `Classification::from_reader` loads a tab-separated codes-and-titles file (spec/05).

## CLI (`opcs` binary, crate `opcs-cli`; verified `opcs --help`)

Install it with one of these:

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

The winget package (`opcs-rust.opcs`) is awaiting Microsoft's review: https://github.com/microsoft/winget-pkgs/pull/515228.
Until it is accepted, use Chocolatey or the Windows archive from https://github.com/opcs-rust/opcs-rust/releases.

```sh
opcs parse O29.1 H22.9          # O29.1<TAB>O29<TAB>W Other Bones and Joints
opcs check Z94.2 W84.4          # prints findings; exit 1 on any error, warnings exit 0
opcs chapters                   # the 24 chapters and published ranges
opcs standard PRule7            # an NCCS standard's title and page
opcs title --release FILE CODE...
opcs search --release FILE WORDS...
opcs fake --count 3             # synthetic episodes, one per line, new each run
opcs fake --count 3 --seed 42   # the same episodes every time
opcs --version                  # also: --help after any command
```

Fake episodes (crate `opcs-fake`, `Faker::with_seed(n).episode()`) pass the checks but their
codes may not exist in a release. Use them only as test data.

Usage, parse and file errors exit 2. To run from a checkout, use
`cargo run -p opcs-cli -- <command> [args...]`.

## Pitfalls

- Only the principal category may use `.8` or `.9` (PRule 5). Use `Category::principal` to find it.
- PGCS14 warns (and `opcs check` still exits 0) when a non-harvest/non-biopsy Chapter Y code
  follows a Chapter Z code in a group, because the codes alone do not say which procedure the Y
  code belongs to. Exit 0 alone does not certify compliance; confirm whether the Y and Z codes
  refer to the same intervention (spec/03 rule 2).
- Loading a different release changes title lookups only. Checks still use OPCS-4.11.
