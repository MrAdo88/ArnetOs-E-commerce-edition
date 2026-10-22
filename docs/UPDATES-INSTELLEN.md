# Updatekanaal instellen (eenmalig, ongeveer 10 minuten)

Hierna krijgt elke computer met ARNET OS nieuwe versies automatisch via **Discover**. Elke update is
ondertekend met jouw eigen sleutel: computers installeren alleen updates met die handtekening.

**Hoe het werkt**
- Je broncode blijft in je privé-repository.
- Alleen het installatiepakket komt in een aparte, openbare repository: `arnet-os-updates`.
- Bij elke echte release (een tag zoals `v1.0.1`) zet GitHub de nieuwe versie daar automatisch in.

## Stap 1 — Update-repository aanmaken

1. Ga naar [github.com/new](https://github.com/new).
2. **Repository name**: `arnet-os-updates`
3. Kies **Public**.
4. Vink **Add a README file** aan.
5. Klik op **Create repository**.

## Stap 2 — GitHub Pages aanzetten

1. Ga in `arnet-os-updates` naar **Settings → Pages**.
2. Kies bij **Source**: **Deploy from a branch**.
3. Kies bij **Branch**: `main` en `/ (root)`. Klik op **Save**.

Na een minuut staat er bovenaan: *Your site is live at https://mrado88.github.io/arnet-os-updates/*.

## Stap 3 — Sleutels maken (kan op je iPhone, in Safari)

GitHub maakt de sleutels zelf, in je eigen privé-repository. De geheime sleutels worden **nergens
getoond**: niet aan jou, niet aan Claude. Ze gaan direct naar de beveiligde opslag van GitHub.
Daarvoor geef je GitHub even een tijdelijke toegangssleutel (token), die je daarna weer verwijdert.

Gebruik **Safari**, niet de GitHub-app (de app heeft deze instellingen niet).

### 3a. Tijdelijk token maken

1. Ga naar [github.com/settings/personal-access-tokens/new](https://github.com/settings/personal-access-tokens/new).
2. **Token name**: `ARNET sleutels (tijdelijk)`
3. **Expiration**: kies **7 days**.
4. **Repository access**: kies **Only select repositories** en selecteer:
   - `ArnetOs-E-commerce-edition`
   - `arnet-os-updates`
5. **Permissions** → **Repository permissions**, zet:
   - **Administration** → **Read and write** (nodig om de schrijfsleutel bij `arnet-os-updates` te zetten)
   - **Secrets** → **Read and write** (nodig om de geheimen op te slaan)
   - (Metadata → Read-only gaat vanzelf)
6. Tik onderaan op **Generate token** en daarna op **Generate token** in de bevestiging.
7. Tik op het kopieer-icoon naast het token (begint met `github_pat_`).

> Het token is geheim: plak het alleen in stap 3b, nergens anders.

### 3b. Token als geheim opslaan

1. Ga naar [de geheimen van ArnetOs-E-commerce-edition](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/settings/secrets/actions/new).
2. **Name**: `ARNET_SETUP_TOKEN`
3. **Secret**: plak het token.
4. Tik op **Add secret**.

### 3c. Sleutels laten maken

1. Ga naar [Actions → Updatesleutels maken](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/actions/workflows/updatesleutels.yml).
2. Tik op **Run workflow** en dan op de groene knop **Run workflow**.
3. Wacht een minuut en ververs de pagina. Een groen vinkje betekent: klaar. Bij de run staat
   "Updatesleutels gemaakt ✅".

### 3d. Token weer verwijderen

1. Ga naar [je tokens](https://github.com/settings/personal-access-tokens) → tik op
   `ARNET sleutels (tijdelijk)` → **Delete** (onderaan).
2. Ga naar [de geheimen](https://github.com/MrAdo88/ArnetOs-E-commerce-edition/settings/secrets/actions) en verwijder
   `ARNET_SETUP_TOKEN` (prullenbak-icoon).

Controleren: bij de geheimen staan nu `ARNET_APT_GPG_KEY` en `ARNET_UPDATES_DEPLOY_KEY`, en bij
`arnet-os-updates` → Settings → **Deploy keys** staat "ARNET OS".

### Met een pc kan het ook

Heb je wel een pc (ARNET OS, Linux of Windows met Git Bash)? Dan kun je de sleutels ook zelf maken
met [`tools/maak-updatesleutels.sh`](../tools/maak-updatesleutels.sh) en ze daarna met de hand in GitHub
zetten. Voordeel: je kunt een kopie op een USB-stick bewaren.

**Geen reservekopie (iPhone-route)?** Dat is niet erg. De sleutel blijft veilig in GitHub staan. Gaat
er ooit iets mis, dan maak je met dezelfde knop (optie "vervangen") nieuwe sleutels. Nieuwe ISO's
krijgen die vanzelf; al geïnstalleerde computers moeten de nieuwe sleutel dan eenmalig met de hand
krijgen (daar helpt Claude bij).

## Klaar?

Laat het weten. Ik maak dan release **v1.0.0**:
- de ISO bevat dan het updatekanaal en jouw publieke sleutel;
- de eerste versie komt in `arnet-os-updates` te staan.

Controleren kan op https://mrado88.github.io/arnet-os-updates/. Daar staat dan "ARNET OS updates".

## Hoe een update daarna werkt

1. Ik verhoog het versienummer (bijv. 1.0.1) en start **Actions → ISO bouwen → Run workflow** met
   bij **versie** `1.0.1` (kan ook vanaf je iPhone). Alleen vanaf `main`, en nooit over een bestaande release heen.
2. GitHub bouwt de nieuwe versie en zet hem ondertekend in het updatekanaal.
3. Op je computers verschijnt de update in **Discover** (of de updatemelding rechtsonder).

Veiligheid: uit het updatekanaal accepteert ARNET OS alleen het ARNET-pakket zelf, nooit andere
software. Een update met een verkeerde of ontbrekende handtekening wordt geweigerd.
