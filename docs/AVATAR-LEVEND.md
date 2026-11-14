# ARNET Avatar Collection — fase 3D: levende avatars

**Stand: ontwikkelbranch, niet samengevoegd.** Vervolg op de audit van 13-11-2026.

## Audit (wat er stond)
- 26 presets (13 man, 13 vrouw), keuzescherm, opslag per agent (`AgentProfile.avatar`).
- 3D = bustes van bolletjes die onderling vooral in kleur en haar verschilden; beweging = alleen een beetje draaien en deinen.
- Niet aanwezig: knipperen, kijken, gezichtsuitdrukkingen, mond/lipsync, eigen uiterlijk per personage, ARIA-avatar, aanpas-studio, snelheidsmeting.

## Wat deze fase bouwt
- **Nieuwe tekenroutine** (`avatarSdfRenderer.ts`): één eigen WebGL2-shader tekent een zacht gevormd personage (hoofd, ogen met iris en glans, oogleden, wenkbrauwen, neus, mond met tanden, haar, baard, kleding, bril, koptelefoon, oorbellen). Geen externe modellen, geen downloads, geen AI-kosten.
- **Eigen uiterlijk per personage** (`avatarLooks.ts`): gelaatsvorm, oogkleur, kapselvariant, baard, kleding (pak, hoodie, T-shirt, coltrui, tech-jack) en accessoires. Malik en Nia hebben de urban/streamer-uitstraling (hoodie, koptelefoon).
- **Animatie-engine** (`avatarAnimator.ts`): ademen, knipperen, kleine oogbewegingen, hoofdbewegingen en uitdrukkingen voor rust, luistert, denkt, spreekt, bezig, klaar, let op en wacht op jou. Elke waarde schuift vloeiend naar zijn doel; alles is begrensd en eindig (geen NaN/Infinity). Pauze, onbekende toestand of "minder beweging" = exact de rustpose.
- **Eerlijke mond**: de mond beweegt alleen op echte geluidssterkte. Zonder gemeten geluid blijft hij dicht.
- **Zwakke computers**: het onderdeel meet bij het starten echt hoe lang één beeld duurt. Traag = lagere kwaliteit en 20 beelden per seconde; veel te traag = de oude eenvoudige buste; geen WebGL2 = het getekende plaatje.
- **Keuzescherm**: het grote voorbeeld beweegt en heeft knoppen om de reacties te bekijken.

## Bewijs
- `npm run typecheck`, `npm test`, `npm run build`.
- `node tests/avatar-living.mjs`: echte beeldtest in Chromium (WebGL2) van alle 26: zichtbaar, verandert bij knipperen/praten/draaien, ongeldige waarden maken het beeld niet leeg, rustpose komt exact terug. Platen: `docs/img/avatars-levend.png` en `docs/img/avatars-levend-uitdrukkingen.png`.

## NIET GETEST
- Echte grafische kaart: de beeldtest draaide op software-rendering (SwiftShader, Linux). Windows, macOS en een echte GPU: niet getest.
- Lipsync met echte spraak in de app: de engine is getest met gemeten waarden, maar nog niet aangesloten op de stem van ARIA.
- Geheugengebruik bij vaak wisselen van avatar: niet gemeten.

## Wat nog ontbreekt (eerlijk)
- Dit is een grote stap vooruit, maar **geen Fortnite/Pixar-niveau**. Dat niveau vraagt handgemaakte 3D-modellen van een 3D-artiest of gekochte/gegenereerde modellen: dat kost geld en is een beslissing van de founder.
- Alleen buste (hoofd en schouders): nog geen armen, handen of zwaaien.
- ARIA heeft nog geen eigen avatar uit deze collectie; koppeling met de stem (luistert/denkt/spreekt) is de volgende stap.
- Aanpas-studio (huid, haar, kleding kiezen), eerste-keer-wizard voor ARIA, opslag per account, gratis/premium-indeling.

## Fase 5, deel 1 (B108): avatar van ARIA
- Kiezen: Instellingen → Weergave → "Avatar van ARIA kiezen". Leeg = het vaste portret.
- Boven de stemweergave in de rechterbalk; volgt de echte stemtoestand (luistert, denkt, spreekt).
- De mond volgt de gemeten geluidssterkte van de voorgelezen stem (dezelfde meting als de rode balken).
- NIET GETEST: met een echte microfoon en echte voorgelezen stem in de geïnstalleerde app; Windows, macOS, echte grafische kaart.

## Fase 4, deel 1 (B109): aanpas-studio
- Openen: Instellingen → Weergave → "Uiterlijk aanpassen" (ARIA), of Mijn team → agent bewerken → "Uiterlijk aanpassen".
- Keuzes: huid, kapsel, kapselvorm, haarkleur, ogen, kleding, kleuren, baard, bril, koptelefoon, oorbellen. Live voorbeeld met reacties.
- Opslag: `avatar_custom` in de weergave-instellingen; blijft bewaard na herstart en update. Plaat: `docs/img/avatars-aanpas-studio.png`.
- NIET GETEST: de studio doorklikken in de geïnstalleerde app; Windows, macOS, echte grafische kaart.
- Nog niet: gezichtsvorm aanpassen, achtergronden en effecten, wizard bij het eerste gebruik, gratis/premium-indeling.

## Fase 4, deel 2 (B110): wizard bij het eerste gebruik en edities
- Eerste scherm van de welkomstwizard: man/vrouw, personages, bewegend voorbeeld, aanpas-studio. Later wijzigen: Instellingen → Weergave.
- `avatarEditions.ts`: aanbevolen man en vrouw per editie, en de centrale indeling gratis/premium (nu alles gratis).
- NIET GETEST: de wizard doorlopen in de geïnstalleerde app; Windows, macOS, echte grafische kaart.
- Nog niet: eigen kleding, kleuren en effecten per editie (bijv. RGB-effecten voor streamers); armen en gebaren.
