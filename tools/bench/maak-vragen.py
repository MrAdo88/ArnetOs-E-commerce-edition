#!/usr/bin/env python3
"""Maakt een vaste, herhaalbare set Engelse testvragen voor de vergelijking ARNET ↔ OpenJarvis (B143)."""
import itertools, pathlib
subj = ["the weather", "my invoice", "a python function", "the integral of x^2", "our marketing plan", "this contract", "the sales report", "a SQL query", "the derivative of sin(x)", "a short poem"]
verbs = ["What is", "Explain", "Compare", "Write a story about", "Calculate", "Fix this: ```def f(x): return x+1```", "Analyze step by step", "Summarize", "Create a design for", "Why does"]
tails = ["", "?", " and then compare the pros and cons.", " First list the facts, next evaluate them.", " 1. Find data 2. Draw conclusions 3. Report?", " Be brief.", " Additionally, include a table and furthermore a chart."]
out = []
for v, s, t in itertools.product(verbs, subj, tails):
    out.append(f"{v} {s}{t}".strip())
out += ["hi", "thanks!", "ok", "yes"]
p = pathlib.Path(__file__).with_name("vragen-en.txt")
p.write_text("\n".join(out) + "\n")
print(len(out), "vragen ->", p)
