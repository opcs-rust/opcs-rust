# Containerization with Podman

Use rootless Podman, a `Containerfile`, and Open Container Initiative (OCI)
images. Keep the project buildable, runnable, and verifiable without Docker
or Google accounts, software, registries, or hosted services.

Apply these rules to projects that use containers. Keep the same checks
available locally and in continuous integration (CI).

## Keep the supply chain independent

- Use Podman for builds and execution. Use Buildah when a scripted build
  needs finer control over the image filesystem.
- Use fully qualified image references. Pin external images by SHA-256 digest
  and record the human-readable version alongside each digest.
- Check every build stage, test service, CI helper, and deployment image.
  Include tool downloads, package mirrors, vulnerability databases, signing
  services, and identity providers in the dependency inventory.
- Keep build and release commands in the repository so another CI provider
  can run them. Document how to replace each external service.
- Stop on an offline cache failure or a failed build for any requested
  platform. Only tag images, assemble manifests or report success after
  every requested build succeeds.
- For public projects, let contributors build and test without registry
  credentials. Restrict publishing to authorized maintainers or release jobs.
- If an upstream dependency requires Docker or Google, flag it and document
  a workable alternative. A mirror alone cannot establish independence if
  rebuilding the mirror still requires the original service.

## Choose the smallest practical runtime

- For a fully static executable, start with `FROM scratch`. Check the binary's
  actual linkage. Include any required CA certificates, time zone data,
  user records, and application resources.
- For a dynamically linked executable, include its loader, shared libraries,
  and required data. For interpreted applications, also include the runtime
  and locked production dependencies.
- When a shared base is useful, build a minimal filesystem from a supported
  distribution's signed packages. One option is Debian's `mmdebstrap` with
  an explicit package list and a verified Debian mirror.
- Keep shared base recipes, package versions, tests, and rebuild instructions
  under version control. Assign responsibility for security updates.
- Use separate build and runtime stages. Leave compilers, package managers,
  shells, and debugging tools out of the runtime unless the application
  requires them. Use an executable-form entrypoint that works without a shell.

## Limit privileges

- Run the application as a non-root user with an explicit UID and GID.
  Rootless Podman and the user inside the container are separate controls.
- Start with a read-only root filesystem, drop all Linux capabilities, and
  enable `no-new-privileges`. Provide only the writable paths the application
  needs. Use temporary storage for scratch files and volumes for durable data.
- Limit network access, exposed ports, CPU, memory, and process counts.
  Bind local development ports to loopback by default.
- Keep secrets out of the build context, image layers, build arguments, and
  logs. Use secret mounts. Avoid privileged mode and host engine sockets.
- Document and test any permissions the workload needs beyond these defaults.

## Verify and publish

- Test the final image on each supported architecture with the intended
  runtime restrictions. Check startup, readiness, normal operation, and
  graceful shutdown. Exercise DNS, TLS, and persistent storage where used.
- Scan operating-system packages and application dependencies, including
  libraries compiled into static binaries. Check scanner coverage before
  interpreting a report with zero findings.
- Block releases with fixable high or critical findings or known exploited
  vulnerabilities. Review remaining high and critical findings. Record the
  reason, owner, mitigation, and expiry for any exception.
- Generate a software bill of materials (SBOM) and build provenance for
  each release. Sign the image digest with independently controlled keys.
  Verify the digest, signer, and provenance before deployment.
- Publish to a replaceable OCI registry. A self-hosted registry such as zot
  can serve as the primary source. Keep portable OCI archives and the
  verification material needed to restore or migrate a release.
- Automate digest update proposals, rebuilds, and tests. Rescan released
  images regularly, even when application code has not changed.

## Test independence

1. On a clean runner, block access to Docker and Google services. Build and
   test with Podman using only the documented sources and credentials.
2. Cache the pinned inputs, including build tools and package dependencies.
   Repeat the build with external network access disabled.
3. Transfer the OCI archive and verification material to another host.
   Verify the release against a separately trusted public key, load the
   image, and run the smoke tests without pulling from a registry.
4. Record which checks passed, which were skipped, and any remaining
   provider dependencies. Use offline scanning when both Trivy and Grype
   databases are cached. Otherwise select online scanning before starting. Any scanner,
   coverage or policy failure fails the independence check. Keep the
   diagnostic and do not retry a failed scan as a different mode.

## Verification requirements

`propose-updates --check` exits 3 when a pin is out of date, and the scheduled
job fails. This covers the builder digest, the Rust archives, musl, Trivy and
Grype. `--write` updates the first two, and changes no file unless every value
was downloaded and has the form of a digest.

Record the build interval, source revision, actual tool archives and image
configuration digest at build time. Bind metadata to those inputs and the
verified archive. Inventory the target Cargo tree, Rust standard library and
linked musl version. For Linux container and native releases, replace the
Rust sysroot's bundled musl archives and startup objects with the same
SHA-256 pinned Alpine musl-dev build. Verify the package identity and record
the source package, distribution, revision and architecture. Use the Alpine
advisory database for this component so backported fixes are accounted for.
Require scanner observations for every name and
version. Parse exception dates as calendar dates. Check both ends of the
early-close pipeline. Require the container process to exit zero. Accept
a client SIGPIPE or Podman's explicit broken-stdout attach diagnostic
only after the reader has received its first line. Verify the Debian inventory and run the hardened
smoke test before reporting success.

Require a separately configured verification key for signed releases.
Retain both signed architecture bundles with each release. Test restoration
on a fresh receiver and rescan the latest published bundles weekly.
