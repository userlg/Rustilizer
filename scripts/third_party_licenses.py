"""Collects the license texts of every crate linked into the Windows build.

Usage: python scripts/third_party_licenses.py OUTPUT
"""
import json
import subprocess
import sys
from pathlib import Path

TARGET = "x86_64-pc-windows-msvc"
PREFIXES = ("license", "licence", "copying", "copyright", "notice", "unlicense", "ofl", "ufl")


def linked_packages():
    tree = subprocess.run(
        ["cargo", "tree", "--locked", "--target", TARGET, "-e", "normal", "--prefix", "none", "-f", "{p}"],
        capture_output=True, text=True, encoding="utf-8", check=True).stdout
    linked = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    metadata = json.loads(subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET],
        capture_output=True, text=True, encoding="utf-8", check=True).stdout)
    return [p for p in metadata["packages"] if p["source"] and (p["name"], f"v{p['version']}") in linked]


def is_license(file):
    name = file.name.lower()
    # Font crates keep each font's license next to it, as a .txt.
    return name.startswith(PREFIXES) or "license" in name or (file.parent.name == "fonts" and file.suffix == ".txt")


def license_files(package):
    root = Path(package["manifest_path"]).parent
    return sorted(f for f in root.rglob("*")
                  if f.is_file() and f.suffix != ".rs" and is_license(f))


def main(output):
    sections, missing = [], []
    for package in linked_packages():
        files = license_files(package)
        if not files:
            missing.append(f"{package['name']} {package['version']}")
        header = f"{package['name']} {package['version']}\n{package['license']}\n{package['repository'] or ''}"
        if package["authors"]:
            header += "\nAuthors: " + ", ".join(package["authors"])
        if not files:
            header += "\nThe published crate has no license file. Its license text is in the repository above."
        texts = [f.read_text(encoding="utf-8", errors="replace").strip() for f in files]
        sections.append("\n\n".join([header, *texts]))
    if not sections:
        sys.exit("No crates found")
    separator = "\n\n" + "=" * 78 + "\n\n"
    Path(output).write_text(separator.join(sections) + "\n", encoding="utf-8")
    print(f"{len(sections)} crates; without a license file: {', '.join(missing) or 'none'}")


if __name__ == "__main__":
    main(sys.argv[1])
