# ARNET Brain — onafhankelijke ondertekende rollback-checkpoints (fase V52)

**Status: geïsoleerd prototype / Draft, gestapeld boven PR #196.**
Deze stap voegt bewust **geen SQLite-migratie** toe: het bestaande V51-schema
blijft intact en een controlepunt hoort juist **niet in dezelfde database**.

## Geïmplementeerd

- `brain_checkpoint.rs` valideert een exact/canoniek JSON-controlepunt met
  Ed25519 en eigen domeinscheiding (`ARNET-BRAIN-PUBLIC-CHECKPOINT-V1\0`).
- Een controlepunt bevat protocol, monotoon volgnummer, uitgifte- en
  vervaldatum (maximaal 30 dagen), en een gesorteerde volledige catalogus van
  release-ID, revisie, toestand (published/revoked) en SHA-256 van het
  werkelijk ondertekende release-manifest.
- Alle velden, tijdvensters, limieten, duplicaten, sortering en hashes worden
  vóór gebruik gevalideerd. Server-meegestuurde sleutels zijn **niet**
  vertrouwd; uitsluitend een vooraf in de app gepinde public key telt.
- Een zelfstandig, ondertekend controlepunt wordt bewaard in **Windows
  Credential Manager, macOS Keychain of Linux Secret Service** via de al
  bestaande `keyring`-dependency van ARNET. Het wordt per workspace
  afzonderlijk opgeslagen, **niet** in SQLite of een ARNET-backup.
- Bij een nieuwe getekende checkpoint weigert de opslag een volgnummer dat
  niet hoger is dan het laatst bewaarde volgnummer.
- Zodra een toekomstig gecontroleerd product een echte uitgeverssleutel
  activeert, zal de Brain bij kennisvragen ook het onafhankelijk ondertekende
  OS-controlepunt ophalen. Ontbrekende, ongeldige, verlopen of onleesbare
  checkpoint leidt tot **geen externe cachekennis**; alleen de ingebouwde
  offline startkennis blijft over.
- Cachegegevens krijgen uitsluitend toegang wanneer het door V51 geverifieerde
  release-manifest **exact** overeenkomt met de checkpoint-catalogus (ID,
  revisie, publicatiestatus, digest).
- Het read-only audit-API `verify_local_against_trusted_checkpoint` kan de
  volledige lokale release-administratie vergelijken met het checkpoint.
- Testgevallen zijn opgenomen voor correct bewijs, volledig herstel naar
  oudere SQLite-revisie, intrekking, verkeerde hash, onbekende release,
  verlopen/manipuleerde/ongeldige handtekeningen, duplicate records en
  monotone volgnummers.

## Veiligheidsgrenzen en noodzakelijke opvolging

1. **De productie-sleutelset is leeg.** Geen echte serverbron of uitgever is
   aangesloten en geen automatische sync is ingeschakeld. De sleutel uit de
   unit-tests wordt nooit in een productiebuild gebruikt.
2. De veiligheid geldt wanneer een aanvaller SQLite kan terugzetten, maar
   **niet ook de OS credential store en app-keypins** kan terugzetten of
   manipuleren. Een gehele apparaatsnapshot kan niet lokaal worden
   onderscheiden van een eerdere, geldig ondertekende toestand.
3. Volledig offline kan ARNET geen recente serverintrekkingen ontdekken.
   Zodra een bewijs verloopt stopt de reader met cachekennis.
4. `save_trusted_checkpoint` is een aparte, expliciete API. Er is nog geen
   productieworkflow die het aanroept. Gelijktijdige checkpoint-schrijvers
   tussen meerdere processen vragen vóór productie om een OS-brede lock of
   single-writer dienst: de OS-credential-API heeft geen native compare-and-swap.
5. De uitgever moet de **volledige catalogus** ondertekenen, niet slechts één
   gekozen release. Er is nog geen server-side ondertekenaar of periodieke
   heruitgifte.
6. Windows/macOS/Linux CI geeft alleen gemockte acceptatie, géén bewijs van
   echte toegang tot Keychain, Credential Manager of Secret Service. Test die
   afzonderlijk met eigen account-/wachtwoordprofielen en herstelprocedures.
7. Geen migratie, merge, deployment, nieuwe externe AI-aanbieder, betaalde
   provider-call, databasepublicatie, Supabase-write of release-activatie
   totdat alle beveiligings- en platformacceptatie expliciet PASS zijn.

## Acceptatie

Het protocol is fail-closed bij verkeerde/ontbrekende sleutel, vervallen
checkpoint en afwijkende cache. De unit-tests gebruiken een tijdelijke
SQLite-database en in-process Ed25519-testuitgever. Ze maken geen echte
credentials aan. De bestaande signer- en providerveiligheid uit PR #195 en
#196 blijft van toepassing.

**Niet voltooid:** echt uitgeverbeheer, multi-process keyring locking,
complete OS keyring-E2E, server/cloud-integratie, bestaande offline-snapshot
herstelervaring voor gebruikers, gepinde productie-sleutels en deployment.
