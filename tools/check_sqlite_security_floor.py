"""Regression guard for RUSTSEC-2026-0459 in ARNET's Rust dependency graphs.

Run: python3 tools/check_sqlite_security_floor.py
The regular cargo audit remains the authoritative advisory scanner.
"""
from pathlib import Path
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[1]
LOCKFILES = (
    "crates/arnet-core/Cargo.lock",
    "runtime/Cargo.lock",
    "apps/command-center/src-tauri/Cargo.lock",
)
MANIFESTS = (
    "crates/arnet-core/Cargo.toml",
    "apps/command-center/src-tauri/Cargo.toml",
)
FLOORS = {"libsqlite3-sys": (0, 39, 1), "rusqlite": (0, 41, 1)}


def semver(value: str) -> tuple[int, int, int]:
    parts = [int(p) for p in value.split(".")]
    return tuple((parts + [0, 0, 0])[:3])


class SqliteSecurityFloorTests(unittest.TestCase):
    def test_all_lockfiles_use_patched_sqlite_bindings(self) -> None:
        for relative in LOCKFILES:
            packages = tomllib.loads((ROOT / relative).read_text(encoding="utf-8"))["package"]
            for name, floor in FLOORS.items():
                with self.subTest(lockfile=relative, dependency=name):
                    versions = [entry["version"] for entry in packages if entry["name"] == name]
                    self.assertEqual(len(versions), 1, "Missing or duplicated SQLite binding")
                    self.assertGreaterEqual(semver(versions[0]), floor)

    def test_manifests_require_patched_rusqlite(self) -> None:
        for relative in MANIFESTS:
            with self.subTest(manifest=relative):
                dependencies = tomllib.loads((ROOT / relative).read_text(encoding="utf-8"))["dependencies"]
                spec = dependencies["rusqlite"]
                version = spec if isinstance(spec, str) else spec["version"]
                self.assertGreaterEqual(semver(version), FLOORS["rusqlite"])


if __name__ == "__main__":
    unittest.main()
