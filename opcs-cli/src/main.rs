//! The `opcs` binary. Everything it does is in the library, [`opcs_cli::run`].
#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    opcs_cli::run()
}
