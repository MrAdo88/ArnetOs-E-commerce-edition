"""Tests voor wer.py: `python3 -m unittest discover -s tools/spraaktest` (alleen standaardbibliotheek)."""

import array
import math
import random
import unittest
from pathlib import Path

import wer as W


def opname(seconds: float, ruis: float, toon: tuple[float, float] | None = None, amp: float = 8000.0) -> array.array:
    rng = random.Random(356)
    out = array.array("h")
    for i in range(int(seconds * 16000)):
        t = i / 16000
        s = rng.uniform(-1, 1) * ruis
        if toon and toon[0] <= t < toon[1]:
            s += math.sin(2 * math.pi * 180 * t) * amp
        out.append(max(-32768, min(32767, int(s))))
    return out


class Normaliseren(unittest.TestCase):
    def test_hoofdletters_leestekens_en_tekens(self):
        self.assertEqual(W.normalize("Zet de prijs op €39,95!"), ["zet", "de", "prijs", "op", "euro", "39,95"])
        self.assertEqual(W.normalize("Geef 10% korting."), ["geef", "10", "procent", "korting"])
        self.assertEqual(W.normalize("Oké, TS-1042 om 9:00."), ["oke", "ts", "1042", "om", "9,00"])
        self.assertEqual(W.normalize("tweeënveertig"), ["tweeenveertig"])


class Woordfouten(unittest.TestCase):
    def test_afstand(self):
        self.assertEqual(W.edit_distance("a b c".split(), "a b c".split()), 0)
        self.assertEqual(W.edit_distance("a b c".split(), "a x c".split()), 1)
        self.assertEqual(W.edit_distance("a b c".split(), "a c".split()), 1)
        self.assertEqual(W.edit_distance("a b".split(), "a b c d".split()), 2)

    def test_beste_referentie_telt(self):
        refs = ["Geef tien procent korting.", "Geef 10% korting."]
        self.assertEqual(W.best_errors(refs, "geef 10 procent korting"), (0, 4))
        self.assertEqual(W.best_errors(refs, ""), (4, 4))
        self.assertEqual(W.wer([(1, 4), (0, 6)]), 0.1)


class Filter(unittest.TestCase):
    def test_spraak_tegen_stilte_en_ruis(self):
        self.assertTrue(W.has_clear_speech(opname(1.5, 100, (0.6, 0.9))))
        self.assertFalse(W.has_clear_speech(opname(1.5, 100)))
        self.assertFalse(W.has_clear_speech(opname(1.5, 6000)))
        self.assertFalse(W.has_clear_speech(opname(1.5, 100, (0.6, 0.66))))
        # Drie losse tikken van 60 ms tellen niet als spraak (geen 0,1 s aaneengesloten).
        tikken = opname(1.5, 100, (0.3, 0.36))
        for a, b in [(0.6, 0.66), (0.9, 0.96)]:
            for i, s in enumerate(opname(1.5, 0, (a, b))):
                tikken[i] = max(-32768, min(32767, tikken[i] + s))
        self.assertFalse(W.has_clear_speech(tikken))

    def test_kort_antwoord_oud_altijd_weg_nieuw_alleen_zonder_spraak(self):
        spraak, ruis = opname(1.5, 100, (0.6, 0.9)), opname(1.5, 3000)
        for kort in ["Ja.", "Oké.", "Dank je."]:
            self.assertTrue(W.old_rejects(kort))
            self.assertFalse(W.new_rejects(kort, spraak))
            self.assertTrue(W.new_rejects(kort, ruis))
        self.assertTrue(W.new_rejects("Ondertiteling TV Gelderland 2021", spraak))
        self.assertFalse(W.new_rejects("Nee.", ruis))

    def test_filterlijst_gelijk_aan_de_kern(self):
        rs = (Path(__file__).resolve().parents[2] / "crates/arnet-core/src/spraak.rs").read_text(encoding="utf-8")
        for woord in W.SHORT_FILLERS + W.HALLUCINATIONS:
            self.assertIn(f'"{woord}"', rs, woord)

    def test_voorbereiden_zoals_de_app(self):
        self.assertIsNone(W.prepare(opname(1.0, 20)))
        zacht = W.prepare(opname(1.0, 0, (0, 1), 1500))
        self.assertAlmostEqual(max(abs(s) for s in zacht), 12000, delta=60)


if __name__ == "__main__":
    unittest.main()
