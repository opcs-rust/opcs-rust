#!/bin/sh
# Toolchain selection for local checks (spec/08 rule 9).
select_rust_toolchain() {
  # `rustup run VERSION cargo` selects Cargo, but its child processes can
  # still resolve rustc and rustdoc from a standalone installation.
  selected_cargo="$(rustup which --toolchain "$1" cargo)" || return 1
  selected_bin="${selected_cargo%/*}"
  for tool in cargo rustc rustdoc; do
    if [ ! -x "$selected_bin/$tool" ]; then
      echo "Missing $tool for Rust $1 in $selected_bin" >&2
      return 1
    fi
  done
  export PATH="$selected_bin:$PATH" RUSTUP_TOOLCHAIN="$1"
  export RUSTC="$selected_bin/rustc" RUSTDOC="$selected_bin/rustdoc"
}

select_workspace_rust() {
  command -v rustup >/dev/null 2>&1 || return 0
  channel="$(sed -nE 's/^channel *= *"([^"]+)".*/\1/p' "$1/rust-toolchain.toml")" || return 1
  [ -n "$channel" ] || { echo "Missing Rust toolchain pin in $1" >&2; return 1; }
  select_rust_toolchain "$channel"
}

# Standalone checks also run outside ci-local. Empty values override
# compiler wrappers in Cargo config as well as in the environment.
disable_rust_wrappers() {
  export RUSTC_WRAPPER='' RUSTC_WORKSPACE_WRAPPER=''
  case "${CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER:-}" in
    *kache*) unset CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER ;;
  esac
}

select_uncached_workspace_rust() {
  disable_rust_wrappers
  select_workspace_rust "$1"
}
