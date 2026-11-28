"""Spraakplan fase 5 (B376): onderbreken met je stem terwijl ARIA praat. Meet met nagebootste echo hoe goed ARNET
(1) merkt dat jij door ARIA heen praat en (2) verstaat wat je zegt, met en zonder echo-onderdrukking (WebRTC AEC3
via pip `livekit`, met het geluid dat ARNET zelf afspeelt als referentie) en ruisonderdrukking (GTCRN via sherpa-onnx).

Opzet per testzin: ARIA's antwoord (computerstem Ronnie, ±6 s) komt via "luidspreker en kamer" terug in de
microfoon (vertraging 30 ms, galm 0,3 s, licht vervormd), na 2 s begint de gebruiker (computerstem uit de
testset) te praten, plus wat ruis. Dit is een eenvoudige lineaire nabootsing, geen echte luidspreker of kamer, en
de echo-onderdrukking van de webweergave (die de app nu al aanzet) zit er niet in.

Gebruik (na `meet.py maak`): python echo.py --modellen MAP [--aantal 21]
"""

from __future__ import annotations

import argparse
import sys
import time
import wave
from pathlib import Path

import numpy as np

HIER = Path(__file__).resolve().parent
sys.path.insert(0, str(HIER))
import meet  # noqa: E402
import wer as W  # noqa: E402

RATE = 16_000
START = 2.0  # de gebruiker begint na 2 s
ANTWOORD = ("Goed nieuws: deze week zijn er achtendertig bestellingen binnengekomen, de omzet is iets gestegen "
            "en de wollen mutsen zijn bijna uitverkocht, dus ik raad aan om snel bij te bestellen.")


def kamer(rng: np.random.Generator, rt60: float = 0.3, vertraging: float = 0.03) -> np.ndarray:
    """Impulsrespons: directe weg na `vertraging` s, daarna uitstervende galm."""
    n = int((vertraging + rt60) * RATE)
    h = np.zeros(n)
    d = int(vertraging * RATE)
    h[d] = 1.0
    t = np.arange(n - d - 1) / RATE
    h[d + 1 :] = rng.normal(0, 0.12, len(t)) * np.exp(-6.9 * t / rt60)
    return h


def niveaus(x: np.ndarray, frame: int = 480) -> np.ndarray:
    """Geluidsniveau 0–1 per 30 ms, ongeveer zoals de meter in de app (spraak ±0,3–0,6)."""
    n = len(x) // frame
    rms = np.sqrt(np.mean(x[: n * frame].reshape(n, frame) ** 2, axis=1))
    return np.clip(rms * 4.0, 0, 1)


def bargein(mic: np.ndarray, play: np.ndarray, floor=0.12, margin=1.8, hold=220, gap=80, learn=400, maxk=1.5) -> float | None:
    """Kopie van createBargeIn (apps/command-center/src/lib/bargeIn.ts). Geeft het moment (s) van onderbreken."""
    k, start, loud_since, last_loud = 0.3, 0.0, -1.0, -1.0
    for i, (m, p) in enumerate(zip(niveaus(mic), niveaus(play))):
        now = i * 30.0
        learning = now - start < learn
        if p > 0.05:
            ratio = min(maxk, m / p)
            if learning:
                k = max(k, ratio)
            elif ratio < k * margin:
                k = k + (ratio - k) * (0.05 if ratio > k else 0.01)
        if learning:
            continue
        loud = m >= floor and m > k * p * margin
        if loud:
            if loud_since < 0 or now - last_loud > gap:
                loud_since = now
            last_loud = now
            if now - loud_since >= hold:
                return now / 1000
        elif now - last_loud > gap:
            loud_since = -1
    return None


def webrtc(mic: np.ndarray, ref: np.ndarray, echo: bool = True, ruis: bool = False) -> np.ndarray:
    """WebRTC-geluidsbewerking (AEC3, dezelfde familie als in Chromium/WebView2), via pip `livekit` (rtc.
    AudioProcessingModule). `ref` = wat ARNET afspeelt (de "verre kant"), per 10 ms tegelijk met de microfoon."""
    from livekit import rtc

    apm = rtc.AudioProcessingModule(echo_cancellation=echo, noise_suppression=ruis, high_pass_filter=True, auto_gain_control=False)
    f = RATE // 100
    to16 = lambda x: np.clip(np.round(x * 32767), -32768, 32767).astype(np.int16)  # noqa: E731
    m16, r16 = to16(mic), to16(ref)
    uit = np.zeros(len(mic), dtype=np.float32)
    for i in range(0, len(mic) - f + 1, f):
        apm.process_reverse_stream(rtc.AudioFrame(r16[i : i + f].tobytes(), RATE, 1, f))
        apm.set_stream_delay_ms(30)
        frame = rtc.AudioFrame(m16[i : i + f].tobytes(), RATE, 1, f)
        apm.process_stream(frame)
        uit[i : i + f] = np.frombuffer(bytes(frame.data), dtype=np.int16) / 32768.0
    return uit


class Denoiser:
    def __init__(self, model: Path):
        import sherpa_onnx

        cfg = sherpa_onnx.OfflineSpeechDenoiserConfig(model=sherpa_onnx.OfflineSpeechDenoiserModelConfig(gtcrn=sherpa_onnx.OfflineSpeechDenoiserGtcrnModelConfig(model=str(model))))
        self.d = sherpa_onnx.OfflineSpeechDenoiser(cfg)

    def __call__(self, x: np.ndarray) -> np.ndarray:
        r = self.d(x.astype(np.float32).tolist(), RATE)
        y = np.array(r.samples, dtype=np.float32)
        return y[: len(x)] if len(y) >= len(x) else np.pad(y, (0, len(x) - len(y)))


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--modellen", required=True)
    ap.add_argument("--aantal", type=int, default=21)
    args = ap.parse_args()
    M = Path(args.modellen)
    rng = np.random.default_rng(376)
    from piper import PiperVoice

    tmp = meet.WERK / "echo"
    tmp.mkdir(parents=True, exist_ok=True)
    with wave.open(str(tmp / "antwoord.wav"), "wb") as w:
        PiperVoice.load(str(M / "nl_NL-ronnie-medium.onnx")).synthesize_wav(ANTWOORD, w)
    antwoord = meet.lees(tmp / "antwoord.wav")
    antwoord = antwoord / np.max(np.abs(antwoord)) * 0.5
    zinnen = [z for z in meet.zinnen() if z["soort"] in ("vraag", "kort", "winkel")]
    zinnen = zinnen[:: max(1, len(zinnen) // args.aantal)][: args.aantal]
    parakeet = meet.Parakeet(M, 4)
    denoise = Denoiser(M / "denoise" / "gtcrn_simple.onnx")
    vad = meet.Vad(str(M / "vad" / "silero_vad.onnx"), 0.1)
    rows = {}
    for luid, err_db in [("echo even hard als jij", 0), ("echo 10 dB zachter", -10)]:
        for z in zinnen:
            user = meet.lees(meet.WERK / "audio" / "schoon" / f"{z['id']}.wav")
            user = user[int(0.4 * RATE) : len(user) - int(0.4 * RATE)]  # zonder stilte ervoor/erna
            n = int(START * RATE) + len(user) + int(0.5 * RATE)
            ref = np.resize(antwoord, n)
            h = kamer(rng)
            echo = np.convolve(ref, h)[:n]
            echo = np.tanh(echo * 1.5) / 1.5  # luidspreker licht vervormd
            gain = (np.sqrt(np.mean(user**2)) / (np.sqrt(np.mean(echo**2)) + 1e-9)) * 10 ** (err_db / 20)
            mic = echo * gain + rng.normal(0, 10 ** (-50 / 20), n)
            u0 = int(START * RATE)
            mic[u0 : u0 + len(user)] += user
            varianten = {"geen": mic}
            t0 = time.perf_counter()
            varianten["echo-onderdrukking (WebRTC AEC3)"] = webrtc(mic, ref)
            t_aec = time.perf_counter() - t0
            t0 = time.perf_counter()
            varianten["ruisonderdrukking (GTCRN)"] = denoise(mic)
            t_dn = time.perf_counter() - t0
            varianten["AEC3 + GTCRN"] = denoise(varianten["echo-onderdrukking (WebRTC AEC3)"])
            for naam, sig in varianten.items():
                r = rows.setdefault((luid, naam), {"fouten": [], "valse": 0, "gemist": 0, "vertraging": [], "vad_vals": 0, "t": []})
                when = bargein(sig, ref)
                if when is not None and when < START:
                    r["valse"] += 1  # onderbroken terwijl alleen ARIA praatte
                elif when is None:
                    r["gemist"] += 1
                else:
                    r["vertraging"].append(when - START)
                # Spraakdetectie op alleen het stuk vóór de gebruiker (echo): zegt die "spraak"?
                if vad(sig[: u0].astype(np.float32)):
                    r["vad_vals"] += 1
                # Onderbreken op spraakdetectie: het eerste spraakstuk ná het begin van de gebruiker (min. 0,1 s spraak).
                st = [t for t in vad.starts(sig.astype(np.float32)) if t >= START - 0.2]
                r.setdefault("vad_vertraging", [])
                if st:
                    r["vad_vertraging"].append(max(0.0, st[0] - START) + 0.1)
                else:
                    r["vad_gemist"] = r.get("vad_gemist", 0) + 1
                tekst = parakeet(sig[u0 - int(0.3 * RATE) :].astype(np.float32))
                r["fouten"].append(W.best_errors(z["refs"], tekst))
                r["t"].append({"geen": 0, "echo-onderdrukking (WebRTC AEC3)": t_aec, "ruisonderdrukking (GTCRN)": t_dn}.get(naam, t_aec + t_dn) / (n / RATE))
                print(luid, naam, z["id"], when, repr(tekst), flush=True)
    print("\n| Echo | Bewerking | woordfouten | onderbreken nu (niveau): gemist / te vroeg / vertraging | spraakdetectie: spraak in alleen-echo / gemist / vertraging | rekentijd |")
    print("|---|---|---|---|---|---|")
    for (luid, naam), r in rows.items():
        nz = len(r["fouten"])
        vt = f"{np.median(r['vertraging']):.2f} s" if r["vertraging"] else "–"
        vv = f"{np.median(r['vad_vertraging']):.2f} s" if r.get("vad_vertraging") else "–"
        print(f"| {luid} | {naam} | {W.wer(r['fouten']) * 100:.0f} % | {r['gemist']}/{nz} / {r['valse']}/{nz} / {vt} | {r['vad_vals']}/{nz} / {r.get('vad_gemist', 0)}/{nz} / {vv} | {np.mean(r['t']):.2f}× |")


if __name__ == "__main__":
    main()
