"""Check exception dates and native scanner reports, including package evidence."""

from datetime import date, datetime, timezone
import json
import os
from pathlib import Path
import sys


def calendar_day(value):
    try:
        parsed = date.fromisoformat(value)
        if parsed.isoformat() == value:
            return parsed
    except ValueError:
        pass
    sys.exit(f"invalid calendar date: {value!r}")


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


mode, exceptions_path, *args = sys.argv[1:]
today = calendar_day(os.environ.get("CONTAINER_TODAY", datetime.now(timezone.utc).date().isoformat()))
exceptions = {}
with open(exceptions_path, "r", encoding="utf-8") as f:
    for lineno, line in enumerate(f, start=1):
        s = line.strip()
        if not s or s.startswith("#"):
            continue
        parts = line.rstrip("\n").split("\t")
        if len(parts) != 7 or any(not p.strip() for p in parts):
            sys.exit(f"error: invalid exception row at {exceptions_path}:{lineno}")
        vid, sev, pkg, owner, reason, mitigation, expires = parts
        if sev not in ("HIGH", "CRITICAL"):
            sys.exit(f"error: exception severity must be HIGH or CRITICAL at {exceptions_path}:{lineno}")
        if calendar_day(expires) < today:
            sys.exit(f"error: exception {vid} expired on {expires} (today {today})")
        exceptions[(vid, sev, pkg)] = (owner, reason, mitigation, expires)


if mode == "dates":
    sys.exit(0)

sbom_path, report_path, *extra = args
sbom = load(sbom_path)
components = sbom["components"]
expected = {(c["name"], c["version"]) for c in components}
required = {"opcs-cli", "opcs-core", "opcs-fake", "rust-stdlib", "musl"}
if not required <= {n for n, v in expected if v}:
    sys.exit("SBOM coverage check failed: missing runtime components")

report = load(report_path)
if mode == "grype":
    descriptor = report["descriptor"]
    if descriptor["name"] != "grype" or not descriptor.get("db"):
        sys.exit("invalid Grype database descriptor")
    distro = report["distro"]
    musl = next(c for c in components if c["name"] == "musl")
    if (distro["name"] != "alpine" or not musl["purl"].endswith("&distro=alpine-" + distro["version"])
            or not musl["purl"].startswith("pkg:apk/alpine/musl@" + musl["version"] + "?arch=")):
        sys.exit("Grype distribution differs from the linked musl package")
    source = report["source"]
    if source["type"] == "image":
        # Grype maps the CycloneDX container name and version to these fields.
        subject = sbom["metadata"]["component"]
        target = source["target"]
        if (subject["type"] != "container" or target["userInput"] != subject["name"]
                or target["manifestDigest"] != subject["version"]):
            sys.exit("Grype image source differs from SBOM")
    elif source["type"] not in ("sbom-file", "sbom"):
        sys.exit("unexpected Grype source")
    # Grype's matches alone omit packages with no findings. Use the inventory
    # emitted by the same scanner invocation, never the input SBOM.
    inventory = load(extra[0])["components"]
    observed = {(c["name"], c.get("version")) for c in inventory}
    for c in components:
        if c["name"] in ("musl", "rust-stdlib"):
            if not c.get("cpe") or not any(
                item["name"] == c["name"] and item.get("version") == c["version"]
                and item.get("cpe") == c["cpe"]
                and (c["name"] != "musl" or item.get("purl") == c["purl"]) for item in inventory
            ):
                sys.exit(f"scanner coverage check failed: missing CPE for {c['name']}")
    vulns = []
    for match in report["matches"]:
        v = match["vulnerability"]
        fixes = (v.get("fix") or {}).get("versions") or []
        vulns.append({
            "VulnerabilityID": v["id"],
            "Severity": v["severity"],
            "PkgName": match["artifact"]["name"],
            "FixedVersion": ", ".join(fixes),
            "KnownExploited": bool(v.get("knownExploited")),
        })
elif mode in ("cargo", "image"):
    results = report.get("Results") or []
    observed = {(p.get("Name"), p.get("Version")) for result in results
                for p in result.get("Packages") or []}
    vulns = [v for result in results for v in result.get("Vulnerabilities") or []]
    expected = {(c["name"], c["version"]) for c in components
                if mode == "cargo" and c["purl"].startswith("pkg:cargo/")}
else:
    sys.exit("unknown scan policy")

if expected - observed:
    sys.exit(f"scanner coverage check failed: missing {sorted(expected - observed)}")

blocked = []
excepted = []
for v in vulns:
    vid = v.get("VulnerabilityID", "")
    sev = (v.get("Severity") or "").upper()
    pkg = v.get("PkgName", "")
    fixed = (v.get("FixedVersion") or "").strip()
    kev = bool(v.get("KnownExploited")) or bool(v.get("Exploited"))
    if not kev:
        cvss_sources = v.get("CVSS") or {}
        if "cisa" in cvss_sources:
            kev = True
    if kev:
        blocked.append(f"KEV: {vid} ({sev}) in {pkg} — never exception-eligible")
        continue
    if sev in ("HIGH", "CRITICAL"):
        if fixed:
            blocked.append(f"FIXABLE {sev}: {vid} in {pkg} (fixed in {fixed}) — never exception-eligible")
        elif (vid, sev, pkg) in exceptions:
            excepted.append(f"EXCEPTED {sev}: {vid} in {pkg} (expires {exceptions[(vid, sev, pkg)][3]})")
        else:
            blocked.append(f"UNFIXED {sev}: {vid} in {pkg} — no active exception in {exceptions_path}")

for e in excepted:
    print(e)
if blocked:
    for b in blocked:
        print(f"BLOCKED: {b}", file=sys.stderr)
    sys.exit(1)

print(f"scan-policy-ok: sbom_components={len(components)} scanned_packages={len(observed)} vulns={len(vulns)} excepted={len(excepted)}")
