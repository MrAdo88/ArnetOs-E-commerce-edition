"""Spraakplan fase 6 (B377): spraakherkenning op een videokaart meten, als korte eigen notebook op Kaggle (T4).

Zelfstandig: maakt de testzinnen met Piper (computerstemmen), bouwt whisper.cpp v1.9.5 (processor en CUDA, en Vulkan
als dat lukt), en meet whisper small/turbo en Parakeet TDT v3 (sherpa-onnx) op processor en videokaart: tijd per zin
en woordfouten. Er gaat niets anders naar Kaggle dan dit script. Uitkomst: JSON op de laatste regel ("UITKOMST").
"""

import json
import os
import re
import subprocess
import sys
import time
import unicodedata
import wave

WERK = "/kaggle/working" if os.path.isdir("/kaggle/working") else "/tmp/arnet-gpu"
os.makedirs(WERK, exist_ok=True)
os.chdir(WERK)
H = "https://huggingface.co"
UIT = {"stappen": []}


def sh(cmd, check=True, timeout=1800):
    t = time.time()
    p = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=timeout)
    UIT["stappen"].append({"cmd": cmd[:120], "rc": p.returncode, "s": round(time.time() - t, 1), "fout": p.stderr[-400:] if p.returncode else ""})
    print(f"[{p.returncode}] {cmd[:100]} ({time.time() - t:.0f} s)", flush=True)
    if check and p.returncode:
        print(p.stdout[-2000:], p.stderr[-2000:], flush=True)
        raise SystemExit(f"mislukt: {cmd}")
    return p


ZINNEN = [
    ("Hoe ging de verkoop deze week?", []),
    ("Welke bestellingen moeten vandaag nog verstuurd worden?", []),
    ("Maak een factuur voor Jansen.", []),
    ("Wat is mijn omzet van vorige maand?", []),
    ("Zet een herinnering voor morgen om negen uur.", ["Zet een herinnering voor morgen om 9 uur."]),
    ("Hoeveel klanten hebben deze maand iets gekocht?", []),
    ("Welke producten zijn bijna uitverkocht?", []),
    ("Wat staat er op mijn agenda voor vrijdag?", []),
    ("Ja, graag.", []),
    ("Nee, dat hoeft niet.", []),
    ("Bestelling tien zevenentachtig is nog niet betaald.", ["Bestelling 1087 is nog niet betaald."]),
    ("Geef tien procent korting op de zomercollectie.", ["Geef 10% korting op de zomercollectie.", "Geef 10 procent korting op de zomercollectie."]),
    ("Wanneer komt de levering van de Hollandse kaasschaaf binnen?", []),
    ("Voeg twintig stuks toe aan de voorraad van de wollen muts.", ["Voeg 20 stuks toe aan de voorraad van de wollen muts."]),
    ("Stuur de offerte naar Bakkerij De Vries voor vijftien december.", ["Stuur de offerte naar Bakkerij De Vries voor 15 december."]),
    ("Verhoog het advertentiebudget naar vijftig euro per dag.", ["Verhoog het advertentiebudget naar 50 euro per dag."]),
]


def norm(t):
    t = unicodedata.normalize("NFKD", t.lower())
    t = "".join(c for c in t if not unicodedata.combining(c))
    t = t.replace("€", " euro ").replace("%", " procent ")
    t = re.sub(r"(?<=\d)[,.:](?=\d)", "\0", t)
    return re.sub(r"[^\w\s\0]", " ", t).replace("\0", ",").split()


def afstand(a, b):
    prev = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        cur = [i] + [0] * len(b)
        for j, y in enumerate(b, 1):
            cur[j] = min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (x != y))
        prev = cur
    return prev[-1]


def wer(rows):
    fout = woorden = 0
    for (zin, alt), tekst in rows:
        best = min(((afstand(norm(r), norm(tekst)), len(norm(r))) for r in [zin] + alt), key=lambda v: v[0] / v[1])
        fout += best[0]
        woorden += best[1]
    return round(100 * fout / woorden, 1)


def main():
    UIT["gpu"] = sh("nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader", check=False).stdout.strip()
    UIT["cpu"] = sh("nproc; grep -m1 'model name' /proc/cpuinfo", check=False).stdout.strip()
    sh("pip install -q piper-tts==1.8.0 numpy")
    # Testzinnen maken (twee computerstemmen, 16 kHz).
    for v in ["nl_NL/pim/medium/nl_NL-pim-medium", "nl_BE/nathalie/medium/nl_BE-nathalie-medium"]:
        n = v.split("/")[-1]
        for e in ["onnx", "onnx.json"]:
            sh(f"curl -sSfL -o {n}.{e} {H}/rhasspy/piper-voices/resolve/main/nl/{v}.{e}")
    from piper import PiperVoice

    stemmen = [PiperVoice.load("nl_NL-pim-medium.onnx"), PiperVoice.load("nl_BE-nathalie-medium.onnx")]
    os.makedirs("zinnen", exist_ok=True)
    for i, (zin, _) in enumerate(ZINNEN):
        with wave.open(f"zinnen/r{i:02d}.wav", "wb") as w:
            stemmen[i % 2].synthesize_wav(zin, w)
        sh(f"ffmpeg -v error -y -i zinnen/r{i:02d}.wav -af adelay=400,apad=pad_dur=0.4 -ar 16000 -ac 1 -c:a pcm_s16le zinnen/z{i:02d}.wav")
    bestanden = [f"zinnen/z{i:02d}.wav" for i in range(len(ZINNEN))]
    duur = [wave.open(b).getnframes() / 16000 for b in bestanden]
    UIT["zinnen"] = {"aantal": len(bestanden), "gemiddeld_s": round(sum(duur) / len(duur), 2)}

    # whisper.cpp v1.9.5: processor (zoals de app, AVX2) en CUDA; Vulkan als het lukt.
    sh("git clone -q --depth 1 --branch v1.9.5 https://github.com/ggml-org/whisper.cpp wsrc")
    UIT["whisper_commit"] = sh("git -C wsrc rev-parse --short=7 HEAD").stdout.strip()
    common = "-DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DWHISPER_BUILD_TESTS=OFF -DWHISPER_SDL2=OFF -DGGML_NATIVE=OFF -DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON"
    sh(f"cmake -S wsrc -B b-cpu {common} > /dev/null && cmake --build b-cpu --target whisper-cli -j 4 > /dev/null")
    cuda = sh(f"cmake -S wsrc -B b-cuda {common} -DGGML_CUDA=ON -DCMAKE_CUDA_ARCHITECTURES=75 > cuda.log 2>&1 && cmake --build b-cuda --target whisper-cli -j 4 >> cuda.log 2>&1", check=False, timeout=2400).returncode == 0
    vk = sh("(apt-get -qq update && apt-get -qq install -y libvulkan-dev glslc vulkan-tools) > vk-apt.log 2>&1", check=False, timeout=900).returncode == 0
    UIT["vulkaninfo"] = sh("vulkaninfo --summary 2>&1 | grep -i -E 'deviceName|driverName|apiVersion' | head -6", check=False).stdout.strip() if vk else "geen vulkan-tools"
    if vk:
        vk = sh(f"cmake -S wsrc -B b-vk {common} -DGGML_VULKAN=ON > vk.log 2>&1 && cmake --build b-vk --target whisper-cli -j 4 >> vk.log 2>&1", check=False, timeout=2400).returncode == 0
    UIT["gebouwd"] = {"cpu": True, "cuda": cuda, "vulkan": vk}
    for m in ["ggml-small.bin", "ggml-large-v3-turbo-q5_0.bin"]:
        sh(f"curl -sSfL -o {m} {H}/ggerganov/whisper.cpp/resolve/main/{m}")

    def whisper(build, model, snel, gpu, n=None):
        rows, tijden, gpu_gebruikt = [], [], None
        for b, (zin, alt) in list(zip(bestanden, ZINNEN))[:n]:
            secs = wave.open(b).getnframes() / 16000
            args = ["-t", "4"]
            if snel:
                args += ["-bs", "1", "-bo", "1"]
                if "small" in model:
                    args += ["-ac", str(min(1500, max(256, int(secs * 2 * 50 + 0.999) + 128)))]
            if not gpu:
                args.append("-ng")
            t = time.time()
            p = subprocess.run([f"./{build}/bin/whisper-cli", "-m", model, "-f", b, "-l", "nl", "-nt", "-np", "-sns", *args], capture_output=True, text=True)
            tijden.append(time.time() - t)
            rows.append(((zin, alt), p.stdout.strip()))
            if gpu_gebruikt is None:
                gpu_gebruikt = bool(re.search(r"using (CUDA|Vulkan)\d* backend|ggml_cuda_init: found|ggml_vulkan: Found", p.stderr))
        return {"wer": wer(rows), "s_per_zin": round(sum(tijden) / len(tijden), 2), "n": len(rows), "gpu_gebruikt": gpu_gebruikt}

    UIT["whisper"] = {}
    UIT["whisper"]["small snel, processor"] = whisper("b-cpu", "ggml-small.bin", True, False)
    UIT["whisper"]["turbo nauwkeurig, processor (6 zinnen)"] = whisper("b-cpu", "ggml-large-v3-turbo-q5_0.bin", False, False, 6)
    for naam, build in [("CUDA", "b-cuda"), ("Vulkan", "b-vk")]:
        if UIT["gebouwd"][naam.lower()]:
            UIT["whisper"][f"small snel, {naam}"] = whisper(build, "ggml-small.bin", True, True)
            UIT["whisper"][f"turbo nauwkeurig, {naam}"] = whisper(build, "ggml-large-v3-turbo-q5_0.bin", False, True)

    # Parakeet TDT v3 (sherpa-onnx 2.0.3): processor, en CUDA via de CUDA-versie van sherpa-onnx als die er is.
    os.makedirs("parakeet", exist_ok=True)
    for f in ["encoder.int8.onnx", "decoder.int8.onnx", "joiner.int8.onnx", "tokens.txt"]:
        sh(f"curl -sSfL -o parakeet/{f} {H}/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/resolve/main/{f}")

    def parakeet(provider):
        code = f"""
import json, time, wave, numpy as np, sherpa_onnx
t = time.time()
r = sherpa_onnx.OfflineRecognizer.from_transducer(encoder="parakeet/encoder.int8.onnx", decoder="parakeet/decoder.int8.onnx",
    joiner="parakeet/joiner.int8.onnx", tokens="parakeet/tokens.txt", num_threads=4, model_type="nemo_transducer", provider="{provider}")
laden = time.time() - t
uit = []
for b in {bestanden!r}:
    w = wave.open(b); x = np.frombuffer(w.readframes(w.getnframes()), dtype=np.int16).astype(np.float32) / 32768
    t = time.time(); s = r.create_stream(); s.accept_waveform(16000, x); r.decode_stream(s); uit.append((s.result.text, time.time() - t))
print("JSON" + json.dumps({{"laden": laden, "uit": uit}}))
"""
        open("p.py", "w").write(code)
        p = subprocess.run([sys.executable, "p.py"], capture_output=True, text=True, timeout=1800)
        line = [l for l in p.stdout.splitlines() if l.startswith("JSON")]
        if not line:
            return {"fout": (p.stderr or p.stdout)[-600:]}
        d = json.loads(line[0][4:])
        tijden = [t for _, t in d["uit"]][1:] or [d["uit"][0][1]]  # eerste is opwarmen
        return {"wer": wer(list(zip(ZINNEN, [t for t, _ in d["uit"]]))), "s_per_zin": round(sum(tijden) / len(tijden), 3), "laden_s": round(d["laden"], 1),
                "cuda_in_log": "CUDAExecutionProvider" in p.stderr or "cuda" in p.stderr.lower()[:5000]}

    UIT["parakeet"] = {}
    sh("pip install -q sherpa-onnx==2.0.3")
    UIT["parakeet"]["processor"] = parakeet("cpu")
    g = sh("pip install -q --force-reinstall 'sherpa-onnx==2.0.3+cuda' -f https://k2-fsa.github.io/sherpa/onnx/cuda.html", check=False, timeout=900)
    UIT["parakeet"]["cuda_pakket"] = g.returncode == 0
    if g.returncode == 0:
        UIT["parakeet"]["CUDA"] = parakeet("cuda")
    print("UITKOMST" + json.dumps(UIT, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    try:
        main()
    except BaseException as e:  # ook bij een fout de tussenstand laten zien
        UIT["fout"] = repr(e)
        print("UITKOMST" + json.dumps(UIT, ensure_ascii=False), flush=True)
        raise
