"""The Mule (B389): ARIA-voorbeelden samenvoegen, controleren en verdelen in train en validatie.

  python3 tools/mule/maak_data.py DEEL1.jsonl DEEL2.jsonl ... --uit MAP

Elke invoerregel: {"id", "vraag", "vervolg", "ideaal": {"antwoord", "taken", "onthouden", optioneel "handeling"}}.
Controles: geldige vorm, agents uit het team, hooguit 3 taken en 2 herinneringen, geen lege antwoorden, unieke id's,
en geen vraag die lijkt op een testvraag (gewone en aparte ARIA-set, alle vakgebiedssets incl. e-commerce-apart en dark-horse; dezelfde vergelijking als
`tools/dunky/maak_trainingsdata.py`). Een gesprek (vraag met vervolg-vragen erna) blijft bij elkaar in train of
validatie. Schrijft `voorbeelden-train.jsonl` en `voorbeelden-validatie.jsonl` (invoer voor
`crates/arnet-core/tests/aria_trainingsdata.rs`) en weigert alles bij een fout.
"""
import json, random, re, sys
from pathlib import Path

HIER = Path(__file__).resolve().parent
REPO = HIER.parent.parent
sys.path.insert(0, str(REPO / "tools" / "dunky"))
import maak_trainingsdata as dunky  # noqa: E402

TEAM = {"assistent", "boekhouding", "dropshipping", "facturatie", "finance", "klantenservice", "marketing", "shopify", "stream", "video", "growth", "creative"}
HANDELINGEN = {"website_openen", "zoeken_op_internet", "web_zoeken", "programma_openen", "scherm_openen", "bestand_zoeken", "bestand_openen",
               "hardware_tonen", "arnet_code_status", "arnet_code_zoeken", "arnet_code_lezen", "arnet_code_testen", "winkel_ophalen"}
METINGEN = REPO / "crates" / "arnet-core" / "data" / "metingen"


def testvragen():
    """Alle testvragen als taken voor `dunky.lijkt_op` ({"id", "opdracht"})."""
    uit = []
    for naam in ("e-commerce.json", "e-commerce-apart.json", "administratie.json", "marketing.json", "dark-horse.json"):
        uit += [{"id": t["id"], "opdracht": t["opdracht"]} for t in json.loads((METINGEN / naam).read_text(encoding="utf-8"))["taken"]]
    uit += [{"id": q["id"], "opdracht": q["tekst"]} for q in json.loads((METINGEN / "aria-apart.json").read_text(encoding="utf-8"))["vragen"]]
    meting = (REPO / "crates" / "arnet-core" / "tests" / "aria_meting.rs").read_text(encoding="utf-8")
    for m in re.finditer(r'\b[vg]\("([^"]+)", Taal::\w+, (?:(?:true|false), )?"((?:[^"\\]|\\.)*)"', meting):
        uit.append({"id": m.group(1), "opdracht": m.group(2)})
    return uit


def controleer(rijen, tests):
    fouten, ids = [], set()
    for r in rijen:
        rid = r.get("id")
        if not rid or rid in ids:
            fouten.append(f"{rid}: ontbrekend of dubbel id")
        ids.add(rid)
        i = r.get("ideaal") or {}
        if not str(r.get("vraag", "")).strip() or not str(i.get("antwoord", "")).strip():
            fouten.append(f"{rid}: lege vraag of leeg antwoord")
        taken = i.get("taken", [])
        if not isinstance(taken, list) or len(taken) > 3 or any(t.get("agent") not in TEAM or not t.get("opdracht") or not t.get("resultaat") for t in taken):
            fouten.append(f"{rid}: taken kloppen niet (hooguit 3, agent uit het team, opdracht en resultaat)")
        if not isinstance(i.get("onthouden", []), list) or len(i.get("onthouden", [])) > 2:
            fouten.append(f"{rid}: onthouden is een lijst van hooguit 2")
        h = i.get("handeling")
        if h is not None:
            for x in h if isinstance(h, list) else [h]:
                if x.get("soort") not in HANDELINGEN:
                    fouten.append(f"{rid}: onbekende handeling {x.get('soort')}")
        for tid in dunky.lijkt_op(dunky.norm(r.get("vraag", "")), tests):
            fouten.append(f"{rid}: lijkt op testvraag {tid}")
    return fouten


def gesprekken(rijen):
    uit = []
    for r in rijen:
        if r.get("vervolg") and uit:
            uit[-1].append(r)
        else:
            uit.append([r])
    return uit


def main(argv):
    if "--uit" not in argv:
        print(__doc__)
        return 2
    i = argv.index("--uit")
    bestanden, uit = argv[1:i], Path(argv[i + 1])
    rijen = [json.loads(l) for b in bestanden for l in Path(b).read_text(encoding="utf-8").splitlines() if l.strip()]
    fouten = controleer(rijen, testvragen())
    if fouten:
        print("\n".join(fouten[:40]), file=sys.stderr)
        sys.exit(f"{len(fouten)} probleem/problemen; er is niets geschreven")
    groepen = gesprekken(rijen)
    random.Random(20261127).shuffle(groepen)
    n_val = max(1, len(groepen) // 10)
    val, train = groepen[:n_val], groepen[n_val:]
    uit.mkdir(parents=True, exist_ok=True)
    for naam, gs in (("train", train), ("validatie", val)):
        (uit / f"voorbeelden-{naam}.jsonl").write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for g in gs for r in g), encoding="utf-8")
    print(f"train: {sum(map(len, train))} voorbeelden, validatie: {sum(map(len, val))}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
