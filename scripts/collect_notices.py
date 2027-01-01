"""Collect license metadata and shipped notice texts for Cargo dependencies."""

import argparse
import json
import subprocess
from pathlib import Path


def collect(output: Path) -> None:
    metadata = json.loads(
        subprocess.check_output(["cargo", "metadata", "--format-version", "1"])
    )
    packages = sorted(
        (p for p in metadata["packages"] if p["source"] is not None),
        key=lambda p: (p["name"], p["version"]),
    )
    sections = [
        "aerolib — Third-party Cargo dependency notices",
        "Inventory of dependencies resolved for this CI workspace. "
        "License declarations and notice files below are from the dependencies; "
        "they are not relicensed under aerolib's MIT license. "
        "Refer to the source repositories for additional notices.",
    ]
    for package in packages:
        base = Path(package["manifest_path"]).parent
        candidates = set()
        if package.get("license_file"):
            path = base / package["license_file"]
            if path.is_file():
                candidates.add(path.resolve())
        for path in base.rglob("*"):
            if path.is_file() and path.name.upper().startswith(
                ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE")
            ):
                candidates.add(path.resolve())
        sections.append(
            f"{'=' * 72}\n{package['name']} {package['version']}\n"
            f"SPDX / license metadata: {package.get('license') or '(see license file)'}\n"
            f"Source: {package.get('repository') or package['source']}"
        )
        if not candidates:
            sections.append("No separate license/notice file found in the Cargo package.")
        for path in sorted(candidates):
            # Cargo packages can use a license file adjacent to the manifest.
            label = str(path.relative_to(base)) if path.is_relative_to(base) else path.name
            sections.append(f"--- {label} ---\n{path.read_text(encoding='utf-8', errors='replace')}")
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n\n".join(sections) + "\n", encoding="utf-8")
    print(f"Collected notices for {len(packages)} registry/git packages.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    collect(args.output)
