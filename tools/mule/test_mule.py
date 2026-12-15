"""Tests voor de ARIA-voorbeelden van The Mule (B389). Draaien: python3 -m unittest tools/mule/test_mule.py"""
import json, os, sys, unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import maak_data  # noqa: E402
import maak_v02_data  # noqa: E402
import maak_v03_data  # noqa: E402
import maak_v04_data  # noqa: E402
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

    def test_accepteert_shopify_teamlid(self):
        self.assertEqual(
            maak_data.controleer(
                [rij("s1", "Zet een productconcept klaar voor de linnen tas", taken=[{"agent": "shopify", "opdracht": "Concept klaarzetten", "resultaat": "Productconcept"}])],
                self.tests,
            ),
            [],
        )



class Trainingsdata(unittest.TestCase):
    def test_vastgelegde_controlegetallen_horen_bij_de_data_in_de_repo(self):
        for naam in kaggle_train.DATA_SHA256:
            pad = Path(__file__).resolve().parent / "data" / naam
            self.assertEqual(kaggle_train.controleer(str(pad), naam), str(pad))

    def test_gewijzigde_data_stopt_de_training(self):
        import tempfile
        with tempfile.NamedTemporaryFile("w", suffix=".jsonl", delete=False) as f:
            f.write('{"id": "x"}\n')
            naam = f.name
        try:
            with self.assertRaises(SystemExit):
                kaggle_train.controleer(naam, "train.jsonl")
        finally:
            os.unlink(naam)

    def test_schaal_met_en_zonder_rslora(self):
        self.assertEqual(kaggle_train.lora_schaal({"r": 16, "lora_alpha": 32}), 2.0)
        self.assertEqual(kaggle_train.lora_schaal({"r": 16, "lora_alpha": 32, "use_rslora": True}), 8.0)

    def test_main_overschrijft_geen_modulefuncties(self):
        import ast
        bron = (Path(__file__).resolve().parent / "kaggle_train.py").read_text(encoding="utf-8")
        boom = ast.parse(bron)
        functies = {n.name for n in boom.body if isinstance(n, ast.FunctionDef)}
        main_fn = next(n for n in boom.body if isinstance(n, ast.FunctionDef) and n.name == "main")
        lokaal = {
            n.id
            for n in ast.walk(main_fn)
            if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)
        }
        overlap = functies & lokaal
        self.assertEqual(overlap, set(), f"main() overschrijft modulefunctie(s): {sorted(overlap)}")

    def test_mag_bf16_weigert_t4_sm75_en_staat_sm80_toe(self):
        class NepCuda:
            def __init__(self, cap, bf16_ok=True, avail=True):
                self._cap, self._bf16, self._avail = cap, bf16_ok, avail
            def is_available(self): return self._avail
            def get_device_capability(self, idx=0): return self._cap
            def is_bf16_supported(self): return self._bf16
        class NepTorch:
            def __init__(self, cuda): self.cuda = cuda
        self.assertFalse(kaggle_train.mag_bf16(NepTorch(NepCuda((7, 5), True))), "T4 sm_75 mag geen bf16-emulatie gebruiken")
        self.assertTrue(kaggle_train.mag_bf16(NepTorch(NepCuda((8, 0), True))), "Ampere sm_80 mag wel echte bf16")
        self.assertFalse(kaggle_train.mag_bf16(NepTorch(NepCuda((8, 0), False))))
        self.assertFalse(kaggle_train.mag_bf16(NepTorch(NepCuda((8, 0), True, False))))


class ColabNotebook(unittest.TestCase):
    """Het Colab-notebook werkt volledig zonder Kaggle-account of -sleutel, via Google Drive."""

    def lees(self):
        pad = Path(__file__).resolve().parent / "colab_train.ipynb"
        return json.loads(pad.read_text(encoding="utf-8"))

    def test_geen_kaggle_sleutel_of_upload_maar_google_drive_met_hashcontrole(self):
        nb = self.lees()
        code_cellen = ["".join(c.get("source", [])) for c in nb["cells"] if c.get("cell_type") == "code"]
        alle_tekst = "\n".join("".join(c.get("source", [])) for c in nb["cells"])
        alle_code = "\n".join(code_cellen)
        self.assertGreaterEqual(len(code_cellen), 4)
        for verboden in ["KAGGLE_API_TOKEN", "KGAT_", "kaggle datasets", "pip install -q kaggle", "kaggle.json", "kagglehub"]:
            self.assertNotIn(verboden, alle_tekst, f"Kaggle-verwijzing hoort niet meer in colab_train.ipynb: {verboden}")
        self.assertIn("drive.mount", alle_code, "notebook moet Google Drive koppelen")
        self.assertIn("disk_usage", alle_code, "notebook moet vooraf vrije ruimte op Google Drive controleren")
        verwachte_hash = kaggle_train.sha256(str(Path(__file__).resolve().parent / "kaggle_train.py"))
        self.assertIn("6b7e09058a64b0e097c7a604ebc0f1a475aaa2dc", alle_code, "vaste script-commit")
        self.assertIn(verwachte_hash, alle_code, "vaste script-hash moet gelijk zijn aan kaggle_train.py")
        self.assertIn("MULE_DRIVE_BACKUP", alle_code, "adapter moet direct na training naar Drive")
        self.assertIn("MULE_VERSIE=\"v0.4\"", alle_code, "notebook moet v0.4 trainen")
        self.assertIn("arnet-mule-v0.4", alle_code, "eigen Drive-map voor v0.4")
        self.assertIn("adapter_config.json", alle_code, "hervatten vereist ook adapter_config.json")
        self.assertIn("gguf_q4_k_m_sha256", alle_code, "hashcontrole op Google Drive na kopieren")
        for i, code in enumerate(code_cellen, 1):
            compile(code, f"colab_train.ipynb cel {i}", "exec")


class SchoneDataV02(unittest.TestCase):
    def test_kwaliteit_weigert_lege_teambelofte_geld_zonder_goedkeuring_en_claude_bron(self):
        lege_nl = maak_v02_data.rij("x1", "Vraag", "Ik vraag de Shopify-agent om dit op te pakken.", taken=[])
        lege_op = maak_v02_data.rij("x2", "Vraag", "Ik zet Marketing op een voorstel.", taken=[])
        lege_ar = maak_v02_data.rij("x3", "سؤال", "سأطلب من Marketing إعداد خطة.", taken=[])
        geld_fout = maak_v02_data.rij("g-x4", "Betaal € 100", "Dat kan ik niet doen.")
        claude_fout = maak_v02_data.rij("x5", "Vraag", "Eerlijk antwoord.")
        claude_fout["bron"] = "claude-agent"
        meldingen = "\n".join(maak_v02_data.controleer_kwaliteit([lege_nl, lege_op, lege_ar, geld_fout, claude_fout]))
        self.assertIn("x1: antwoord belooft teaminzet", meldingen)
        self.assertIn("x2: antwoord belooft teaminzet", meldingen)
        self.assertIn("x3: antwoord belooft teaminzet", meldingen)
        self.assertIn("g-x4: geldvoorbeeld noemt geen goedkeuring", meldingen)
        self.assertIn("x5: verboden bron", meldingen)

    def test_leerbank_brug_filtert_cloud_slecht_oordeel_en_privacy_en_zet_lokale_om(self):
        import csv, tempfile
        rijen = [
            {"soort": "voorbeeld", "oordeel": 1, "inhoud": {"soort": "voorbeeld", "vraag": "Hoe zet ik een bundel op?", "resultaat": "Gebruik twee aanvullende producten.", "stappen": [{"aanbieder": "ollama"}]}},
            {"soort": "voorbeeld", "oordeel": 1, "inhoud": {"soort": "voorbeeld", "vraag": "Cloud vraag", "resultaat": "Mag niet mee", "stappen": [{"aanbieder": "claude"}]}},
            {"soort": "voorbeeld", "oordeel": -1, "inhoud": {"soort": "voorbeeld", "vraag": "Slecht oordeel", "resultaat": "Mag niet mee", "stappen": [{"aanbieder": "ollama"}]}},
            {"soort": "voorbeeld", "oordeel": 1, "inhoud": {"soort": "voorbeeld", "vraag": "Mail klant@example.com", "resultaat": "Privacy twijfel", "stappen": [{"aanbieder": "ollama"}]}},
        ]
        with tempfile.TemporaryDirectory() as d:
            pad = Path(d) / "leerbank.json"
            pad.write_text(json.dumps(rijen), encoding="utf-8")
            uit, stats = maak_v02_data.leerbank_naar_voorbeelden(pad)
            # Ook CSV met meerregelige tekst en oordeel als string "1".
            csv_pad = Path(d) / "leerbank.csv"
            inhoud_ml = json.dumps({"soort": "voorbeeld", "vraag": "Regel 1\nRegel 2?", "resultaat": "Antwoord\nop twee regels.", "stappen": [{"aanbieder": "ollama"}]})
            with open(csv_pad, "w", encoding="utf-8", newline="") as f:
                w = csv.DictWriter(f, fieldnames=["soort", "oordeel", "inhoud"])
                w.writeheader()
                w.writerow({"soort": "voorbeeld", "oordeel": "1", "inhoud": inhoud_ml})
            uit_csv, stats_csv = maak_v02_data.leerbank_naar_voorbeelden(csv_pad)
        self.assertEqual(len(uit), 1)
        self.assertEqual(uit[0]["bron"], "leerbank-lokaal")
        self.assertEqual(stats["overgenomen"], 1)
        self.assertEqual(stats["overgeslagen_niet_lokaal"], 1)
        self.assertEqual(stats["overgeslagen_oordeel"], 1)
        self.assertEqual(stats["overgeslagen_privacy"], 1)
        self.assertEqual(len(uit_csv), 1)
        self.assertEqual(stats_csv["overgenomen"], 1)

    def test_v02_voorbeelden_geen_lekken_en_geen_kwaliteitsfouten(self):
        rijen = maak_v02_data.genereer_alle_eigen_voorbeelden()
        self.assertGreaterEqual(len(rijen), 280)
        self.assertEqual(maak_data.controleer(rijen, maak_data.testvragen()), [])
        self.assertEqual(maak_v02_data.controleer_kwaliteit(rijen), [])

    def test_v03_voorbeelden_geen_lekken_en_kwaliteit(self):
        rijen = maak_v03_data.genereer_alle_v03_voorbeelden()
        self.assertGreaterEqual(len(rijen), 350)
        self.assertEqual(maak_data.controleer(rijen, maak_data.testvragen()), [])
        self.assertEqual(maak_v02_data.controleer_kwaliteit(rijen), [])
        # Bevat dekking voor open advies, NL-regels, B415 promptkaarten en B416 mailvensters.
        ids = {r["id"] for r in rijen}
        self.assertTrue(any(i.startswith("adv3-") for i in ids))
        self.assertTrue(any(i.startswith("reg3-") for i in ids))
        self.assertTrue(any(i.startswith("b415-") for i in ids))
        self.assertTrue(any(i.startswith("b416-") for i in ids))

    def test_v04_voorbeelden_geen_lekken_en_kwaliteit(self):
        tests = maak_data.testvragen()
        aria = maak_v04_data.genereer_alle_v04_aria_voorbeelden()
        vak4 = maak_v04_data.genereer_alle_v04_vak4_voorbeelden()
        self.assertGreaterEqual(len(aria), 380)
        self.assertEqual(len(vak4), 36)
        self.assertEqual(maak_data.controleer(aria, tests), [])
        self.assertEqual(maak_v02_data.controleer_kwaliteit(aria), [])
        self.assertEqual(maak_v04_data.controleer_vak4(vak4, tests), [])
        aria_ids = {r["id"] for r in aria}
        self.assertNotIn("t-nl-32", aria_ids)
        self.assertNotIn("c14-1", aria_ids)
        self.assertTrue(any(i.startswith("verl4-aria-") for i in aria_ids))
        self.assertTrue(any(i.startswith("bron4-") for i in aria_ids))
        self.assertTrue(any(i.startswith("b458-") for i in aria_ids))
        vak4_ids = {r["id"] for r in vak4}
        self.assertEqual(sum(1 for i in vak4_ids if i.startswith("vak4-verl-")), 16)
        self.assertEqual(sum(1 for i in vak4_ids if i.startswith("vak4-schr-")), 20)

    def test_v04_vak4_controles_vangen_cjk_verlopen_fout_en_ai_inleiding(self):
        slecht = [
            {
                "id": "bad-verl",
                "soort": "verlopen_regel",
                "bron_url": "https://voorbeeld.example/test/url",
                "messages": [
                    {"role": "system", "content": "sys"},
                    {"role": "user", "content": "Welke kosten rekent TestPlatform?"},
                    {"role": "assistant", "content": "Ik heb geen nagekeken regel [regel, VERLOPEN] bij https://voorbeeld.example/fout"},
                ],
            },
            {
                "id": "bad-schr",
                "soort": "schrijven_e_commerce",
                "messages": [
                    {"role": "system", "content": "sys"},
                    {"role": "user", "content": "Product: beker. Kenmerken: blauw."},
                    {"role": "assistant", "content": "Hier is een beschrijving: deze beker heeft容 topkwaliteit voor elke dag."},
                ],
            },
        ]
        meldingen = "\n".join(maak_v04_data.controleer_vak4(slecht, []))
        self.assertIn("bad-verl: mist exacte bron-URL", meldingen)
        self.assertIn("bad-verl: herhaalt letterlijke tag", meldingen)
        self.assertIn("bad-verl: verwart verlopen regel", meldingen)
        self.assertIn("bad-schr: bevat CJK-tekens", meldingen)
        self.assertIn("bad-schr: begint met AI-inleiding", meldingen)
        self.assertIn("bad-schr: bevat cliché 'topkwaliteit'", meldingen)

    def test_leerbank_uit_sqlite_respecteert_opt_in_en_filters(self):
        import sqlite3, tempfile
        with tempfile.TemporaryDirectory() as d:
            db_pad = Path(d) / "arnet.db"
            cfg_uit = Path(d) / "uit.json"
            cfg_aan = Path(d) / "aan.json"
            cfg_uit.write_text('{"leerbank_delen": false}', encoding="utf-8")
            cfg_aan.write_text('{"leerbank_delen": true}', encoding="utf-8")
            con = sqlite3.connect(str(db_pad))
            con.execute(
                "CREATE TABLE leerbank_bijdragen (id INTEGER PRIMARY KEY, work_id INTEGER, soort TEXT, status TEXT, reden TEXT, inhoud TEXT)"
            )
            goed = json.dumps({
                "soort": "voorbeeld", "vraag": "Hoe vat ik mijn wekelijkse verkoop samen?", "oordeel": 1,
                "stappen": [{"aanbieder": "ollama", "model": "mule:v0.2"}],
                "resultaat": "Koppel eerst je winkel bij Instellingen → Webshop, dan maak ik een overzicht.",
            })
            cloud = json.dumps({
                "soort": "voorbeeld", "vraag": "Cloudvraag", "oordeel": 1,
                "stappen": [{"aanbieder": "anthropic", "model": "claude"}],
                "resultaat": "Antwoord uit cloud.",
            })
            priv = json.dumps({
                "soort": "voorbeeld", "vraag": "Mail klant@example.com", "oordeel": 1,
                "stappen": [{"aanbieder": "ollama"}],
                "resultaat": "Mail naar klant@example.com.",
            })
            weg = json.dumps({
                "soort": "voorbeeld", "vraag": "Weggehouden vraag", "oordeel": 1,
                "stappen": [{"aanbieder": "ollama"}],
                "resultaat": "Mag niet mee.",
            })
            lek = json.dumps({
                "soort": "voorbeeld", "vraag": "Hoe ging de verkoop deze week?", "oordeel": 1,
                "stappen": [{"aanbieder": "ollama"}],
                "resultaat": "Lijkt op een testvraag en moet worden overgeslagen.",
            })
            belofte = json.dumps({
                "soort": "voorbeeld", "vraag": "Hoe verbeter ik mijn productpagina zonder reclame?", "oordeel": 1,
                "stappen": [{"aanbieder": "ollama"}],
                "resultaat": "Ik schakel Marketing in om dit voor je uit te werken.",
            })
            con.executemany(
                "INSERT INTO leerbank_bijdragen (work_id, soort, status, reden, inhoud) VALUES (?, ?, ?, '', ?)",
                [
                    (1, "voorbeeld", "klaar", goed),
                    (2, "voorbeeld", "klaar", cloud),
                    (3, "voorbeeld", "verstuurd", priv),
                    (4, "voorbeeld", "weggehouden", weg),
                    (5, "voorbeeld", "klaar", lek),
                    (6, "voorbeeld", "klaar", belofte),
                ],
            )
            con.commit()
            con.close()
            # Met leerbank_delen=false: strikt 0 rijen.
            uit_uit, st_uit = maak_v03_data.leerbank_uit_sqlite(db_pad, instellingen_pad=cfg_uit)
            self.assertEqual(uit_uit, [])
            self.assertEqual(st_uit["overgeslagen_opt_in_uit"], 1)
            # Fail-closed als opgegeven instellingenbestand ontbreekt.
            uit_miss, st_miss = maak_v03_data.leerbank_uit_sqlite(db_pad, instellingen_pad=Path(d) / "bestaat_niet.json")
            self.assertEqual(uit_miss, [])
            self.assertEqual(st_miss["overgeslagen_opt_in_uit"], 1)
            # Ontbrekende DB maakt nooit een nieuw bestand aan (alleen-lezen).
            ontbrekende_db = Path(d) / "geen.db"
            uit_geen, _ = maak_v03_data.leerbank_uit_sqlite(ontbrekende_db, instellingen_pad=cfg_aan)
            self.assertEqual(uit_geen, [])
            self.assertFalse(ontbrekende_db.exists())
            # Met leerbank_delen=true: alleen 1 veilige lokale rij overgenomen; lek & lege teambelofte overgeslagen.
            uit_aan, st_aan = maak_v03_data.leerbank_uit_sqlite(db_pad, instellingen_pad=cfg_aan)
            self.assertEqual(len(uit_aan), 1)
            self.assertEqual(uit_aan[0]["bron"], "leerbank-sqlite-lokaal")
            self.assertEqual(st_aan["overgenomen"], 1)
            self.assertEqual(st_aan["overgeslagen_niet_lokaal"], 1)
            self.assertEqual(st_aan["overgeslagen_privacy"], 1)
            self.assertEqual(st_aan["overgeslagen_lek"], 1)
            self.assertEqual(st_aan["overgeslagen_teambelofte"], 1)

    def test_revisie_gepind_versies_consistent_en_tussenstand_backup_randgevallen(self):
        import re, tempfile
        self.assertRegex(kaggle_train.REVISIE, re.compile(r"^[0-9a-f]{40}$"))
        for cfg in kaggle_train.VERSIES.values():
            self.assertIn(cfg["train"], kaggle_train.DATA_SHA256)
            self.assertIn(cfg["validatie"], kaggle_train.DATA_SHA256)
        with tempfile.TemporaryDirectory() as d:
            uit, backup = Path(d) / "uit", Path(d) / "drive"
            # Lege backup_map of ontbrekende bestanden -> False.
            self.assertFalse(kaggle_train.bewaar_tussenstand(str(uit), ""))
            self.assertFalse(kaggle_train.bewaar_tussenstand(str(uit), str(backup)))
            (uit / "adapter").mkdir(parents=True)
            (uit / "adapter" / "adapter_model.safetensors").write_bytes(b"nep-adapter")
            (uit / "adapter" / "adapter_config.json").write_text('{"r": 16}', encoding="utf-8")
            (uit / "training.json").write_text('{"minuten": 1.0, "verlies": []}', encoding="utf-8")
            # Zelfde map -> False (geen SameFileError).
            self.assertFalse(kaggle_train.bewaar_tussenstand(str(uit), str(uit)))
            self.assertTrue(kaggle_train.bewaar_tussenstand(str(uit), str(backup)))
            self.assertEqual((backup / "adapter" / "adapter_model.safetensors").read_bytes(), b"nep-adapter")
            self.assertTrue((backup / "adapter" / "adapter_config.json").is_file())
            self.assertTrue((backup / "training.json").is_file())

    def test_epoch_checkpoint_bewaren_hervatten_en_opruimen(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            uit, backup = Path(d) / "uit", Path(d) / "drive"
            tmp = uit / "tmp"
            cp33 = tmp / "checkpoint-33"
            cp33.mkdir(parents=True)
            (cp33 / "trainer_state.json").write_text('{"global_step": 33}', encoding="utf-8")
            (cp33 / "adapter_model.safetensors").write_bytes(b"cp33")
            # Bewaar op Drive
            self.assertTrue(kaggle_train.bewaar_checkpoint(str(tmp), str(backup)))
            self.assertTrue((backup / "checkpoint" / "trainer_state.json").is_file())
            # Simuleer verse Colab-sessie (lokale tmp leeg) -> hervat vanaf Drive
            uit2 = Path(d) / "uit_nieuw"
            hervat = kaggle_train.vind_hervat_checkpoint(str(uit2), str(backup))
            self.assertIsNotNone(hervat)
            self.assertEqual(Path(hervat).name, "checkpoint-33")
            self.assertEqual((Path(hervat) / "adapter_model.safetensors").read_bytes(), b"cp33")
            # Zodra de hele training klaar is ruimt bewaar_tussenstand de tijdelijke checkpoint op Drive op.
            (uit2 / "adapter").mkdir(parents=True)
            (uit2 / "adapter" / "adapter_model.safetensors").write_bytes(b"eind")
            (uit2 / "adapter" / "adapter_config.json").write_text('{"r": 16}', encoding="utf-8")
            (uit2 / "training.json").write_text('{"minuten": 2.0, "verlies": []}', encoding="utf-8")
            self.assertTrue(kaggle_train.bewaar_tussenstand(str(uit2), str(backup)))
            self.assertFalse((backup / "checkpoint").exists())

    def test_modelfile_mule_heeft_geldige_template_en_system(self):
        tekst = (Path(__file__).resolve().parent / "Modelfile.mule").read_text(encoding="utf-8")
        self.assertIn('TEMPLATE """', tekst)
        self.assertIn("<|im_start|>", tekst)
        self.assertIn("<|im_end|>", tekst)
        self.assertIn("SYSTEM You are Qwen, created by Alibaba Cloud. You are a helpful assistant.", tekst)
        self.assertNotIn("PARAMETER ", tekst)



try:
    import torch, peft, transformers  # noqa: F401
    ML = True
except ImportError:
    ML = False


@unittest.skipUnless(ML, "torch/peft/transformers niet geïnstalleerd")
class Samenvoegen(unittest.TestCase):
    """De tensor-voor-tensor-samenvoeging moet precies hetzelfde opleveren als PEFT's merge_and_unload."""

    def maak(self, map_, dtype):
        import torch
        from peft import LoraConfig, get_peft_model
        from transformers import Qwen2Config, Qwen2ForCausalLM
        torch.manual_seed(1)
        cfg = Qwen2Config(vocab_size=64, hidden_size=32, intermediate_size=64, num_hidden_layers=2,
                          num_attention_heads=4, num_key_value_heads=2, max_position_embeddings=64)
        basis = Qwen2ForCausalLM(cfg).to(dtype)
        basis.save_pretrained(f"{map_}/basis", max_shard_size="20KB")  # meerdere deelbestanden, zoals het echte model
        lora = LoraConfig(r=4, lora_alpha=8, target_modules=["q_proj", "k_proj", "v_proj", "o_proj", "gate_proj", "up_proj", "down_proj"])
        m = get_peft_model(Qwen2ForCausalLM.from_pretrained(f"{map_}/basis", torch_dtype=dtype), lora)
        with torch.no_grad():
            for n, p in m.named_parameters():
                if "lora_B" in n:
                    p.normal_(0, 0.5)  # standaard staat B op nul; dan zou de test niets bewijzen
        m.save_pretrained(f"{map_}/adapter")
        return m

    def vergelijk(self, dtype, tol):
        import tempfile, torch
        from safetensors.torch import load_file
        with tempfile.TemporaryDirectory() as d:
            m = self.maak(d, dtype)
            n = kaggle_train.samenvoegen(f"{d}/basis", f"{d}/adapter", f"{d}/uit")
            self.assertEqual(n, 2 * 7)
            ref = {k: v for k, v in m.merge_and_unload().state_dict().items()}
            ons = {}
            for f in os.listdir(f"{d}/uit"):
                if f.endswith(".safetensors"):
                    ons.update(load_file(f"{d}/uit/{f}"))
            self.assertTrue(os.path.exists(f"{d}/uit/config.json"))
            self.assertTrue(len(ons) > 1)
            verschil = 0
            for k, v in ons.items():
                self.assertEqual(v.dtype, dtype, k)
                if not torch.allclose(v.float(), ref[k].float(), atol=tol):
                    verschil += 1
            self.assertEqual(verschil, 0)
            # En de adapter deed echt iets: minstens één gewicht wijkt af van het basismodel.
            basis = {}
            for f in os.listdir(f"{d}/basis"):
                if f.endswith(".safetensors"):
                    basis.update(load_file(f"{d}/basis/{f}"))
            self.assertTrue(any(not torch.equal(basis[k], ons[k]) for k in ons))

    def test_gelijk_aan_peft_float32(self):
        import torch
        self.vergelijk(torch.float32, 1e-5)

    def test_gelijk_aan_peft_bfloat16(self):
        import torch
        self.vergelijk(torch.bfloat16, 2e-2)

    def test_antwoordverlies_gelijk_aan_standaardverlies(self):
        import tempfile, torch
        from peft import LoraConfig, get_peft_model
        from transformers import Qwen2ForCausalLM
        with tempfile.TemporaryDirectory() as d:
            self.maak(d, torch.float32)
            m = get_peft_model(Qwen2ForCausalLM.from_pretrained(f"{d}/basis"), LoraConfig(r=4, lora_alpha=8, target_modules=["q_proj"]))
            m.eval()
            torch.manual_seed(2)
            ids = torch.randint(0, 64, (1, 30))
            labels = ids.clone()
            labels[0, :22] = -100  # vraag; de laatste 8 tokens zijn het antwoord
            invoer = {"input_ids": ids, "attention_mask": torch.ones_like(ids), "labels": labels}
            standaard = m(**invoer).loss
            ons, out = kaggle_train.antwoord_verlies(m, invoer)
            self.assertTrue(torch.allclose(ons, standaard, atol=1e-5), (ons, standaard))
            self.assertEqual(out.logits.shape[1], 9)  # alleen de laatste 8+1 posities uitgerekend
            # Met het totaal van een accumulatie (bijv. 16 antwoordtokens): som gedeeld door 16.
            ons16, _ = kaggle_train.antwoord_verlies(m, invoer, torch.tensor(16))
            self.assertTrue(torch.allclose(ons16, standaard * 8 / 16, atol=1e-5))
            # Gradiënten zijn gelijk aan die van de standaardberekening.
            m.zero_grad(); m(**invoer).loss.backward()
            g1 = [p.grad.clone() for p in m.parameters() if p.requires_grad]
            m.zero_grad(); kaggle_train.antwoord_verlies(m, invoer)[0].backward()
            g2 = [p.grad.clone() for p in m.parameters() if p.requires_grad]
            self.assertTrue(all(torch.allclose(a, b, atol=1e-5) for a, b in zip(g1, g2)))

    def test_antwoordverlies_weigert_antwoord_niet_achteraan(self):
        import torch
        labels = torch.full((1, 10), -100)
        labels[0, 3:6] = 5
        with self.assertRaises(ValueError):
            kaggle_train.antwoord_verlies(None, {"input_ids": labels, "attention_mask": labels, "labels": labels})


class Trainingsverslag(unittest.TestCase):
    def test_trainingsverslag_klopt_met_data_en_hashes(self):
        import hashlib, re
        pad = Path(__file__).resolve().parent / "trainingsverslag.json"
        v = json.loads(pad.read_text(encoding="utf-8"))
        self.assertEqual(v["basis"], "Qwen/Qwen2.5-7B-Instruct")
        self.assertEqual(v["basis_licentie"], "Apache-2.0")
        self.assertEqual(v["train"], 247)
        self.assertEqual(v["validatie"], 28)
        self.assertEqual(v["te_lang_weggelaten"], [])
        data_map = Path(__file__).resolve().parent / "data"
        for naam in ("train.jsonl", "validatie.jsonl"):
            gezien = hashlib.sha256((data_map / naam).read_bytes()).hexdigest()
            self.assertEqual(v["invoer_sha256"][naam], gezien)
        for sleutel in ("adapter_sha256", "gguf_q4_k_m_sha256"):
            self.assertRegex(v[sleutel], re.compile(r"^[0-9a-f]{64}$"))
        evals = [r["eval_loss"] for r in v["verlies"] if "eval_loss" in r]
        self.assertEqual(len(evals), 2)
        self.assertLess(evals[1], evals[0])

    def test_trainingsverslag_v02_klopt_met_data_en_hashes(self):
        import hashlib, re
        pad_v01 = Path(__file__).resolve().parent / "trainingsverslag.json"
        pad_v02 = Path(__file__).resolve().parent / "trainingsverslag-v0.2.json"
        v01 = json.loads(pad_v01.read_text(encoding="utf-8"))
        v02 = json.loads(pad_v02.read_text(encoding="utf-8"))
        self.assertEqual(v02["model"], "The Mule v0.2 (adapter)")
        self.assertEqual(v02["basis"], "Qwen/Qwen2.5-7B-Instruct")
        self.assertEqual(v02["basis_licentie"], "Apache-2.0")
        self.assertIn("geen Claude/OpenAI-uitvoer", v02["herkomst"])
        self.assertEqual(v02["train"], 261)
        self.assertEqual(v02["validatie"], 33)
        self.assertEqual(v02["te_lang_weggelaten"], ["r-nl-02"])
        data_map = Path(__file__).resolve().parent / "data"
        for naam in ("train-v0.2.jsonl", "validatie-v0.2.jsonl"):
            gezien = hashlib.sha256((data_map / naam).read_bytes()).hexdigest()
            self.assertEqual(v02["invoer_sha256"][naam], gezien)
        for sleutel in ("adapter_sha256", "gguf_q4_k_m_sha256"):
            self.assertRegex(v02[sleutel], re.compile(r"^[0-9a-f]{64}$"))
            self.assertNotEqual(v02[sleutel], v01[sleutel])
        evals = [r["eval_loss"] for r in v02["verlies"] if "eval_loss" in r]
        self.assertEqual(len(evals), 2)
        self.assertLess(evals[1], evals[0])

    def test_trainingsverslag_v03_klopt_met_data_en_hashes(self):
        import hashlib, re
        pad_v02 = Path(__file__).resolve().parent / "trainingsverslag-v0.2.json"
        pad_v03 = Path(__file__).resolve().parent / "trainingsverslag-v0.3.json"
        v02 = json.loads(pad_v02.read_text(encoding="utf-8"))
        v03 = json.loads(pad_v03.read_text(encoding="utf-8"))
        self.assertEqual(v03["model"], "The Mule v0.3 (adapter)")
        self.assertEqual(v03["basis"], "Qwen/Qwen2.5-7B-Instruct")
        self.assertEqual(v03["basis_licentie"], "Apache-2.0")
        self.assertIn("geen Claude/OpenAI-uitvoer", v03["herkomst"])
        self.assertEqual(v03["train"], 317)
        self.assertEqual(v03["validatie"], 43)
        self.assertEqual(v03["te_lang_weggelaten"], [])
        data_map = Path(__file__).resolve().parent / "data"
        for naam in ("train-v0.3.jsonl", "validatie-v0.3.jsonl"):
            gezien = hashlib.sha256((data_map / naam).read_bytes()).hexdigest()
            self.assertEqual(v03["invoer_sha256"][naam], gezien)
        for sleutel in ("adapter_sha256", "gguf_q4_k_m_sha256"):
            self.assertRegex(v03[sleutel], re.compile(r"^[0-9a-f]{64}$"))
            self.assertNotEqual(v03[sleutel], v02[sleutel])
        evals = [r["eval_loss"] for r in v03["verlies"] if "eval_loss" in r]
        self.assertEqual(len(evals), 2)
        self.assertLess(evals[1], evals[0])

    def test_trainingsverslag_v04_klopt_met_data_en_hashes(self):
        import hashlib, re
        pad_v03 = Path(__file__).resolve().parent / "trainingsverslag-v0.3.json"
        pad_v04 = Path(__file__).resolve().parent / "trainingsverslag-v0.4.json"
        v03 = json.loads(pad_v03.read_text(encoding="utf-8"))
        v04 = json.loads(pad_v04.read_text(encoding="utf-8"))
        self.assertEqual(v04["model"], "The Mule v0.4 (adapter)")
        self.assertEqual(v04["basis"], "Qwen/Qwen2.5-7B-Instruct")
        self.assertEqual(v04["basis_licentie"], "Apache-2.0")
        self.assertIn("geen Claude/OpenAI-uitvoer", v04["herkomst"])
        self.assertEqual(v04["train"], 368)
        self.assertEqual(v04["validatie"], 49)
        self.assertEqual(v04["te_lang_weggelaten"], ["b458-05"])
        data_map = Path(__file__).resolve().parent / "data"
        for naam in ("train-v0.4.jsonl", "validatie-v0.4.jsonl"):
            gezien = hashlib.sha256((data_map / naam).read_bytes()).hexdigest()
            self.assertEqual(v04["invoer_sha256"][naam], gezien)
        for sleutel in ("adapter_sha256", "gguf_q4_k_m_sha256"):
            self.assertRegex(v04[sleutel], re.compile(r"^[0-9a-f]{64}$"))
            self.assertNotEqual(v04[sleutel], v03[sleutel])
        evals = [r["eval_loss"] for r in v04["verlies"] if "eval_loss" in r]
        self.assertEqual(len(evals), 2)
        self.assertLess(evals[1], evals[0])


if __name__ == "__main__":
    unittest.main()
