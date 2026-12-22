# 08 — Crates

How the workspace is divided. Project behaviour, not part of the NCCS.

1. All OPCS-4 logic is in `opcs-core`, which has no dependencies.
2. `opcs` is a facade with no logic of its own: it re-exports `opcs-core` at
   its root, so `opcs::Code` and `opcs_core::Code` are the same type.
3. Features of `opcs` add the other crates: `fake` gives `opcs::fake`
   (`opcs-fake`), `cli` gives `opcs::cli` (`opcs-cli`), and `full` turns on
   every feature. There are no default features.
4. `opcs-cli` is a library, whose `run` runs the command line (spec/06), and
   the `opcs` binary that calls it.
5. `opcs-fake` and `opcs-cli` build on `opcs-core`, never on the facade.
   No crate has a dependency from outside the workspace.
6. Each release tag `v<version>` has a GitHub release with the `opcs` binary
   for macOS and Linux (arm64 and x86-64; Linux statically linked), built with
   overflow checks, and a `SHA256SUMS` file.

## Planned changes

Not in force until the code changes; see [tasks.md](../tasks.md).

- **Licence texts** (B1). Each published crate includes the texts of the
  licences it offers, checked with `cargo package --list`.
- **Release workflow** (B4). Actions are pinned to commit hashes.
