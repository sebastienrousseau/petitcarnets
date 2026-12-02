#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Write the CycloneDX 1.6 SBOM of the petitcarnets crate.

The crate has no dependencies (the `No dependencies` CI job holds that),
so the SBOM names one component, the crate itself, with its licence, its
package URL and, when given the packaged `.crate`, its SHA-256. Written
here rather than by a tool, so the release adds no dependency.

    scripts/sbom.py --crate target/package/petitcarnets-0.0.10.crate \
        --out petitcarnets-0.0.10.cdx.json
    scripts/sbom.py --check     # write one to target/sbom and validate it

The output is reproducible: the serial number is derived from the
version and the hash, and the timestamp is SOURCE_DATE_EPOCH or the last
commit's time.
"""

import argparse
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys
import uuid
from datetime import datetime, timezone

ROOT = pathlib.Path(__file__).resolve().parent.parent


def manifest():
    """Name, version, licence and repository from Cargo.toml's [package]."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    package = text.split("[package]", 1)[1].split("\n[", 1)[0]
    fields = dict(re.findall(r'^(\w[\w-]*) = "([^"]*)"', package, re.M))
    return {k: fields[k] for k in ("name", "version", "license", "repository")}


def timestamp():
    """SOURCE_DATE_EPOCH, else the last commit's time, in UTC."""
    epoch = os.environ.get("SOURCE_DATE_EPOCH")
    if epoch is None:
        epoch = subprocess.run(
            ["git", "log", "-1", "--format=%ct"], cwd=ROOT, check=True,
            capture_output=True, text=True,
        ).stdout.strip()
    moment = datetime.fromtimestamp(int(epoch), tz=timezone.utc)
    return moment.strftime("%Y-%m-%dT%H:%M:%SZ")


def sbom(pkg, crate_sha256):
    """The CycloneDX document for the crate."""
    purl = f"pkg:cargo/{pkg['name']}@{pkg['version']}"
    component = {
        "type": "library",
        "bom-ref": purl,
        "name": pkg["name"],
        "version": pkg["version"],
        "licenses": [{"expression": pkg["license"]}],
        "purl": purl,
        "externalReferences": [{"type": "vcs", "url": pkg["repository"]}],
    }
    if crate_sha256:
        component["hashes"] = [{"alg": "SHA-256", "content": crate_sha256}]
    serial = uuid.uuid5(uuid.NAMESPACE_URL, f"{purl}#{crate_sha256 or ''}")
    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.6",
        "serialNumber": f"urn:uuid:{serial}",
        "version": 1,
        "metadata": {"timestamp": timestamp(), "component": component},
        "components": [],
        "dependencies": [{"ref": purl, "dependsOn": []}],
    }


def validate(doc, pkg):
    """The fields a scanner reads, and no dependency."""
    problems = []
    if doc.get("bomFormat") != "CycloneDX" or doc.get("specVersion") != "1.6":
        problems.append("not a CycloneDX 1.6 document")
    component = doc.get("metadata", {}).get("component", {})
    if component.get("version") != pkg["version"]:
        problems.append("component version differs from Cargo.toml")
    if doc.get("components"):
        problems.append("the crate has no dependencies, yet components are listed")
    if not re.fullmatch(r"urn:uuid:[0-9a-f-]{36}", doc.get("serialNumber", "")):
        problems.append("serialNumber is not a UUID URN")
    return problems


def main(argv=None):
    """Write the SBOM; with --check, also validate it."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--crate", type=pathlib.Path, help="the packaged .crate to hash")
    parser.add_argument("--out", type=pathlib.Path, help="where to write the SBOM")
    parser.add_argument("--check", action="store_true", help="validate what is written")
    args = parser.parse_args(argv)
    pkg = manifest()
    digest = hashlib.sha256(args.crate.read_bytes()).hexdigest() if args.crate else None
    doc = sbom(pkg, digest)
    out = args.out or ROOT / "target" / "sbom" / f"{pkg['name']}-{pkg['version']}.cdx.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
    problems = validate(json.loads(out.read_text(encoding="utf-8")), pkg) if args.check else []
    for problem in problems:
        print(f"sbom: {problem}", file=sys.stderr)
    print(f"sbom: wrote {out}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
