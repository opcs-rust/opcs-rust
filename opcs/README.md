# opcs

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
on any input.

## Features

The logic is in [`opcs-core`](https://docs.rs/opcs-core), re-exported here.
Features add the rest; none is on by default.

| Feature | Adds |
|---|---|
| `fake` | `opcs::fake`: synthetic episodes ([`opcs-fake`](https://docs.rs/opcs-fake)) |
| `cli` | `opcs::cli`: the command line as a library ([`opcs-cli`](https://docs.rs/opcs-cli)) |
| `full` | both |

```sh
cargo add opcs --features fake
cargo install opcs-cli   # the opcs command
```

To install the command without Rust, use Homebrew, apt, Chocolatey or winget: see
[Install](https://github.com/opcs-rust/opcs-rust#install).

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
