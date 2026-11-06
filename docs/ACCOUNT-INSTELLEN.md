# ARNET-account instellen (B100)

Het inloggen in ARNET gebruikt **Supabase Auth**, dezelfde dienst als het bestaande inloggen (B52).
De app zelf heeft **geen geheime sleutels**: die staan bij Supabase. ARNET werkt ook volledig **zonder
account**. Een account maken uploadt nooit stilletjes bedrijfsgegevens.

Zolang dit niet is ingesteld, toont ARNET eerlijk "Het ARNET-account is nog niet ingesteld" en kun je
gewoon zonder account verder. Knoppen voor Apple, Google of GitHub verschijnen **alleen** als die in
het Supabase-project echt aan staan (ARNET leest dat via `/auth/v1/settings`).

## Wat de founder moet doen (in het Supabase-dashboard, niet in de chat)

1. **Kies het project.** Gebruik je het bestaande project `arnet-os` (B14) voor het ARNET-account?
   Vul daarna in ARNET bij Instellingen → Apps & Accounts het Supabase-adres in en sla de
   **publieke (anon) sleutel** op. Plak nooit een sleutel in een chat.
2. **E-mail** (Authentication → Providers → Email): aan, met **Confirm email** aan.
3. **Herstelmail met code** (Authentication → Emails → Reset password): zet in de tekst de code
   `{{ .Token }}` (6 cijfers). ARNET vraagt die code; een link alleen werkt niet in de desktop-app.
4. **Terugkeer naar de app** (Authentication → URL Configuration → Redirect URLs): voeg
   `http://127.0.0.1:*/**` toe. ARNET luistert tijdens het inloggen op een tijdelijk adres op je eigen
   computer. (Nog niet met een echt project gecontroleerd of Supabase dit patroon met een
   willekeurige poort accepteert; lukt het niet, dan meld ik dat en kies ik een vaste poort.)
5. **Google** (optioneel): maak in Google Cloud een OAuth-client van het type *Web application*, met
   als redirect `https://<jouw-project>.supabase.co/auth/v1/callback`. Zet client-ID en secret in
   Supabase (Authentication → Providers → Google), niet in ARNET.
6. **GitHub** (optioneel): GitHub → Settings → Developer settings → OAuth Apps, callback-adres zoals
   bij Google; client-ID en secret in Supabase.
7. **Apple** (optioneel, kost € 99 per jaar voor het Apple Developer-programma): Services ID +
   sleutel; dit vraag ik apart, met een stappenplan, want het kost geld.

## Veiligheid

- PKCE (S256) en een eigen `state`; een terugkeer met een andere `state` wordt geweigerd.
- Alleen de vernieuwingssleutel staat in de systeem-keyring; wachtwoorden nergens.
- Inloggen met Google of GitHub geeft **alleen** toegang tot het ARNET-account. Gmail, Drive of
  GitHub-repositories koppel je apart bij Apps, met eigen toestemming.
- ARNET voegt nooit zelf accounts samen. Supabase koppelt een tweede aanmeldmethode alleen aan een
  bestaand account als het e-mailadres bij beide bevestigd is.
- Uitloggen en inloggen met een ander account: het vorige account wordt eerst helemaal vergeten
  (sessie en organisaties).
