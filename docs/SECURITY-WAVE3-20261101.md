> Historische momentopname tot commit 4bf8fcc. Het vervolg met schema 36, herstelbare logpublicatie en bijgewerkte PDF-reader staat in [ACCEPTATIE-PR112-20261101.md](ACCEPTATIE-PR112-20261101.md).

# Beveiligingsbatch 3 — herstel, instellingen en webhooks

Branch: `fix/audit-stability-wave3-20261101`, PR #112, basis `b84227c`.
Niet samenvoegen of uitbrengen zonder volledige acceptatie.

## Gedrag

- Schema 35 bewaart instellingen zonder geheimen in `settings_state` in dezelfde SQLite-database als bedrijfsgegevens. Oude `instellingen.json` is uitsluitend een importbron als er nog geen SQL-instellingen bestaan. Een beschadigde SQL-versie valt nooit stilzwijgend terug op oude JSON.
- Alle migraties en hun versienummers worden samen teruggedraaid bij een fout. Een onmiddellijke schrijftransactie serialiseert concurrerende migraties. Nieuwere databases worden geweigerd.
- Herstel valideert en migreert eerst een tijdelijke database, voegt de instellingen met een nieuwe willekeurige versie toe en gebruikt daarna de SQLite-back-up-API. WAL-bestanden worden nooit hernoemd. SQLite publiceert database en instellingen samen; `synchronous=FULL` beschermt de commit. Een bezette schrijver breekt herstel veilig af. De noodstop wordt opnieuw gecontroleerd vóór het terugzetten.
- Instellingenopslag en herstel delen dezelfde procesoverschrijdende bestandslock. Volledige saves vergelijken de gelezen versie. De desktop stuurt ook bij patches een versie mee; verouderde wijzigingen geven een conflict. Expliciete interne patches zonder versie passen alleen benoemde velden op de nieuwste staat aan.
- Externe webhooks controleren alle IPv4- en IPv6-antwoorden in de resolver die de TCP-verbinding daadwerkelijk gebruikt. Niet-publieke en gemengde antwoorden falen gesloten. Geen tweede DNS-lookup tussen controle en verbinding. Alleen expliciet lokaal HTTP wordt rechtstreeks op 127.0.0.1 vastgezet.
- Webhooks volgen geen redirects en melden een 3xx niet als bevestiging. Een gekozen forward proxy wordt expliciet geweigerd: lokale DNS-controle kan diens eigen DNS niet garanderen. Geen stille directe fallback; NO_PROXY schakelt de directe adrescontrole niet uit. Overige HTTP-verbindingen vallen bij een ongeldige geselecteerde proxy evenmin terug op direct verkeer.

## Bewijs en grenzen

- Lokale controle: schema's 1–35 uitgevoerd in één SQLite-transactie; integriteitscontrole, verwijzingscontrole en alle 26 agents geslaagd. Diffcontrole geslaagd.
- Lokale interfacecontrole na de versieoverdrachtcorrectie: 101 tests PASS, TypeScript PASS, productiebuild PASS. De drie aanvankelijk mislukte integratietests slagen ook afzonderlijk. Testbronnen zijn met de exacte PR-branch vergeleken; pakketversies volgen het bestaande lockbestand.
- CI op `d72d9d9`: interface PASS; Rust-kern 482 PASS, 0 FAIL, 8 expliciet overgeslagen tests. Clippy wees alleen een niet-gecontroleerd aantal gelezen bytes in de nieuwe testserver af; dat is gecorrigeerd. De daaropvolgende volledige CI-run bepaalt de eindstatus.
- Nieuwe Rust-regressies: abrupt proces beëindigen vóór/tijdens/na herstel, database en instellingen als één geheel heropenen, bezette schrijver, migratiefout en rollback, nieuwe databaseversie, oude instellingenversies uit een afzonderlijk proces, gelijktijdige patches uit twee processen, oude JSON-import en corrupte SQL-instellingen.
- Nieuwe netwerkregressies: interne/mapped/NAT64/transition/multicast-adressen, gemengde DNS-antwoorden, rebound-antwoorden, werkelijke verbindingsweigering vóór TCP, proxyweigering, NO_PROXY en vastgezet localhost zonder DNS of redirects.
- Nieuwe interfaceregressies: oude volledige saves en patches weigeren; conflicterende concepten behouden hun oude versie.
- Volledige Rust-, interface-, Clippy- en afhankelijkheidscontroles: zie de CI-run op de commit van deze batch. Deze tekst is geen verklaring dat die al geslaagd is.
- Lokaal is geen Rust-toolchain beschikbaar. De aanwezige Linux-omgeving kan niet starten omdat virtualisatie niet beschikbaar is. Daarom levert GitHub Actions het compileer- en testbewijs.
- Een abrupt proces stoppen is geen fysieke stroomuitvaltest. Duurzaamheid blijft afhankelijk van correcte opslaghardware en filesystem-implementaties.
- Het bestaande actielogboek blijft behouden. Alleen als dat ontbreekt/leeg is wordt het historische logboek na de gegevenscommit atomisch als bestand overgenomen. Die logimport en de nieuwe auditregel zijn geen onderdeel van de SQLite-commit; een crash kan de aanvullende logregels missen, maar mag database en instellingen niet splitsen.
- Na schema 35 niet teruggaan naar oudere appversies of oude en nieuwe processen mengen: die oude versies kennen de SQL-instellingen niet. Alle processen moeten met dezelfde bijgewerkte build starten.
- Echte desktopinstallatie, WebView, vensters/touchpad en OAuth-/AI-integraties blijven afzonderlijke acceptatieblokkades. Niet getest met echte klantaccounts of externe webhookdiensten.

## Handmatige acceptatie

1. Start twee bijgewerkte appvensters, wijzig en bewaar in één venster. Opslaan met de oude versie in het andere venster moet een conflict tonen. Heropen de instellingen en controleer de bewaarde waarde.
2. Maak een versleutelde back-up, wijzig taken/bedrijfsnaam, zet de noodstop aan en herstel. Controleer beide waarden samen na herstart. Controleer ook bestaande back-ups van vóór schema 35.
3. Controleer een toegestane publieke HTTPS-webhook en expliciet lokaal n8n. Controleer dat interne DNS-antwoorden, redirects en proxyroutes worden geweigerd zonder berichtbezorging.
4. Voer daarna de echte desktop- en OAuth-acceptatie uit. Release blijft NO-GO zolang iets ontbreekt of faalt.
