#!/usr/bin/env python3
"""Vergelijkt uitkomst-openjarvis.tsv met uitkomst-arnet.tsv (B143) en toont de verschillen."""
import pathlib
d = pathlib.Path(__file__).resolve().parent
q = (d / "vragen-en.txt").read_text().splitlines()
o = [l.split("\t") for l in (d / "uitkomst-openjarvis.tsv").read_text().splitlines()]
a = [l.split("\t") for l in (d / "uitkomst-arnet.tsv").read_text().splitlines()]
assert len(q) == len(o) == len(a), "ongelijk aantal regels"
score = sum(abs(float(x[0]) - float(y[0])) < 0.0015 for x, y in zip(o, a))
niveau = sum(x[1] == y[1] for x, y in zip(o, a))
print(f"{len(q)} vragen: score gelijk {score}, niveau gelijk {niveau}")
for i, (x, y) in enumerate(zip(o, a)):
    if x != y:
        print(f"  verschil: {q[i]!r} OpenJarvis {x} ARNET {y}")
