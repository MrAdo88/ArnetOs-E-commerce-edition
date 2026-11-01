#!/usr/bin/env python3
"""Keep the writer-only RustSec exemption from hiding an unsafe PDF reader."""
from pathlib import Path
import re
import sys
import tomllib


def version(value):
    if not re.fullmatch(r"\d+\.\d+\.\d+", value):
        raise ValueError(f"unsupported dependency version: {value}")
    return tuple(map(int, value.split(".")))


def check(lockfile):
    with lockfile.open("rb") as source:
        packages = tomllib.load(source)["package"]
    lopdf = {p["version"] for p in packages if p["name"] == "lopdf"}
    readers = [p for p in packages if p["name"] == "pdf-extract"]
    if not readers:
        raise ValueError("pdf-extract reader is missing")
    for package in packages:
        for dependency in package.get("dependencies", []):
            parts = dependency.split()
            if parts[0] != "lopdf":
                continue
            if len(parts) > 1:
                resolved = parts[1]
            elif len(lopdf) == 1:
                resolved = next(iter(lopdf))
            else:
                raise ValueError("ambiguous lopdf dependency")
            if resolved not in lopdf:
                raise ValueError(f"unresolved lopdf {resolved}")
            if version(resolved) < (0, 42, 0):
                if (package["name"], package["version"], resolved) != ("printpdf", "0.7.0", "0.31.0"):
                    raise ValueError(f'{package["name"]} {package["version"]} reads through vulnerable lopdf {resolved}')
    for reader in readers:
        if not any(d.split()[0] == "lopdf" for d in reader.get("dependencies", [])):
            raise ValueError("pdf-extract has no verifiable lopdf dependency")


def main():
    root = Path(__file__).resolve().parents[1]
    locks = [root / p / "Cargo.lock" for p in ("crates/arnet-core", "runtime", "apps/command-center/src-tauri")]
    failures = []
    for lock in locks:
        try:
            check(lock)
            print(f"PASS: {lock.relative_to(root)} reader lopdf >=0.42; legacy writer exemption is scoped")
        except (ValueError, KeyError, OSError, tomllib.TOMLDecodeError) as error:
            failures.append(f"FAIL: {lock.relative_to(root)}: {error}")
    for failure in failures:
        print(failure, file=sys.stderr)
    return bool(failures)


if __name__ == "__main__":
    sys.exit(main())
