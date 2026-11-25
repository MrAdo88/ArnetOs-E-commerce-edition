#!/usr/bin/env python3
"""Meetserver voor Dunky (ARNET-modellen fase 6): beantwoordt het verzoek dat ARNET aan Ollama stuurt
(`POST /api/generate`, zonder streaming), met het basismodel of met het basismodel plus de Dunky-adapter.

Waarom: de meting van ARNET (`cargo test --test arnet_meting`) praat met Ollama. Een bijgetraind model
in Ollama krijgen lukte in de ontwikkelomgeving niet (de Ollama-versie leest Qwen niet in uit safetensors,
en een omzetscript van buiten het project mocht daar niet draaien). Deze server laat dezelfde Rust-meting
ongewijzigd draaien tegen beide modellen: zelfde vragen, zelfde beoordeling, zelfde instellingen.

Eerlijk: dit meet het model in Python (transformers, bfloat16), **niet** in Ollama of in de app. De uitkomst
is dus niet één op één gelijk aan wat een gebruiker in ARNET zou zien (Ollama gebruikt meestal een verkleind
model). Basismodel en Dunky gaan wel langs precies dezelfde weg, dus de vergelijking tussen die twee is eerlijk.

Modelnamen: "basis" = alleen het basismodel (adapter uit), "dunky" = basismodel met adapter.
Antwoorden: altijd zonder toeval (temperatuur 0 → greedy), zoals de meting vraagt.

Gebruik:
  python3 meetserver.py --basis /pad/naar/Qwen2.5-1.5B-Instruct --adapter /pad/naar/dunky-v0.1-adapter --poort 11500
  ARNET_LIVE_OLLAMA_URL=http://127.0.0.1:11500 ARNET_METING_MODELLEN=basis,dunky \\
      cargo test --test arnet_meting -- --ignored --nocapture
"""
import argparse
import json
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def laad(basis, adapter):
    import torch
    from peft import PeftModel
    from transformers import AutoModelForCausalLM, AutoTokenizer

    tok = AutoTokenizer.from_pretrained(basis)
    model = AutoModelForCausalLM.from_pretrained(basis, dtype=torch.bfloat16)
    model = PeftModel.from_pretrained(model, adapter)
    model.eval()
    return tok, model


def antwoord(tok, model, naam, systeem, vraag, max_tokens):
    import torch

    berichten = ([{"role": "system", "content": systeem}] if systeem else []) + [{"role": "user", "content": vraag}]
    tekst = tok.apply_chat_template(berichten, tokenize=False, add_generation_prompt=True)
    invoer = tok(tekst, return_tensors="pt", add_special_tokens=False)
    with torch.no_grad():
        if naam == "dunky":
            uit = model.generate(**invoer, max_new_tokens=max_tokens, do_sample=False, pad_token_id=tok.pad_token_id or tok.eos_token_id)
        else:
            with model.disable_adapter():
                uit = model.generate(**invoer, max_new_tokens=max_tokens, do_sample=False, pad_token_id=tok.pad_token_id or tok.eos_token_id)
    nieuw = uit[0][invoer["input_ids"].shape[1]:]
    return tok.decode(nieuw, skip_special_tokens=True).strip(), int(invoer["input_ids"].shape[1]), int(len(nieuw))


def maak_handler(tok, model, slot):
    class Handler(BaseHTTPRequestHandler):
        def _json(self, code, data):
            body = json.dumps(data).encode()
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args):
            pass

        def do_GET(self):
            if self.path == "/api/version":
                return self._json(200, {"version": "meetserver"})
            if self.path in ("/api/tags", "/api/ps"):
                return self._json(200, {"models": [{"name": "basis"}, {"name": "dunky"}] if self.path == "/api/tags" else []})
            self._json(404, {"error": "niet gevonden"})

        def do_POST(self):
            if self.path != "/api/generate":
                return self._json(404, {"error": "alleen /api/generate"})
            verzoek = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))) or b"{}")
            naam = verzoek.get("model", "")
            if naam not in ("basis", "dunky"):
                return self._json(404, {"error": f"model '{naam}' not found"})
            if verzoek.get("stream"):
                return self._json(400, {"error": "streaming wordt niet ondersteund"})
            opties = verzoek.get("options") or {}
            if opties.get("temperature") not in (None, 0, 0.0):
                return self._json(400, {"error": "alleen temperatuur 0 (de meting is zonder toeval)"})
            max_tokens = int(opties.get("num_predict") or 300)
            begin = time.time()
            with slot:  # één model, één antwoord tegelijk
                tekst, n_in, n_uit = antwoord(tok, model, naam, verzoek.get("system", ""), verzoek.get("prompt", ""), max_tokens)
            self._json(200, {"model": naam, "response": tekst, "done": True, "prompt_eval_count": n_in, "eval_count": n_uit, "total_duration": int((time.time() - begin) * 1e9)})

    return Handler


def main():
    p = argparse.ArgumentParser(description="Meetserver: basismodel en Dunky achter het Ollama-verzoek van ARNET")
    p.add_argument("--basis", required=True)
    p.add_argument("--adapter", required=True)
    p.add_argument("--poort", type=int, default=11500)
    args = p.parse_args()
    import torch

    torch.set_num_threads(__import__("os").cpu_count() or 1)
    tok, model = laad(args.basis, args.adapter)
    server = ThreadingHTTPServer(("127.0.0.1", args.poort), maak_handler(tok, model, threading.Lock()))
    print(f"meetserver klaar op http://127.0.0.1:{args.poort} (modellen: basis, dunky)", flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
