"""Rekenwerk voor de spraakmeting (B362): tekst normaliseren, woordfoutpercentage (WER) en een kopie
van het spookzinnenfilter van de kern (`crates/arnet-core/src/spraak.rs`), oud en nieuw.

Alleen de standaardbibliotheek, zodat de tests (`python3 -m unittest` in deze map) overal draaien.
"""

from __future__ import annotations

import array
import re
import unicodedata

# ---------------------------------------------------------------------------------------------
# Normaliseren en WER
# ---------------------------------------------------------------------------------------------


def normalize(text: str) -> list[str]:
    """Kleine letters, geen accenten of leestekens; "€" wordt "euro", "%" wordt "procent".

    Een komma of dubbele punt tussen cijfers blijft staan ("39,95", "9:00"); een streepje wordt een spatie
    ("e-mails" → "e mails", "TS-1042" → "ts 1042").
    """
    t = unicodedata.normalize("NFKD", text.lower())
    t = "".join(c for c in t if not unicodedata.combining(c))
    t = t.replace("€", " euro ").replace("%", " procent ")
    t = re.sub(r"(?<=\d)[,.:](?=\d)", "\0", t)  # cijferscheiding bewaren
    t = re.sub(r"[^\w\s\0]", " ", t).replace("\0", ",")
    return t.split()


def edit_distance(ref: list[str], hyp: list[str]) -> int:
    """Levenshtein-afstand in woorden (vervangen, weglaten, toevoegen kosten elk 1)."""
    prev = list(range(len(hyp) + 1))
    for i, r in enumerate(ref, 1):
        cur = [i] + [0] * len(hyp)
        for j, h in enumerate(hyp, 1):
            cur[j] = min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (r != h))
        prev = cur
    return prev[-1]


def best_errors(references: list[str], hypothesis: str) -> tuple[int, int]:
    """(fouten, woorden) voor de referentie die het best past. Lege herkenning = alle woorden fout."""
    hyp = normalize(hypothesis)
    best: tuple[int, int] | None = None
    for ref_text in references:
        ref = normalize(ref_text)
        if not ref:
            continue
        e = edit_distance(ref, hyp)
        if best is None or e / len(ref) < best[0] / best[1]:
            best = (e, len(ref))
    if best is None:
        raise ValueError("geen referentietekst")
    return best


def wer(rows: list[tuple[int, int]]) -> float:
    """Woordfoutpercentage over een reeks zinnen: totaal fouten / totaal woorden (0–1, kan >1)."""
    words = sum(n for _, n in rows)
    return sum(e for e, _ in rows) / words if words else float("nan")


# ---------------------------------------------------------------------------------------------
# Kopie van het filter in de kern (spraak.rs). Houd gelijk met de Rust-code.
# ---------------------------------------------------------------------------------------------

HALLUCINATIONS = [
    "tv gelderland", "ondertiteld door", "ondertitels ingediend", "ondertiteling door", "ondertiteling tv", "ondertiteling: ",
    "amara.org", "bedankt voor het kijken", "bedankt voor het luisteren", "abonneer je op", "thanks for watching",
    "thank you for watching", "subtitles by", "please subscribe", "like and subscribe", "transcribed by", "اشتركوا في القناة",
    "ترجمة نانسي",
]
OLD_FILLERS = ["dank je", "dank u", "bedankt", "thank you", "thanks", "you", "ja", "oké", "ok"]
SHORT_FILLERS = ["dank je", "dank u", "bedankt", "thank you", "thanks", "ja", "oké", "oke", "ok", "okay"]


def _norm_filter(text: str) -> str:
    t = text.lower().strip()
    return t.strip("".join(c for c in set(t) if not c.isalnum()))


def clean_transcript(raw: str) -> str:
    keep = []
    for line in raw.splitlines():
        l = line.strip()
        if not l or (l[0], l[-1]) in {("[", "]"), ("(", ")"), ("*", "*")}:
            continue
        keep.append(l)
    return " ".join(" ".join(keep).split())


def old_rejects(text: str) -> bool:
    """Filter van vóór B362: elk los "ja"/"oké"/"dank je" werd weggegooid."""
    t = _norm_filter(clean_transcript(text))
    return not t or t in OLD_FILLERS or any(h in t for h in HALLUCINATIONS)


def has_clear_speech(pcm: "array.array[int]") -> bool:
    """Kopie van `has_clear_speech` (spraak.rs): stukjes van 20 ms ruim boven de ruisvloer, samen ≥ 0,16 s
    en minstens 0,1 s aaneengesloten."""
    frame = 320
    frames = []
    for i in range(0, len(pcm) - frame + 1, frame):
        seg = pcm[i : i + frame]
        frames.append((sum(s * s for s in seg) / frame) ** 0.5)
    if len(frames) < 5:
        return False
    floor = max(sorted(frames)[len(frames) // 10], 1.0)
    level = max(floor * 4.0, 500.0)
    voiced = run = longest = 0
    for r in frames:
        run = run + 1 if r >= level else 0
        voiced += r >= level
        longest = max(longest, run)
    return voiced >= 8 and longest >= 5


def is_hallucination(text: str) -> bool:
    """Kopie van `is_hallucination` (spraak.rs): leeg, een spookzin of een losse "you"."""
    t = _norm_filter(clean_transcript(text))
    return not t or t == "you" or any(h in t for h in HALLUCINATIONS)


def new_rejects(text: str, pcm: "array.array[int]") -> bool:
    """Filter sinds B362: spookzinnen altijd weg; een kort "ja"/"oké" alleen als er geen duidelijke spraak was."""
    t = _norm_filter(clean_transcript(text))
    if not t or t == "you" or any(h in t for h in HALLUCINATIONS):
        return True
    return t in SHORT_FILLERS and not has_clear_speech(pcm)


def prepare(pcm: "array.array[int]") -> "array.array[int] | None":
    """Kopie van `prepare_recording`: None bij stilte, anders zacht geluid luider (max. 8×) tot piek 20000."""
    if not pcm:
        return None
    peak = max(abs(s) for s in pcm)
    rms = (sum(s * s for s in pcm) / len(pcm)) ** 0.5
    if rms < 60.0 or peak < 400:
        return None
    gain = min(max(20_000.0 / peak, 1.0), 8.0)
    if gain <= 1.05:
        return pcm
    return array.array("h", (max(-32768, min(32767, round(s * gain))) for s in pcm))
