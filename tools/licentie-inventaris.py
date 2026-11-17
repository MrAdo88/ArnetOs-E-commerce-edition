#!/usr/bin/env python3
"""Licentie-inventaris van ARNET Desktop (AUIC fase 9, B142).

Maakt `docs/LICENTIE-INVENTARIS.md`: alle onderdelen van derden die in de app terechtkomen, met hun
licentie, en een lijst van licenties die extra aandacht vragen voor commerciële verspreiding.

- Rust: `cargo tree` op de app (src-tauri, inclusief arnet-core) en de runtime, alleen normale en
  bouw-afhankelijkheden (geen testonderdelen), voor alle doelsystemen (Windows, macOS, Linux).
- npm: `apps/command-center/package-lock.json`, alleen onderdelen die niet "dev" zijn (die gaan mee
  in de interface).

Gebruik (in de hoofdmap van de repository):  python3 tools/licentie-inventaris.py
Werkt offline als de Rust-onderdelen al gedownload zijn (cargo build/test eerder gedraaid).
"""
import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Toegestaan voor een commerciële, gesloten app (met de gebruikelijke vermelding van licentie/copyright).
PERMISSIVE = {
    "MIT", "MIT-0", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib",
    "0BSD", "Unlicense", "CC0-1.0", "Unicode-3.0", "Unicode-DFS-2016", "BSL-1.0", "MIT/Apache-2.0", "Apache-2.0/MIT",
    "CDLA-Permissive-2.0", "BlueOak-1.0.0", "Python-2.0", "CC-BY-4.0",
}
# Mag, maar met voorwaarden (bijv. wijzigingen in die bestanden openbaar maken, of dynamisch linken).
CONDITIONAL = {"MPL-2.0", "LGPL-2.1", "LGPL-2.1-or-later", "LGPL-3.0", "LGPL-3.0-or-later", "LGPL-2.1-only", "LGPL-3.0-only", "EPL-2.0"}


def classify(expr: str) -> str:
    """'toegestaan', 'voorwaarden' of 'controleren' voor een SPDX-uitdrukking (OR = keuze, AND = alles)."""
    if not expr or expr.strip() in ("", "UNKNOWN", "None"):
        return "controleren"
    e = expr.replace("(", " ").replace(")", " ")
    best = "controleren"
    for alt in re.split(r"\s+OR\s+|/", e):
        parts = [p.strip() for p in re.split(r"\s+AND\s+", alt) if p.strip()]
        if parts and all(p in PERMISSIVE for p in parts):
            return "toegestaan"
        if parts and all(p in PERMISSIVE or p in CONDITIONAL for p in parts):
            best = "voorwaarden"
    return best


def cargo(manifest: Path) -> dict:
    out = subprocess.run(
        ["cargo", "tree", "-e", "normal,build", "--target", "all", "--prefix", "none", "--no-dedupe", "-f", "{p}|{l}", "--offline", "--manifest-path", str(manifest)],
        capture_output=True, text=True, check=True,
    ).stdout
    found = {}
    for line in out.splitlines():
        if "|" not in line:
            continue
        pkg, lic = line.rsplit("|", 1)
        name_ver = pkg.split(" (")[0].strip()
        found[name_ver] = lic.strip()
    return found


def npm(lock: Path) -> dict:
    data = json.loads(lock.read_text())
    found = {}
    for path, info in data.get("packages", {}).items():
        if not path or info.get("dev") or info.get("devOptional"):
            continue
        name = path.split("node_modules/")[-1]
        lic = info.get("license") or ""
        if isinstance(lic, dict):
            lic = lic.get("type", "")
        found[f"{name} v{info.get('version', '?')}"] = lic
    return found


def main() -> int:
    rust = {}
    for m in ["apps/command-center/src-tauri/Cargo.toml", "runtime/Cargo.toml"]:
        rust.update(cargo(ROOT / m))
    # Eigen ARNET-onderdelen niet meetellen.
    rust = {k: v for k, v in rust.items() if not k.startswith(("arnet-", "arnet_"))}
    js = npm(ROOT / "apps/command-center/package-lock.json")
    rows = [("Rust", k, v, classify(v)) for k, v in sorted(rust.items())] + [("npm", k, v, classify(v)) for k, v in sorted(js.items())]
    counts = defaultdict(int)
    by_license = defaultdict(int)
    for _, _, lic, cls in rows:
        counts[cls] += 1
        by_license[lic or "(geen opgegeven)"] += 1
    attention = [r for r in rows if r[3] != "toegestaan"]
    lines = [
        "# Licentie-inventaris ARNET Desktop",
        "",
        "Gemaakt met `python3 tools/licentie-inventaris.py` (AUIC fase 9, B142). Telt alle onderdelen van derden",
        "die in de app terechtkomen: Rust (app en runtime, alle doelsystemen, zonder testonderdelen) en npm",
        "(zonder ontwikkelonderdelen). Eigen ARNET-code is niet meegeteld. Overgenomen code uit OpenJarvis staat",
        "in `THIRD_PARTY_NOTICES.md`.",
        "",
        f"- Totaal: **{len(rows)}** onderdelen ({sum(1 for r in rows if r[0]=='Rust')} Rust, {sum(1 for r in rows if r[0]=='npm')} npm)",
        f"- Toegestaan (permissief, alleen vermelding nodig): **{counts['toegestaan']}**",
        f"- Mag met voorwaarden (bijv. MPL-2.0: wijzigingen in die bestanden delen): **{counts['voorwaarden']}**",
        f"- Handmatig controleren (onbekend of sterk copyleft): **{counts['controleren']}**",
        "",
        "## Vragen aandacht",
        "",
        "| Soort | Onderdeel | Licentie | Oordeel |",
        "|---|---|---|---|",
    ]
    lines += [f"| {s} | {n} | {l or '(geen opgegeven)'} | {c} |" for s, n, l, c in attention] or ["| — | — | — | — |"]
    lines += [
        "",
        "MPL-2.0 (Mozilla Public License) mag in een gesloten, commerciële app: de voorwaarden gelden per bestand.",
        "ARNET wijzigt deze onderdelen niet; hun broncode is openbaar (crates.io). Bij een wijziging moeten die",
        "gewijzigde bestanden onder MPL-2.0 gedeeld worden.",
        "",
        "## Buiten Rust en npm",
        "",
        "| Onderdeel | Hoe | Licentie | Opmerking |",
        "|---|---|---|---|",
        "| whisper.cpp v1.9.5 (spraak naar tekst) | Meegeleverd in de installer (`tools/whisper-desktop.sh`) | MIT | Licentietekst gaat mee als `LICENSE-whisper.cpp.txt` |",
        "| Whisper-modellen (bijv. base) | Door de gebruiker gedownload na een klik | MIT (OpenAI) | Niet meegeleverd |",
        "| Piper (tekst naar spraak) | Door de gebruiker gedownload na een klik (`spraak.rs`) | MIT | Niet meegeleverd |",
        "| Piper-stemmen | Door de gebruiker gedownload | Per stem verschillend (zie de modelkaart van de stem) | Niet meegeleverd; de gebruiker kiest |",
        "| Ollama en modellen (Llama, Qwen, Mistral, …) | Door de gebruiker zelf geïnstalleerd of gedownload | Ollama: MIT; modellen: eigen licenties (bijv. Llama Community License, Apache-2.0) | Niet meegeleverd; ARNET verspreidt geen modellen |",
        "| OpenJarvis-code | Overgenomen in de ARNET-kern | Apache-2.0 | Zie `THIRD_PARTY_NOTICES.md` en `licenses/OpenJarvis-LICENSE.txt` |",
    ]
    lines += ["", "## Licenties (aantal onderdelen)", "", "| Licentie | Aantal |", "|---|---|"]
    lines += [f"| {l} | {n} |" for l, n in sorted(by_license.items(), key=lambda x: (-x[1], x[0]))]
    lines += ["", "## Alle onderdelen", "", "| Soort | Onderdeel | Licentie |", "|---|---|---|"]
    lines += [f"| {s} | {n} | {l or '(geen opgegeven)'} |" for s, n, l, _ in rows]
    (ROOT / "docs/LICENTIE-INVENTARIS.md").write_text("\n".join(lines) + "\n")
    print(f"{len(rows)} onderdelen; toegestaan {counts['toegestaan']}, voorwaarden {counts['voorwaarden']}, controleren {counts['controleren']}")
    for r in attention:
        print("  aandacht:", r[0], r[1], "|", r[2], "|", r[3])
    return 0


if __name__ == "__main__":
    sys.exit(main())
