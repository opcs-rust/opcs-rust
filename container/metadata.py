"""Bind build-time facts to the OCI configuration and validate saved archives."""

import datetime
import gzip
import hashlib
import io
import json
from pathlib import Path
import os
import uuid
import re
import subprocess
import sys
import tarfile

ROOT = Path(__file__).resolve().parents[1]
BUILDS = ROOT / "target/container/builds"


def now():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def source():
    commit = subprocess.check_output(["git", "rev-parse", "--verify", "HEAD"], cwd=ROOT, text=True).strip()
    # Include local edits and new inputs without attributing them to a clean commit.
    inputs = ["Containerfile", ".containerignore", "Cargo.toml", "rust-toolchain.toml",
              "clippy.toml", "container/pins.env", "container/install-musl.sh", "container/check_elf_static.rs",
              "LICENSE.md", "LICENSE-MIT", "LICENSE-APACHE", "LICENSES",
              "opcs", "opcs-cli", "opcs-core", "opcs-fake"]
    files = subprocess.check_output(["git", "ls-files", "-z", "--cached", "--others",
                                     "--exclude-standard", "--", *inputs], cwd=ROOT)
    h = hashlib.sha256()
    for name in sorted(files.split(b"\0")[:-1]):
        path = ROOT / name.decode()
        if path.is_file():
            h.update(name + b"\0" + hashlib.sha256(path.read_bytes()).digest())
    dirty = subprocess.check_output(["git", "status", "--porcelain", "--untracked-files=all",
                                     "--", *inputs], cwd=ROOT)
    return dict(commit=commit, dirty=bool(dirty), sha256=h.hexdigest())


def read_archive(path):
    with tarfile.open(path) as tf:
        def blob(descriptor):
            digest = descriptor["digest"]
            if not re.fullmatch("sha256:[0-9a-f]{64}", digest):
                sys.exit("invalid OCI descriptor")
            data = tf.extractfile("blobs/" + digest.replace(":", "/")).read()
            if "sha256:" + hashlib.sha256(data).hexdigest() != digest:
                sys.exit("OCI blob digest mismatch")
            return data

        entry, = json.load(tf.extractfile("index.json"))["manifests"]
        manifest = json.loads(blob(entry))
        config = json.loads(blob(manifest["config"]))
        layer, = manifest["layers"]  # scratch + a single COPY
        payload = blob(layer)
        if payload.startswith(b"\x1f\x8b"):
            payload = gzip.decompress(payload)
        if config["rootfs"]["diff_ids"] != ["sha256:" + hashlib.sha256(payload).hexdigest()]:
            sys.exit("OCI filesystem differs from the recorded image configuration")
        with tarfile.open(fileobj=io.BytesIO(payload)) as fs:
            files = {m.name.removeprefix("./"): m for m in fs if m.isfile()}

            def read(name):
                return fs.extractfile(files[name]).read()

            binary = hashlib.sha256(read("usr/bin/opcs")).hexdigest()
            inventory = {key: read("usr/share/opcs/" + key).decode().strip()
                         for key in ("crates", "musl", "toolchain")}
        return dict(config=manifest["config"]["digest"][7:], arch=config["architecture"],
                    digest=entry["digest"], binary=binary, **inventory)


def main():
    action, filename, *args = sys.argv[1:]
    path = Path(filename)
    if action == "start":
        arch, version = args
        pins = dict(line.split("=", 1) for line in (ROOT / "container/pins.env").read_text().splitlines()
                    if line and not line.startswith("#"))
        record = dict(arch=arch, version=version, source=source(), pins=pins,
                      podman=subprocess.check_output(["podman", "--version"], text=True).strip(),
                      started=now())
        path.write_text(json.dumps(record))
    elif action == "finish":
        record = json.loads(path.read_text())
        image_id = args[0].removeprefix("sha256:")
        if not re.fullmatch("[0-9a-f]{64}", image_id) or record["source"] != source():
            sys.exit("invalid image ID or build inputs changed during build")
        record.update(config=image_id, finished=now())
        path.write_text(json.dumps(record, indent=2) + "\n")
        path.replace(BUILDS / (image_id + ".json"))
    else:
        image = read_archive(path)
        original = json.loads((BUILDS / (image["config"] + ".json")).read_text())
        if action == "bind":
            record = original
        else:
            record = json.loads((path.parent / "build.json").read_text())
            if any(record.get(key) != value for key, value in original.items()):
                sys.exit("bundle differs from the original build record")
        if (image["config"] != record["config"] or image["arch"] != record["arch"]
                or record["source"] != source()):
            sys.exit("archive, build record or source mismatch")
        if action == "bind":
            if args != [image["arch"], record["version"]]:
                sys.exit("archive platform or version mismatch")
            record.update(digest=image["digest"], archive=hashlib.sha256(path.read_bytes()).hexdigest())
            (path.parent / "build.json").write_text(json.dumps(record, indent=2) + "\n")
        else:
            if (image["digest"] != record["digest"]
                    or hashlib.sha256(path.read_bytes()).hexdigest() != record["archive"]
                    or (path.parent / "image-digest.txt").read_text().strip() != record["digest"]):
                sys.exit("archive differs from build record")
            if action == "sbom":
                write_sbom(path, record, image)
            elif action == "provenance":
                write_provenance(path, record, image)
            else:
                sys.exit("unknown metadata action")


def musl_package(record, image):
    fields = dict(line.split(" = ", 1) for line in image["musl"].splitlines() if " = " in line)
    arch = {"arm64": "aarch64", "amd64": "x86_64"}[image["arch"]]
    if (fields["origin"] != "musl" or fields["pkgname"] != "musl-dev"
            or fields["pkgver"] != record["pins"]["MUSL_VERSION"] or fields["arch"] != arch):
        sys.exit("linked musl package differs from build inputs")
    return fields


def write_sbom(path, record, image):
    out_dir = path.parent
    pins = record["pins"]
    builder_name = pins["BUILDER_IMAGE_NAME"]
    builder_ver = pins["BUILDER_IMAGE_VERSION"]
    builder_digest = pins["BUILDER_IMAGE_DIGEST"]
    ver, digest, arch = record["version"], image["digest"], image["arch"]
    bin_sha256 = image["binary"]
    now = record["finished"]
    licenses_expr = "MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0"

    components = []
    for line in image["crates"].splitlines():
        name, version = line.split()
        version = version.removeprefix("v")
        crate = {"type": "library", "name": name, "version": version,
                 "purl": f"pkg:cargo/{name}@{version}", "licenses": [{"expression": licenses_expr}]}
        if name == "opcs-cli":
            if version != ver:
                sys.exit("CLI version differs from build record")
            crate.update(type="application", hashes=[{"alg": "SHA-256", "content": bin_sha256}])
        components.append(crate)
    rust = pins["RUST_VERSION"]
    components.append({"type": "library", "name": "rust-stdlib", "version": rust,
                       "purl": f"pkg:generic/rust-stdlib@{rust}?arch={arch}",
                       "cpe": f"cpe:2.3:a:rust-lang:rust:{rust}:*:*:*:*:*:*:*"})
    info = musl_package(record, image)
    # Alpine tracks security updates against the source package ("origin").
    # Preserve the exact binary package and revision used to supply libc.a.
    version = info["pkgver"]
    components.append({
        "type": "library", "name": info["origin"], "version": version,
        "purl": f"pkg:apk/alpine/musl@{version}?arch={info['arch']}&distro=alpine-{pins['ALPINE_VERSION']}",
        "cpe": f"cpe:2.3:a:musl-libc:musl:{version.split('-')[0]}:*:*:*:*:*:*:*",
        "properties": [{"name": "opcs:link_input", "value": f"musl-dev-{version}.apk/usr/lib/libc.a"}],
        "licenses": [{"license": {"id": "MIT"}}],
    })

    cdx = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": f"urn:uuid:{uuid.uuid4()}",
        "version": 1,
        "metadata": {
            "timestamp": now,
            "tools": [
                {
                    "vendor": "opcs-rust",
                    "name": "bin/container",
                    "version": ver,
                }
            ],
            "component": {
                "type": "container",
                "name": "opcs",
                "version": ver,
                "purl": f"pkg:oci/opcs@{digest}?arch={arch}",
                "hashes": [{"alg": "SHA-256", "content": digest.split(":", 1)[1]}],
                "properties": [
                    {"name": "opcs:builder_image", "value": f"{builder_name}@{builder_digest}"},
                    {"name": "opcs:builder_version", "value": f"Fedora {builder_ver}"},
                    {"name": "opcs:runtime_base", "value": "scratch"},
                    {"name": "opcs:binary_sha256", "value": bin_sha256},
                ],
            },
        },
        "components": components,
    }

    with open(os.path.join(out_dir, "sbom.cdx.json"), "w", encoding="utf-8") as f:
        json.dump(cdx, f, indent=2)
        f.write("\n")

    spdx_packages = [
        {
            "SPDXID": "SPDXRef-Image",
            "name": "opcs",
            "versionInfo": ver,
            "downloadLocation": "NOASSERTION",
            "filesAnalyzed": False,
            "licenseConcluded": licenses_expr,
            "checksums": [{"algorithm": "SHA256", "checksumValue": digest.split(":", 1)[1]}],
            "externalRefs": [
                {
                    "referenceCategory": "PACKAGE-MANAGER",
                    "referenceType": "purl",
                    "referenceLocator": f"pkg:oci/opcs@{digest}?arch={arch}",
                }
            ],
        }
    ]
    for idx_c, c in enumerate(components, start=1):
        pkg = {
            "SPDXID": f"SPDXRef-Comp-{idx_c}",
            "name": c["name"],
            "versionInfo": c["version"],
            "downloadLocation": "NOASSERTION",
            "filesAnalyzed": False,
            "externalRefs": [
                {
                    "referenceCategory": "PACKAGE-MANAGER",
                    "referenceType": "purl",
                    "referenceLocator": c["purl"],
                }
            ],
        }
        if "hashes" in c:
            pkg["checksums"] = [{"algorithm": "SHA256", "checksumValue": c["hashes"][0]["content"]}]
        spdx_packages.append(pkg)

    spdx = {
        "spdxVersion": "SPDX-2.3",
        "dataLicense": "CC0-1.0",
        "SPDXID": "SPDXRef-DOCUMENT",
        "name": f"opcs-{ver}-linux-{arch}",
        "documentNamespace": f"https://github.com/opcs-rust/opcs-rust/spdx/opcs-{ver}-linux-{arch}-{digest.split(':', 1)[1][:16]}",
        "creationInfo": {
            "created": now,
            "creators": [f"Tool: opcs-rust-bin-container-{ver}"],
        },
        "packages": spdx_packages,
        "relationships": [
            {
                "spdxElementId": "SPDXRef-DOCUMENT",
                "relationshipType": "DESCRIBES",
                "relatedSpdxElement": "SPDXRef-Image",
            }
        ] + [
            {
                "spdxElementId": "SPDXRef-Image",
                "relationshipType": "CONTAINS",
                "relatedSpdxElement": f"SPDXRef-Comp-{idx_c}",
            }
            for idx_c in range(1, len(components) + 1)
        ],
    }

    with open(os.path.join(out_dir, "sbom.spdx.json"), "w", encoding="utf-8") as f:
        json.dump(spdx, f, indent=2)
        f.write("\n")

    print(f"sbom written: {len(components)} components ({arch}, binary sha256 {bin_sha256[:12]}...)")


def write_provenance(path, record, image):
    out_dir = path.parent
    archive_name, archive_sha = path.name, record["archive"]
    digest_hex = image["digest"][7:]
    ver, pins = record["version"], record["pins"]
    builder = pins["BUILDER_IMAGE_DIGEST"]
    resolved_deps = [{
        "uri": f"oci://{pins['BUILDER_IMAGE_NAME']}@{builder}",
        "digest": {"sha256": builder[7:]},
        "annotations": {"version": pins["BUILDER_IMAGE_VERSION"]},
    }]
    info = musl_package(record, image)
    arch = info["arch"]
    base = f"{pins['ALPINE_MIRROR']}/v{pins['ALPINE_VERSION']}/main/{arch}"
    resolved_deps.append({
        "uri": f"{base}/musl-dev-{info['pkgver']}.apk",
        "digest": {"sha256": pins[f"MUSL_DEV_{arch.upper()}_SHA256"]},
    })
    for line in image["toolchain"].splitlines():
        name, digest = line.split()
        resolved_deps.append({"uri": f"{pins['RUST_DIST_URL']}/{name}", "digest": {"sha256": digest}})

    stmt = {
        "_type": "https://in-toto.io/Statement/v1",
        "subject": [
            {
                "name": f"opcs:{ver}",
                "digest": {"sha256": digest_hex},
            },
            {
                "name": archive_name,
                "digest": {"sha256": archive_sha},
            },
        ],
        "predicateType": "https://slsa.dev/provenance/v1",
        "predicate": {
            "buildDefinition": {
                "buildType": "https://opcs-rust.github.io/container/build/v1",
                "externalParameters": {
                    "containerfile": "Containerfile",
                    "pins": "container/pins.env",
                    "sourceCommit": record["source"]["commit"],
                    "sourceDirty": record["source"]["dirty"],
                    "sourceSHA256": record["source"]["sha256"],
                    "platform": "linux/" + image["arch"],
                },
                "internalParameters": {
                    "podmanVersion": record["podman"],
                    "runtimeBase": "scratch",
                },
                "resolvedDependencies": resolved_deps,
            },
            "runDetails": {
                "builder": {
                    "id": "https://opcs-rust.github.io/container/builder/podman-rootless",
                },
                "metadata": {
                    "startedOn": record["started"],
                    "finishedOn": record["finished"],
                },
            },
        },
    }

    out_path = os.path.join(out_dir, "provenance.intoto.json")
    with open(out_path, "w", encoding="utf-8") as f:
        json.dump(stmt, f, indent=2)
        f.write("\n")
    print(f"provenance written: {out_path}")


if __name__ == "__main__":
    main()
