"""Offline regression tests for the signed desktop update manifest builder."""
import importlib.util
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock

SCRIPT = Path(__file__).with_name("desktop-updatemanifest.py")
spec = importlib.util.spec_from_file_location("desktop_updatemanifest", SCRIPT)
manifest_builder = importlib.util.module_from_spec(spec)
spec.loader.exec_module(manifest_builder)


class UpdateManifestSafetyTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.src = self.root / "input"
        self.out = self.root / "output"
        self.src.mkdir()
        self.installer = self.src / "ARNET Desktop-setup.exe"
        self.installer.write_bytes(b"fake installer, not executable")
        (self.src / (self.installer.name + ".sig")).write_text("fake-signature")

    def publish(self, base_url="https://updates.example.test/desktop/"):
        return manifest_builder.main(self.src, self.out, "1.2.3", base_url, "offline test")

    def test_https_manifest_preserves_signature_and_encodes_filename(self):
        self.installer.rename(self.src / "ARNET #1-setup.exe")
        (self.src / (self.installer.name + ".sig")).rename(self.src / "ARNET #1-setup.exe.sig")
        result = self.publish()
        entry = result["platforms"]["windows-x86_64"]
        self.assertEqual(entry["url"], "https://updates.example.test/desktop/ARNET-%231-setup.exe")
        self.assertEqual(entry["signature"], "fake-signature")
        self.assertTrue((self.out / "ARNET-#1-setup.exe").is_file())
        self.assertTrue((self.out / "latest.json").is_file())

    def test_rejects_unsafe_urls_without_writing_output(self):
        for url in (
            "http://updates.example.test/desktop/",
            "https://user:pass@updates.example.test/desktop/",
            "https://updates.example.test/desktop/?token=x",
            "https://updates.example.test/desktop/#frag",
            "https://updates.example.test/desktop\\evil",
            "https://updates.example.test:invalid/desktop/",
            "https://",
            "https://updates.example.test/desktop/\n",
        ):
            with self.subTest(url=url):
                with self.assertRaises(ValueError):
                    self.publish(url)
                self.assertFalse(self.out.exists())

    def test_empty_signature_is_not_published(self):
        (self.src / (self.installer.name + ".sig")).write_text(" \n")
        with self.assertRaises(SystemExit):
            self.publish()
        self.assertFalse((self.out / "latest.json").exists())
        self.assertFalse((self.out / "ARNET-Desktop-setup.exe").exists())
        self.assertFalse(self.out.exists())


    def test_missing_signature_does_not_create_output_directory(self):
        (self.src / (self.installer.name + ".sig")).unlink()
        with self.assertRaises(SystemExit):
            self.publish()
        self.assertFalse(self.out.exists())

    def test_rejects_symlinked_installer_without_copying(self):
        outside = self.root / "outside-setup.exe"
        outside.write_bytes(b"not an update artifact")
        self.installer.unlink()
        try:
            self.installer.symlink_to(outside)
        except (OSError, NotImplementedError):
            self.skipTest("symlinks unavailable on this host")
        with self.assertRaisesRegex(ValueError, "Symbolische link"):
            self.publish()
        self.assertFalse(self.out.exists())

    def test_later_unsafe_platform_does_not_publish_earlier_valid_platform(self):
        outside = self.root / "outside.AppImage"
        outside.write_bytes(b"not a trusted linux installer")
        linux = self.src / "ARNET.AppImage"
        try:
            linux.symlink_to(outside)
        except (OSError, NotImplementedError):
            self.skipTest("symlinks unavailable on this host")
        (self.src / "ARNET.AppImage.sig").write_text("fake-linux-signature")
        with self.assertRaisesRegex(ValueError, "Symbolische link"):
            self.publish()
        self.assertFalse(self.out.exists())

    def test_rejects_symlinked_signature_without_copying(self):
        outside = self.root / "outside.sig"
        outside.write_text("not a trusted update signature")
        signature = self.src / (self.installer.name + ".sig")
        signature.unlink()
        try:
            signature.symlink_to(outside)
        except (OSError, NotImplementedError):
            self.skipTest("symlinks unavailable on this host")
        with self.assertRaisesRegex(ValueError, "Symbolische link"):
            self.publish()
        self.assertFalse(self.out.exists())

    def test_rejects_symlinked_output_directory(self):
        outside = self.root / "external"
        outside.mkdir()
        try:
            self.out.symlink_to(outside, target_is_directory=True)
        except (OSError, NotImplementedError):
            self.skipTest("symlinks unavailable on this host")
        with self.assertRaisesRegex(ValueError, "Symbolische link"):
            self.publish()
        self.assertEqual(list(outside.iterdir()), [])

    def test_rejects_existing_symlinked_installer_target(self):
        outside = self.root / "outside-installer"
        outside.write_bytes(b"do not overwrite")
        self.out.mkdir()
        try:
            (self.out / "ARNET-Desktop-setup.exe").symlink_to(outside)
        except (OSError, NotImplementedError):
            self.skipTest("symlinks unavailable on this host")
        with self.assertRaisesRegex(ValueError, "Symbolische link"):
            self.publish()
        self.assertEqual(outside.read_bytes(), b"do not overwrite")
        self.assertFalse((self.out / "latest.json").exists())

    def test_rejects_symlinked_manifest_target_before_copying(self):
        outside = self.root / "outside-manifest"
        outside.write_text("do not overwrite")
        self.out.mkdir()
        try:
            (self.out / "latest.json").symlink_to(outside)
        except (OSError, NotImplementedError):
            self.skipTest("symlinks unavailable on this host")
        with self.assertRaisesRegex(ValueError, "Symbolische link"):
            self.publish()
        self.assertEqual(outside.read_text(), "do not overwrite")
        self.assertFalse((self.out / "ARNET-Desktop-setup.exe").exists())


    def test_atomic_manifest_failure_keeps_previous_manifest(self):
        self.out.mkdir()
        latest = self.out / "latest.json"
        latest.write_text("previous manifest")
        with mock.patch.object(os, "replace", side_effect=OSError("simulated interruption")):
            with self.assertRaisesRegex(OSError, "simulated interruption"):
                self.publish()
        self.assertEqual(latest.read_text(), "previous manifest")
        self.assertEqual(list(self.out.glob(".latest-*.tmp")), [])

    def test_atomic_manifest_replace_ignores_late_symlink(self):
        self.out.mkdir()
        outside = self.root / "outside-manifest"
        outside.write_text("do not overwrite")
        target = self.out / "latest.json"
        real_replace = os.replace
        calls = []

        def race_injection(src, dst):
            if Path(dst) == target:
                try:
                    target.symlink_to(outside)
                except (OSError, NotImplementedError):
                    self.skipTest("symlinks unavailable on this host")
                calls.append(True)
            return real_replace(src, dst)

        with mock.patch.object(os, "replace", side_effect=race_injection):
            self.publish()
        self.assertTrue(calls, "manifest must be atomically replaced")
        self.assertFalse(target.is_symlink())
        self.assertEqual(outside.read_text(), "do not overwrite")
        self.assertEqual(__import__("json").loads(target.read_text())["version"], "1.2.3")


    def test_installer_copy_interruption_preserves_existing_file(self):
        self.out.mkdir()
        target = self.out / "ARNET-Desktop-setup.exe"
        target.write_bytes(b"previous signed installer")
        with mock.patch.object(manifest_builder.shutil, "copyfileobj", side_effect=OSError("copy interrupted")):
            with self.assertRaisesRegex(OSError, "copy interrupted"):
                self.publish()
        self.assertEqual(target.read_bytes(), b"previous signed installer")
        self.assertFalse((self.out / "latest.json").exists())
        self.assertEqual(list(self.out.glob(".ARNET-Desktop-setup.exe-*.tmp")), [])

    def test_installer_replacement_does_not_follow_late_output_symlink(self):
        self.out.mkdir()
        outside = self.root / "outside-installer"
        outside.write_bytes(b"must stay untouched")
        target = self.out / "ARNET-Desktop-setup.exe"
        real_replace = os.replace
        seen = []

        def race_injection(src, dst):
            if Path(dst) == target:
                try:
                    target.symlink_to(outside)
                except (OSError, NotImplementedError):
                    self.skipTest("symlinks unavailable on this host")
                seen.append(True)
            return real_replace(src, dst)

        with mock.patch.object(os, "replace", side_effect=race_injection):
            self.publish()
        self.assertTrue(seen, "installer must use atomic replacement")
        self.assertFalse(target.is_symlink())
        self.assertEqual(outside.read_bytes(), b"must stay untouched")
        self.assertEqual(target.read_bytes(), b"fake installer, not executable")
        self.assertTrue((self.out / "latest.json").is_file())


    def test_separate_installer_directory_keeps_manifest_small_b104(self):
        # B104: de releaseworkflow zet installers op een eigen plek (6e argument);
        # alleen latest.json staat in het updatekanaal zelf.
        files = self.root / "bestanden"
        result = manifest_builder.main(self.src, self.out, "1.2.3", "https://raw.example.test/desktop/", "", files)
        self.assertTrue((files / "ARNET-Desktop-setup.exe").is_file())
        self.assertFalse((self.out / "ARNET-Desktop-setup.exe").exists())
        self.assertTrue((self.out / "latest.json").is_file())
        self.assertEqual(result["platforms"]["windows-x86_64"]["url"], "https://raw.example.test/desktop/ARNET-Desktop-setup.exe")

    def test_too_large_installer_is_skipped_other_platforms_still_published_b203(self):
        # B203: GitHub weigert bestanden boven 100 MiB; 0.24.8 liep daarop vast (AppImage 104,5 MiB).
        big = self.src / "ARNET Desktop_1.2.3_amd64.AppImage"
        big.write_bytes(b"x" * 200)
        (self.src / (big.name + ".sig")).write_text("linux-signature")
        files = self.root / "bestanden"
        result = manifest_builder.main(self.src, self.out, "1.2.3", "https://raw.example.test/desktop/", "", files, max_bytes=100)
        self.assertIn("windows-x86_64", result["platforms"])
        self.assertNotIn("linux-x86_64", result["platforms"])
        self.assertFalse((files / "ARNET-Desktop_1.2.3_amd64.AppImage").exists())
        self.assertTrue((files / "ARNET-Desktop-setup.exe").is_file())

    def test_too_large_installer_goes_to_the_large_file_place_b289(self):
        # B289: met een plek voor grote bestanden komt Linux wél in het updatekanaal, met dat adres.
        big = self.src / "ARNET Desktop_1.2.3_amd64.AppImage"
        big.write_bytes(b"x" * 200)
        (self.src / (big.name + ".sig")).write_text("linux-signature")
        files = self.root / "bestanden"
        large = self.root / "groot"
        result = manifest_builder.main(self.src, self.out, "1.2.3", "https://raw.example.test/desktop/", "", files, max_bytes=100,
                                       large_url="https://github.com/o/r/releases/download/desktop-v1.2.3/", large_out=large)
        self.assertEqual(result["platforms"]["linux-x86_64"]["url"], "https://github.com/o/r/releases/download/desktop-v1.2.3/ARNET-Desktop_1.2.3_amd64.AppImage")
        self.assertEqual(result["platforms"]["linux-x86_64"]["signature"], "linux-signature")
        self.assertEqual(result["platforms"]["windows-x86_64"]["url"], "https://raw.example.test/desktop/ARNET-Desktop-setup.exe")
        self.assertTrue((large / "ARNET-Desktop_1.2.3_amd64.AppImage").is_file())
        self.assertFalse((files / "ARNET-Desktop_1.2.3_amd64.AppImage").exists(), "nooit op de tak met de grens van 100 MiB")
        self.assertFalse((large / "ARNET-Desktop-setup.exe").exists())

    def test_large_file_place_needs_https_and_both_parts_b289(self):
        with self.assertRaises(ValueError):
            manifest_builder.main(self.src, self.out, "1.2.3", "https://updates.example.test/desktop/", "", large_url="http://insecure.test/", large_out=self.root / "g")
        with self.assertRaises(ValueError):
            manifest_builder.main(self.src, self.out, "1.2.3", "https://updates.example.test/desktop/", "", large_url="https://ok.test/")
        self.assertFalse((self.out / "latest.json").exists())

    def test_only_too_large_installers_publishes_nothing_b203(self):
        with self.assertRaises(SystemExit):
            manifest_builder.main(self.src, self.out, "1.2.3", "https://updates.example.test/desktop/", "", max_bytes=1)
        self.assertFalse((self.out / "latest.json").exists())

    def test_github_limit_is_below_100_mib(self):
        self.assertLess(manifest_builder.MAX_BYTES, 100 * 1024 * 1024)
        self.assertGreater(manifest_builder.MAX_BYTES, 99 * 1024 * 1024)


if __name__ == "__main__":
    unittest.main()
