# opcs-cli

The `opcs` command-line tool for OPCS-4 (spec/06-cli.md).

Version 0.3.0 targets OPCS-4.11. Version 0.1.0 targets OPCS-4.10.

```sh
cargo install opcs-cli

opcs parse H22.9 O29.1
opcs check O29.1 Y76.7 W84.4 Z81.2 Z94.2
opcs chapters
opcs standard PRule7
opcs title H22.9 --release OPCS4.txt
opcs search --release OPCS4.txt closure cornea
opcs fake --count 3 --seed 42   # synthetic episodes (spec/07)
```

Exit status: 0 success; 1 a check found an error, or a code is not in the
release; 2 usage, parse, or file errors, or output that cannot be written.

## As a library

The binary is a thin shell around `opcs_cli::run`, which is also
`opcs::cli::run` with the `cli` feature of `opcs`.

```rust,no_run
fn main() -> std::process::ExitCode {
    opcs_cli::run()
}
```
