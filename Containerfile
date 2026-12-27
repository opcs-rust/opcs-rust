# Rootless Podman multi-stage Containerfile (spec/containerization-with-podman).
# Zero Docker Hub or Google images/services. Every external input is SHA-256 pinned
# in container/pins.env with its human-readable version recorded alongside it.

FROM scratch AS rustcache

# Fedora Linux 45 (human-readable version: registry.fedoraproject.org/fedora:45)
FROM --platform=$BUILDPLATFORM registry.fedoraproject.org/fedora@sha256:e8f557c53f9cf21c1d1ee7a48630a1ab719ce43e3d3685b3c09ece33954eae8e AS builder
ARG TARGETARCH
ARG RUST_DIST_BASE_URL=https://static.rust-lang.org/dist
WORKDIR /build

COPY --from=rustcache / /tmp/rust-cache/
COPY container/pins.env container/check_elf_static.rs /build/container/

RUN set -eu; \
    . /build/container/pins.env; \
    host_arch="$(uname -m)"; \
    case "$host_arch" in \
        x86_64) \
            host_triple="x86_64-unknown-linux-gnu"; \
            host_musl_triple="x86_64-unknown-linux-musl"; \
            host_musl_sha="$RUST_STD_X86_64_MUSL_SHA256"; \
            rustc_sha="$RUSTC_X86_64_GNU_SHA256"; \
            cargo_sha="$CARGO_X86_64_GNU_SHA256"; \
            host_std_sha="$RUST_STD_X86_64_GNU_SHA256"; \
            ;; \
        aarch64|arm64) \
            host_triple="aarch64-unknown-linux-gnu"; \
            host_musl_triple="aarch64-unknown-linux-musl"; \
            host_musl_sha="$RUST_STD_AARCH64_MUSL_SHA256"; \
            rustc_sha="$RUSTC_AARCH64_GNU_SHA256"; \
            cargo_sha="$CARGO_AARCH64_GNU_SHA256"; \
            host_std_sha="$RUST_STD_AARCH64_GNU_SHA256"; \
            ;; \
        *) \
            echo "error: unsupported build host architecture '$host_arch'" >&2; \
            exit 1; \
            ;; \
    esac; \
    target_arch="${TARGETARCH:-$host_arch}"; \
    case "$target_arch" in \
        amd64|x86_64) \
            musl_triple="x86_64-unknown-linux-musl"; \
            musl_sha="$RUST_STD_X86_64_MUSL_SHA256"; \
            elf_machine="62"; \
            ;; \
        arm64|aarch64) \
            musl_triple="aarch64-unknown-linux-musl"; \
            musl_sha="$RUST_STD_AARCH64_MUSL_SHA256"; \
            elf_machine="183"; \
            ;; \
        *) \
            echo "error: unsupported target architecture '$target_arch'" >&2; \
            exit 1; \
            ;; \
    esac; \
    mkdir -p /tmp/rust-dist; \
    install_archive() { \
        archive="$1"; \
        expected_sha="$2"; \
        if [ -f "/tmp/rust-cache/$archive" ]; then \
            cp "/tmp/rust-cache/$archive" "/tmp/rust-dist/$archive"; \
        else \
            curl -fsSL --proto '=https' --tlsv1.2 \
                -o "/tmp/rust-dist/$archive" \
                "${RUST_DIST_BASE_URL}/${archive}"; \
        fi; \
        printf '%s  %s\n' "$expected_sha" "/tmp/rust-dist/$archive" | sha256sum -c -; \
        printf '%s %s\n' "$archive" "$expected_sha" >> /tmp/rust-inputs; \
        tar -xf "/tmp/rust-dist/$archive" -C /tmp/rust-dist; \
        "/tmp/rust-dist/${archive%.tar.xz}/install.sh" --prefix=/usr/local --disable-ldconfig; \
    }; \
    install_archive "rustc-${RUST_VERSION}-${host_triple}.tar.xz" "$rustc_sha"; \
    install_archive "cargo-${RUST_VERSION}-${host_triple}.tar.xz" "$cargo_sha"; \
    install_archive "rust-std-${RUST_VERSION}-${host_triple}.tar.xz" "$host_std_sha"; \
    install_archive "rust-std-${RUST_VERSION}-${host_musl_triple}.tar.xz" "$host_musl_sha"; \
    if [ "$musl_triple" != "$host_musl_triple" ]; then \
        install_archive "rust-std-${RUST_VERSION}-${musl_triple}.tar.xz" "$musl_sha"; \
    fi; \
    rm -rf /tmp/rust-dist /tmp/rust-cache; \
    printf '%s\n' "$host_musl_triple" > /tmp/host-musl-triple; \
    printf '%s\n' "$musl_triple" > /tmp/target-musl-triple; \
    printf '%s\n' "$elf_machine" > /tmp/target-elf-machine; \
    rpm -qa --qf '%{NAME}\t%{VERSION}-%{RELEASE}\t%{ARCH}\n' | LC_ALL=C sort > /build/builder-rpms.tsv

COPY Cargo.toml rust-toolchain.toml clippy.toml LICENSE.md LICENSE-MIT LICENSE-APACHE /build/
COPY LICENSES/ /build/LICENSES/
COPY opcs/ /build/opcs/
COPY opcs-core/ /build/opcs-core/
COPY opcs-fake/ /build/opcs-fake/
COPY opcs-cli/ /build/opcs-cli/

RUN set -eu; \
    . /build/container/pins.env; \
    grep -qx "channel = \"$RUST_VERSION\"" /build/rust-toolchain.toml; \
    host_musl_triple="$(cat /tmp/host-musl-triple)"; \
    musl_triple="$(cat /tmp/target-musl-triple)"; \
    elf_machine="$(cat /tmp/target-elf-machine)"; \
    static_flags="-C linker=rust-lld -C link-self-contained=yes -C target-feature=+crt-static --remap-path-prefix=/build=/opcs-rust"; \
    /usr/local/bin/rustc --edition 2024 -O \
        --target "$host_musl_triple" \
        -C linker=rust-lld -C link-self-contained=yes -C target-feature=+crt-static \
        /build/container/check_elf_static.rs -o /tmp/check-elf-static; \
    RUSTFLAGS="$static_flags" \
        /usr/local/bin/cargo test --offline --lib --workspace --all-features --target "$host_musl_triple"; \
    RUSTFLAGS="$static_flags" \
        /usr/local/bin/cargo build --offline --release -p opcs-cli --target "$musl_triple"; \
    bin="/build/target/${musl_triple}/release/opcs"; \
    /tmp/check-elf-static "$bin" "$elf_machine"; \
    if [ "$musl_triple" = "$host_musl_triple" ]; then \
        "$bin" --version; \
        "$bin" parse H22.9 | grep -q "Lower Digestive Tract"; \
    fi; \
    mkdir -p /out/usr/bin /out/etc /out/usr/share/licenses/opcs \
        /out/data /out/tmp /out/work /out/run/secrets; \
    inventory=/out/usr/share/opcs; mkdir -p "$inventory"; \
    cp /tmp/rust-inputs "$inventory/toolchain"; \
    /usr/local/bin/cargo tree --offline -p opcs-cli --target "$musl_triple" \
        --edges normal --prefix none --format '{p}' > /tmp/tree; \
    awk '{print $1, $2}' /tmp/tree | LC_ALL=C sort -u > "$inventory/crates"; \
    libc="/usr/local/lib/rustlib/$musl_triple/lib/self-contained/libc.a"; \
    LC_ALL=C grep -azEx '[0-9]+[.][0-9]+[.][0-9]+' "$libc" > /tmp/musl-version; \
    tr '\000' '\n' < /tmp/musl-version | sort -u > "$inventory/musl"; \
    test "$(wc -l < "$inventory/musl")" -eq 1; \
    cp "$bin" /out/usr/bin/opcs; \
    chmod 0555 /out/usr/bin/opcs; \
    printf 'opcs:x:65532:65532:opcs:/nonexistent:/sbin/nologin\n' > /out/etc/passwd; \
    printf 'opcs:x:65532:\n' > /out/etc/group; \
    chmod 0444 /out/etc/passwd /out/etc/group; \
    cp /build/LICENSE.md /build/LICENSE-MIT /build/LICENSE-APACHE /out/usr/share/licenses/opcs/; \
    cp -R /build/LICENSES /out/usr/share/licenses/opcs/LICENSES; \
    chmod 0555 /out/data /out/work /out/run /out/run/secrets /out/tmp; \
    find /out -exec env TZ=UTC touch -h -t 202001010000 {} +

# Minimal runtime: opcs is a self-contained static ELF binary that performs no
# network/TLS I/O and no local time-zone conversion (SECURITY.md), so CA
# certificates, tzdata, shells, and package managers are omitted.
FROM scratch
COPY --from=builder /out/ /
WORKDIR /work
USER 65532:65532
LABEL org.opencontainers.image.title="opcs" \
      org.opencontainers.image.description="OPCS-4 procedure code parser, chapter lookup, sequencing checker, and synthetic episode generator" \
      org.opencontainers.image.url="https://opcs-rust.github.io/" \
      org.opencontainers.image.source="https://github.com/opcs-rust/opcs-rust" \
      org.opencontainers.image.licenses="MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0"
ENTRYPOINT ["/usr/bin/opcs"]
CMD ["--help"]
