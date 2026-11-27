"""Kopie van de nacorrectie in de kern (`crates/arnet-core/src/spraakwoorden.rs`, B371): verkeerd verstane
eigen woorden ("loe mora lampen") terugzetten naar de schrijfwijze uit de woordenlijst ("Lumora lampen"),
alleen bij hoge gelijkenis. Houd gelijk met de Rust-code; de gedeelde testgevallen staan in
`nacorrectie-gevallen.tsv` (beide testen ze).
"""

from __future__ import annotations

import unicodedata

DREMPEL = 0.8  # minimale gelijkenis (0–1) na klankgelijk maken
MIN_LETTERS = 5  # kortere woorden worden nooit vervangen


def letters(s: str) -> str:
    """Kleine letters, zonder accenten, alleen a–z en 0–9."""
    t = unicodedata.normalize("NFKD", s.lower())
    return "".join(c for c in t if c.isascii() and c.isalnum())


KLANK = [("ij", "ei"), ("au", "ou"), ("dt", "t"), ("ch", "g"), ("ck", "k"), ("ph", "f"), ("th", "t"), ("c", "k"), ("y", "i"), ("z", "s")]


def klank(s: str) -> str:
    """Grof klankgelijk: Nederlandse spellingvarianten gelijktrekken en dubbele letters enkel maken."""
    t = letters(s)
    for a, b in KLANK:
        t = t.replace(a, b)
    out = []
    for c in t:
        if not out or out[-1] != c:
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


def corrigeer(tekst: str, woorden: list[str]) -> str:
    tokens = tekst.split()
    if not tokens:
        return tekst
    kandidaten = []  # (gelijkenis, start, eind, vervanging)
    for frase in woorden:
        fw = frase.split()
        sleutel = klank(frase)
        if not fw or len(letters(frase)) < MIN_LETTERS:
            continue
        for n in range(max(1, len(fw) - 1), len(fw) + 2):
            for start in range(0, len(tokens) - n + 1):
                stuk = tokens[start : start + n]
                kern = [_rand(t)[1] for t in stuk]
                if not all(kern):
                    continue
                lw = letters(fw[-1])
                laatste = letters(kern[-1])
                # Meervoud of verkleinwoord van het laatste woord ("lampen", "mokje") mag blijven.
                achter = ""
                if len(laatste) > len(lw) and laatste.startswith(lw[: max(1, len(lw) - 1)]) and len(laatste) - len(lw) <= 3:
                    achter = kern[-1][len(kern[-1]) - (len(laatste) - len(lw)) :]
                vergelijk = "".join(kern)
                if achter:
                    vergelijk = vergelijk[: len(vergelijk) - len(achter)]
                if " ".join(kern).lower() == frase.lower() or (achter and " ".join(kern).lower() == (frase + achter).lower()):
                    kandidaten.append((1.0, start, start + n, None))  # staat er al goed: niets aan veranderen
                    continue
                g = 1.0 if letters(vergelijk) == letters(frase) else gelijkenis(klank(vergelijk), sleutel)
                lengte = len(letters(vergelijk)) / max(1, len(letters(frase)))
                if g >= DREMPEL and 0.75 <= lengte <= 1.34:
                    voor = _rand(stuk[0])[0]
                    na = _rand(stuk[-1])[2]
                    kandidaten.append((g, start, start + n, f"{voor}{frase}{achter}{na}"))
    # Beste eerst, niet overlappend.
    kandidaten.sort(key=lambda k: (-k[0], k[2] - k[1] if k[3] is None else 99, k[1]))
    gebruikt = [False] * len(tokens)
    vervang = {}
    for g, a, b, nieuw in kandidaten:
        if any(gebruikt[a:b]):
            continue
        for i in range(a, b):
            gebruikt[i] = True
        if nieuw is not None:
            vervang[a] = (b, nieuw)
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
