#!/usr/bin/env python3
"""Maakt het updatekanaal van ARNET Desktop: latest.json plus de ondertekende bestanden.

Gebruik: desktop-updatemanifest.py <map met installers en .sig-bestanden> <uitvoermap> <versie> <basis-url> [notities] [map voor installers]

- Windows: *-setup.exe (NSIS), macOS: *.app.tar.gz (universeel → ook darwin-x86_64), Linux: *.AppImage — elk met een .sig ernaast
  (gemaakt door `tauri build` met TAURI_SIGNING_PRIVATE_KEY).
- Spaties in bestandsnamen worden '-' (veilige adressen).
- Zonder handtekening wordt een bestand niet opgenomen: de app installeert alleen ondertekende updates.
"""
import datetime
import json
import shutil
import sys
from pathlib import Path

PLATFORMS = [
    ("windows-x86_64", "-setup.exe"),
    ("darwin-aarch64", ".app.tar.gz"),
    ("linux-x86_64", ".AppImage"),
]


def main(src: Path, out: Path, version: str, base_url: str, notes: str, files_out: Path | None = None) -> dict:
    """`files_out`: installers daar neerzetten in plaats van naast latest.json (dan blijft de
    Pages-site klein; `base_url` wijst dan naar waar die map online staat)."""
    out.mkdir(parents=True, exist_ok=True)
    dest = files_out or out
    dest.mkdir(parents=True, exist_ok=True)
    platforms = {}
    for key, suffix in PLATFORMS:
        files = sorted(p for p in src.iterdir() if p.is_file() and p.name.endswith(suffix))
        if not files:
            continue
        f = files[0]
        sig = f.with_name(f.name + ".sig")
        if not sig.is_file():
            print(f"Geen handtekening voor {f.name}: niet opgenomen", file=sys.stderr)
            continue
        name = f.name.replace(" ", "-")
        shutil.copyfile(f, dest / name)
        platforms[key] = {"signature": sig.read_text().strip(), "url": base_url.rstrip("/") + "/" + name}
        # Universele Mac-app (Apple Silicon + Intel, zie _universal.dmg): ook voor Intel-Macs.
        if key == "darwin-aarch64" and any(p.name.endswith("_universal.dmg") for p in src.iterdir()):
            platforms["darwin-x86_64"] = dict(platforms[key])
    if not platforms:
        raise SystemExit("Geen ondertekende installers gevonden (ontbreekt TAURI_SIGNING_PRIVATE_KEY?)")
    manifest = {
        "version": version,
        "notes": notes,
        "pub_date": datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z"),
        "platforms": platforms,
    }
    (out / "latest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")
    return manifest


if __name__ == "__main__":
    if len(sys.argv) < 5:
        raise SystemExit(__doc__)
    m = main(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5] if len(sys.argv) > 5 else "", Path(sys.argv[6]) if len(sys.argv) > 6 else None)
    print(f"latest.json: versie {m['version']}, {', '.join(m['platforms'])}")
