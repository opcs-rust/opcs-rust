"""Offline policy regressions with separate scanner and inventory fixtures."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

POLICY = Path(__file__).with_name("policy.py")


class Policy(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.components = [
            dict(name=name, version="1", purl=f"pkg:{kind}/{name}@1")
            for kind, names in [("cargo", ["opcs-core", "opcs-cli", "opcs-fake"]),
                                ("generic", ["rust-stdlib", "musl"])]
            for name in names
        ]
        self.packages = [dict(Name=n, Version="1") for n in
                         ["opcs-core", "opcs-cli", "opcs-fake"]]
        self.observed = [dict(name=n, version="1") for n in
                         ["opcs-core", "opcs-cli", "opcs-fake", "rust-stdlib", "musl"]]
        for items in (self.components, self.observed):
            for c in items[-2:]:
                c["cpe"] = "cpe:2.3:a:fixture:" + c["name"] + ":1:*:*:*:*:*:*:*"
        self.components[-1]["purl"] = "pkg:apk/alpine/musl@1?arch=aarch64&distro=alpine-3.24"
        self.observed[-1]["purl"] = self.components[-1]["purl"]
        self.grype = dict(distro=dict(name="alpine", version="3.24"), descriptor=dict(name="grype", db=dict(status="valid")),
                          source=dict(type="sbom-file"), matches=[])

    def check(self, ok, mode="cargo", findings=(), expiry=None):
        report = self.grype if mode == "grype" else dict(Results=[
            dict(Packages=self.packages, Vulnerabilities=findings)])
        for name, data in [("sbom", dict(components=self.components, metadata=dict(
                               component=dict(type="container", name="opcs", version="1")))), ("report", report),
                           ("observed", dict(components=self.observed))]:
            (self.root / name).write_text(json.dumps(data))
        (self.root / "exceptions").write_text(
            f"TEST\tHIGH\tmusl\towner\treason\tmitigation\t{expiry}\n" if expiry else "")
        cmd = [sys.executable, str(POLICY.resolve()), mode, "exceptions", "sbom", "report"]
        if mode == "grype":
            cmd.append("observed")
        result = subprocess.run(cmd, cwd=self.root, text=True, capture_output=True)
        self.assertEqual(result.returncode == 0, ok, result)

    def test_policy(self):
        self.check(True)
        high = dict(VulnerabilityID="TEST", Severity="HIGH", PkgName="musl")
        self.check(False, findings=[high])
        self.check(True, findings=[high], expiry="2099-12-31")
        for date in ["2020-01-01", "2099-02-30", "20990228"]:
            self.check(False, findings=[high], expiry=date)
        self.check(False, "image", [high], "2099-02-30")
        self.check(False, findings=[dict(high, FixedVersion="2")], expiry="2099-12-31")
        self.check(False, findings=[dict(high, Severity="LOW", KnownExploited=True)])

    def test_inventory(self):
        self.check(True, "grype")
        self.grype["source"] = dict(type="image", target=dict(userInput="opcs", manifestDigest="1"))
        self.check(True, "grype")
        self.grype["source"]["target"]["manifestDigest"] = "2"
        self.check(False, "grype")
        self.grype["source"] = dict(type="sbom")
        del self.observed[-1]["cpe"]
        self.check(False, "grype")
        self.observed[-1]["version"] = "2"
        self.check(False, "grype")
        self.observed = []
        self.check(False, "grype")
        self.packages[-1] = self.packages[0]
        self.check(False)
        self.components = []
        self.check(False)

    def test_grype(self):
        self.grype["matches"] = [dict(artifact=dict(name="musl"), vulnerability=dict(
            id="TEST", severity="High", fix=dict(versions=["2"])))]
        self.check(False, "grype", expiry="2099-12-31")
        self.grype["matches"] = []
        self.grype["source"]["type"] = "directory"
        self.check(False, "grype")
        self.grype["source"]["type"] = "sbom"
        del self.grype["descriptor"]["db"]
        self.check(False, "grype")


if __name__ == "__main__":
    unittest.main()
