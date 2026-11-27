"""Kopie van de nacorrectie in de kern (`crates/arnet-core/src/spraakwoorden.rs`, B371): verkeerd verstane
eigen woorden ("loe mora lampen") terugzetten naar de schrijfwijze uit de woordenlijst ("Lumora lampen"),
alleen bij hoge gelijkenis en nooit met andere getallen. Houd gelijk met de Rust-code; de gedeelde
testgevallen staan in `nacorrectie-gevallen.tsv` (beide testen ze).
"""

from __future__ import annotations

import re
import unicodedata
from pathlib import Path

DREMPEL = 0.8  # minimale gelijkenis (0–1) na klankgelijk maken
DREMPEL_EEN_WOORD = 0.9
MIN_LETTERS = 5  # kortere namen worden nooit ingevuld
MIN_LETTERS_EEN_WOORD = 7
ACHTERVOEGSELS = ["en", "s", "je", "tje", "jes"]


def _gewone_woorden() -> set[str]:
    """De lijst COMMON uit spraakwoorden.rs (gelezen uit de Rust-bron, zodat ze gelijk blijven)."""
    rs = (Path(__file__).resolve().parents[2] / "crates/arnet-core/src/spraakwoorden.rs").read_text(encoding="utf-8")
    blok = rs[rs.index("const COMMON: &[&str] = &[") : rs.index("];", rs.index("const COMMON"))]
    return set(re.findall(r'"([^"]+)"', blok))


GEWOON = _gewone_woorden()


def letters(s: str) -> str:
    """Kleine letters, zonder accenten, alleen a–z en 0–9."""
    t = unicodedata.normalize("NFKD", s.lower())
    return "".join(c for c in t if c.isascii() and c.isalnum())


def cijfers(s: str) -> str:
    return "".join(c for c in s if c in "0123456789")


KLANK = [("ij", "ei"), ("au", "ou"), ("dt", "t"), ("ch", "g"), ("ck", "k"), ("ph", "f"), ("th", "t"), ("c", "k"), ("y", "i"), ("z", "s")]


def klank(s: str) -> str:
    """Grof klankgelijk: Nederlandse spellingvarianten gelijktrekken en dubbele letters (geen cijfers) enkel maken."""
    t = letters(s)
    for a, b in KLANK:
        t = t.replace(a, b)
    out = []
    for c in t:
        if not out or out[-1] != c or c.isdigit():  # cijfers niet samenvoegen ("2000" blijft 2000)
            out.append(c)
    return "".join(out)


def afstand(a: str, b: str) -> int:
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i] + [0] * len(b)
        for j, cb in enumerate(b, 1):
            cur[j] = min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb))
        prev = cur
    return prev[-1]


def gelijkenis(a: str, b: str) -> float:
    if not a or not b:
        return 0.0
    return 1.0 - afstand(a, b) / max(len(a), len(b))


def _rand(token: str) -> tuple[str, str, str]:
    """(leestekens ervoor, kern, leestekens erna)."""
    i, j = 0, len(token)
    while i < j and not token[i].isalnum():
        i += 1
    while j > i and not token[j - 1].isalnum():
        j -= 1
    return token[:i], token[i:j], token[j:]


def achtervoegsel(kern: str, basis: str) -> str | None:
    """Het toegestane achtervoegsel na de naam ("lampen" na "lamp" → "en", "mok's" → "'s"), anders None."""
    b = letters(basis)
    gezien = 0
    for i, c in enumerate(kern):
        if gezien == len(b):
            staart = kern[i:]
            return staart if letters(kern[:i]) == b and letters(staart) in ACHTERVOEGSELS else None
        if c.isalnum():
            gezien += 1
    return None


def corrigeer(tekst: str, woorden: list[str]) -> str:
    tokens = tekst.split()
    if not tokens:
        return tekst
    kandidaten = []  # (gelijkenis, voorrang, start, eind, vervanging; None = staat al goed)
    for frase in woorden:
        fw = frase.split()
        een = len(fw) == 1
        fl = letters(frase)
        if not fw or len(fl) < (MIN_LETTERS_EEN_WOORD if een else MIN_LETTERS):
            continue
        sleutel = klank(frase)
        laatste_woord = fw[-1]
        for n in range(max(1, len(fw) - 1), len(fw) + 2):
            for start in range(0, len(tokens) - n + 1):
                stuk = tokens[start : start + n]
                kern = [_rand(t)[1] for t in stuk]
                if not all(kern):
                    continue
                staart = achtervoegsel(kern[-1], laatste_woord) or ""
                lc, lw = letters(kern[-1]), letters(laatste_woord)
                if not staart and len(lc) > len(lw) and lc.startswith(lw):
                    continue  # ander achtervoegsel ("mokken"): niet aankomen
                gesproken = " ".join(kern)
                if gesproken.lower() == frase.lower() or (staart and gesproken.lower() == (frase + staart).lower()):
                    kandidaten.append((1.0, n, start, start + n, None))
                    continue
                samen = "".join(kern)
                vergelijk = samen[: len(samen) - len(staart)]
                if cijfers(vergelijk) != cijfers(frase):
                    continue  # nooit andere getallen
                exact = letters(vergelijk) == fl
                g = 1.0 if exact else gelijkenis(klank(vergelijk), sleutel)
                if not exact and een and (g < DREMPEL_EEN_WOORD or any(letters(k) in GEWOON for k in kern)):
                    continue
                lengte = len(letters(vergelijk)) / max(1, len(fl))
                if g >= DREMPEL and 0.75 <= lengte <= 1.34:
                    voor = _rand(stuk[0])[0]
                    na = _rand(stuk[-1])[2]
                    kandidaten.append((g, 99, start, start + n, f"{voor}{frase}{staart}{na}"))
    kandidaten.sort(key=lambda k: (-k[0], k[1], k[2]))
    gebruikt = [False] * len(tokens)
    vervang = {}
    for g, voorrang, a, b, nieuw in kandidaten:
        if any(gebruikt[a:b]):
            continue
        for i in range(a, b):
            gebruikt[i] = True
        if nieuw is not None:
            vervang[a] = (b, nieuw)
    if not vervang:
        return tekst
    uit = []
    i = 0
    while i < len(tokens):
        if i in vervang:
            b, nieuw = vervang[i]
            uit.append(nieuw)
            i = b
        else:
            uit.append(tokens[i])
            i += 1
    return " ".join(uit)
