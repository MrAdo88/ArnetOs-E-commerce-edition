# Acceptatietests "betrouwbare AI-werkplek" (fase 6, B93)

Per verplicht scenario uit de opdracht staat hier welke test het bewijst, en wat echt is en wat
nagebootst. **Nagebootst** betekent: een testserver op de eigen computer speelt de AI, de mailserver
of de app (`youtube::tests::server`, of een nep-uitvoerder in de test). Daarmee is het gedrag van
ARNET bewezen, **niet** dat het echte Gmail, Meta of een betaalde AI precies zo reageert.

Alles draait met `cargo test` in `crates/arnet-core` (en de schermtest met `npm test` in
`apps/command-center`). Eén scenario los draaien: `cargo test --lib <naam van de test>`.

| | Scenario | Test(s) | Echt / nagebootst | Uitkomst |
|---|---|---|---|---|
| A | Klantmail lezen → volledig antwoordconcept → goedkeuring → gecontroleerd versturen | `klantenservice::tests::reply_needs_approval_and_is_sent_as_answer`, `draft_uses_order_facts_from_the_shop`, `runtime::tests::support_mail_is_read_and_reply_sent_only_after_approval`, Vitest "Klantenservice: mail lezen, concept aanpassen, versturen na goedkeuring" | Nagebootste mailbox (IMAP) en mailserver (SMTP); TLS-controle met een echt certificaat (`imap_over_tls_checks_the_certificate`) | ✅ |
| B | Campagnevraag → juiste specialisten → complete campagne en contentplanning | **nieuw** `assistent::tests::a_campaign_request_reaches_the_right_specialists_and_returns_both_results` | Nagebootste AI. Met een echt model: zie de meting (team waar verwacht) | ✅ na herstel (zie hieronder) |
| C | Verkoopanalyse → echte of duidelijk gemarkeerde testgegevens → juiste berekeningen en bronnen | `finance::tests::*` (6), `dashboard::tests::nothing_linked_is_none_never_zero`, `real_orders_give_totals_series_and_only_a_covered_comparison`, `opdracht::tests::verkoop_zonder_webshop_is_geen_nul_en_met_webshop_uit_de_bestellingen`; demo-cijfers heten "DEMO" op het scherm (Vitest) | Rekenwerk door ARNET zelf, met testbestellingen; geen echte Shopify | ✅ |
| D | Terugkerende briefing → op tijd → resultaat bewaard en gemeld | `planner::tests::a_due_briefing_runs_once_as_normal_work_and_records_the_result` (**uitgebreid**: precies één melding, niet herhaald) | Nagebootste tijd en werkstroom | ✅ |
| E | Herstart tijdens taak → herstel zonder dubbele externe actie | **nieuw** `apps::tests::herstart_tijdens_uitvoering_wordt_onzeker_en_nooit_dubbel`, **nieuw** `klantenservice::tests::timeout_or_restart_while_sending_is_uncertain_until_the_user_checks`, **nieuw** `facturatie::tests::timeout_or_restart_while_sending_an_invoice_is_never_retried_blindly`, `werk::tests::noodstop_annuleren_en_herstel_na_onderbreking`, `approvals::tests::approved_items_are_executed_once`, `growth_content::tests::afwijzen_afgebroken_upload_en_noodstop` | Nagebootste crash (status zoals een afgebroken proces die achterlaat) | ✅ na herstel |
| F | Gemiste planning door slaapstand → juist inhaalbeleid | `planner::tests::missed_runs_after_sleep_follow_the_catch_up_policy_without_a_flood`, `runtime` (onderbreking met van/tot) | Nagebootste tijd (6 dagen uit) | ✅ |
| G | Ontbrekende koppeling → duidelijke blokkade, geen verzonnen resultaat | **nieuw** `werk::tests::ontbrekende_koppeling_geeft_blokkade_en_geen_verzonnen_resultaat`, `apps_gebruik` ("Koppel eerst …"), `finance::tests::no_report_without_shop_data`, `dashboard::tests::nothing_linked_is_none_never_zero` | Nagebootste AI die na de fout tóch "3 mails gelezen" probeert | ✅ na herstel |
| H | Budget op → betaalde taak stopt, geen andere betaalde AI | `werk::tests::budget_op_blokkeert_netjes`, `werkstroom_vraagt_json_vorm_en_wacht_bij_betaalde_ai_zonder_toestemming`, `planner::tests::blocked_agent_paid_money_and_unknown_cost_are_honest`, `agentconfig` (reserveren, geen stille betaalde fallback) | Nagebootste betaalde AI; **geen** echte betaalde rekening (bewust, zonder toestemming) | ✅ |
| I | Noodstop → geen nieuwe achtergrondacties | `planner::tests::emergency_stop_blocks_background_runs_and_run_now`, `runtime::tests::emergency_stop_means_nothing_happens`, `stop_between_approval_and_execution_blocks_execution`, `approvals::tests::emergency_stop_blocks_requests` | Echte noodstop-bestand op schijf | ✅ |
| J | Tijdzone- en zomertijdwissel → voorspelbaar | `planner::tests::next_moments_respect_weekdays_months_and_daylight_saving` (Europe/Amsterdam, maart en oktober 2026); hele kern ook met `TZ=Europe/Amsterdam` | Echte tijdzonedatabase (chrono-tz) | ✅ |
| K | Externe API-time-out → onzeker resultaat veilig afhandelen | `apps::tests::mislukt_onzeker_afgewezen_en_gepland`, `ad_actions::tests::mislukt_of_onzeker_is_nooit_uitgevoerd`, `growth_channels` (onzeker na 24 uur), **nieuw** klantenservice- en facturatietests hierboven, Vitest "Klantenservice: time-out bij versturen is onzeker" | Nagebootste time-out | ✅ na herstel |
| L | Onvolledige specialist-output → aanvullen of eerlijk melden | `assistent::tests::an_empty_or_promise_only_result_is_reported_as_incomplete`, `werk::tests::onafhankelijke_overdrachtcontrole_weigert_lege_of_onbewezen_resultaten`, `klaar_zonder_bewijs_of_met_afgekeurde_controle_telt_niet` | Nagebootste AI | ✅ |

## Wat de acceptatietests aan het licht brachten (en is hersteld)

1. **E: een herstart midden in een externe actie liet die eeuwig op "bezig" staan.** Gmail/Outlook
   versturen, Meta-posts, Notion en webhooks (`app_actions`): er werd nooit iets dubbel gedaan (de
   goedkeuring is vóór het uitvoeren al gemarkeerd), maar de gebruiker zag "bezig" zonder einde.
   Nu: na 10 minuten heet het eerlijk **onzeker** ("kijk in de app zelf of het gelukt is voordat je
   het opnieuw doet"). Hetzelfde voor een klantantwoord en een factuur die na een herstart op
   "wacht" bleven hangen.
2. **K: een time-out van de mailserver heette "mislukt".** Een time-out kan betekenen dat de mail
   tóch is aangekomen. Wie dan op "opnieuw versturen" drukte, kon de klant twee keer mailen.
   Nu: een klantantwoord wordt **onzeker**. Opnieuw versturen kan pas als de gebruiker heeft
   gekeken en "Wel aangekomen" of "Niet aangekomen" heeft gekozen. Een factuur gaat terug naar
   concept met de waarschuwing "Onzeker: kijk in je verzonden mail voordat je opnieuw verstuurt".
   Het factuurnummer is dan nog niet vergeven, dus er ontstaat geen gat in de nummering.
3. **G: een ontbrekende koppeling werd "klaar gemeld zonder bewijs".** Het resultaat was al eerlijk
   (mislukt, niets verzonnen), maar de reden zei niet wat de gebruiker moet doen, en de agent
   probeerde het eerst nog een paar keer. Nu: meteen **geblokkeerd** met "Ontbrekende koppeling:
   Koppel eerst Gmail of Outlook (pagina Apps)", zonder nieuwe pogingen of extra AI-aanroepen.
4. **B: na teamwerk met twee of meer resultaten stonden korte resultaten niet zelf in het gesprek.**
   Alleen de samenvatting van de AI stond er, en een klein model kan daarin iets weglaten. Nu
   staat bij een maak- of schrijfvraag elk echt resultaat volledig (uitklapbaar) onder het
   antwoord.

## Hersteld na de meting met echte modellen (fase 6)

5. Een Arabische vraag kreeg bij een AI-fout een Nederlandse melding: nu in de taal van de vraag.
6. Een antwoord dat ophield na "Here's a product description:" stond er zonder uitleg. Nu zegt ARIA
   eerlijk dat het antwoord daar ophield. Zet het model de tekst in een los veld, dan wordt die
   getoond.
7. "Ik geef het door aan het marketingteam … de resultaten verschijnen later", terwijl niemand was
   ingeschakeld: zulke zinnen haalt ARIA nu weg als er geen werk is gestart.

## Wat níet is bewezen

- Geen enkele test gebruikt een echte betaalde AI, echte Gmail/Outlook, Meta of Shopify. Dat
  vraagt sleutels en (voor betaalde AI) jouw toestemming.
- Slaapstand en herstart zijn nagebootst in de database, niet met een echte computer die slaapt.
- De gesprekskwaliteit met een echt (gratis) model staat in de meting van fase 6 (zie
  `docs/VOORTGANG.md`).
