#!/usr/bin/env python3
"""Maakt het updatekanaal van ARNET Desktop: latest.json plus de ondertekende bestanden.

Gebruik: desktop-updatemanifest.py <map met installers en .sig-bestanden> <uitvoermap> <versie> <basis-url> [notities] [map voor installers]

- Windows: *-setup.exe (NSIS), macOS: *.app.tar.gz (universeel → ook darwin-x86_64), Linux: *.AppImage — elk met een .sig ernaast
  (gemaakt door `tauri build` met TAURI_SIGNING_PRIVATE_KEY).
- Spaties in bestandsnamen worden '-' (veilige adressen).
- Zonder handtekening wordt een bestand niet opgenomen: de app installeert alleen ondertekende updates.
- Groter dan MAX_BYTES (GitHub weigert bestanden boven 100 MiB op de tak `bestanden`): niet opgenomen,
  met een waarschuwing. De andere systemen krijgen de update gewoon; dat systeem houdt de vorige versie
  en de installer staat nog in de GitHub-release (B203, 0.24.8: AppImage 104,5 MiB).
- B289: is er een aparte plek voor grote bestanden (`large_url` + `large_out`, in de workflow een release in de
  openbare update-opslag, tot 2 GiB per bestand), dan gaat zo'n bestand dáár heen en komt hij wél in latest.json.
"""
import datetime
import json
import os
import shutil
import sys
import tempfile
from pathlib import Path
from urllib.parse import quote, urlsplit

PLATFORMS = [
    ("windows-x86_64", "-setup.exe"),
    ("darwin-aarch64", ".app.tar.gz"),
    ("linux-x86_64", ".AppImage"),
]

# GitHub weigert bestanden boven 100 MiB; een kleine marge voorkomt een mislukte push.
MAX_BYTES = 100 * 1024 * 1024 - 512 * 1024


def checked_update_url(base_url: str) -> str:
    """Refuse insecure or ambiguous update destinations before publishing files."""
    if (not base_url or any(ch.isspace() or ord(ch) < 32 for ch in base_url)
            or any(ch in base_url for ch in "\\?#")):
        raise ValueError("Update basis-URL moet een ondubbelzinnige HTTPS-URL zijn")
    try:
        parsed = urlsplit(base_url)
        if (parsed.scheme != "https" or not parsed.hostname
                or parsed.username is not None or parsed.password is not None):
            raise ValueError("Update basis-URL moet HTTPS zonder inloggegevens gebruiken")
        _ = parsed.port  # Reject malformed port values as well.
    except ValueError as error:
        raise ValueError(f"Ongeldige update basis-URL: {error}") from error
    return base_url.rstrip("/") + "/"



def publish_installer(source: Path, target: Path) -> None:
    """Stage each installer beside its destination, then replace without following late symlinks.

    A failed copy must leave the previous installer intact. The manifest is
    published separately only after all installer replacements complete.
    """
    fd, temp_name = tempfile.mkstemp(prefix=f".{target.name}-", suffix=".tmp", dir=target.parent)
    temporary = Path(temp_name)
    try:
        with os.fdopen(fd, "wb") as output, source.open("rb") as installer:
            shutil.copyfileobj(installer, output)
            output.flush()
            os.fsync(output.fileno())
        temporary.chmod(0o644)
        os.replace(temporary, target)
    finally:
        temporary.unlink(missing_ok=True)



def main(src: Path, out: Path, version: str, base_url: str, notes: str, files_out: Path | None = None,
         max_bytes: int = MAX_BYTES, large_url: str | None = None, large_out: Path | None = None) -> dict:
    """`files_out`: installers daar neerzetten in plaats van naast latest.json (dan blijft de
    Pages-site klein; `base_url` wijst dan naar waar die map online staat).
    `large_url` + `large_out` (B289): te grote installers daar neerzetten en met dat adres opnemen."""
    update_url = checked_update_url(base_url)
    big_url = checked_update_url(large_url) if large_url else None
    if (big_url is None) != (large_out is None):
        raise ValueError("large_url en large_out horen samen")
    dest = files_out or out
    # Validate all selected artifacts before creating or copying anything to the output.
    planned_copies = []
    platforms = {}
    for key, suffix in PLATFORMS:
        files = sorted(p for p in src.iterdir() if p.is_file() and p.name.endswith(suffix))
        if not files:
            continue
        f = files[0]
        sig = f.with_name(f.name + ".sig")
        # CI artifacts are expected to be regular files, never links to runner files.
        if f.is_symlink() or sig.is_symlink():
            raise ValueError(f"Symbolische link in update-artifact: {f.name}")
        size = f.stat().st_size
        large = size > max_bytes
        if large and big_url is None:
            print(f"::warning::{f.name} is {size / 1048576:.1f} MiB, groter dan de grens van GitHub: niet in het "
                  f"updatekanaal ({key} houdt de vorige versie; de installer staat wel in de release)", file=sys.stderr)
            continue
        if not sig.is_file():
            print(f"Geen handtekening voor {f.name}: niet opgenomen", file=sys.stderr)
            continue
        signature = sig.read_text().strip()
        if not signature:
            print(f"Lege handtekening voor {f.name}: niet opgenomen", file=sys.stderr)
            continue
        name = f.name.replace(" ", "-")
        planned_copies.append((f, name, large))
        if large:
            print(f"{f.name} is {size / 1048576:.1f} MiB: via de plek voor grote bestanden (B289)", file=sys.stderr)
        platforms[key] = {"signature": signature, "url": (big_url if large else update_url) + quote(name, safe="")}
        # Universele Mac-app (Apple Silicon + Intel, zie _universal.dmg): ook voor Intel-Macs.
        if key == "darwin-aarch64" and any(p.name.endswith("_universal.dmg") for p in src.iterdir()):
            platforms["darwin-x86_64"] = dict(platforms[key])
    if not platforms:
        raise SystemExit("Geen ondertekende installers gevonden (ontbreekt TAURI_SIGNING_PRIVATE_KEY?)")
    # Existing output links must never redirect update artifacts or the manifest
    # outside the intended publication directory. Check every target first.
    if out.is_symlink() or dest.is_symlink() or (large_out is not None and large_out.is_symlink()):
        raise ValueError("Symbolische link in update-uitvoermap")
    target_of = lambda name, large: (large_out if large else dest) / name  # noqa: E731
    for target in [*(target_of(name, large) for _, name, large in planned_copies), out / "latest.json"]:
        if target.is_symlink():
            raise ValueError(f"Symbolische link in update-uitvoer: {target.name}")
    out.mkdir(parents=True, exist_ok=True)
    dest.mkdir(parents=True, exist_ok=True)
    if large_out is not None and any(large for _, _, large in planned_copies):
        large_out.mkdir(parents=True, exist_ok=True)
    for installer, name, large in planned_copies:
        publish_installer(installer, target_of(name, large))
    manifest = {
        "version": version,
        "notes": notes,
        "pub_date": datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z"),
        "platforms": platforms,
    }
    # Publish the manifest last and atomically. A failed write must not leave
    # a truncated latest.json; os.replace also replaces, rather than follows,
    # a symlink inserted after the preflight check.
    fd, temp_name = tempfile.mkstemp(prefix=".latest-", suffix=".tmp", dir=out)
    temporary = Path(temp_name)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as stream:
            stream.write(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")
            stream.flush()
            os.fsync(stream.fileno())
        # latest.json is a public update-channel document, like the old file.
        temporary.chmod(0o644)
        os.replace(temporary, out / "latest.json")
    finally:
        temporary.unlink(missing_ok=True)
    return manifest


if __name__ == "__main__":
    if len(sys.argv) < 5:
        raise SystemExit(__doc__)
    # B289: plek voor grote bestanden via de omgeving (leeg = niet gebruiken).
    big_dir = os.environ.get("ARNET_LARGE_DIR") or None
    m = main(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], sys.argv[4], sys.argv[5] if len(sys.argv) > 5 else "",
             Path(sys.argv[6]) if len(sys.argv) > 6 else None, large_url=os.environ.get("ARNET_LARGE_URL") or None,
             large_out=Path(big_dir) if big_dir else None)
    print(f"latest.json: versie {m['version']}, {', '.join(m['platforms'])}")
