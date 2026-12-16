# ARNET: blijvende VoXtream3-stem (B520). Laadt het model één keer en leest daarna regels van stdin.
# Elke regel is JSON: {"text": ..., "lang": "nl", "prompt": pad-naar-stemvoorbeeld, "out": pad.wav, "speed": 1.0}
# Antwoord op stdout, één regel per opdracht: "OK <pad>" of "FOUT <reden>". Bij de start: "KLAAR".
# Andere uitvoer van de bibliotheken gaat naar stderr, zodat stdout alleen deze regels bevat.
# Met "--proef <prompt> <uit.wav>" spreekt hij één zin uit en stopt (bij het installeren: alle
# modelbestanden worden dan opgehaald en gecontroleerd dat het werkt).
import json
import os
import sys
from itertools import repeat
from pathlib import Path

PROTOCOL = sys.stdout
sys.stdout = sys.stderr


def say(line):
    PROTOCOL.write(line.replace("\n", " ").replace("\r", " ") + "\n")
    PROTOCOL.flush()


def use_bundled_espeak():
    # VoXtream3 zoekt bij het laden een espeak-ng-programma op PATH, ook al gebruikt het daarna de
    # bibliotheek. Op Windows staat dat programma er meestal niet; het pakket espeakng-loader brengt
    # wel een eigen espeak-ng-bibliotheek met taaldata mee. Die gebruiken we dan, zonder iets op de
    # computer zelf te installeren.
    try:
        import espeakng_loader
    except ImportError:
        return
    os.environ.setdefault("ESPEAK_LIBRARY", espeakng_loader.get_library_path())
    os.environ.setdefault("ESPEAK_DATA_PATH", espeakng_loader.get_data_path())
    from voxtream.utils.text import phonemizer

    if phonemizer.ESpeak._ESPEAK_LIB is None:
        phonemizer.ESpeak._ESPEAK_LIB = "espeak-ng"
        phonemizer.ESpeak._ESPEAK_VER = "1.52"
        phonemizer.ESpeak.is_available = classmethod(lambda cls: True)


def main():
    use_bundled_espeak()
    import numpy as np
    import soundfile as sf
    from voxtream.generator import SpeechGenerator, SpeechGeneratorConfig
    from voxtream.resources import find_file

    with open(find_file("configs/generator.json"), encoding="utf-8") as f:
        cfg = json.load(f)
    cfg["cpu_threads"] = max(1, int(os.environ.get("ARNET_VOXTREAM_THREADS", "4")))
    config = SpeechGeneratorConfig(**cfg)
    with open(find_file("configs/speaking_rate.json"), encoding="utf-8") as f:
        rate_cfg = json.load(f)
    gen = SpeechGenerator(config, rate_cfg)
    prompts = {}

    def speak(text, lang, prompt, out, speed):
        if prompt not in prompts:
            prompts[prompt] = gen.encode_prompt(Path(prompt))
        rate = None
        if abs(speed - 1.0) > 0.05:
            rate = repeat(min(6.0, max(2.0, 4.0 * speed)))
        frames = [
            frame
            for frame, _ in gen.generate_stream(
                prompt_audio_path=Path(prompt),
                text=text,
                language=lang,
                speaking_rate=rate,
                prompt_encoding=prompts[prompt],
            )
        ]
        if not frames:
            raise RuntimeError("geen geluid gemaakt")
        sf.write(out, np.concatenate(frames), config.mimi_sr, subtype="PCM_16")

    if len(sys.argv) >= 4 and sys.argv[1] == "--proef":
        speak("Hallo, ik ben ARIA. Deze stem werkt.", "nl", sys.argv[2], sys.argv[3], 1.0)
        say("OK " + sys.argv[3])
        return

    say("KLAAR")
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
            speak(str(req["text"]), str(req.get("lang") or "nl"), str(req["prompt"]), str(req["out"]), float(req.get("speed") or 1.0))
            say("OK " + str(req["out"]))
        except Exception as e:  # noqa: BLE001 - elke fout wordt één regel voor ARNET
            say("FOUT " + (str(e) or e.__class__.__name__)[:300])


if __name__ == "__main__":
    try:
        main()
    except Exception as e:  # noqa: BLE001
        say("FOUT " + (str(e) or e.__class__.__name__)[:300])
        sys.exit(1)
