#!/usr/bin/env python3
"""Controles voor de export van de leerbank (B302). Draaien: python3 tools/leerbank/test_export.py"""
import csv
import io
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HIER = Path(__file__).resolve().parent
sys.path.insert(0, str(HIER))
import export  # noqa: E402

LOKAAL = [{"aanbieder": "ollama", "model": "qwen2.5:7b", "uitkomst": "ok"}]


def rij(sleutel, soort="voorbeeld", oordeel=1, stappen=None, **inhoud):
    basis = {"soort": soort, "vraag": "Schrijf een productbeschrijving voor de blauwe winterjas", "omschrijving": "Kort en vriendelijk",
             "resultaat": "Een warme blauwe winterjas.", "stappen": LOKAAL if stappen is None else stappen}
    basis.update(inhoud)
    if soort == "vraag":
        basis.pop("stappen")
        basis.pop("resultaat")
    return {"sleutel": sleutel, "soort": soort, "inhoud": basis, "oordeel": oordeel}


class Export(unittest.TestCase):
    def test_alleen_goed_beoordeelde_lokale_voorbeelden_gaan_in_de_dataset(self):
        rijen = [
            rij("a" * 32),
            rij("b" * 32, vraag="Hoeveel kost verzending naar België?", stappen=[{"aanbieder": "anthropic", "model": "x"}]),
            rij("c" * 32, vraag="Maak een kortingsactie voor de zomer", oordeel=-1),
            rij("d" * 32, vraag="Wat is de levertijd?", oordeel=None),
            rij("e" * 32, vraag="Schrijf een nieuwsbrief", soort="vraag"),
            rij("f" * 32, vraag="Vat de week samen", resultaat=""),
            rij("g" * 32, vraag="Welke stap is dit", stappen=[{"aanbieder": "", "model": ""}]),
        ]
        uit = export.maak(rijen, [])
        self.assertEqual(len(uit["dataset"]), 1)
        gesprek = uit["dataset"][0]["messages"]
        self.assertEqual([m["role"] for m in gesprek], ["system", "user", "assistant"])
        self.assertIn("blauwe winterjas", gesprek[1]["content"])
        self.assertEqual(gesprek[2]["content"], "Een warme blauwe winterjas.")
        t = uit["telling"]
        # Online AI en "geen model bekend" gaan niet mee; geen oordeel of "niet goed" ook niet; zonder resultaat niet.
        self.assertEqual((t["niet_lokaal"], t["geen_goed_oordeel"], t["geen_resultaat"]), (2, 2, 1))
        # Elke vraag (ook van online AI of zonder antwoord) kan wel een kandidaat voor de vragenronde zijn.
        self.assertEqual(len(uit["vragen"]), 7)
        self.assertTrue(all(v["verwacht"] == "" and v["moet"] == [] and v["cat"] == "L" for v in uit["vragen"]))

    def test_bij_twijfel_niet_en_geen_dubbele_vragen(self):
        bestaand = [{"vraag": "Wat kost de wollen plaid?", "variant": "Wat is de prijs van de plaid in oker?"}]
        rijen = [
            rij("a" * 32, vraag="Wat kost de wollen plaid?"),
            rij("b" * 32, vraag="wat kost de wollen plaid"),
            rij("c" * 32, vraag="Stuur dit t.a.v. de boekhouder"),
            rij("d" * 32, vraag="Mail jan@voorbeeld.nl"),
            {"sleutel": "e" * 32, "soort": "voorbeeld", "inhoud": None, "oordeel": 1},
        ]
        uit = export.maak(rijen, bestaand, ["Schrijf een korte productbeschrijving voor een linnen kussen"])
        t = uit["telling"]
        self.assertEqual((t["dubbel"], t["twijfel"], t["leeg"], t["vragen"]), (2, 2, 1, 0))
        # Een vraag uit de vragenronde gaat ook niet in de dataset (anders trainen we op de meting);
        # een twijfelachtige bijdrage gaat nergens in.
        self.assertEqual(uit["dataset"], [])
        self.assertEqual(t["in_meting"], 2)
        # Hetzelfde voor een opdracht uit de modelmeting, en twee gelijke bijdragen geven één gesprek.
        uit = export.maak([rij("h" * 32, vraag="Schrijf een korte productbeschrijving voor een linnen kussen"), rij("i" * 32), rij("j" * 32)],
                          [], ["Schrijf een korte productbeschrijving voor een linnen kussen"])
        self.assertEqual((uit["telling"]["in_meting"], len(uit["dataset"])), (1, 1))

    def test_csv_download_van_supabase_en_de_echte_vragenlijst(self):
        buf = io.StringIO()
        w = csv.DictWriter(buf, fieldnames=["id", "eigenaar", "sleutel", "app_versie", "soort", "inhoud", "oordeel", "aangemaakt"])
        w.writeheader()
        w.writerow({"id": "1", "eigenaar": "u", "sleutel": "a" * 32, "app_versie": "0.24.40", "soort": "voorbeeld",
                    "inhoud": json.dumps(rij("a" * 32)["inhoud"]), "oordeel": "1", "aangemaakt": "2026-11-25"})
        w.writerow({"id": "2", "eigenaar": "u", "sleutel": "b" * 32, "app_versie": "0.24.40", "soort": "vraag",
                    "inhoud": json.dumps({"soort": "vraag", "vraag": "Wat kost de wollen plaid?"}), "oordeel": "", "aangemaakt": "2026-11-25"})
        with tempfile.TemporaryDirectory() as d:
            bron = Path(d) / "leerbank.csv"
            bron.write_text(buf.getvalue(), encoding="utf-8")
            uit = subprocess.run([sys.executable, str(HIER / "export.py"), str(bron), str(Path(d) / "uit")], capture_output=True, text=True)
            self.assertEqual(uit.returncode, 0, uit.stderr)
            self.assertIn("Er is niets verstuurd en niets getraind", uit.stdout)
            vragen = json.loads((Path(d) / "uit" / "vragen-kandidaten.json").read_text(encoding="utf-8"))
            dataset = (Path(d) / "uit" / "dataset.jsonl").read_text(encoding="utf-8").splitlines()
        # De plaid staat al in de echte vragenlijst; de winterjas is nieuw.
        self.assertEqual([v["vraag"] for v in vragen], ["Schrijf een productbeschrijving voor de blauwe winterjas"])
        self.assertEqual(len(dataset), 1)
        self.assertEqual(json.loads(dataset[0])["soort"], "leerbank")

    def test_dit_script_gebruikt_geen_netwerk(self):
        bron = (HIER / "export.py").read_text(encoding="utf-8")
        for verboden in ["urllib", "requests", "http.client", "socket", "supabase.co", "service_role"]:
            self.assertNotIn(verboden, bron)


if __name__ == "__main__":
    unittest.main()
