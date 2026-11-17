#!/usr/bin/env python3
"""Draait de ECHTE OpenJarvis-moeilijkheidsinschatting (complexity.py) op de testvragen (B143).

Gebruik: python3 tools/bench/openjarvis-complexity.py <pad/naar/openjarvis/src/openjarvis/learning/routing/complexity.py> tools/bench/vragen-en.txt
Schrijft per vraag "score<TAB>niveau" naar stdout-bestand ...-openjarvis.tsv en meldt de tijd.
"""
import sys, time, types, pathlib

# complexity.py importeert twee OpenJarvis-typen die voor de berekening niet nodig zijn: lege stand-ins.
for mod, attrs in {"openjarvis": {}, "openjarvis.core": {}, "openjarvis.core.types": {"RoutingContext": dict},
                   "openjarvis.learning": {}, "openjarvis.learning._stubs": {"QueryAnalyzer": object}}.items():
    m = types.ModuleType(mod)
    for k, v in attrs.items():
        setattr(m, k, v)
    sys.modules[mod] = m
src = pathlib.Path(sys.argv[1]).read_text()
mod = types.ModuleType("oj_complexity")
sys.modules["oj_complexity"] = mod
ns = mod.__dict__
exec(compile(src, sys.argv[1], "exec"), ns)
score = ns["score_complexity"]
vragen = pathlib.Path(sys.argv[2]).read_text().splitlines()
TIERS = {"trivial": "triviaal", "simple": "eenvoudig", "moderate": "gemiddeld", "complex": "moeilijk", "very_complex": "zeer_moeilijk"}
results = []
start = time.perf_counter()
for _ in range(20):
    results = [score(v) for v in vragen]
elapsed = time.perf_counter() - start
out = pathlib.Path(sys.argv[2]).with_name("uitkomst-openjarvis.tsv")
out.write_text("".join(f"{r.score:.3f}\t{TIERS[r.tier]}\n" for r in results))
print(f"OpenJarvis (Python): {len(vragen)} vragen x 20 = {len(vragen)*20} keer in {elapsed*1000:.1f} ms -> {elapsed/len(vragen)/20*1e6:.2f} µs per vraag")
