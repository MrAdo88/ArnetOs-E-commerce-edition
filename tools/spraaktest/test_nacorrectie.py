"""Tests voor nacorrectie.py: dezelfde gevallen als de Rust-test in spraakwoorden.rs (B371)."""

import unittest
from pathlib import Path

import nacorrectie as N


class Nacorrectie(unittest.TestCase):
    def test_gedeelde_gevallen(self):
        n = 0
        for regel in (Path(__file__).parent / "nacorrectie-gevallen.tsv").read_text(encoding="utf-8").splitlines():
            if not regel.strip() or regel.startswith("#"):
                continue
            tekst, woorden, verwacht = regel.split("\t")
            self.assertEqual(N.corrigeer(tekst, woorden.split(";")), verwacht, tekst)
            n += 1
        self.assertGreaterEqual(n, 10)

    def test_hint_zoals_de_kern(self):
        import importlib.util

        if importlib.util.find_spec("numpy") is None:
            self.skipTest("numpy ontbreekt (alleen nodig voor de meting)")
        import meet

        # Belangrijkste achteraan (whisper.cpp kort een te lange hint van voren in).
        self.assertEqual(meet.whisper_hint(["Kasteel Wonen", "Lumora lamp"]), "Woorden: Lumora lamp, Kasteel Wonen.")
        self.assertEqual(meet.whisper_hint([]), "")
        lang = meet.whisper_hint([f"Productnaam nummer {i}" for i in range(100)])
        self.assertLessEqual(len(lang), 280)
        self.assertTrue(lang.endswith("Productnaam nummer 0."))


if __name__ == "__main__":
    unittest.main()
