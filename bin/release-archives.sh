#!/usr/bin/env bash
# Shared by the publisher and the offline checks (spec/08 rule 6 and spec/08 rule 10).
# Keep the order of existing SHA256SUMS files to avoid needless uploads.
load_release_archives() {
  archives=(
    "opcs-$1-aarch64-apple-darwin.tar.gz"
    "opcs-$1-aarch64-unknown-linux-musl.tar.gz"
    "opcs-$1-oci-amd64.tar.gz"
    "opcs-$1-oci-arm64.tar.gz"
    "opcs-$1-x86_64-apple-darwin.tar.gz"
    "opcs-$1-x86_64-unknown-linux-musl.tar.gz"
    "opcs-$1-aarch64-pc-windows-msvc.zip"
    "opcs-$1-x86_64-pc-windows-msvc.zip"
  )
  require_archives "${archives[@]}"
}

require_archives() {
  local archive
  for archive in "$@"; do
    [[ -f "$archive" && -s "$archive" ]] || {
      echo "Missing or empty archive: $archive" >&2
      return 1
    }
  done
}

# Compare locally computed digests with the published manifest. Only a
# publication retry can fill gaps. Homebrew needs just the four input rows.
check_manifest() {
  [[ -f "$2" && -s "$2" && -f "$3" ]] || {
    echo "Cannot compare release checksums in $2 and $3" >&2
    return 1
  }
  LC_ALL=C awk -v mode="$1" '
    FILENAME == ARGV[1] { expected[$2] = $1; next }
    NF == 0 { next }
    mode == "homebrew" && !($2 in expected) { next }
    NF != 2 || !($2 in expected) || seen[$2]++ || "x" expected[$2] != "x" tolower($1) {
      print "Unexpected, duplicate or mismatched release checksum for " $2
      bad = 1
    }
    END {
      if (mode != "retry") {
        for (name in expected) if (!(name in seen)) {
          print "Missing release checksum for " name
          bad = 1
        }
      }
      exit bad
    }
  ' "$2" "$3" >&2
}
