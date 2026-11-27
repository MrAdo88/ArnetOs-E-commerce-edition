"""BPE-tokenizer van Parakeet TDT v3 (uit `tokenizer.json` van nvidia/parakeet-tdt-0.6b-v3), om eigen woorden
als "hotwords" in tokens om te zetten voor sherpa-onnx (B371). Zelfde werkwijze als in de kern."""

from __future__ import annotations

import json
from pathlib import Path


class Bpe:
    def __init__(self, tokenizer_json: Path, tokens_txt: Path):
        t = json.loads(Path(tokenizer_json).read_text(encoding="utf-8"))
        self.rank = {tuple(m if isinstance(m, list) else m.split(" ")): i for i, m in enumerate(t["model"]["merges"])}
        self.vocab = {l.rsplit(" ", 1)[0] for l in Path(tokens_txt).read_text(encoding="utf-8").splitlines() if l.strip()}

    def woord(self, w: str) -> list[str] | None:
        sym = list("▁" + w)
        while len(sym) > 1:
            best = min(((self.rank.get((a, b), 1 << 30), i) for i, (a, b) in enumerate(zip(sym, sym[1:]))), default=(1 << 30, -1))
            if best[0] == 1 << 30:
                break
            i = best[1]
            sym[i : i + 2] = [sym[i] + sym[i + 1]]
        return sym if all(s in self.vocab for s in sym) else None

    def frase(self, f: str) -> str | None:
        delen = []
        for w in f.split():
            t = self.woord(w)
            if t is None:
                return None
            delen += t
        return " ".join(delen)
