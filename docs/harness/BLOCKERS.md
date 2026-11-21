# Harness 2.0 — blokkades

| Blokkade | Gevolg | Wie lost het op |
|---|---|---|
| GitHub Actions draait niet (betalingsachterstand) | Alle controles lokaal; samenvoegen alleen met akkoord van de founder | Founder |
| Geen echte Windows-/macOS-machine in de ontwikkelomgeving | "Geverifieerd in de echte app" kan Claude niet zelf aantonen; alleen met tests en de demo | Founder test na elke update |
| Geen echte sleutels voor betaalde AI-diensten in tests (bewust) | Modelrouter getest tegen nagebootste diensten | — (zo hoort het) |
| Echte winkel/Meta/Gmail niet gekoppeld in de testomgeving | Schrijfacties getest tegen nagebootste servers | Founder (koppelingen) |
| GitHub Actions start sinds 21-11 (±01:00) geen enkele taak meer: eerst faalde alleen de Intel-Mac-taak (0.24.23), daarna ook de eerste Linux-taak (0.24.24, run 44854137652, binnen 2 s, zonder stappen). Waarschijnlijk is het Actions-budget op | Geen nieuwe release mogelijk: 0.24.23, 0.24.24 en 0.24.25 staan op main maar niet in het updatekanaal (dat staat op 0.24.22). Op 21-11 13:08 opnieuw bevestigd: de taken van #421 en #422 stopten binnen 3 seconden | Founder: betaling/budget bij GitHub → Settings → Billing |
