#!/bin/sh
# Build a minimal shared Debian OCI base image from signed packages using
# mmdebstrap and an explicit package list (spec/containerization-with-podman).
#
# opcs itself runs on FROM scratch because its musl binary is fully static and
# makes no TLS or time-zone calls. This recipe provides a version-controlled,
# reproducible minimal base when a workload needs CA certificates or tzdata.
#
# Usage:
#   container/base-debian-mmdebstrap.sh [options]
#
# Options:
#   --dry-run              Print commands without executing them
#   --suite <suite>        Debian suite (default: trixie)
#   --mirror <url>         Verified Debian mirror (default: https://deb.debian.org/debian)
#   --keyring <path>       Archive keyring (default: /usr/share/keyrings/debian-archive-keyring.gpg)
#   --tag <image>          Output OCI image tag (default: localhost/opcs-debian-base:<suite>)
#   --out <dir>            Output directory for rootfs tarball and package manifest
#                          (default: target/container/debian-base)
#   -h, --help             Show this help
set -eu

dry_run=no
suite="trixie"
mirror="https://deb.debian.org/debian"
keyring="/usr/share/keyrings/debian-archive-keyring.gpg"
tag=""
out="target/container/debian-base"
pkgs="base-files,ca-certificates,tzdata"

usage() {
  sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
  case "$1" in
    --dry-run)
      dry_run=yes
      ;;
    --suite)
      [ $# -ge 2 ] || { echo "error: --suite requires a value" >&2; exit 64; }
      shift
      suite="$1"
      ;;
    --mirror)
      [ $# -ge 2 ] || { echo "error: --mirror requires a value" >&2; exit 64; }
      shift
      mirror="$1"
      ;;
    --keyring)
      [ $# -ge 2 ] || { echo "error: --keyring requires a value" >&2; exit 64; }
      shift
      keyring="$1"
      ;;
    --tag)
      [ $# -ge 2 ] || { echo "error: --tag requires a value" >&2; exit 64; }
      shift
      tag="$1"
      ;;
    --out)
      [ $# -ge 2 ] || { echo "error: --out requires a value" >&2; exit 64; }
      shift
      out="$1"
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown option '$1'" >&2
      usage >&2
      exit 64
      ;;
  esac
  shift
done

if [ -z "$tag" ]; then
  tag="localhost/opcs-debian-base:$suite"
fi

case "$mirror" in
  http://* | https://*) ;;
  *)
    echo "error: --mirror must be an http:// or https:// URL (got '$mirror')" >&2
    exit 64
    ;;
esac

case "$suite" in
  "" | *[!a-z0-9-]*)
    echo "error: invalid Debian suite '$suite'" >&2
    exit 64
    ;;
esac

rootfs="$out/rootfs.tar.zst"
manifest="$out/packages.tsv"

smoke() {
  "$@" podman run --rm --pull=never --user 65532:65532 --read-only --cap-drop=ALL \
    --security-opt=no-new-privileges --network=none "$tag" /bin/true
}

if [ "$dry_run" = yes ]; then
  echo "mmdebstrap --variant=minbase --include=$pkgs --keyring=$keyring $suite $rootfs $mirror"
  echo "Check dpkg-query inventory in $manifest and import $tag with Buildah or Podman"
  smoke echo
  exit 0
fi

for tool in mmdebstrap dpkg-query podman; do
  command -v "$tool" >/dev/null 2>&1 || { echo "error: $tool required" >&2; exit 1; }
done
[ -r "$keyring" ] || { echo "error: unreadable keyring $keyring" >&2; exit 1; }

mkdir -p "$out"
stage="$(mktemp -d /tmp/opcs-packages.XXXXXXXX)"
trap 'rm -rf "$stage"' EXIT HUP INT TERM
# Query the installed database with the host tool. Keep the query separate
# from sorting so mmdebstrap propagates any hook failure.
mmdebstrap --variant=minbase --include="$pkgs" --keyring="$keyring" \
  --dpkgopt='path-exclude=/usr/share/doc/*' \
  --dpkgopt='path-exclude=/usr/share/man/*' \
  --customize-hook="dpkg-query --admindir=\"\$1/var/lib/dpkg\" -W -f='\${Package}\t\${Version}\t\${Architecture}\n' > '$stage/raw'" \
  "$suite" "$rootfs" "$mirror"
awk -F'\t' -v required="$pkgs" '
  NF != 3 || !$1 || !$2 || !$3 { exit 1 }
  { found[$1] = 1 }
  END {
    n = split(required, names, ",")
    for (i = 1; i <= n; i++) if (!(names[i] in found)) exit 1
  }
' "$stage/raw" || { echo "error: invalid or incomplete package manifest" >&2; exit 1; }
LC_ALL=C sort "$stage/raw" >"$manifest"
rm -rf "$stage"
trap - EXIT HUP INT TERM

if command -v buildah >/dev/null 2>&1; then
  ctr="$(buildah from scratch)"
  trap 'buildah rm "$ctr" >/dev/null 2>&1 || true' EXIT HUP INT TERM
  buildah add "$ctr" "$rootfs" /
  buildah config \
    --user 65532:65532 \
    --workingdir /work \
    --label "org.opencontainers.image.title=opcs-debian-base" \
    --label "org.opencontainers.image.version=$suite" \
    --label "org.opencontainers.image.description=Minimal Debian $suite base built with mmdebstrap" \
    "$ctr"
  buildah commit --format oci "$ctr" "$tag"
  buildah rm "$ctr"
  trap - EXIT HUP INT TERM
elif command -v podman >/dev/null 2>&1; then
  podman import \
    --change 'USER 65532:65532' \
    --change 'WORKDIR /work' \
    --change 'LABEL org.opencontainers.image.title=opcs-debian-base' \
    --change "LABEL org.opencontainers.image.version=$suite" \
    --change "LABEL org.opencontainers.image.description=Minimal Debian $suite base built with mmdebstrap" \
    "$rootfs" "$tag"
else
  echo "error: buildah or podman is required to import $rootfs" >&2
  exit 1
fi

podman image inspect "$tag" --format '{{.Config.User}}' | grep -qx '65532:65532' || {
  echo "error: imported image $tag is not configured for USER 65532:65532" >&2
  exit 1
}
smoke
printf 'Built %s (package manifest: %s)\n' "$tag" "$manifest"
