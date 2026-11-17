# Meting: ARNET-modelkeuze tegen OpenJarvis (AUIC fase 7, B143)

Vergelijkt de moeilijkheidsinschatting van ARNET (`crates/arnet-core/src/modelkeuze.rs`, overgenomen uit
OpenJarvis) met de **echte** OpenJarvis-code (`complexity.py`, commit `3b1aa17`) op dezelfde 704 Engelse
vragen en dezelfde machine. Ook meet het de extra tijd van de scanner (`injectie.rs`) en het zoeken naar
werkwijzen (`werkwijzen.rs`).

```sh
python3 tools/bench/maak-vragen.py                       # maakt vragen-en.txt (704 vragen, vast)
python3 tools/bench/openjarvis-complexity.py <openjarvis>/src/openjarvis/learning/routing/complexity.py tools/bench/vragen-en.txt
cd crates/arnet-core && ARNET_BENCH=../../tools/bench cargo test --release --lib meting_ -- --ignored --nocapture
python3 tools/bench/vergelijk.py
```

## Uitkomst 17-11-2026 (cloudmachine, 4 kernen Intel Xeon, Python 3.13, Rust 1.97, release-stand)

| Meting | Uitkomst |
|---|---|
| Zelfde score als OpenJarvis | **704 van 704** (na herstel, zie hieronder) |
| Zelfde niveau (triviaal … zeer moeilijk) | **704 van 704** |
| Tijd per vraag, OpenJarvis (Python) | 22,1 µs |
| Tijd per vraag, ARNET (Rust) | 1,1–1,3 µs (±17× sneller) |
| Scanner op ±100 kB uitkomst van gereedschap | 0,33 ms per keer |
| Werkwijzen zoeken in 200 taken | 0,6–0,7 ms per keer |

De eerste meting gaf 646 van 704 gelijke niveaus: de woordparen van OpenJarvis ("write … story",
"generate … code") ontbraken in de overname. Hersteld en vastgelegd in de test
`creatieve_woordparen_zoals_openjarvis`.

Wat dit **niet** meet: de snelheid of kwaliteit van de AI-modellen zelf (vraagt Ollama met modellen, niet in
deze omgeving), Nederlandse vragen (OpenJarvis kent geen Nederlands; ARNET heeft daar eigen woorden bij),
Windows of macOS.
