"""Package tested CI artifacts for a GitHub Release; no compilation here."""

import argparse
import hashlib
import shutil
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def package(artifacts: Path, output: Path, root: Path) -> None:
    with (root / "Cargo.toml").open("rb") as stream:
        version = tomllib.load(stream)["workspace"]["package"]["version"]
    with (root / "crates/python/pyproject.toml").open("rb") as stream:
        py_version = tomllib.load(stream)["project"]["version"]
    require(version == py_version, "Rust and Python versions differ")
    tag = f"v{version}"
    require((root / "docs/releases" / f"{tag}.md").is_file(), "Missing release notes")
    license_bytes = (root / "LICENSE").read_bytes()
    require(
        license_bytes == (root / "crates/python/LICENSE").read_bytes(),
        "Python LICENSE differs from the repository LICENSE",
    )

    excel = artifacts / "aerolib-xll-windows-x64"
    wasm = artifacts / "aerolib-wasm-web"
    notices = artifacts / "third-party-notices" / "THIRD_PARTY_NOTICES.txt"
    require(notices.is_file() and notices.stat().st_size > 0, "Missing dependency notices")
    xll = excel / "aerolib.xll"
    require(xll.read_bytes()[:2] == b"MZ", "Invalid Windows XLL")
    xml = ET.parse(excel / "aerolib.IntelliSense.xml").getroot()
    namespace = "{http://schemas.excel-dna.net/intellisense/1.0}"
    require(xml.tag == namespace + "IntelliSense", "Invalid IntelliSense XML root")
    functions = xml.findall(f"{namespace}FunctionInfo/{namespace}Function")
    require(len(functions) == 36, "Incomplete IntelliSense XML")
    require((wasm / "index.html").is_file(), "Missing WASM demo")
    require((wasm / "pkg/aerolib_wasm.js").is_file(), "Missing WASM JavaScript module")
    require(
        (wasm / "pkg/aerolib_wasm_bg.wasm").read_bytes()[:4] == b"\0asm",
        "Invalid WASM binary",
    )

    wheels = []
    for artifact, platform in [
        ("wheel-windows-latest", "win_amd64"),
        ("wheel-ubuntu-latest", "manylinux_2_34_x86_64"),
    ]:
        wheel = artifacts / artifact / f"aerolib-{version}-cp314-cp314-{platform}.whl"
        require(wheel.is_file(), f"Missing expected wheel: {wheel.name}")
        require(list(wheel.parent.glob("*.whl")) == [wheel], "Unexpected extra wheel")
        with ZipFile(wheel) as archive:
            require(archive.testzip() is None, f"Corrupt wheel: {wheel.name}")
            dist_info = f"aerolib-{version}.dist-info/"
            metadata = archive.read(dist_info + "METADATA").decode("utf-8")
            require(f"Version: {version}\n" in metadata, "Unexpected wheel version")
            require("License-Expression: MIT" in metadata, "Missing MIT license metadata")
            # Git checkout on Windows may use CRLF; require identical
            # license content after normalizing only the line endings.
            require(
                any(
                    name.startswith(dist_info + "licenses/")
                    and archive.read(name).replace(b"\r\n", b"\n")
                    == license_bytes.replace(b"\r\n", b"\n")
                    for name in archive.namelist()
                ),
                "Missing MIT license text in wheel",
            )
        wheels.append(wheel)

    output.mkdir(parents=True, exist_ok=False)
    prefix = f"aerolib-{tag}"
    docs = (
        root / "README.md",
        root / "LICENSE",
        root / "docs/initial-specification.md",
        root / "docs/releases" / f"{tag}.md",
    )

    def write_zip(name: str, base: Path, entries: list[Path]) -> None:
        path = output / name
        with ZipFile(path, "w", ZIP_DEFLATED) as archive:
            for file in entries:
                archive.write(file, file.relative_to(base).as_posix())
            for file in docs:
                archive.write(file, file.relative_to(root).as_posix())
            archive.write(notices, "THIRD_PARTY_NOTICES.txt")
        with ZipFile(path) as archive:
            require(archive.testzip() is None, f"Corrupt ZIP: {name}")

    write_zip(
        f"{prefix}-xll-windows-x64.zip",
        excel,
        [xll, excel / "aerolib.IntelliSense.xml"],
    )
    write_zip(
        f"{prefix}-wasm-web.zip",
        wasm,
        [wasm / "index.html"]
        + sorted(file for file in (wasm / "pkg").rglob("*") if file.is_file()),
    )
    for wheel in wheels:
        shutil.copy2(wheel, output / wheel.name)
    shutil.copy2(notices, output / notices.name)

    manifest = "".join(
        f"{hashlib.sha256(file.read_bytes()).hexdigest()}  {file.name}\n"
        for file in sorted(output.iterdir())
    )
    (output / "SHA256SUMS.txt").write_text(manifest, encoding="utf-8")
    print(f"Packaged {tag}:")
    for file in sorted(output.iterdir()):
        print(f"  {file.name} ({file.stat().st_size:,} bytes)")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    package(args.artifacts, args.output, Path(__file__).resolve().parents[1])
