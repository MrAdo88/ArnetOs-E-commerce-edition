# ARNET Brain — centrale openbare kennis (voorbereiding, geen deployment)

## Huidige stand

- ARNET OS heeft een lokaal SQLite-geheugen per workspace.
- PR #191 heeft algemene vragen en vijf gedeelde startkennisitems geleverd.
- PR #193 (apart en nog Draft) introduceert lokale cache V49 en bronmetadata.
- Dit voorstel gebruikt het bestaande Supabase-project `arnet-os`. Het heeft nog
  geen centrale openbare kennistabellen. Er is niets naar het project geschreven.
- `brain-central-public-knowledge-schema.proposal.sql` is een **niet-uitgevoerde
  ontwerpschets**. Zet deze niet automatisch in een migratiepipeline.

## Veiligheidsmodel

Het product splitst vier lagen:

1. **Publieke, gelicentieerde feiten** — centraal, alleen na redactionele controle
   en cryptografisch ondertekende release. Alleen deze laag mag worden gedeeld
   met alle bestaande en toekomstige gebruikers.
2. **Privé-geheugen** — lokale SQLite `agent_memories`, niet globaal.
3. **Organisatie-/workspace-informatie** — alleen expliciet geautoriseerde
   accounts en workspaces, geen automatische wereldwijde publicatie.
4. **Privé-documenten/embeddings/gesprekken** — nooit als public fact importeren
   of ongemerkt uploaden.

### Publisher (toekomstige server)

- Redactie schrijft alleen gelicentieerde korte feiten met identificeerbare bron.
- De uitgever bundelt een **canoniek, byte-exact manifest** met release ID,
  revision, items en hun SHA-256.
- Een geïsoleerde publisher ondertekent het manifest met Ed25519. De private
  signing key staat **niet** in GitHub, een desktop-binary of Supabase Data API.
- Server schrijft in één transactie release en items, en publiceert pas na review.
- Revocaties veranderen de zichtbare publicatiestatus. Oudere revisions mogen
  nooit een nieuwere goedgekeurde clientversie vervangen.
- De publisher moet licenties, auteursrechten, bronwijzigingen, veilige input en
  maximale grootte controleren.

### Client (toekomstige desktop)

- Gebruikt bestaande ARNET-providerconfiguratie; kennisopslag is modelonafhankelijk.
- Alleen read-only toegang tot publieke releases (RLS plus minimale GRANT).
- Verifieert Ed25519 met een **in de app gepinde** public key en gecontroleerd
  rotatieprotocol. Vertrouw nooit op een server-meegestuurde 'trusted key'.
- Checkt canonicalisatie, digest, itemlijst, revisie, publicatie-/intrekkingsstatus,
  bron en licentie **voordat** een enkele rij in SQLite als approved mag worden
  opgenomen. Alleen de V49-cache mag veranderen.
- Importeert in één SQLite-transactie met rollback, en bewaart laatst
  geverifieerde manifest/revisie.
- Offline gebruikt ARNET de laatst veilig geverifieerde openbare kennis plus de
  vijf ingebouwde onderwerpen. Een offline app kan een nieuwe intrekking nog
  niet weten; toon daarom de datum van de laatste controle.
- Stuurt nooit account-ID, chatinhoud, vragen, geheugens of documenten naar de
  wereldwijde publieke databank.
- AI-vragen naar externe providers blijven onder de bestaande toestemming en
  budgetbescherming vallen; kennisupdates vormen geen toestemming voor een AI-call.

## Acceptatie vóór echte migratie of koppeling

1. Supabase schema audit: public tables + RLS, geen write-grants voor `anon`
   of `authenticated`, geen onbeschermde `SECURITY DEFINER` functies.
2. Real RLS tests voor anonieme en ingelogde gebruikers: alleen gepubliceerde
   en goedgekeurde publieke items zichtbaar; geen draft, ingetrokken of privé.
3. Attempts tot INSERT/UPDATE/DELETE door desktoprollen moeten geweigerd worden,
   óók als iemand een eigen `user_metadata` claim maakt.
4. Tampered manifest, vervalste handtekening, foutieve sleutel, gewijzigde
   payload, verkeerde digest en replay van een oudere revision: **FAIL CLOSED**.
5. V48→V49 en oudere SQLite-migraties blijven idempotent en behouden de
   bestaande privégegevens. Herstelde back-ups en parallelle processen testen.
6. Windows/macOS/Linux smoke en echte E2E met gecontroleerde testdata.
7. Test een bronintrekking, licentie-update en client die lang offline was.
8. Controleer kosten, limieten, auditlogs en sleutelrotatie.
9. Geen merge, deployment, live migratie of Ready-status vóór aantoonbaar PASS
   en afzonderlijke toestemming.

## Volgorde

A. PR #193 CI volledig groen krijgen; geen externe data verspreiden.
B. Serverontwerp beoordelen (dit document); signing key-eigenaarschap bepalen.
C. Met Supabase CLI een echte migratie aanmaken, en eerst lokaal in testomgeving
   uitvoeren en beveiligingsadviezen nalopen.
D. Ed25519-manifestverifier en replaybestendige lokale import implementeren.
E. Alleen publieke demo-feiten publiceren vanuit een beheerd serverproces.
F. Native E2E uitvoeren, privacy en licenties testen, pas daarna rollout.

**Niet geleverd in deze branch:** Ed25519-verifier, publisher, automatische
synchronisatie, sync-UI, live SQL-migraties, cloudkennis, echte RLS-tests of
pakketacceptatie. Dit is uitsluitend een gecontroleerde code-/architectuurfase.
