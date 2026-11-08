# ARNET Avatar Collection — fase 2 (catalogus en keuzescherm)

**Status: ontwikkelbranch, nog niet gemerged. Dit is GEEN 3D-release.**

## Wat deze fase werkelijk bouwt
- 26 gratis presets: 13 mannelijk, 13 vrouwelijk; uiteenlopende professionele, urban, gaming, creatieve en futuristische stijlen.
- Originele, lichte **2D-conceptillustraties**, getekend met SVG. Dit zijn geen 3D-modellen.
- Keuzemodal met filters, preview, annuleren en expliciete bevestiging.
- Keuze tijdens onboarding per nieuw agentprofiel en na installatie bij Mijn team.
- Opslag via het bestaande SQLite-veld `AgentProfile.avatar` (geen database-migratie).
- Bestaande statusring en werkstatus blijven bruikbaar; een lege avatar-keuze behoudt de eerdere portretten.
- Nieuwe keuzes worden ook getoond bij Agents, Home, Workspace en in de agentlijst van de rechterzijbalk.

## Nog niet gebouwd
- Echte 3D-assets, lichaamsmodellen, morph targets, visemen of lipsynchronisatie.
- ARIA's aparte vaste portret wordt in een latere integratiefase aanpasbaar.
- Uitgebreide huidtoon-/kleding-/lichaamscustomization hoort bij fase 4.
- Vervolgtesten op Windows/macOS/Linux en echte spraak vereisen aparte acceptatie.

## Compatibiliteit en regels
Agent-ID's, bestaande `public/agents/*.webp` en werkstromen blijven ongewijzigd. Avatar is een visuele voorkeur, nooit een rol, recht, budget of werkstroom-ID. Assets blijven lokaal en werken offline.

## Verificatie
`cd apps/command-center && npm run typecheck && npm test && npm run build`

Lever PASS/FAIL-bewijs per exacte commit SHA. Green CI is vereist voordat PR ooit Ready wordt. Geen merge zonder apart akkoord.
