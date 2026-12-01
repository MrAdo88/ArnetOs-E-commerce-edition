"""Spraakmeting (B362, fase 0): hoe goed verstaan de spraakmotoren van ARNET Nederlands?

Stappen (alles lokaal, niets naar buiten):
  1. maak    – Piper (computerstem) spreekt de zinnen uit zinnen.tsv in; daarvan worden varianten gemaakt
               (schoon, witte ruis, gebrabbel, muziekachtig, zacht, hard/oversturing, telefoon 8 kHz) en een
               paar opnames zonder spraak (stilte, ruis) om verzonnen tekst te tellen.
  2. herken  – per motor (whisper base/small/turbo via pywhispercpp, Parakeet TDT v3 via sherpa-onnx) elke
               opname herkennen, met dezelfde instellingen als de app (taal nl, niet-spraak onderdrukken,
               "snel" = rechtdoor zoeken, "nauwkeurig" = 5 kandidaten).
  3. rapport – WER (woordfoutpercentage) en tijd per motor en variant, als Markdown-tabel.

Gebruik (in een venv met `pip install piper-tts==1.8.0 pywhispercpp==1.5.1 sherpa-onnx==2.0.3 numpy==2.5.5`):
  python meet.py maak    --modellen MAP
  python meet.py herken  --modellen MAP --motor small-snel [--motor parakeet ...]
  python meet.py rapport
MAP bevat de Piper-stemmen uit STEMMEN (.onnx + .onnx.json), ggml-base.bin,
ggml-small.bin, ggml-large-v3-turbo-q5_0.bin en een map parakeet/ (encoder/decoder/joiner.int8.onnx,
tokens.txt). Uitvoer komt in werk/ (staat in .gitignore).
"""

from __future__ import annotations

import argparse
import array
import json
import subprocess
import sys
import time
import wave
from pathlib import Path

import numpy as np

HIER = Path(__file__).resolve().parent
sys.path.insert(0, str(HIER))
import wer as W  # noqa: E402

WERK = HIER / "werk"
RATE = 16_000
STEMMEN = ["nl_NL-pim-medium", "nl_BE-nathalie-medium", "nl_NL-ronnie-medium"]  # om de beurt
VARIANTEN = ["schoon", "witte-ruis", "gebrabbel", "muziek", "zacht", "hard", "telefoon", "tikken"]
ZONDER_SPRAAK = ["stilte", "zachte-ruis", "ruis", "gebrabbel-alleen", "muziek-alleen", "tikken-alleen", "geroezemoes-alleen"]


def zinnen() -> list[dict]:
    rows = []
    for line in (HIER / "zinnen.tsv").read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        id_, soort, gesproken, alt = (line.split("\t") + [""])[:4]
        rows.append({"id": id_, "soort": soort, "gesproken": gesproken, "refs": [gesproken] + [a for a in alt.split("|") if a]})
    return rows


def lees(path: Path) -> np.ndarray:
    with wave.open(str(path)) as w:
        assert w.getnchannels() == 1 and w.getsampwidth() == 2, path
        data = np.frombuffer(w.readframes(w.getnframes()), dtype=np.int16).astype(np.float32) / 32768.0
        rate = w.getframerate()
    if rate != RATE:
        data = resample(data, rate, RATE)
    return data


def schrijf(path: Path, x: np.ndarray, rate: int = RATE) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    pcm = np.clip(np.round(x * 32767), -32768, 32767).astype(np.int16)
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(rate)
        w.writeframes(pcm.tobytes())


def resample(x: np.ndarray, src: int, dst: int) -> np.ndarray:
    """Via ffmpeg (met goed filter), zodat de meting niet afhangt van eigen rekenwerk."""
    p = subprocess.run(
        ["ffmpeg", "-v", "error", "-f", "f32le", "-ar", str(src), "-ac", "1", "-i", "-", "-f", "f32le", "-ar", str(dst), "-"],
        input=x.astype(np.float32).tobytes(), capture_output=True, check=True)
    return np.frombuffer(p.stdout, dtype=np.float32)


def rms(x: np.ndarray) -> float:
    return float(np.sqrt(np.mean(x.astype(np.float64) ** 2))) if len(x) else 0.0


def meng(spraak: np.ndarray, ruis: np.ndarray, snr_db: float) -> np.ndarray:
    ruis = np.resize(ruis, len(spraak))
    factor = rms(spraak) / (rms(ruis) * 10 ** (snr_db / 20)) if rms(ruis) else 0.0
    return spraak + ruis * factor


def muziek(n: int, rng: np.random.Generator) -> np.ndarray:
    """Zelfgemaakte muziekachtige ruis: wisselende akkoorden met boventonen en een tik op de tel."""
    t = np.arange(n) / RATE
    out = np.zeros(n)
    for start in range(0, n, RATE // 2):
        grond = 110 * 2 ** (rng.integers(0, 12) / 12)
        seg = slice(start, min(n, start + RATE // 2))
        for interval in (0, 4, 7, 12):
            f = grond * 2 ** (interval / 12)
            for k in (1, 2, 3):
                out[seg] += np.sin(2 * np.pi * f * k * t[seg]) / k
        out[start : start + 400] += rng.normal(0, 2, min(400, n - start))
    return out / (np.max(np.abs(out)) or 1)


def gebrabbel(schoon: dict[str, np.ndarray], eigen: str, n: int, rng: np.random.Generator) -> np.ndarray:
    """Vier andere testzinnen tegelijk, verschoven: klinkt als mensen die door elkaar praten."""
    andere = [k for k in schoon if k != eigen]
    out = np.zeros(n)
    for k in rng.choice(andere, 4, replace=False):
        z = np.tile(schoon[k], 2 + n // max(1, len(schoon[k])))
        start = int(rng.integers(0, len(schoon[k])))
        out += z[start : start + n]
    return out


def tikken(n: int, rng: np.random.Generator, per_seconde: float = 3.0) -> np.ndarray:
    """Korte klikken (toetsenbord, muis, tafel): 3–10 ms uitstervende ruis, op willekeurige momenten (B366)."""
    out = np.zeros(n)
    for _ in range(max(1, int(rng.poisson(per_seconde * n / RATE)))):
        lengte = int(RATE * rng.uniform(0.003, 0.010))
        start = int(rng.integers(0, max(1, n - lengte)))
        out[start : start + lengte] += rng.normal(0, 1, lengte) * np.exp(-np.arange(lengte) / (lengte / 4)) * rng.uniform(0.3, 0.8)
    return out


def telefoon(x: np.ndarray) -> np.ndarray:
    p = subprocess.run(
        ["ffmpeg", "-v", "error", "-f", "f32le", "-ar", str(RATE), "-ac", "1", "-i", "-",
         "-af", "highpass=f=300,lowpass=f=3400,aresample=8000,aresample=16000", "-f", "f32le", "-"],
        input=x.astype(np.float32).tobytes(), capture_output=True, check=True)
    return np.frombuffer(p.stdout, dtype=np.float32)


def stuk(x: np.ndarray) -> np.ndarray:
    """0,4 s stilte ervoor en erna, zoals bij een knop indrukken en loslaten."""
    pad = np.zeros(int(0.4 * RATE))
    return np.concatenate([pad, x, pad])


def maak(args) -> None:
    from piper import PiperVoice

    m = Path(args.modellen)
    stemmen = [PiperVoice.load(str(m / f"{s}.onnx")) for s in STEMMEN]
    rng = np.random.default_rng(356)
    schoon: dict[str, np.ndarray] = {}
    for i, z in enumerate(zinnen()):
        stem = stemmen[i % len(stemmen)]
        ruw = WERK / "piper" / f"{z['id']}.wav"
        ruw.parent.mkdir(parents=True, exist_ok=True)
        with wave.open(str(ruw), "wb") as w:
            stem.synthesize_wav(z["gesproken"], w)
        x = lees(ruw)
        x = x / (np.max(np.abs(x)) or 1) * 0.5  # piek op -6 dB, zoals een normale microfoon na de app
        schoon[z["id"]] = x
    for id_, x in schoon.items():
        x = stuk(x)
        n = len(x)
        v = {
            "schoon": x,
            "witte-ruis": meng(x, rng.normal(0, 1, n), 10),
            "gebrabbel": meng(x, gebrabbel(schoon, id_, n, rng), 5),
            "muziek": meng(x, muziek(n, rng), 10),
            "zacht": x * 10 ** (-30 / 20),  # 30 dB zachter: de app maakt het max. 8× (18 dB) luider
            "hard": np.clip(x * 10 ** (18 / 20), -1, 1),  # oversturing: afgekapte toppen
            "telefoon": telefoon(x),
        }
        # Fase 2 (B366): eigen toevalsreeks, zodat de oudere varianten precies gelijk blijven.
        rng2 = np.random.default_rng(362 + int.from_bytes(id_.encode(), "big") % 1000)
        v["tikken"] = x + tikken(n, rng2) * 0.5
        for naam, y in v.items():
            y = np.clip(y / max(1.0, float(np.max(np.abs(y)))), -1, 1) if naam not in ("zacht", "hard") else y
            schrijf(WERK / "audio" / naam / f"{id_}.wav", y)
    # Opnames zonder spraak (2 s): telt hoe vaak een motor tekst verzint.
    n = 2 * RATE
    for i in range(4):
        leeg = {
            "stilte": rng.normal(0, 10 ** (-70 / 20), n),
            "zachte-ruis": rng.normal(0, 10 ** (-45 / 20), n),
            "ruis": rng.normal(0, 10 ** (-25 / 20), n),
            "gebrabbel-alleen": gebrabbel(schoon, "", n, rng) * 0.05,
            "muziek-alleen": muziek(n, rng) * 0.3,
        }
        for naam, y in leeg.items():
            schrijf(WERK / "audio" / naam / f"leeg{i}.wav", y)
    # Fase 2 (B366): klikken zonder spraak en ver geroezemoes (zacht, gedempt), 8 van elk.
    rng3 = np.random.default_rng(362)
    for i in range(8):
        schrijf(WERK / "audio" / "tikken-alleen" / f"leeg{i}.wav", np.clip(tikken(n, rng3, 4.0) + rng3.normal(0, 10 ** (-60 / 20), n), -1, 1))
        rumoer = gebrabbel(schoon, "", n, rng3) + gebrabbel(schoon, "", n, rng3)
        rumoer = telefoon(rumoer / (np.max(np.abs(rumoer)) or 1))  # gedempt: geen heldere hoge tonen, zoals uit een andere kamer
        schrijf(WERK / "audio" / "geroezemoes-alleen" / f"leeg{i}.wav", rumoer * 0.03)
    print(f"{len(schoon)} zinnen × {len(VARIANTEN)} varianten + opnames zonder spraak in {WERK / 'audio'}")


# ---------------------------------------------------------------------------------------------
# Motoren
# ---------------------------------------------------------------------------------------------

WHISPER = {"base": "ggml-base.bin", "small": "ggml-small.bin", "turbo": "ggml-large-v3-turbo-q5_0.bin"}


def audio_ctx_for(secs: float) -> int:
    """Kopie van `audio_ctx_for` (spraak.rs): venster = lengte + 2,5 s marge, 256–1500 frames."""
    return max(256, min(1500, int(np.ceil(max(secs, 0) * 50)) + 128))


class Whisper:
    def __init__(self, modellen: Path, model: str, snel: bool, threads: int, venster: bool = True):
        from pywhispercpp.model import Model

        self.model_id, self.snel, self.venster = model, snel, venster
        params = dict(n_threads=threads, language="nl", print_progress=False, print_realtime=False, no_timestamps=True,
                      suppress_nst=True, translate=False)
        if snel:
            params.update(greedy={"best_of": 1})
            self.strategy = 0
        else:
            params.update(beam_search={"beam_size": 5, "patience": -1.0}, greedy={"best_of": 5})
            self.strategy = 1
        self.m = Model(str(modellen / WHISPER[model]), params_sampling_strategy=self.strategy, redirect_whispercpp_logs_to=None, **params)

    def __call__(self, pcm: np.ndarray) -> str:
        # Zoals stt_plan: alleen bij "snel" + small een venster op maat van de opname.
        ctx = audio_ctx_for(len(pcm) / RATE) if (self.venster and self.snel and self.model_id == "small") else 0
        segs = self.m.transcribe(pcm.astype(np.float32), audio_ctx=ctx, initial_prompt=hint_voor(pcm))
        return " ".join(s.text for s in segs)


class WhisperCli:
    """Het whisper-cli-programma zelf (zoals de app het meelevert, whisper.cpp v1.9.5), met de argumenten van
    `transcribe_with`/`plan_args` in spraak.rs. Venster: "kort" = audio_ctx_for (B177), "2x" = twee keer de
    opnameduur + marge, "vol" = geen -ac."""

    def __init__(self, exe: str, modellen: Path, model: str, snel: bool, threads: int, venster: str):
        self.exe, self.model = exe, str(modellen / WHISPER[model])
        self.model_id, self.snel, self.threads, self.venster = model, snel, threads, venster

    def __call__(self, pcm: np.ndarray) -> str:
        import tempfile

        secs = len(pcm) / RATE
        args = ["-t", str(self.threads)]
        if self.snel:
            args += ["-bs", "1", "-bo", "1"]
        if self.snel and self.model_id == "small" and self.venster != "vol":
            ctx = audio_ctx_for(secs) if self.venster == "kort" else audio_ctx_for(2 * secs)
            args += ["-ac", str(ctx)]
        args.append("-ng")
        if hint_voor(pcm):
            args += ["--prompt", hint_voor(pcm)]
        with tempfile.TemporaryDirectory() as d:
            wav = Path(d) / "opname.wav"
            schrijf(wav, pcm)
            base = Path(d) / "tekst"
            subprocess.run([self.exe, "-m", self.model, "-f", str(wav), "-l", "nl", "-nt", "-np", "-sns", "-otxt", "-of", str(base), *args],
                           capture_output=True, check=True)
            return base.with_suffix(".txt").read_bytes().decode("utf-8", errors="replace")  # zoals de kern: geen fout bij een afgeknipt teken


class Parakeet:
    def __init__(self, modellen: Path, threads: int):
        import sherpa_onnx

        d = modellen / "parakeet"
        extra = {}
        if HOTWORDS:
            # Eigen woorden als tokens (BPE van Parakeet), via "modified beam search" met contextgewicht.
            from bpe import Bpe

            b = Bpe(modellen / "pk" / "tokenizer.json", d / "tokens.txt")
            regels = [t for t in (b.frase(w) for w in HOTWORDS) if t]
            f = WERK / "hotwords.txt"
            f.write_text("\n".join(regels) + "\n", encoding="utf-8")
            extra = dict(decoding_method="modified_beam_search", hotwords_file=str(f), hotwords_score=HOTWORDS_SCORE, max_active_paths=4)
        self.r = sherpa_onnx.OfflineRecognizer.from_transducer(
            encoder=str(d / "encoder.int8.onnx"), decoder=str(d / "decoder.int8.onnx"), joiner=str(d / "joiner.int8.onnx"),
            tokens=str(d / "tokens.txt"), num_threads=threads, model_type="nemo_transducer", **extra)

    def __call__(self, pcm: np.ndarray) -> str:
        s = self.r.create_stream()
        s.accept_waveform(RATE, pcm.astype(np.float32))
        self.r.decode_stream(s)
        return s.result.text


class Kroko:
    """Fase 4b (B374): streamingmodel Kroko-ASR NL Community (zipformer2), uit het .data-bestand van Banafo
    gesplitst in encoder/decoder/joiner/tokens (zie `kroko_uitpakken`). Gevoed in stukjes van 0,1 s zoals een
    microfoon; houdt bij wanneer de eerste tussenuitkomst verschijnt en hoe vaak die nog verandert."""

    def __init__(self, modellen: Path, threads: int):
        import sherpa_onnx

        d = modellen / "kroko"
        self.r = sherpa_onnx.OnlineRecognizer.from_transducer(
            tokens=str(d / "tokens.txt"), encoder=str(d / "encoder.onnx"), decoder=str(d / "decoder.onnx"),
            joiner=str(d / "joiner.onnx"), num_threads=threads, sample_rate=RATE, feature_dim=80)
        self.extra: dict = {}

    def __call__(self, pcm: np.ndarray) -> str:
        s = self.r.create_stream()
        stap = RATE // 10
        eerste = None
        vorige = ""
        herzien = 0
        x = np.concatenate([pcm.astype(np.float32), np.zeros(int(0.8 * RATE), dtype=np.float32)])  # staart: laatste woord afmaken
        for i in range(0, len(x), stap):
            s.accept_waveform(RATE, x[i : i + stap])
            while self.r.is_ready(s):
                self.r.decode_stream(s)
            t = self.r.get_result(s).strip()
            if t and eerste is None:
                eerste = (i + stap) / RATE
            if vorige and not t.startswith(vorige):
                herzien += 1  # tussenuitkomst veranderde iets wat er al stond
            vorige = t
        s.input_finished()
        while self.r.is_ready(s):
            self.r.decode_stream(s)
        tekst = self.r.get_result(s).strip()
        self.extra = {"eerste_tussen_s": eerste, "herzien": herzien}
        return tekst


def kroko_uitpakken(data: Path, doel: Path) -> None:
    """Het .data-bestand van Banafo: stukken van [lengte (4 bytes, little-endian)][inhoud]: kop (JSON), encoder,
    decoder, joiner, tokens."""
    import struct

    d = data.read_bytes()
    delen, pos = [], 0
    while pos < len(d):
        n = struct.unpack("<I", d[pos : pos + 4])[0]
        delen.append(d[pos + 4 : pos + 4 + n])
        pos += 4 + n
    assert len(delen) == 5 and pos == len(d), "onverwacht formaat"
    doel.mkdir(parents=True, exist_ok=True)
    for naam, inhoud in zip(["kop.json", "encoder.onnx", "decoder.onnx", "joiner.onnx", "tokens.txt"], delen):
        (doel / naam).write_bytes(inhoud)


WHISPER_CLI = ""
HINT = ""  # fase 3: korte hint voor Whisper (zoals spraakwoorden::whisper_hint)
HOTWORDS: list[str] = []  # fase 3: eigen woorden voor Parakeet
HOTWORDS_SCORE = 1.5
NACORRECTIE: list[str] = []  # fase 3: nacorrectie op de herkende tekst


HINT_KOP = "Woorden: "


def whisper_hint(woorden: list[str], max_tekens: int = 280) -> str:
    """Kopie van `spraakwoorden::whisper_hint`: de belangrijkste woorden tot ±280 tekens, belangrijkste achteraan."""
    gekozen = []
    lengte = len(HINT_KOP) + 1
    for w in woorden:
        if lengte + len(w) + 2 > max_tekens:
            break
        gekozen.append(w)
        lengte += len(w) + 2
    gekozen.reverse()
    return f"{HINT_KOP}{', '.join(gekozen)}." if gekozen else ""


def hint_voor(pcm: np.ndarray) -> str:
    """Zoals `spraakwoorden::hint_for`: geen hint bij opnames korter dan 3 s (daar zitten "ja", "doe maar")."""
    return HINT if len(pcm) / RATE >= 3.0 else ""


def lees_woorden(pad: str) -> list[str]:
    return [l.strip() for l in Path(pad).read_text(encoding="utf-8").splitlines() if l.strip() and not l.startswith("#")]


def motor(naam: str, modellen: Path, threads: int):
    if naam == "parakeet":
        return Parakeet(modellen, threads)
    if naam == "kroko":
        return Kroko(modellen, threads)
    if naam.startswith("cli-"):  # "cli-small-snel[-vol|-2x]": het echte whisper-cli-programma
        if not WHISPER_CLI:
            raise SystemExit("Geef --whisper-cli PAD voor de cli-motoren")
        _, model, modus, *rest = naam.split("-")
        return WhisperCli(WHISPER_CLI, modellen, model, modus == "snel", threads, rest[0] if rest else "kort")
    model, modus, *rest = naam.split("-")  # "small-snel-vol" = snel, maar zonder venster op maat
    return Whisper(modellen, model, modus == "snel", threads, venster="vol" not in rest)


class Vad:
    """Silero VAD via sherpa-onnx, met dezelfde instellingen als de kern (spraak_sherpa.rs, VAD_ARGS)."""

    def __init__(self, model: str, min_spraak: float):
        import sherpa_onnx

        cfg = sherpa_onnx.VadModelConfig()
        cfg.silero_vad.model = model
        cfg.silero_vad.threshold = 0.5
        cfg.silero_vad.min_silence_duration = 0.5
        cfg.silero_vad.min_speech_duration = min_spraak
        cfg.sample_rate = RATE
        self.cfg = cfg

    def starts(self, x: np.ndarray) -> list[float]:
        """Begintijden (s) van de spraakstukken (fase 5: onderbreken op spraakdetectie)."""
        import sherpa_onnx

        v = sherpa_onnx.VoiceActivityDetector(self.cfg, buffer_size_in_seconds=150)
        w = self.cfg.silero_vad.window_size
        for i in range(0, len(x) - w + 1, w):
            v.accept_waveform(x[i : i + w])
        v.flush()
        out = []
        while not v.empty():
            out.append(v.front.start / RATE)
            v.pop()
        return out

    def __call__(self, x: np.ndarray) -> list[np.ndarray]:
        import sherpa_onnx

        v = sherpa_onnx.VoiceActivityDetector(self.cfg, buffer_size_in_seconds=150)
        w = self.cfg.silero_vad.window_size
        for i in range(0, len(x) - w + 1, w):
            v.accept_waveform(x[i : i + w])
        v.flush()
        out = []
        while not v.empty():
            out.append(np.array(v.front.samples, dtype=np.float32))
            v.pop()
        return out


def herken(args) -> None:
    global WHISPER_CLI, HINT, HOTWORDS, NACORRECTIE, HOTWORDS_SCORE, HINT_KOP
    if args.hint_kop is not None:
        HINT_KOP = args.hint_kop
    WHISPER_CLI = args.whisper_cli
    if args.woorden:
        woorden = lees_woorden(args.woorden)
        HINT = whisper_hint(woorden) if "hint" in args.eigen else ""
        HOTWORDS = woorden if "hotwords" in args.eigen else []
        NACORRECTIE = woorden if "nacorrectie" in args.eigen else []
        HOTWORDS_SCORE = args.hotwords_score
    modellen = Path(args.modellen)
    vad = Vad(args.vad, args.vad_min_spraak) if args.vad else None
    bestanden = sorted((WERK / "audio").glob("*/*.wav"))
    if args.varianten:
        bestanden = [b for b in bestanden if b.parent.name in args.varianten]
    for naam in args.motor:
        uit = WERK / args.map / f"{naam}.jsonl"
        uit.parent.mkdir(parents=True, exist_ok=True)
        klaar = set()
        if uit.exists():
            klaar = {(r["variant"], r["id"]) for r in map(json.loads, uit.read_text().splitlines())}
        m = motor(naam, modellen, args.threads)
        m(np.zeros(RATE, dtype=np.float32) + 1e-4)  # opwarmen (model laden telt niet mee)
        with uit.open("a") as f:
            for b in bestanden:
                if (b.parent.name, b.stem) in klaar:
                    continue
                pcm16 = array.array("h", np.clip(np.round(lees(b) * 32767), -32768, 32767).astype(np.int16).tobytes())
                prepared = W.prepare(pcm16)  # zoals de app: stilte weigeren, zacht luider maken
                stukken = None
                if prepared is not None and vad is not None:
                    stukken = vad(np.array(prepared, dtype=np.float32) / 32768.0)
                if prepared is None:
                    rec = {"variant": b.parent.name, "id": b.stem, "tekst": None, "geweigerd": "stilte", "ms": 0}
                elif stukken is not None and len(stukken) == 0:
                    rec = {"variant": b.parent.name, "id": b.stem, "tekst": None, "geweigerd": "vad", "ms": 0}
                else:
                    x = np.array(prepared, dtype=np.float32) / 32768.0
                    if stukken is not None and args.vad_modus == "stukken":
                        # Zoals de kern: de spraakstukken achter elkaar (sherpa-onnx-vad), met 0,25 s stilte ervoor en erna.
                        pad = np.zeros(RATE // 4, dtype=np.float32)
                        x = np.concatenate([pad, *stukken, pad])
                    t0 = time.perf_counter()
                    tekst = m(x)
                    extra = dict(getattr(m, "extra", {}))
                    if NACORRECTIE:
                        from nacorrectie import corrigeer

                        tekst = corrigeer(tekst, NACORRECTIE)
                    ms = round((time.perf_counter() - t0) * 1000)
                    rec = {"variant": b.parent.name, "id": b.stem, "tekst": tekst, "ms": ms,
                           "oud_weg": W.old_rejects(tekst),
                           # Zoals de kern: de eigen controle op korte woorden blijft, ook met spraakdetectie.
                           "nieuw_weg": W.new_rejects(tekst, prepared),
                           "spraak": W.has_clear_speech(prepared), **extra}
                f.write(json.dumps(rec, ensure_ascii=False) + "\n")
                f.flush()
                print(naam, rec["variant"], rec["id"], rec.get("ms"), repr(rec["tekst"]), flush=True)


# ---------------------------------------------------------------------------------------------
# Rapport
# ---------------------------------------------------------------------------------------------


def rapport(args) -> None:
    refs = {z["id"]: z for z in zinnen()}
    motoren = sorted(p.stem for p in (WERK / args.map).glob("*.jsonl"))
    data = {m: [json.loads(l) for l in (WERK / args.map / f"{m}.jsonl").read_text().splitlines()] for m in motoren}
    pct = lambda v: "–" if v != v else f"{v * 100:.0f} %"  # noqa: E731

    def errs(rec, filt: str | None) -> tuple[int, int]:
        tekst = rec["tekst"] or ""
        if rec["tekst"] is None or (filt and rec[filt]):
            tekst = ""  # weggegooid door de app = niets verstaan
        return W.best_errors(refs[rec["id"]]["refs"], tekst)

    print("### WER per motor en variant (na het filter van de app sinds B362)\n")
    print("| Motor | " + " | ".join(VARIANTEN) + " | gem. tijd/zin |")
    print("|---|" + "---|" * (len(VARIANTEN) + 1))
    for m in motoren:
        cel = []
        for v in VARIANTEN:
            rows = [errs(r, "nieuw_weg") for r in data[m] if r["variant"] == v and r["id"] in refs]
            cel.append(pct(W.wer(rows)) if rows else "–")
        tijd = WERK / "tijd" / f"{m}.jsonl"  # aparte meting zonder ander werk op de computer, als die er is
        bron = [json.loads(l) for l in tijd.read_text().splitlines()] if tijd.exists() else data[m]
        ms = [r["ms"] for r in bron if r["variant"] == "schoon" and r["id"] in refs]
        cel.append(f"{np.mean(ms) / 1000:.2f} s" if ms else "–")
        print(f"| {m} | " + " | ".join(cel) + " |")

    print("\n### WER per soort zin (schone opname, zonder filter)\n")
    soorten = ["vraag", "kort", "winkel", "eigen"]
    print("| Motor | " + " | ".join(soorten) + " |")
    print("|---|" + "---|" * len(soorten))
    for m in motoren:
        cel = []
        for s in soorten:
            rows = [errs(r, None) for r in data[m] if r["variant"] == "schoon" and r["id"] in refs and refs[r["id"]]["soort"] == s]
            cel.append(pct(W.wer(rows)) if rows else "–")
        print(f"| {m} | " + " | ".join(cel) + " |")

    print("\n### Korte antwoorden (9 zinnen × alle varianten): weggegooid door het filter, oud → nieuw\n")
    print("| Motor | goed herkend | weggegooid oud | weggegooid nieuw | waarvan goed herkend: oud weg → nieuw weg |")
    print("|---|---|---|---|---|")
    for m in motoren:
        kort = [r for r in data[m] if r["id"] in refs and refs[r["id"]]["soort"] == "kort" and r["tekst"] is not None]
        goed = [r for r in kort if errs(r, None)[0] == 0]
        print(f"| {m} | {len(goed)}/{len(kort)} | {sum(r['oud_weg'] for r in kort)} | {sum(r['nieuw_weg'] for r in kort)} | "
              f"{sum(r['oud_weg'] for r in goed)} → {sum(r['nieuw_weg'] for r in goed)} |")

    print("\n### Opnames zonder spraak: verzonnen tekst die doorkomt, oud → nieuw filter\n")
    print("| Motor | " + " | ".join(ZONDER_SPRAAK) + " |")
    print("|---|" + "---|" * len(ZONDER_SPRAAK))
    for m in motoren:
        cel = []
        for v in ZONDER_SPRAAK:
            rs = [r for r in data[m] if r["variant"] == v]
            door_oud = sum(1 for r in rs if r["tekst"] is not None and not r["oud_weg"])
            door_nieuw = sum(1 for r in rs if r["tekst"] is not None and not r["nieuw_weg"])
            geweigerd = sum(1 for r in rs if r["tekst"] is None)
            cel.append(f"{door_oud} → {door_nieuw} van {len(rs)}" + (f" ({geweigerd} geweigerd)" if geweigerd else "") if rs else "–")
        print(f"| {m} | " + " | ".join(cel) + " |")
    verzonnen = sorted({(m, r["tekst"].strip()) for m in motoren for r in data[m] if r["variant"] in ZONDER_SPRAAK and r["tekst"] and r["tekst"].strip()})
    if verzonnen:
        print("\nVerzonnen teksten bij opnames zonder spraak: " + "; ".join(f"{m}: \"{t}\"" for m, t in verzonnen[:20]))


def vergelijk(args) -> None:
    """Fase 3: WER per soort zin en variant, per motor en per map (bijv. zonder/hint/nacorrectie)."""
    refs = {z["id"]: z for z in zinnen()}
    soorten = ["eigen", "winkel", "vraag", "kort"]
    varianten = [v for v in VARIANTEN if any((WERK / m).exists() for m in args.maps)]
    print("| Motor | Instelling | " + " | ".join(f"{s} ({v})" for s in soorten[:2] for v in args.varianten) + " | vraag+kort (alle) | verzonnen bij geen spraak | tijd/zin |")
    print("|---|---|" + "---|" * (len(args.varianten) * 2 + 3))
    for m in args.maps:
        for f in sorted((WERK / m).glob("*.jsonl")):
            data = [json.loads(l) for l in f.read_text().splitlines()]

            def w(sel):
                rows = []
                for r in data:
                    if r["id"] in refs and sel(r):
                        t = "" if r["tekst"] is None or r.get("nieuw_weg") else r["tekst"]
                        rows.append(W.best_errors(refs[r["id"]]["refs"], t))
                return f"{W.wer(rows) * 100:.0f} %" if rows else "–"

            cel = [w(lambda r, s=s, v=v: refs[r["id"]]["soort"] == s and r["variant"] == v) for s in soorten[:2] for v in args.varianten]
            cel.append(w(lambda r: refs[r["id"]]["soort"] in ("vraag", "kort") and r["variant"] in args.varianten))
            leeg = [r for r in data if r["id"].startswith("leeg") and r["variant"] != "stilte"]
            door = sum(1 for r in leeg if r["tekst"] is not None and not r.get("nieuw_weg"))
            cel.append(f"{door} van {len(leeg)}" if leeg else "–")
            ms = [r["ms"] for r in data if r["variant"] == "schoon" and r["id"] in refs]
            cel.append(f"{np.mean(ms) / 1000:.2f} s" if ms else "–")
            print(f"| {f.stem} | {m} | " + " | ".join(cel) + " |")
    del varianten


def koud_warm(args) -> None:
    """Fase 4a: tijd per vraag voor Parakeet met elke keer opnieuw laden (zoals nu: een nieuw programma per vraag)
    tegenover één keer laden (blijvend geladen). Via Python sherpa-onnx; het opstarten van een los programma zelf
    (proces, bibliotheken) zit hier níet in, de echte winst in de app is dus eerder groter."""
    global HOTWORDS
    modellen = Path(args.modellen)
    if args.woorden:
        HOTWORDS = lees_woorden(args.woorden)
    bestanden = sorted((WERK / "audio" / "schoon").glob("*.wav"))[: args.aantal]
    audio = [lees(b) for b in bestanden]
    koud_laden, koud_herkennen = [], []
    for x in audio[: args.koud]:
        t0 = time.perf_counter()
        m = Parakeet(modellen, args.threads)
        t1 = time.perf_counter()
        m(x)
        t2 = time.perf_counter()
        koud_laden.append(t1 - t0)
        koud_herkennen.append(t2 - t1)
        del m
    m = Parakeet(modellen, args.threads)
    m(audio[0])  # opwarmen
    warm = []
    for x in audio:
        t0 = time.perf_counter()
        m(x)
        warm.append(time.perf_counter() - t0)
    secs = [len(x) / RATE for x in audio]
    print(f"Parakeet{' met hotwords' if HOTWORDS else ''}: {len(audio)} zinnen, gemiddeld {np.mean(secs):.1f} s spraak")
    print(f"koud (model laden + herkennen): {np.mean(koud_laden):.2f} s laden + {np.mean(koud_herkennen):.2f} s herkennen = {np.mean(koud_laden) + np.mean(koud_herkennen):.2f} s per vraag (n={len(koud_laden)})")
    print(f"warm (model blijft geladen):   {np.mean(warm):.2f} s per vraag (mediaan {np.median(warm):.2f} s, max {np.max(warm):.2f} s)")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="stap", required=True)
    a = sub.add_parser("maak")
    a.add_argument("--modellen", required=True)
    a = sub.add_parser("herken")
    a.add_argument("--modellen", required=True)
    a.add_argument("--motor", action="append", required=True,
                   help="base-snel, small-snel, small-snel-vol, turbo-snel, turbo-nauwkeurig, small-nauwkeurig, parakeet, cli-small-snel, cli-small-snel-vol, cli-small-snel-2x")
    a.add_argument("--varianten", nargs="*")
    a.add_argument("--threads", type=int, default=4)
    a.add_argument("--vad", default="", help="pad naar silero_vad.onnx: eerst spraakdetectie (fase 2)")
    a.add_argument("--vad-modus", choices=["stukken", "poort"], default="stukken",
                   help="stukken = alleen de spraakstukken naar de motor; poort = alleen weigeren als er geen spraak is")
    a.add_argument("--vad-min-spraak", type=float, default=0.1)
    a.add_argument("--woorden", default="", help="fase 3: woordenlijst (bijv. woorden.txt)")
    a.add_argument("--eigen", nargs="*", default=[], choices=["hint", "hotwords", "nacorrectie"], help="wat er met de woordenlijst gebeurt")
    a.add_argument("--hotwords-score", type=float, default=1.5)
    a.add_argument("--hint-kop", default=None, help="begin van de Whisper-hint (standaard 'Woorden: ')")
    a.add_argument("--whisper-cli", default="", help="pad naar whisper-cli (voor de motoren cli-…)")
    a.add_argument("--map", default="uitkomst", help="uitvoermap in werk/; 'tijd' = aparte tijdmeting op een rustige computer")
    a = sub.add_parser("rapport")
    a.add_argument("--map", default="uitkomst")
    a = sub.add_parser("koud-warm")
    a.add_argument("--modellen", required=True)
    a.add_argument("--woorden", default="")
    a.add_argument("--aantal", type=int, default=42)
    a.add_argument("--koud", type=int, default=8)
    a.add_argument("--threads", type=int, default=4)
    a = sub.add_parser("vergelijk")
    a.add_argument("--maps", nargs="+", required=True)
    a.add_argument("--varianten", nargs="+", default=["schoon", "witte-ruis", "muziek"])
    args = ap.parse_args()
    {"maak": maak, "herken": herken, "rapport": rapport, "vergelijk": vergelijk, "koud-warm": koud_warm}[args.stap](args)


if __name__ == "__main__":
    main()
