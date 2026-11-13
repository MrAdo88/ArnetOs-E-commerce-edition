# ARNET Brain V53 — veilige checkpointschrijver per workspace

**Status:** geïsoleerd Draft-prototype bovenop PR #197 → #196 → #195 → #193.
Geen deployment of live opslagmutatie.

## Wat is geïmplementeerd

- Alle samenwerkende ARNET-processen die een nieuw *reeds door een in-app gepinde
  uitgever ondertekend* checkpoint willen opslaan, gebruiken dezelfde
  per-workspace lockfile `.brain-public-checkpoint-writer.lock`.
- De lock staat in de gebruikersconfiguratiemap voor die workspace, buiten SQLite.
  De lockfile bevat **geen** kennisinhoud, ondertekende bytes of credentials.
- OS-brede, exclusieve advisory file lock via bestaande `fs2`-dependency.
  De lock geldt voor de complete kritieke sectie:
  **bestaand credential lezen → authentiek controlepunt valideren →
  sequence vergelijken → nieuw credential schrijven**.
- Maximaal twee seconden proberen te locken; bij vergrendeling,
  permissiefout of niet-beschikbare opslag **fail-closed** met een verklaarbare
  fout. Geen terugval naar een onbeschermde schrijfoperatie.
- Een verlopen maar authentiek bestaand controlepunt blijft als monotone
  ondergrens gelden. Vernieuwing kan alleen met een strikt hoger, geldig
  ondertekend volgnummer.
- De productie-checkpointuitgever blijft **niet geconfigureerd**; deze code
  verbindt niet met externe servers en activeert geen kosten.
- Bestaande V51-bewijsverificatie blijft intact; geen nieuwe databaseversie.

## Tests en acceptatie

Automatische tests met tijdelijke afzonderlijke configmappen controleren:
1. Een actieve writer-lock verhindert een tweede schrijver om de kritieke
   sectie te betreden. Na vrijgave kan de volgende writer wel werken.
2. Duplicate of oudere ondertekende volgnummers worden afgewezen.
3. Workspaces gebruiken verschillende lockpaden; padtraversal-ID's geweigerd.

Er is daarnaast een **expliciet genegeerde** smoke test voor Windows
Credential Manager / macOS Keychain / Linux Secret Service. Deze gebruikt
uitsluitend een unieke, tijdelijke test-servicenaam en ruimt het credential
weer op, maar draait niet automatisch: een echte ontgrendelde OS-sessie is
vereist. Het is nog **geen bewijs van een geslaagde productiekoppeling**.

## Restrisico's / volgende poorten

- Locking beschermt alleen schrijvers die dit protocol volgen en de
  gebruikersconfiguratiemap delen. Een aanvaller met toegang tot de
  OS-keyring, applicatiecode of de ondertekeningssleutel valt buiten dit
  lokale beschermingsmodel.
- Als zowel de SQLite-database als de OS-keyring teruggezet worden, is
  volledige offline rollbackdetectie onmogelijk zonder onafhankelijke
  server-side checkpointvalidatie.
- De credentials-backend kan per OS verschillende maximale geheimgroottes,
  permissies, ontgrendelgedrag en foutcodes hebben. Een echte cross-platform
  keyring-acceptatie is noodzakelijk voor productie.
- Een langlopende of niet-reagerende eigenaar van een lock veroorzaakt na
  twee seconden een veilige weigering; geen verlies of stille overschrijving.
- Testresultaten op de **exacte PR head**, een onafhankelijke securityreview,
  sleutelbeheer, keyring-smoke in echte sessies en een veilige publisher
  blijven verplichte releasepoorten.

Geen merges, releases, publicaties, inlog-/API-credentials, productiekeys
of wijzigingen aan de live Supabase-database.
