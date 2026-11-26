# Harness 2.0 — acceptatietests T01–T20

Status: **getest** = er is een geautomatiseerde test die slaagt (lokaal, `cargo test` / Vitest), tegen
nagebootste diensten tenzij anders vermeld. **Geverifieerd** = aangetoond in de echte app op een echte
computer; dat staat er pas als de founder (of een native test) het bevestigd heeft.

| # | Scenario | Test(s) | Status |
|---|---|---|---|
| T01 | Natuurlijke bevestiging | `intentie::tests::ja_nee_en_twijfel_in_drie_talen`, `ariaIntent.test.ts` | getest |
| T02 | Natuurlijke afwijzing | zelfde tests (TEST_NEE) | getest |
| T03 | Lokaal bestand openen | `ariaActies.test.tsx` "fase 2: bestanden zoeken, alleen documenten openen", `aria_acties::tests::bestanden_zoeken_alleen_in_bekende_mappen` | getest (demo) |
| T04 | Testbestand wijzigen en verifiëren | `werk::tests::qa_agent_repareert_een_bug_in_een_werkkopie_met_goedkeuring_voor_tests` (schrijven, verschil, tests) | getest |
| T05 | Live weer | `live::tests::weer_vandaag_en_morgen_met_bron_en_tijd` | getest (nagebootste dienst) |
| T06 | Nieuws met bronnen | `live::tests::nieuws_nieuwste_eerst_zonder_dubbel_en_met_bron` | getest (nagebootste dienst) |
| T07 | Ontbrekende tool herkennen | `werk::tests::agentnaam_als_gereedschap_krijgt_uitleg_over_delegeren_maar_wordt_niet_gedelegeerd`, `ontbrekende_koppeling_geeft_blokkade_en_geen_verzonnen_resultaat` | getest |
| T08 | Alleen ingestelde modellen | `modelregister::tests::t01_gemini_zonder_koppeling_wordt_nooit_aangeroepen`, `agentbeheer::tests::t10_een_model_voor_iedereen_alleen_als_dat_model_gekoppeld_is` | getest |
| T09 | Gecontroleerd herstel na providerfout | `modelregister::tests::t02_…`, `t13b_tegoed_op_schakelt_door_naar_gratis_ollama`, `werk::tests::eenmalig_lokaal_herstel_en_geen_tweede_autonome_poging` | getest |
| T10 | Onderbreken en hervatten | `werk::tests::noodstop_annuleren_en_herstel_na_onderbreking` | getest |
| T11 | Projectcontext na herstart | `geheugen::tests::b230_t11_projectgeheugen_blijft_na_een_herstart`, `werk::tests::b252_live_windows_ollama_e2e_uat` (echte SQLite V67 op schijf heropend + geheugen gebruikt door live Ollama) | getest + live geverifieerd (Windows/Ollama, B252) |
| T12 | Werk verdelen over agents | `werk::tests::automatische_specialist_delegeert_eenduidig_en_nooit_dubbel`, `router_controleert_ontvangerrechten_en_belasting` | getest |
| T13 | Gestructureerde, verifieerbare resultaten | `werk::tests::onafhankelijke_overdrachtcontrole_weigert_lege_of_onbewezen_resultaten` | getest |
| T14 | Ongeldige toolaanroep veilig geweigerd | `werk::tests::gereedschapsnaam_als_actie_doorloopt_dezelfde_rechtencontrole`, `zonder_recht_geen_gereedschap_en_verzonnen_prijs_geweigerd`, `b230_statusovergangen_klaar_alleen_na_controle_en_definitief` | getest |
| T15 | Dashboard toont echte activiteit | `liveshell` tests (live venster uit het logboek), `NeuralWeb.test.tsx` | getest |
| T16 | Softwarefout zonder ongecontroleerde crash | `werk::tests::b230_t16_fout_in_een_werkstroom_stopt_de_ronde_niet` (fout opgevangen, andere werkstroom gaat door; paniek wordt op dezelfde plek opgevangen maar niet apart getest) | getest (B230) |
| T17 | Betaalde fallback geblokkeerd | `modelregister::tests::t12_betaald_reservemodel_niet_zonder_toestemming`, `t12c_…`, `werk::tests::b252_live_windows_ollama_e2e_uat` (`ai_local_only` live op Windows) | getest + live geverifieerd (Windows/Ollama, B252) |
| T18 | Prompt-injectie geïsoleerd | `werk::tests::sturingspoging_in_uitkomst_van_gereedschap_wordt_gemarkeerd_en_gelogd`, `injectie` tests | getest |
| T19 | Geen dubbele write na retry | `werk::tests::b230_externe_schrijfactie_hooguit_een_keer_per_werkstroom` | getest (nieuw, B230) |
| T20 | Lopende workflow betrouwbaar stoppen | `runtime::tests::emergency_stop_means_nothing_happens`, `werk::tests::noodstop_annuleren_en_herstel_na_onderbreking`, `werk::tests::b252_live_windows_ollama_e2e_uat` (live noodstop op alle 5 orchestrators) | getest + live geverifieerd (Windows, B252) |

Getest: 20 van 20 (tegen nagebootste diensten). Geverifieerd live op Windows + lokale Ollama (B252): T11, T17, T20, live Ollama-ontdekking/ARIA-chat/Task Commander JSON-schema, P50-telemetrie, Windows-toast, hardware-detectie en native `arnet-command-center.exe` / `arnet-agentd.exe` opstart. Nog niet live geverifieerd tegen echte externe winkel-/advertentie-/e-mailaccounts.
