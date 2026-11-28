"""Tests voor de ARIA-voorbeelden van The Mule (B371). Draaien: python3 -m unittest tools/mule/test_mule.py"""
import json, sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import maak_data  # noqa: E402
import kaggle_train  # noqa: E402


def rij(rid, vraag, antwoord="Goed, ik help je.", taken=None, vervolg=False, **extra):
    return {"id": rid, "vraag": vraag, "vervolg": vervolg, "ideaal": {"antwoord": antwoord, "taken": taken or [], "onthouden": [], **extra}}


class Controles(unittest.TestCase):
    def setUp(self):
        self.tests = maak_data.testvragen()

    def test_testvragen_uit_alle_vier_de_sets(self):
        ids = {t["id"] for t in self.tests}
        self.assertTrue({"nl-verkoop", "w-prijs"} <= ids, "gewone ARIA-set")
        self.assertTrue(any(i.startswith("a") and i[1:].isdigit() for i in ids), "aparte ARIA-set")
        self.assertGreater(len(self.tests), 200)

    def test_weigert_foute_vorm_onbekende_agent_en_testvragen(self):
        goed = rij("x1", "Kun je uitleggen wat een retourpercentage is?")
        self.assertEqual(maak_data.controleer([goed], self.tests), [])
        fout = [
            rij("x2", "Schrijf een post", taken=[{"agent": "onbekend", "opdracht": "a", "resultaat": "b"}]),
            rij("x3", "Leg iets uit", antwoord=""),
            rij("x4", "Open iets", handeling={"soort": "betalen"}),
            rij("x1", "Dubbel id"),
            rij("x5", "Hoe ging de verkoop deze week?"),  # staat letterlijk in de gewone ARIA-set
        ]
        meldingen = "\n".join(maak_data.controleer([goed] + fout, self.tests))
        for verwacht in ["x2: taken", "x3: lege", "x4: onbekende handeling", "x1: ontbrekend of dubbel", "x5: lijkt op testvraag nl-verkoop"]:
            self.assertIn(verwacht, meldingen)

    def test_gesprek_blijft_bij_elkaar(self):
        g = maak_data.gesprekken([rij("a", "Eerste"), rij("b", "Vervolg", vervolg=True), rij("c", "Los")])
        self.assertEqual([[r["id"] for r in x] for x in g], [["a", "b"], ["c"]])



class Trainingsdata(unittest.TestCase):
    def test_vastgelegde_controlegetallen_horen_bij_de_data_in_de_repo(self):
        for naam in kaggle_train.DATA_SHA256:
            pad = Path(__file__).resolve().parent / "data" / naam
            self.assertEqual(kaggle_train.controleer(str(pad), naam), str(pad))

    def test_gewijzigde_data_stopt_de_training(self):
        import tempfile
        with tempfile.NamedTemporaryFile("w", suffix=".jsonl", delete=False) as f:
            f.write('{"id": "x"}\n')
        with self.assertRaises(SystemExit):
            kaggle_train.controleer(f.name, "train.jsonl")


if __name__ == "__main__":
    unittest.main()
