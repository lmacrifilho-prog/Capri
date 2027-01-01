#!/usr/bin/env python3
"""Normalize exact, verified third-party Cargo license labels in CycloneDX SBOMs.

Only exact (crate, version, original label) tuples are rewritten. Capri's own
license fields are intentionally not guessed or populated.
"""
from __future__ import annotations
import json
import sys
from collections import Counter
from pathlib import Path

NORMALIZATIONS = {
    ("atomic", "0.5.3", "Apache-2.0/MIT"): "Apache-2.0 OR MIT",
    ("bitstream-io", "4.10.0", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("core_detect", "1.0.0", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("fallible-iterator", "0.3.0", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("fallible-streaming-iterator", "0.1.9", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("flume", "0.12.0", "Apache-2.0/MIT"): "Apache-2.0 OR MIT",
    ("fnv", "1.0.7", "Apache-2.0 / MIT"): "Apache-2.0 OR MIT",
    ("num-bigint-dig", "0.9.1", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("page_size", "0.6.0", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("pollster", "0.2.5", "Apache-2.0/MIT"): "Apache-2.0 OR MIT",
    ("qoi", "0.4.1", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("quick-error", "1.2.3", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("quick-error", "2.0.1", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("rustc-demangle", "0.1.28", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("rusty-fork", "0.3.1", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("same-file", "1.0.6", "Unlicense/MIT"): "Unlicense OR MIT",
    ("serde_urlencoded", "0.7.1", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("unicode-vo", "0.1.0", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("vcpkg", "0.2.15", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("version_check", "0.9.5", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("wait-timeout", "0.2.1", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("walkdir", "2.5.1", "Unlicense/MIT"): "Unlicense OR MIT",
    ("bitflags", "1.3.2", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("custom_derive", "0.1.7", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("itertools", "0.10.5", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("matrixmultiply", "0.3.11", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("rawpointer", "0.2.1", "MIT/Apache-2.0"): "MIT OR Apache-2.0",
    ("rusttype", "0.9.3", "MIT / Apache-2.0"): "MIT OR Apache-2.0",
}
SBOMS = (
    Path("apps/capri-desktop/capri-desktop.cdx.json"),
    Path("crates/capri-domain/capri-domain.cdx.json"),
    Path("crates/capri-application/capri-application.cdx.json"),
    Path("crates/capri-infrastructure/capri-infrastructure.cdx.json"),
)

def fail(message: str) -> None:
    raise SystemExit(f"ERROR: {message}")

def normalize_component(component: dict, path: Path, counts: Counter) -> None:
    name, version = str(component.get("name")), str(component.get("version"))
    for item in component.get("licenses", []):
        if not isinstance(item, dict):
            fail(f"unexpected license structure: {name}@{version} ({path})")
        if isinstance(item.get("expression"), str):
            continue
        license_data = item.get("license")
        if not isinstance(license_data, dict):
            fail(f"unexpected license entry: {name}@{version} ({path})")
        legacy_name = license_data.get("name")
        if legacy_name is None:
            if isinstance(license_data.get("id"), str):
                continue
            fail(f"license entry has no expression/id/name: {name}@{version} ({path})")
        key = (name, version, str(legacy_name))
        expression = NORMALIZATIONS.get(key)
        if expression is None:
            fail(f"unreviewed named license metadata: {key} ({path})")
        item["license"] = {"expression": expression}
        counts[key] += 1

def main() -> int:
    counts: Counter = Counter()
    internal_missing: set[tuple[str, str]] = set()
    for relative in SBOMS:
        path = Path.cwd() / relative
        if not path.is_file():
            fail(f"required SBOM is missing: {relative}")
        document = json.loads(path.read_text(encoding="utf-8"))
        if document.get("bomFormat") != "CycloneDX" or document.get("specVersion") != "1.6":
            fail(f"unexpected CycloneDX format/specVersion: {relative}")
        for component in document.get("components", []):
            normalize_component(component, relative, counts)
            if not component.get("licenses"):
                identity = (str(component.get("name")), str(component.get("version")))
                if identity[0].startswith("capri-"):
                    internal_missing.add(identity)
                else:
                    fail(f"third-party component has no license metadata: {identity} ({relative})")
        root = document.get("metadata", {}).get("component", {})
        if root and not root.get("licenses"):
            identity = (str(root.get("name")), str(root.get("version")))
            if identity[0].startswith("capri-"):
                internal_missing.add(identity)
            else:
                fail(f"root component has no license metadata: {identity} ({relative})")
        path.write_text(json.dumps(document, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    missing = sorted(set(NORMALIZATIONS) - set(counts))
    if missing:
        fail(f"expected reviewed crate metadata missing from SBOMs: {missing}")
    actual = sum(counts.values())
    if actual != 37:
        fail(f"expected 37 exact normalizations; observed {actual}")

    print(f"PASS: normalized {actual} exact third-party license occurrences across four CycloneDX 1.6 SBOMs.")
    for key, count in sorted(counts.items()):
        print(f"  {key[0]}@{key[1]}: {NORMALIZATIONS[key]} ({count})")
    print("UNRESOLVED: Capri internal package licenses remain intentionally unset:")
    for name, version in sorted(internal_missing):
        print(f"  {name}@{version}")
    print("No Cargo.toml license fields were changed; project license decision remains with the rights holder.")
    return 0

if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1)
