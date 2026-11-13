"""Regression guard for RUSTSEC-2026-0459 in ARNET's Rust dependency graphs.

Run: python3 tools/check_sqlite_security_floor.py
The regular cargo audit remains the authoritative advisory scanner.
"""
from pathlib import Path
import re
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
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"


def pinned_registry_package(entry: dict, floor: tuple[int, int, int]) -> bool:
    """Reject a version-spoofed local/git override or an unpinned registry package."""
    return (
        semver(entry["version"]) >= floor
        and entry.get("source") == REGISTRY
        and isinstance(entry.get("checksum"), str)
        and re.fullmatch(r"[0-9a-f]{64}", entry["checksum"]) is not None
    )


def semver(value: str) -> tuple[int, int, int]:
    parts = [int(p) for p in value.split(".")]
    return tuple((parts + [0, 0, 0])[:3])


class SqliteSecurityFloorTests(unittest.TestCase):
    def test_all_lockfiles_use_patched_sqlite_bindings(self) -> None:
        for relative in LOCKFILES:
            packages = tomllib.loads((ROOT / relative).read_text(encoding="utf-8"))["package"]
            for name, floor in FLOORS.items():
                with self.subTest(lockfile=relative, dependency=name):
                    entries = [entry for entry in packages if entry["name"] == name]
                    self.assertEqual(len(entries), 1, "Missing or duplicated SQLite binding")
                    self.assertTrue(pinned_registry_package(entries[0], floor),
                        "SQLite binding must use a patched crates.io version with a pinned checksum")

    def test_rejects_version_spoofing_and_unpinned_sqlite_bindings(self) -> None:
        valid = {"version": "0.39.1", "source": REGISTRY, "checksum": "a" * 64}
        self.assertTrue(pinned_registry_package(valid, FLOORS["libsqlite3-sys"]))
        for changes in (
            {"version": "0.38.2"},
            {"source": "git+https://example.invalid/fork"},
            {"source": None},
            {"checksum": None},
            {"checksum": "not-a-sha256"},
        ):
            with self.subTest(changes=changes):
                self.assertFalse(pinned_registry_package({**valid, **changes}, FLOORS["libsqlite3-sys"]))

    def test_manifests_require_patched_rusqlite(self) -> None:
        for relative in MANIFESTS:
            with self.subTest(manifest=relative):
                dependencies = tomllib.loads((ROOT / relative).read_text(encoding="utf-8"))["dependencies"]
                spec = dependencies["rusqlite"]
                version = spec if isinstance(spec, str) else spec["version"]
                self.assertGreaterEqual(semver(version), FLOORS["rusqlite"])


if __name__ == "__main__":
    unittest.main()
