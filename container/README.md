# Containerization with Rootless Podman

Build, verify, scan, sign, and run `opcs` as a minimal Open Container
Initiative (OCI) image using rootless Podman, per
[spec/containerization-with-podman](../spec/containerization-with-podman/index.md).

No Docker account, Docker Hub image, Google account, Google Container
Registry/Artifact Registry image, or Google-hosted signing service is required.

## Quick start

```sh
bin/check-container                    # fast static policy check (no daemon)
make container-build                   # rootless Podman OCI build (FROM scratch)
make container-test                    # hardened runtime test suite
bin/container run parse H22.9 O29.1    # run with read-only rootfs and no network
bin/container independence             # local build, offline rebuild and verification
```

To query your own OPCS-4 release file without copying it into an image, mount
it read-only or pass it as a Podman secret:

```sh
# Read-only bind mount
podman run --rm \
  --user 65532:65532 \
  --read-only \
  --cap-drop=ALL \
  --security-opt=no-new-privileges \
  --network=none \
  --pids-limit=32 \
  --memory=64m --memory-swap=64m --cpus=1 \
  --tmpfs /tmp:rw,noexec,nosuid,nodev,size=16m \
  -v /path/to/OPCS4.txt:/data/OPCS4.txt:ro \
  localhost/opcs:0.6.1 title --release /data/OPCS4.txt H22.9

# Podman secret mount
podman secret create opcs_release /path/to/OPCS4.txt
podman run --rm \
  --user 65532:65532 \
  --read-only \
  --cap-drop=ALL \
  --security-opt=no-new-privileges \
  --network=none \
  --pids-limit=32 \
  --memory=64m --memory-swap=64m --cpus=1 \
  --secret opcs_release,type=mount,uid=65532,gid=65532,mode=0400 \
  localhost/opcs:0.6.1 title --release /run/secrets/opcs_release H22.9
```

## Runtime architecture and privilege limits

- **Runtime base:** `FROM scratch`. The `opcs` binary is statically linked
  against musl (`-C linker=rust-lld -C link-self-contained=yes -C target-feature=+crt-static`)
  and verified by [check_elf_static.rs](check_elf_static.rs) to contain no
  `PT_INTERP` dynamic loader and no `DT_NEEDED`, `DT_RPATH`, or `DT_RUNPATH`
  entries. Static-PIE (`ET_DYN`) self-relocation is permitted.
- **Omitted files:** `opcs` performs no network/TLS I/O and no local time-zone
  conversion ([SECURITY.md](../SECURITY.md)), so CA certificates, `tzdata`,
  shells, compilers, and package managers are omitted from the runtime stage.
- **Included files:** `/usr/bin/opcs` (`0555`), `/etc/passwd` and `/etc/group`
  for UID/GID `65532:65532`, license texts under `/usr/share/licenses/opcs/`,
  and empty mountpoints `/data`, `/tmp`, `/work`, and `/run/secrets`.
- **Entrypoint:** executable-form `["/usr/bin/opcs"]` with default `CMD ["--help"]`.
- **User:** explicit non-root `USER 65532:65532` (separate from rootless Podman).
- **Defaults:** `--read-only`, `--cap-drop=ALL`, `--security-opt=no-new-privileges`,
  `--network=none`, no exposed ports, `--pids-limit=32`, `--memory=64m`,
  `--memory-swap=64m`, `--cpus=1`. Local development services (such as a
  self-hosted zot registry) bind to `127.0.0.1` only.
- **Extra permissions:** none required by `opcs`. Passing a release file needs
  only a read-only file mount or a read-only secret mount.
- **Reproducibility:** builds remap `/build` to `/opcs-rust`, normalize `/out`
  file timestamps to `2020-01-01T00:00:00Z` (matching `bin/make-homebrew`), and
  pass `--timestamp 1577836800` to `podman build`. `bin/container independence`
  asserts that online and cold `--no-cache --network=none` builds produce the
  same image ID.

## Supply-chain dependency inventory

All image and archive digests live in [pins.env](pins.env) with human-readable
versions alongside each SHA-256 digest.

| Component | Current source | Verification / Notes | Replacement |
|---|---|---|---|
| Builder base image | `registry.fedoraproject.org/fedora:45` (Fedora Project) | Fully qualified, SHA-256 digest pinned in `pins.env` and `Containerfile` | Mirror in self-hosted zot or build via [base-debian-mmdebstrap.sh](base-debian-mmdebstrap.sh) |
| Runtime base image | `scratch` (OCI empty rootfs) | Verified zero dynamic linkage via `check_elf_static.rs` | None required |
| Rust compiler, Cargo, stdlib (GNU & musl) | `https://static.rust-lang.org/dist` (Rust Foundation) | Per-archive SHA-256 pinned in `pins.env`; matches `rust-toolchain.toml` | Offline cache dir passed via `--build-context rustcache=...` |
| Static musl library and startup objects | Alpine v3.24 main, `musl-dev` from `dl-cdn.alpinelinux.org` | Per-architecture SHA-256 and package metadata checked by `container/install-musl.sh` | Cache the pinned APKs or use a verified Alpine mirror |
| Published Cargo crates | Zero external dependencies | Workspace contains only `opcs`, `opcs-core`, `opcs-fake`, `opcs-cli` | N/A |
| Package mirrors (builder OS) | None used at build time | No `dnf`/`apt` calls in `Containerfile`; RPM inventory saved to `/build/builder-rpms.tsv` | Self-hosted mirror if a future workload installs packages |
| Vulnerability scanners | GitHub releases of `aquasecurity/trivy` and `anchore/grype` | Linux archives pinned in `pins.env` for both architectures | Mirror the verified archives internally |
| Grype database | `grype.anchore.io` | Grype checks database integrity and age | Preload the approved database before offline scanning |
| Vulnerability databases | `ghcr.io/aquasecurity/trivy-db:2`, `ghcr.io/aquasecurity/trivy-java-db:1`, `ghcr.io/aquasecurity/trivy-checks:2` | **Flagged upstream default:** Trivy defaults to `mirror.gcr.io/aquasec/trivy-db:2` and `mirror.gcr.io/aquasec/trivy-checks:2`; `bin/container` explicitly overrides both to `ghcr.io` | Air-gapped local DB cache (`--offline`) or Grype / RustSec advisory DB |
| Signing & identity | Local OpenSSL Ed25519 keys (`bin/container keygen` / `sign` / `verify`) | **Flagged alternative:** Sigstore Fulcio/Rekor rely on Google-hosted infrastructure and are not used | Any independently controlled Ed25519 key, HSM, or GPG key |
| OCI registry | Replaceable; portable `.oci.tar` archives are primary | Contributors build and test with zero registry credentials | Self-hosted [zot](https://zotregistry.dev/) on `127.0.0.1:5000` |
| CI provider | Repository scripts (`bin/container`, `bin/check-container`) | Same commands run locally, in GitHub Actions, GitLab CI, or Codefloe | Any Linux runner with rootless Podman |

## Shared minimal Debian base recipe

When a future service requires CA certificates or `tzdata`,
[base-debian-mmdebstrap.sh](base-debian-mmdebstrap.sh) builds a minimal rootfs
from signed Debian minbase packages plus `base-files,ca-certificates,tzdata` with an
explicit package list and verified Debian mirror, capturing exact `dpkg`
versions to `packages.tsv`. It checks all three entries before import and runs
`/bin/true` as UID 65532 with read-only storage and networking disabled.

```sh
container/base-debian-mmdebstrap.sh --dry-run
```

## Security updates, scanning, and exceptions

- **Owner:** repository maintainer (`opcs-rust`).
- **Update automation:** Dependabot checks `Containerfile` monthly
  (`.github/dependabot.yml`); `.github/workflows/container-maintenance.yml`
  rebuilds, runs hardened tests, rescans with fresh vulnerability data, and
  runs `bin/container propose-updates --check` every week. That job fails
  when the builder digest, a Rust checksum, musl, Trivy or Grype is out of
  date. `--write` updates the first two. Update the others by hand, verifying
  the new archives. Alpine removes a replaced package, so a stale
  `MUSL_VERSION` stops the Linux release and container builds.
- **Coverage** requires both Trivy and Grype. On Linux use
  `bin/container install-trivy DIR` and `bin/container install-grype DIR`,
  then add DIR to PATH. Trivy checks Cargo packages and the scratch image.
  Grype checks the complete SBOM including Rust and musl CPEs. The policy
  compares names and versions with each scanner's own inventory. Warm both
  databases with `bin/container scan` before using `--offline`.
- **Blocking policy:** fixable `HIGH`/`CRITICAL` findings and any known
  exploited vulnerability (KEV) always block a release and are never eligible
  for an exception. Unfixed `HIGH`/`CRITICAL` findings require a complete,
  non-expired row in [exceptions.tsv](exceptions.tsv) recording `id`,
  `severity`, `package`, `owner`, `reason`, `mitigation`, and `expires`
  (`YYYY-MM-DD`).

## Release configuration

Set the Actions secret `CONTAINER_SIGNING_KEY` to the private Ed25519 PEM.
Configure the corresponding public PEM independently in the Actions variable
`CONTAINER_SIGNING_PUBLIC_KEY`. A missing key, a failed scan, or a failed
restore on either fresh runner stops publication. GitHub releases retain
`opcs-VERSION-oci-ARCH.tar.gz` and its checksum for amd64 and arm64. Weekly
maintenance verifies and rescans both signed bundles from the latest release.
A release predating these bundles will fail that check until a signed release
is available.

## Portable OCI archive transfer and verification

Start from a Git checkout with Python 3.9+ and OpenSSL with Ed25519 support.
The build records its inputs, image ID, source state and timing under
`target/container/builds`. Generate metadata in the same checkout before
changing build inputs. The image carries the resolved target Cargo tree,
installed toolchain archive digests and the musl package metadata.
Both Linux release paths replace the Rust toolchain's musl library and
startup objects in an isolated target sysroot. The SBOM names the Alpine
source package `musl` and records the `musl-dev` archive that supplied libc.a.
Grype uses Alpine's version and advisory data for the backported fixes.
Keep the Alpine branch, package revision and both hashes in `pins.env`
in sync with the [Alpine security database](https://secdb.alpinelinux.org/v3.24/main.json).
Local independence reports identify the separate receiver test as pending.


```sh
# Build host
bin/container keygen target/signer
bin/container archive --platform linux/amd64 --out target/release-bundle
bin/container sbom --out target/release-bundle
bin/container provenance --out target/release-bundle
bin/container scan --out target/release-bundle
bin/container sign --key target/signer/signing.key --bundle target/release-bundle

# Send only the bundle. Provision the public key via a separate trusted channel.
# On a clean receiver with an empty Podman store and matching checkout
bin/container restore --public-key /trusted/signing.pub --bundle release-bundle
```

Publishing to a replaceable OCI registry is restricted to maintainers and
release jobs:

```sh
CONTAINER_PUBLISH_CONFIRM=1 bin/container publish \
  --public-key signing.pub \
  --registry 127.0.0.1:5000/opcs-rust/opcs:0.6.1 \
  --bundle release-bundle
```
