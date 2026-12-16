#!/usr/bin/env python3
"""Leerbank: export voor de founder (B302). Maakt van een download van de tabel `leerbank_bijdragen` twee bestanden:

1. `vragen-kandidaten.json`: nieuwe vragen voor de e-commerce-vragenronde, in de vorm van
   `crates/arnet-core/src/testdata/aria_ecommerce_vragen.json`. Het juiste antwoord ("verwacht", "moet") is leeg:
   dat vult de founder of Claude zelf in voordat een vraag in de echte vragenlijst komt.
2. `dataset.jsonl`: gesprekken (systeem, gebruiker, assistent) in de vorm van `tools/dunky/data/train.jsonl`, voor
   later bijtrainen. Alleen bijdragen van de soort "voorbeeld", met het oordeel "goed" van de gebruiker, een
   resultaat, en uitsluitend stappen van AI op de eigen computer (Ollama, ARNET LLM).

Er gaat niets over het netwerk: het script leest één bestand en schrijft twee bestanden. Er wordt niets getraind.

Gebruik:
    1. Supabase-dashboard → project arnet-os → Table Editor → leerbank_bijdragen → Export → "Export as CSV"
       (of een JSON-lijst van de rijen).
    2. python3 tools/leerbank/export.py <download.csv|.json> <uitvoermap>

Bij twijfel niet: een bijdrage waarin na het opschonen op de computer toch iets staat dat op persoonsgegevens
lijkt (dezelfde controle als `leerbank.rs`), gaat in geen van beide bestanden.
"""
import csv
import json
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent.parent
VRAGENLIJST = REPO / "crates" / "arnet-core" / "src" / "testdata" / "aria_ecommerce_vragen.json"
METING = REPO / "crates" / "arnet-core" / "data" / "metingen" / "e-commerce.json"

# AI op de eigen computer; al het andere draagt het merk "niet voor modeltraining" (werk::training_mark).
LOKAAL = {"", "ollama", "arnet_llm"}
# Zelfde vangnet als TWIJFEL in crates/arnet-core/src/leerbank.rs.
TWIJFEL = re.compile(
    r"@|\b\d{9,}\b|\b(?:dhr|mevr|mw|t\.a\.v|geboortedatum|geboren op|bsn|burgerservicenummer|paspoort|rijbewijs|iban|cvc|cvv|pincode)\b\.?",
    re.IGNORECASE,
)
SYSTEEM = "Je bent de assistent van een Nederlandse webwinkelier. Antwoord kort, in het Nederlands."


def lees(pad: Path) -> list:
    """Rijen uit een CSV- of JSON-download. De kolom `inhoud` mag tekst (CSV) of al een object zijn."""
    tekst = pad.read_text(encoding="utf-8-sig")
    if pad.suffix.lower() == ".json":
        rijen = json.loads(tekst)
    else:
        rijen = list(csv.DictReader(tekst.splitlines()))
    uit = []
    for r in rijen:
        inhoud = r.get("inhoud")
        if isinstance(inhoud, str):
            try:
                inhoud = json.loads(inhoud) if inhoud.strip() else None
            except json.JSONDecodeError:
                inhoud = None
        oordeel = r.get("oordeel")
        try:
            oordeel = int(oordeel) if oordeel not in (None, "", "null") else None
        except (TypeError, ValueError):
            oordeel = None
        uit.append({"sleutel": str(r.get("sleutel") or ""), "soort": str(r.get("soort") or ""), "inhoud": inhoud, "oordeel": oordeel})
    return uit


def schoon(t: str) -> str:
    return re.sub(r"\s+", " ", t or "").strip()


def norm(t: str) -> str:
    return re.sub(r"[^\w ]", "", schoon(t).lower())


def twijfel(inhoud: dict) -> bool:
    return bool(TWIJFEL.search(json.dumps(inhoud, ensure_ascii=False)))


def maak(rijen: list, bestaande_vragen: list, meting_opdrachten: list = ()) -> dict:
    """`bestaande_vragen`: de vragenronde; `meting_opdrachten`: de opdrachten van de modelmeting. Wat daarin staat,
    komt nooit in de dataset: anders traint een model op de vragen waarmee we het meten."""
    gemeten = {norm(v.get("vraag", "")) for v in bestaande_vragen} | {norm(v.get("variant", "")) for v in bestaande_vragen}
    gemeten |= {norm(o) for o in meting_opdrachten}
    gemeten.discard("")
    gezien = set(gemeten)
    vragen, dataset, in_dataset = [], [], set()
    telling = {"rijen": len(rijen), "vragen": 0, "dataset": 0, "dubbel": 0, "twijfel": 0, "leeg": 0,
               "niet_lokaal": 0, "geen_goed_oordeel": 0, "geen_resultaat": 0, "in_meting": 0}
    for r in rijen:
        inhoud = r["inhoud"]
        if not isinstance(inhoud, dict) or not schoon(inhoud.get("vraag", "")):
            telling["leeg"] += 1
            continue
        if twijfel(inhoud):
            telling["twijfel"] += 1
            continue
        vraag = schoon(inhoud["vraag"])
        omschrijving = schoon(inhoud.get("omschrijving", ""))
        # 1. Vragen: elke bijdrage levert hooguit één nieuwe vraag; wat al in de vragenlijst staat niet.
        if norm(vraag) in gezien:
            telling["dubbel"] += 1
        else:
            gezien.add(norm(vraag))
            vragen.append({"id": f"L{len(vragen) + 1:03d}", "cat": "L", "vraag": vraag, "variant": "", "verwacht": "",
                           "moet": [], "niet": [], "bron": f"leerbank {r['sleutel'][:8]}", "omschrijving": omschrijving})
        # 2. Dataset: alleen een goed beoordeeld voorbeeld met resultaat, helemaal gemaakt met AI op de eigen computer.
        if r["soort"] != "voorbeeld" or inhoud.get("soort") != "voorbeeld":
            continue
        stappen = inhoud.get("stappen") or []
        if not stappen or any(str(s.get("aanbieder") or "") not in LOKAAL for s in stappen) or all(not s.get("aanbieder") for s in stappen):
            telling["niet_lokaal"] += 1
            continue
        if r["oordeel"] != 1:
            telling["geen_goed_oordeel"] += 1
            continue
        resultaat = schoon(inhoud.get("resultaat") or "")
        if not resultaat:
            telling["geen_resultaat"] += 1
            continue
        if norm(vraag) in gemeten:
            telling["in_meting"] += 1
            continue
        if (norm(vraag), norm(resultaat)) in in_dataset:
            continue
        in_dataset.add((norm(vraag), norm(resultaat)))
        gebruiker = vraag if not omschrijving or omschrijving == vraag else f"{vraag}\n\n{omschrijving}"
        dataset.append({"soort": "leerbank", "messages": [
            {"role": "system", "content": SYSTEEM},
            {"role": "user", "content": gebruiker},
            {"role": "assistant", "content": resultaat},
        ]})
    telling["vragen"], telling["dataset"] = len(vragen), len(dataset)
    return {"vragen": vragen, "dataset": dataset, "telling": telling}


def main(argv: list) -> int:
    if len(argv) != 3:
        print(__doc__)
        return 2
    bron, map_ = Path(argv[1]), Path(argv[2])
    meting = [t.get("opdracht", "") for t in json.loads(METING.read_text(encoding="utf-8"))["taken"]]
    # B370/B428/B510: ook de aparte testsets, extra vakgebiedssets en Dark Horse-set mogen niet in een trainingsbestand belanden.
    for extra in ("e-commerce-apart.json", "administratie.json", "marketing.json", "dark-horse.json"):
        meting += [t.get("opdracht", "") for t in json.loads(METING.with_name(extra).read_text(encoding="utf-8"))["taken"]]
    meting += [q.get("tekst", "") for q in json.loads(METING.with_name("aria-apart.json").read_text(encoding="utf-8"))["vragen"]]
    uit = maak(lees(bron), json.loads(VRAGENLIJST.read_text(encoding="utf-8")), meting)
    map_.mkdir(parents=True, exist_ok=True)
    (map_ / "vragen-kandidaten.json").write_text(json.dumps(uit["vragen"], ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    (map_ / "dataset.jsonl").write_text("".join(json.dumps(d, ensure_ascii=False) + "\n" for d in uit["dataset"]), encoding="utf-8")
    t = uit["telling"]
    print(f"{t['rijen']} bijdragen gelezen.")
    print(f"vragen-kandidaten.json: {t['vragen']} nieuwe vragen ({t['dubbel']} stonden er al in). Vul 'verwacht' en 'moet' zelf in.")
    print(f"dataset.jsonl: {t['dataset']} gesprekken. Niet mee: {t['niet_lokaal']} zonder of met online AI, "
          f"{t['geen_goed_oordeel']} zonder oordeel 'goed', {t['geen_resultaat']} zonder resultaat, "
          f"{t['in_meting']} die in de vragenronde of de meting staan.")
    print(f"Helemaal overgeslagen: {t['twijfel']} met mogelijke persoonsgegevens, {t['leeg']} leeg of onleesbaar.")
    print("Er is niets verstuurd en niets getraind.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
