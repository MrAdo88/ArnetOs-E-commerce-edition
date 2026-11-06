# Acceptatie persoonlijke teams (B87/B100, fase G)

Per scenario uit de opdracht: waar het bewezen is en wat **niet** echt getest is.
Kern = Rust-test in `crates/arnet-core`; Vitest = schermtest tegen de demo-backend (`src/Teams.test.tsx`).
Mocks bewijzen geen echte inlog bij Google, GitHub of Apple.

| # | Scenario | Bewijs | Stand |
|---|---|---|---|
| 1 | Nieuwe gebruiker registreert met e-mail en maakt een persoonlijk team | Kern `registreren_met_bevestiging_en_bestaand_adres_b100`, `start_maakt_team_zonder_duplicaten_ook_bij_herhalen`; Vitest "nieuwe gebruiker: registreert…" | ✅ nagebootste Supabase; ⏳ echt project |
| 2 | Apple, Google en GitHub met echte providerconfiguratie | Kern `inloggen_met_google_via_pkce_b100` (nagebootst), knoppen alleen bij aangezette aanmelders (Vitest) | ⛔ wacht op providerconfiguratie (`ACCOUNT-INSTELLEN.md`) |
| 3 | Annuleren en verlopen login begrijpelijk | Kern `annuleren_valse_terugkeer_en_uitgezette_aanmelder_b100`, `verlopen_sessie_logt_uit…`; Vitest Apple/Google/GitHub | ✅ nagebootst |
| 4 | Onderbroken onboarding hervat zonder verlies | Kern `concept_wordt_hervat_en_krijgt_een_vaste_sleutel`; Vitest "onderbroken wizard…" | ✅ |
| 5 | Herhaald afronden maakt geen duplicaten | Kern `start_maakt_team_zonder_duplicaten…`, `fout_halverwege_maakt_bij_opnieuw_niets_dubbel`; Vitest | ✅ |
| 6 | Twee agents met dezelfde rol onafhankelijk | Kern (fase B) + Vitest (Mila en Sam, eigen specialisme) | ✅ |
| 7 | ARIA routeert naar persoonlijke specialisten | Kern fase B (ARIA ziet alleen actieve agents met specialisme) | ✅ kern; ⏳ met een echt AI-model |
| 8 | Hernoemde agent blijft gekoppeld aan bestaande taken | Kern fase B (stabiel ID) + Vitest "Mijn team: hernoemen…" | ✅ |
| 9 | Workspace A kan niet bij kennis, sleutels of taken van B | Kern fase B `workspaces_are_isolated_from_each_other` | ✅ kern |
| 10 | NL, EN en AR door de volledige wizard | Vitest (alle sleutels in 3 talen; Engels en Arabisch, RTL, Arabische foutmelding); schermafbeelding Arabisch | ✅ wizard, navigatie, account, Mijn team; ⏳ overige schermen nog Nederlands |
| 11 | Bestaande gebruikers behouden alle gegevens | Kern `bestaande_gebruiker_verliest_niets` + fase B migratie V44; Vitest "bestaande gebruiker…" | ✅ |
| 12 | Ontbrekende AI of koppelingen eerlijk als blokkade | Wizard: "Nog in te stellen" (AI, Shopify, e-mail); kern `missing_connections` | ✅ |
| 13 | Instructies kunnen rechten of budget niet verhogen | Kern fase B (profiel verandert nooit rechten/budget); persoonlijke agents € 0 (Vitest) | ✅ |
| 14 | Archiveren laat geen verweesde planning achter | Kern `archiveren_laat_geen_verweesde_automatisering_achter_b100`; Vitest | ✅ |
| 15 | Uitloggen en inloggen met ander account lekt niets | Kern `ander_account_lekt_niets_van_het_vorige_b100` | ✅ nagebootst |
| 16 | Later team, taal en voorkeuren wijzigen | Vitest "Instellingen: taal…", "Mijn team…"; kern `talen_en_tijdzone_b100` | ✅ |

Niet getest: een echte installatie op Windows, macOS of Linux met dit scherm; een echt Supabase-project;
echte Google-, GitHub- en Apple-logins; ARIA met een echt AI-model.
