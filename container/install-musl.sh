#!/bin/sh
# Linux builders only. Install into an ephemeral target sysroot, never the host.
set -eu
target="${1:?musl target triple}"
lib="${2:?private target library directory}/self-contained"
cache="${3:?cache directory}"
# shellcheck source=container/pins.env
. "$(dirname "$0")/pins.env"
case "$target" in
  aarch64-unknown-linux-musl) arch=aarch64; sha="$MUSL_DEV_AARCH64_SHA256" ;;
  x86_64-unknown-linux-musl) arch=x86_64; sha="$MUSL_DEV_X86_64_SHA256" ;;
  *) echo "Unsupported musl target $target" >&2; exit 1 ;;
esac
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT HUP INT TERM
name="musl-dev-$MUSL_VERSION.apk"
apk="$cache/$arch-$name"
if [ ! -f "$apk" ]; then
  apk="$stage/$name"
  curl -fsSL --proto '=https' --tlsv1.2 -o "$apk" "$ALPINE_MIRROR/v$ALPINE_VERSION/main/$arch/$name"
fi
printf '%s  %s\n' "$sha" "$apk" | sha256sum -c - >&2
# APK v2 concatenates the signature, control and file archives.
gzip -dc "$apk" >"$stage/package.tar"
tar --ignore-zeros -xf "$stage/package.tar" -C "$stage" .PKGINFO usr/lib
grep -Fxq 'pkgname = musl-dev' "$stage/.PKGINFO"
grep -Fxq 'origin = musl' "$stage/.PKGINFO"
grep -Fxq "pkgver = $MUSL_VERSION" "$stage/.PKGINFO"
grep -Fxq "arch = $arch" "$stage/.PKGINFO"
test -f "$lib/libc.a"
for object in libc.a crt1.o Scrt1.o rcrt1.o crti.o crtn.o; do
  cp "$stage/usr/lib/$object" "$lib/$object"
done
cp "$stage/.PKGINFO" "$lib/musl.pkginfo"
