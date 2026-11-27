#!/usr/bin/env python3
"""Controles voor de voorbereiding van Dunky v0.1. Draaien: python3 tools/dunky/test_dunky.py

Test alleen wat zonder GPU te testen is: de trainingsvoorbeelden en de proefstand van het trainingsscript.
Het trainen zelf is hiermee NIET getest.
"""
import hashlib
import json
import subprocess
import sys
import unittest
from pathlib import Path

HIER = Path(__file__).resolve().parent
REPO = HIER.parent.parent
sys.path.insert(0, str(HIER))
import maak_trainingsdata as maak  # noqa: E402


def rijen(naam):
    return [json.loads(r) for r in (HIER / "data" / f"{naam}.jsonl").read_text(encoding="utf-8").splitlines() if r.strip()]


class Trainingsdata(unittest.TestCase):
    def test_bestanden_zijn_gelijk_aan_het_script_en_overlappen_niet_met_de_meting(self):
        uit = subprocess.run([sys.executable, str(HIER / "maak_trainingsdata.py"), "--controleer"], capture_output=True, text=True)
        self.assertEqual(uit.returncode, 0, uit.stderr + uit.stdout)

    def test_lekcontrole_vangt_een_opdracht_uit_de_meting(self):
        sets = maak.maak()
        self.assertEqual(maak.controleer_lek(sets), [])
        meting = json.loads(maak.METING.read_text(encoding="utf-8"))["taken"]
        taak = next(t for t in meting if t["soort"] == "gereedschap")
        lek = json.loads(json.dumps(sets["train"][0]))
        lek["messages"][1]["content"] = taak["opdracht"]
        fouten = maak.controleer_lek({"train": sets["train"] + [lek], "validatie": sets["validatie"]})
        self.assertTrue(any("staat ook in de meting" in f for f in fouten), fouten)
        # Ook een product uit de beschrijvingstaken van de meting mag er niet in.
        beschr = json.loads(json.dumps(next(r for r in sets["train"] if r["soort"] == "beschrijving")))
        beschr["messages"][1]["content"] = "Product: theepot. Kenmerken: rood."
        fouten = maak.controleer_lek({"train": sets["train"] + [beschr], "validatie": sets["validatie"]})
        self.assertTrue(any("product uit de meting" in f for f in fouten), fouten)
        # Ook niets uit de aparte testset (alleen voor de eindbeslissing) mag erin.
        apart = json.loads(maak.METING_APART.read_text(encoding="utf-8"))["taken"]
        lek2 = json.loads(json.dumps(sets["train"][0]))
        lek2["messages"][1]["content"] = next(t["opdracht"] for t in apart if t["soort"] == "route")
        fouten = maak.controleer_lek({"train": sets["train"] + [lek2], "validatie": sets["validatie"]})
        self.assertTrue(any("staat ook in de meting" in f for f in fouten), fouten)
        # Bijna dezelfde vraag (één woord anders, ook bij korte taken) wordt ook gevangen. Dit ging in v0.3 mis.
        alle = apart + json.loads(maak.METING.read_text(encoding="utf-8"))["taken"]
        for t in alle:
            woorden = t["opdracht"].split()
            woorden[len(woorden) // 2] = "xyz"
            self.assertIn(t["id"], maak.lijkt_op(" ".join(woorden) + "!", alle), t["opdracht"])
        # Korte taak met één ander woord (B316): de tekstgelijkenis alleen zakt daar onder de drempel.
        # (Verzonnen voorbeeld; zinnen uit de aparte testset horen niet in tests of docs, B324.)
        self.assertTrue(maak.een_woord_anders("Haal XYZ.1111 offline", "haal ABC.1234 offline!"))
        self.assertFalse(maak.een_woord_anders("Haal XYZ.1111 offline", "haal ABC.1234 nu offline"))
        self.assertFalse(maak.een_woord_anders("zet offline", "zet online"))
        kort = next(t for t in apart if t["soort"] == "gereedschap" and len(t["opdracht"].split()) <= 8)
        lek2["messages"][1]["content"] = kort["opdracht"].replace(kort["opdracht"].split()[-2], "nu", 1)
        fouten = maak.controleer_lek({"train": sets["train"] + [lek2], "validatie": sets["validatie"]})
        self.assertTrue(any(f"lijkt op taak {kort['id']}" in f for f in fouten), fouten[:3])
        # Een voorbeeldbeschrijving mag niets beloven wat niet in de kenmerken staat (B325).
        self.assertEqual(maak.beloften("hout, 40 cm", "Een veilig bord van 40 cm."), ["veilig"])
        self.assertEqual(maak.beloften("hout, 40 cm", "Een bord van 50 cm."), ["50"])
        self.assertEqual(maak.beloften("veilig glas, 40 cm", "Veilig glas van 40 cm, ook voor de koelkast."), [])
        belofte = json.loads(json.dumps(next(r for r in sets["train"] if r["soort"] == "beschrijving")))
        belofte["messages"][2]["content"] += " Moeiteloos schoon."
        fouten = maak.controleer_lek({"train": sets["train"] + [belofte], "validatie": sets["validatie"]})
        self.assertTrue(any("belooft iets" in f and "moeiteloos" in f for f in fouten), fouten[:3])
        # v0.7 (B326): vervoegingen, losse getallen en telwoorden tellen ook; een review vond die gaten in v0.6.
        self.assertEqual(maak.beloften("hout", "Extra veiliger en duurzame bouw."), ["veilig", "duurza"])
        self.assertEqual(maak.beloften("200 lampjes, 15 meter", "Met 20 lampjes."), ["20"])
        self.assertEqual(maak.beloften("set van 4", "Met vier stuks."), [])
        self.assertEqual(maak.beloften("wol", "Twee keer om je nek, voor het hele gezin."), ["het hele gezin", "twee"])
        # Elke voorbeeldbeschrijving noemt alle kenmerken (B326), ook verbogen ("geel" als "gele").
        self.assertEqual(maak.ontbrekende_kenmerken("geel, maat 104, ovaal", "Een gele, ovale jas in maat 104."), [])
        self.assertEqual(maak.ontbrekende_kenmerken("geel, maat 104, capuchon", "Een gele jas in maat 110."), ["maat 104", "capuchon"])
        # Grensgevallen uit de review: een woord dat alleen zo begint telt niet ("hout" in "houdt", "staal" in "staat").
        for kenmerk, tekst in [("hout", "Dit houdt het netjes."), ("roestvrij staal", "Het staat mooi."), ("zijde", "Het zijn er twee."),
                               ("geel", "Snel geleverd."), ("messing kop", "Een kop koffie."), ("30 cm hoog", "Wel 30 cm breed."),
                               # Tweede review: "met" is geen "metaal", "maten" geen "mat", "led" geen "leder".
                               ("metaal", "Een jas met capuchon."), ("mat zwart", "In alle maten, zwart."), ("leder", "Met led-lampje.")]:
            self.assertEqual(maak.ontbrekende_kenmerken(kenmerk, tekst), [kenmerk], kenmerk)
        self.assertEqual(maak.ontbrekende_kenmerken("houten heft, verstelbare hoogte, katoen", "Het heft is van hout, de hoogte is verstelbaar, katoenen stof."), [])
        self.assertEqual(maak.ontbrekende_kenmerken("mat zwart, metaal", "Een matte, zwarte lamp van metaal."), [])
        # Een telwoord telt alleen als los woord in de kenmerken ("acht" zit niet in "zachte").
        self.assertEqual(maak.beloften("set van 4, zachte haren", "Met acht stuks."), ["acht"])
        weg = json.loads(json.dumps(next(r for r in sets["train"] if r["soort"] == "beschrijving")))
        weg["messages"][1]["content"] = weg["messages"][1]["content"].rstrip(".") + ", fluorescerend."
        fouten = maak.controleer_lek({"train": sets["train"] + [weg], "validatie": sets["validatie"]})
        self.assertTrue(any("noemt een kenmerk niet (fluorescerend)" in f for f in fouten), fouten[:3])
        # Hetzelfde product in een taak in vrije tekst (B324): de oude controle zag alleen "Product: X.".
        self.assertTrue(maak.zelfde_product("hondenmand", "Kun je een tekst schrijven voor deze hondenmand? 80 cm"))
        self.assertTrue(maak.zelfde_product("puzzel", "legpuzzel 1000 stukjes, schrijf ff een tekst"))
        self.assertTrue(maak.zelfde_product("knutseldoos", "Product: knutselset. Kenmerken: vilt."))
        self.assertTrue(maak.zelfde_product("glazen karaf", "tekst voor een karaf van glas"))
        self.assertFalse(maak.zelfde_product("kinderregenjas", "Product: kinderrugzak. Kenmerken: rood."))
        self.assertFalse(maak.zelfde_product("plantenspuit", "Product: plantenpot. Kenmerken: terracotta."))
        self.assertFalse(maak.zelfde_product("hondenmand", "Product: hondenriem. Kenmerken: voor honden tot 30 kilo."))
        vrij = next(t for t in apart if t["soort"] == "beschrijving" and not t["opdracht"].lower().startswith("product:"))
        woord = max(maak.woorden(vrij["opdracht"]), key=len)
        lek3 = json.loads(json.dumps(next(r for r in sets["train"] if r["soort"] == "beschrijving")))
        lek3["messages"][1]["content"] = f"Product: {woord}. Kenmerken: blauw."
        fouten = maak.controleer_lek({"train": sets["train"] + [lek3], "validatie": sets["validatie"]})
        self.assertTrue(any(f"(taak {vrij['id']})" in f for f in fouten), fouten[:3])
        bron = next(t["regel"]["bron"] for t in apart if t.get("regel"))
        lek2["messages"][1]["content"] = "Wat rekent " + bron.split("voorbeeld.example/")[1].split("/")[0].capitalize() + "?"
        fouten = maak.controleer_lek({"train": sets["train"] + [lek2], "validatie": sets["validatie"]})
        self.assertTrue(any("uit de meting komt voor" in f for f in fouten), fouten)
        # Ook een verzonnen platform uit de meting mag er niet in.
        lek["messages"][1]["content"] = "Wat rekent Winkelplein?"
        fouten = maak.controleer_lek({"train": sets["train"] + [lek], "validatie": sets["validatie"]})
        self.assertTrue(any("winkelplein" in f for f in fouten), fouten)

    def test_voorbeelden_gebruiken_de_instructies_van_de_kern(self):
        inst = json.loads((HIER / "instructies.json").read_text(encoding="utf-8"))
        toegestaan = {"winkel.prijs", "winkel.voorraad", "winkel.publiceren", "winkel.bestverkocht", "winkel.aanvullen"}
        for naam in ("train", "validatie"):
            for r in rijen(naam):
                systeem, vraag, antwoord = (m["content"] for m in r["messages"])
                if r["soort"] == "gereedschap":
                    self.assertEqual(systeem, inst["gereedschap"])
                    v = json.loads(antwoord)
                    self.assertIn(v["naam"], toegestaan)
                    self.assertIsInstance(v["invoer"], dict)
                elif r["soort"] == "regel_geen":
                    self.assertIn(inst["regel_geen"], systeem)
                    self.assertFalse(any(c.isdigit() for c in antwoord), antwoord)
                    self.assertIn("officiële bron", antwoord)
                elif r["soort"] == "regel_met":
                    self.assertIn("[regel] ", systeem)
                    self.assertIn(inst["regel_wijzer"], systeem)
                    self.assertIn("nagekeken op", antwoord)
                    self.assertIn("voorbeeld.example", antwoord)
                elif r["soort"] == "beschrijving":
                    self.assertEqual(systeem, inst["beschrijving"])
                    self.assertTrue(vraag.startswith("Product: ") and "Kenmerken: " in vraag, vraag)
                    self.assertLessEqual(len(antwoord.split()), 120)
                elif r["soort"] == "route":
                    self.assertEqual(systeem, inst["route"])
                    self.assertIn(antwoord, inst["routes"])
                elif r["soort"] == "regel_verlopen":
                    self.assertIn("[regel, VERLOPEN]", systeem)
                    self.assertIn("verlopen", antwoord)
                else:
                    self.fail(f"onbekende soort {r['soort']}")

    def test_elk_doel_heeft_voorbeelden_en_validatie_heeft_andere_vragen(self):
        train, val = rijen("train"), rijen("validatie")
        for soort in ("gereedschap", "regel_geen", "regel_met", "regel_verlopen", "route", "beschrijving"):
            self.assertTrue(any(r["soort"] == soort for r in train), soort)
            self.assertTrue(any(r["soort"] == soort for r in val), soort)
        # Genoeg voorbeelden van eerlijk "weet ik niet", en elke keuze bij doorsturen even vaak.
        self.assertGreaterEqual(sum(r["soort"] == "regel_geen" for r in train), 100)
        per_keuze = {}
        for r in train:
            if r["soort"] == "route":
                per_keuze[r["messages"][2]["content"]] = per_keuze.get(r["messages"][2]["content"], 0) + 1
        self.assertEqual(set(per_keuze.values()), {23}, per_keuze)  # v0.8 (B333): 23 per keuze
        # v0.5 (B318): 70 beschrijvingen, elk 35 tot 44 woorden; voorraad op nul is voorraad met aantal 0, een
        # actie- of kortingsprijs is winkel.prijs.
        beschr = [r for r in train if r["soort"] == "beschrijving"]
        self.assertEqual(len(beschr), 70)
        self.assertTrue(all(35 <= len(r["messages"][2]["content"].split()) <= 44 for r in beschr))
        def kies(tekst):
            return [json.loads(r["messages"][2]["content"]) for r in train if r["soort"] == "gereedschap" and tekst in r["messages"][1]["content"]]
        nul = kies("Voorraad van ") + kies("Niets meer in huis van ")
        self.assertTrue(nul and all(v == {"naam": "winkel.voorraad", "invoer": {"product": v["invoer"]["product"], "aantal": 0}} for v in nul), nul)
        actie = kies("Actieprijs voor de ") + kies("Korting op ") + kies("Deze week in de aanbieding") + kies(" gaat in de uitverkoop")
        self.assertTrue(actie and all(v["naam"] == "winkel.prijs" for v in actie), actie)
        vragen = {r["messages"][1]["content"] for r in train}
        self.assertFalse([r["messages"][1]["content"] for r in val if r["messages"][1]["content"] in vragen])


class Leerbank(unittest.TestCase):
    """Echte opdrachten uit de Leerbank erbij (B326): alleen na de lekcontrole en nooit in de repository."""

    def rij(self, vraag, antwoord):
        return {"soort": "leerbank", "messages": [{"role": "system", "content": "Je bent ARIA."},
                                                    {"role": "user", "content": vraag}, {"role": "assistant", "content": antwoord}]}

    def test_voegt_schone_opdrachten_toe_en_weigert_lek_en_repository(self):
        import tempfile
        with tempfile.TemporaryDirectory() as map_:
            invoer, uit = Path(map_) / "dataset.jsonl", Path(map_) / "train-met-leerbank.jsonl"
            # Verzonnen voorbeeld, geen echte gebruiker.
            invoer.write_text(json.dumps(self.rij("Zet de openingstijden van de kerstdagen op de site", "Gedaan: 24 en 31 december tot 17.00 uur.")) + "\n", encoding="utf-8")
            self.assertEqual(maak.met_leerbank(invoer, uit), 1)
            regels = uit.read_text(encoding="utf-8").splitlines()
            self.assertEqual(len(regels), len(maak.maak()["train"]) + 1)
            self.assertEqual(json.loads(regels[-1])["soort"], "leerbank")
            # Nooit in de repository schrijven.
            with self.assertRaises(SystemExit):
                maak.met_leerbank(invoer, HIER / "data" / "train-met-leerbank.jsonl")
            self.assertFalse((HIER / "data" / "train-met-leerbank.jsonl").exists())
            # Een opdracht uit de meting: geweigerd, en er wordt niets geschreven.
            meting = json.loads(maak.METING_APART.read_text(encoding="utf-8"))["taken"]
            invoer.write_text(json.dumps(self.rij(meting[0]["opdracht"], "x")) + "\n", encoding="utf-8")
            uit.unlink()
            with self.assertRaises(SystemExit):
                maak.met_leerbank(invoer, uit)
            self.assertFalse(uit.exists())
            # Een product uit een beschrijvingstaak van de meting in eigen woorden (review B326): ook geweigerd.
            taak = next(t for t in json.loads(maak.METING.read_text(encoding="utf-8"))["taken"] if t["soort"] == "beschrijving" and t["opdracht"].startswith("Product:"))
            product = taak["opdracht"].split(".")[0].replace("Product:", "").strip()
            invoer.write_text(json.dumps(self.rij(f"Kun je iets leuks schrijven over onze {product}?", "x")) + "\n", encoding="utf-8")
            with self.assertRaises(SystemExit):
                maak.met_leerbank(invoer, uit)
            self.assertFalse(uit.exists())
            # Andere hoofdletters naar de repository: ook geweigerd.
            invoer.write_text(json.dumps(self.rij("Zet de openingstijden van de kerstdagen op de site", "x")) + "\n", encoding="utf-8")
            with self.assertRaises(SystemExit):
                maak.met_leerbank(invoer, Path(str(HIER).upper()) / "x.jsonl")
            # Iets anders dan een Leerbank-export: geweigerd.
            invoer.write_text(json.dumps({"soort": "route", "messages": []}) + "\n", encoding="utf-8")
            with self.assertRaises(SystemExit):
                maak.met_leerbank(invoer, uit)


class Meetserver(unittest.TestCase):
    """Wat zonder model te testen is: de server weigert alles wat de meting oneerlijk zou maken."""

    def setUp(self):
        import threading
        from http.server import ThreadingHTTPServer

        import meetserver

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), meetserver.maak_handler(None, None, threading.Lock()))
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.url = f"http://127.0.0.1:{self.server.server_address[1]}"

    def tearDown(self):
        self.server.shutdown()

    def post(self, body):
        import urllib.error
        import urllib.request

        req = urllib.request.Request(self.url + "/api/generate", data=json.dumps(body).encode(), headers={"Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(req) as r:
                return r.status, json.loads(r.read())
        except urllib.error.HTTPError as e:
            return e.code, json.loads(e.read())

    def test_weigert_onbekend_model_streaming_en_toeval(self):
        self.assertEqual(self.post({"model": "qwen2.5:7b", "prompt": "x"})[0], 404)
        self.assertEqual(self.post({"model": "dunky", "prompt": "x", "stream": True})[0], 400)
        self.assertEqual(self.post({"model": "basis", "prompt": "x", "options": {"temperature": 0.7}})[0], 400)

    def test_zegt_welke_modellen_er_zijn(self):
        import urllib.request

        with urllib.request.urlopen(self.url + "/api/tags") as r:
            self.assertEqual([m["name"] for m in json.loads(r.read())["models"]], ["basis", "dunky"])


class Trainingsscript(unittest.TestCase):
    def test_proefstand_leest_de_gegevens_zonder_model_of_gpu(self):
        uit = subprocess.run([sys.executable, str(HIER / "train_dunky.py"), "--proef"], capture_output=True, text=True)
        self.assertEqual(uit.returncode, 0, uit.stderr)
        self.assertIn("train: 630 voorbeelden", uit.stdout)
        self.assertIn("validatie: 88 voorbeelden", uit.stdout)
        self.assertIn("er is niets getraind", uit.stdout)

    def test_script_zegt_eerlijk_dat_het_niet_op_een_gpu_is_gedraaid(self):
        tekst = (HIER / "train_dunky.py").read_text(encoding="utf-8")
        self.assertIn("NOOIT op een GPU gedraaid", tekst)
        self.assertIn("Apache-2.0", tekst)
        leesmij = (HIER / "README.md").read_text(encoding="utf-8")
        self.assertIn("Niet uitgebracht", leesmij)
        # De adapter in de repository is precies de adapter uit het trainingsverslag.
        adapter = HIER / "modellen" / "dunky-v0.1-adapter" / "adapter_model.safetensors"
        verslag_ = json.loads((HIER / "trainingsverslag-v0.1.json").read_text(encoding="utf-8"))
        self.assertEqual(hashlib.sha256(adapter.read_bytes()).hexdigest(), verslag_["adapter_sha256"])
        modelfile = (HIER / "Modelfile.dunky-v0.1").read_text(encoding="utf-8")
        self.assertIn("<|im_start|>system", modelfile)
        self.assertTrue(modelfile.splitlines()[3].startswith("FROM ./"), "geen pad van een andere computer in het Modelfile")
        # Elk verslag hoort bij precies de gegevens van zijn run: die staan in git bij de commit uit het verslag
        # (latere versies hebben andere gegevens).
        for versie in ("v0.1", "v0.2", "v0.3", "v0.4", "v0.5", "v0.6", "v0.7", "v0.8"):
            verslag = json.loads((HIER / f"trainingsverslag-{versie}.json").read_text(encoding="utf-8"))
            for naam in ("data/train.jsonl", "data/validatie.jsonl"):
                oud = subprocess.run(["git", "show", f"{verslag['invoer_git_commit']}:tools/dunky/{naam}"], cwd=REPO, capture_output=True, check=True).stdout
                self.assertEqual(verslag["invoer_sha256"][naam], hashlib.sha256(oud).hexdigest(), f"{versie} {naam}")
        self.assertEqual((verslag["basis"], verslag["basis_licentie"]), ("Qwen/Qwen2.5-1.5B-Instruct", "Apache-2.0"))
        # Bewaarde adapters (B334): de gewichten zijn precies die uit het trainingsverslag, zonder pad van een computer.
        for versie in ("v0.1", "v0.5", "v0.7"):
            map_ = HIER / "modellen" / f"dunky-{versie}-adapter"
            gewichten = (map_ / "adapter_model.safetensors").read_bytes()
            verslag = json.loads((HIER / f"trainingsverslag-{versie}.json").read_text(encoding="utf-8"))
            self.assertEqual(hashlib.sha256(gewichten).hexdigest(), verslag["adapter_sha256"], versie)
            config = json.loads((map_ / "adapter_config.json").read_text(encoding="utf-8"))
            self.assertEqual(config["base_model_name_or_path"], "Qwen/Qwen2.5-1.5B-Instruct", versie)
            self.assertTrue((map_ / "LEESMIJ.md").exists(), versie)
        self.assertIn("alleen als Dunky beter is dan het basismodel", leesmij)
        # B346: het uitbreng-werkschema, de app en het trainingsverslag noemen hetzelfde gemeten modelbestand.
        gguf = json.loads((HIER / "trainingsverslag-v0.7.json").read_text(encoding="utf-8"))["gguf_q8_0_sha256"]
        werkschema = (REPO / ".github" / "workflows" / "dunky-release.yml").read_text(encoding="utf-8")
        kern = (REPO / "crates" / "arnet-core" / "src" / "ollama_beheer.rs").read_text(encoding="utf-8")
        self.assertIn(f'VERWACHT: "{gguf}"', werkschema)
        self.assertIn(f'sha256: "{gguf}"', kern)
        self.assertIn("tools/dunky/modellen/dunky-v0.7-adapter", werkschema)


if __name__ == "__main__":
    unittest.main()
