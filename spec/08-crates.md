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
   for macOS, Linux and Windows (arm64 and x86-64), built with overflow checks,
   and a `SHA256SUMS` file. The Linux binary is statically linked, and the
   Windows one includes the C runtime. Use the container build’s pinned
   musl package for both Linux binaries. Resolve the requested tag under
   `refs/tags/` and test its commit first. For a tag push, require the
   commit to match the push event. Use the tested commit for every native
   build, container build and cold restore, even if a branch shares the
   tag name. Immediately before publication or a retry, check that the
   remote tag still resolves to that commit. A manual run may use the
   dispatch branch's publisher to release an older tag.
   Before packaging each native binary, require `--version` to report
   `opcs <version>` for the requested tag, `parse H22.9` to identify the
   Lower Digestive Tract and `fake --count 2` to print two episodes.
   Require exit status 0 as well as the expected output for all three
   commands, including after installation with winget.
   Publish only after the native and container jobs succeed on all platforms,
   including both container scans. Collect the native archives separately
   from the container bundles. Require independent signature verification
   and cold restoration on fresh runners for both architectures. Include both
   signed bundles in the release assets and checksum file. Before publishing,
   require all six native archives and both OCI bundles for the requested
   version to be present and nonempty. Publish only those eight archives
   and their checksums. A rerun adds missing archives but never replaces a
   published one.
   Serialize runs per tag. Compare the live archives with recorded checksums
   and stop on a mismatch, including a rebuilt file that would replace a
   missing archive with different bytes. Reject empty live archives even
   when the old manifest lacks their checksums. Repair a missing or incomplete
   manifest separately after uploading missing archives. The offline release
   check requires all eight nonempty files and exactly one matching SHA-256
   entry per archive, with no other entries. After publication or a retry,
   download the release again and apply this check. Require the downloaded
   manifest to match the one prepared for publication before generating
   winget manifests. Actions are pinned to commit hashes.
7. Each published crate includes the texts of the licences it offers.
   `bin/check-packages` derives the required `LICENSES/<id>/index.md`
   paths from the workspace's OR-separated licence identifiers in
   `Cargo.toml`, using lowercase directory names. Require each text,
   `LICENSE.md`, `LICENSE-MIT` and `LICENSE-APACHE` in Cargo's package
   listing. Each file must be nonempty and match the workspace copy.
8. The winget package is `opcs-rust.opcs`, with the name and moniker `opcs`, so
   that `winget install opcs` finds it. `bin/make-winget` writes its
   manifests from `SHA256SUMS`, and the release workflow validates them and
   installs from them on Windows, on x64 and arm64. Before writing files,
   require exactly one 64-digit hexadecimal digest per Windows archive.
9. Every crate uses Rust edition 2024 and supports the two stable Rust versions
   before the current one. `rust-version` in the root `Cargo.toml` names the
   oldest; `rust-toolchain.toml` pins the current one.
10. The Homebrew formula is `opcs`, in the tap `opcs-rust/homebrew-tap`. It has
    a bottle with the release's binary for macOS and Linux, on arm64 and x86-64.
    Without one, Homebrew treats the install as a build from source and refuses
    it on a Mac whose Command Line Tools are outdated. `bin/make-homebrew` writes
    the formula and the bottles, which are assets of the tap's release
    `opcs-<version>`. Before extracting any archive, check each of the four
    macOS and Linux archives against its single SHA-256 digest in the
    published `SHA256SUMS`. Only these four files and the manifest are
    needed to build bottles. Require a nonempty executable regular file
    `opcs` at the archive root. Reject symbolic links for that file and
    reserve `bin/` and `.brew/` for the bottle builder. Verify the finished
    bottle contains the same executable bytes at `opcs/<version>/bin/opcs`
    before writing its checksum into the formula. A bottle doesn't name
    the user who built it.
11. The Debian and Ubuntu package is `opcs`, in the signed `apt` repository
    `opcs-rust/apt` served at `https://opcs-rust.github.io/apt` (`stable`
    suite, `main` component, `amd64` and `arm64`). Its `Release` metadata is
    signed (`InRelease` and `Release.gpg`) with OpenPGP key
    `82BF111F447042D14B08AF68D2724C1A0E3153FD`, whose public keyring is
    published at `https://opcs-rust.github.io/apt/opcs-archive-keyring.gpg`.
    Before installing the keyring, verify its SHA-256 digest
    `1aca580c99dd89b45fde9fb3adbd85852506b1c8d70f0cb80db3a5a684e9eca3`.
    Stop on a failed download or checksum mismatch. Install the verified
    file with mode 0644 so apt can read it, and use it only for this source.
12. The Chocolatey package is `opcs`, so that `choco install opcs` installs it
    on Windows (x64 and arm64). `bin/make-choco` writes its `.nuspec`,
    install script, verification file and licence text from `SHA256SUMS`.
    Before writing files, require exactly one 64-digit hexadecimal digest per
    Windows archive. The release workflow packs the `.nupkg`, installs from
    it on Windows x64 and arm64, runs the same CLI checks as rule 6,
    uninstalls it, and pushes the `.nupkg` to the Chocolatey Community
    Repository when `CHOCOLATEY_API_KEY` is configured. A rerun does not push a version that
    Chocolatey already has.
13. The Scoop manifest is `bucket/opcs.json`, for the bucket repository
    `opcs-rust/scoop-bucket`. That repository does not exist yet (`tasks.md`).
    Once it does, `scoop bucket add opcs-rust https://github.com/opcs-rust/scoop-bucket`
    and `scoop install opcs-rust/opcs` are to install `opcs` on Windows (x64 and
    arm64). `bin/make-scoop` writes `bucket/opcs.json` from `SHA256SUMS`.
    Before writing files, require exactly one 64-digit hexadecimal digest per
    Windows archive. The release workflow installs from the generated
    manifest on Windows x64 and arm64, runs the same CLI checks as rule 6,
    uninstalls it, and updates `opcs-rust/scoop-bucket` when
    `SCOOP_BUCKET_TOKEN` is configured, including the first publication
    into an empty bucket. Keep the token out of the clone URL and the
    repository configuration. Without a token, raise a workflow warning.
