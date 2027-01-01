# opcs-cli

The `opcs` command-line tool for OPCS-4 (spec/06-cli.md).

Version 0.6.2 targets OPCS-4.11. Version 0.1.0 targets OPCS-4.10.

## Install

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

winget finds the package once
[Microsoft has accepted it](https://github.com/microsoft/winget-pkgs/pull/515228).
Until then, use Chocolatey or the Windows archive.

## Use

```sh
opcs parse H22.9 O29.1
opcs check O29.1 Y76.7 W84.4 Z81.2 Z94.2
opcs chapters
opcs standard PRule7
opcs title H22.9 --release OPCS4.txt
opcs search --release OPCS4.txt closure cornea
opcs fake --count 3             # synthetic episodes, new each run (spec/07)
opcs fake --count 3 --seed 42   # the same episodes every time
```

A successful command returns 0, including when `opcs check` finds only
warnings. For example,
`opcs check A01.1 Z10.1 Y01.1` warns about PGCS14. Check whether the Y and
Z codes refer to the same procedure. Exit status 0 alone cannot establish
compliance.

The command returns 1 for a check error or a code missing from the release.
It returns 2 for usage, parsing, file or output errors.

## As a library

The binary is a thin shell around `opcs_cli::run`, which is also
`opcs::cli::run` with the `cli` feature of `opcs`.

```rust,no_run
fn main() -> std::process::ExitCode {
    opcs_cli::run()
}
```

## Content

The command ships no OPCS-4 classification content: `title` and `search` read
your own release file, which NHS England (TRUD) supplies under its own terms.

This is an independent work, not affiliated with or endorsed by NHS England.
