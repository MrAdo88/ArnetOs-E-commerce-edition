//! Lokale SQLite-database (beslissing B13): ~/.local/share/arnet-os/arnet.db.
//!
//! Het Command Center en de agent-runtime gebruiken dezelfde database tegelijk;
//! WAL-modus en een wachttijd voorkomen dat ze elkaar blokkeren.

use crate::store::Paths;
use rusqlite::Connection;
use std::fs;
use std::time::Duration;

/// Bedragen staan overal in centen, zodat er nooit afrondingsfouten ontstaan.
pub type Cents = i64;

const SCHEMA_V1: &str = "
CREATE TABLE agents (
    id                TEXT PRIMARY KEY,
    name              TEXT NOT NULL,
    role              TEXT NOT NULL,
    phase             INTEGER NOT NULL,
    -- Uitgaven tot dit bedrag per dag worden automatisch goedgekeurd (0 = nooit automatisch).
    auto_limit_cents  INTEGER NOT NULL DEFAULT 0 CHECK (auto_limit_cents >= 0),
    -- Harde grens per dag; NULL = geen harde grens ingesteld. Ook met goedkeuring nooit hoger.
    hard_limit_cents  INTEGER CHECK (hard_limit_cents IS NULL OR hard_limit_cents >= 0)
);

CREATE TABLE platform_limits (
    platform          TEXT PRIMARY KEY,
    label             TEXT NOT NULL,
    hard_limit_cents  INTEGER CHECK (hard_limit_cents IS NULL OR hard_limit_cents >= 0)
);

CREATE TABLE tasks (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    agent_id    TEXT NOT NULL REFERENCES agents(id),
    title       TEXT NOT NULL,
    detail      TEXT NOT NULL DEFAULT '',
    status      TEXT NOT NULL,
    demo        INTEGER NOT NULL DEFAULT 1,
    result      TEXT,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE TABLE approvals (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id       INTEGER NOT NULL REFERENCES tasks(id),
    agent_id      TEXT NOT NULL REFERENCES agents(id),
    kind          TEXT NOT NULL CHECK (kind IN ('uitgave', 'actie')),
    title         TEXT NOT NULL,
    detail        TEXT NOT NULL,
    amount_cents  INTEGER CHECK (amount_cents IS NULL OR amount_cents > 0),
    platform      TEXT REFERENCES platform_limits(platform),
    status        TEXT NOT NULL,
    reason        TEXT,
    day           TEXT NOT NULL,
    created_at    TEXT NOT NULL,
    decided_at    TEXT,
    decided_by    TEXT,
    executed_at   TEXT
);
CREATE INDEX approvals_status ON approvals(status);
CREATE INDEX approvals_day ON approvals(day, agent_id);

CREATE TABLE briefings (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    day         TEXT NOT NULL,
    source      TEXT NOT NULL,
    text        TEXT NOT NULL,
    created_at  TEXT NOT NULL
);

CREATE TABLE signals (
    agent_id    TEXT NOT NULL REFERENCES agents(id),
    day         TEXT NOT NULL,
    message     TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    PRIMARY KEY (agent_id, day)
);
";

/// Fase 4: momentopname van de Shopify-winkel (alleen gelezen, nooit teruggeschreven).
const SCHEMA_V2: &str = "
CREATE TABLE shopify_products (
    id                TEXT PRIMARY KEY,
    title             TEXT NOT NULL,
    status            TEXT NOT NULL,
    inventory         INTEGER,
    tracks_inventory  INTEGER NOT NULL DEFAULT 0,
    price_cents       INTEGER
);

CREATE TABLE shopify_orders (
    id                TEXT PRIMARY KEY,
    name              TEXT NOT NULL,
    created_at        TEXT NOT NULL,
    day               TEXT NOT NULL,
    financial_status  TEXT NOT NULL,
    cancelled         INTEGER NOT NULL DEFAULT 0,
    total_cents       INTEGER NOT NULL
);
CREATE INDEX shopify_orders_day ON shopify_orders(day);

CREATE TABLE shopify_sync (
    id            INTEGER PRIMARY KEY CHECK (id = 1),
    shop_name     TEXT,
    currency      TEXT,
    last_sync     TEXT,
    last_attempt  TEXT,
    last_error    TEXT
);
";

/// (id, naam, rol, fase, automatische limiet, harde limiet) — limieten in centen per dag.
type AgentSeed = (&'static str, &'static str, &'static str, i64, Cents, Option<Cents>);

const AGENTS: [AgentSeed; 11] = [
    ("ceo", "CEO", "Verdeelt taken, stelt prioriteiten en bewaakt de prestaties van alle agents", 3, 0, Some(0)),
    ("shopify", "Shopify", "Producten, voorraad, bestellingen en prijzen (aanpassen met jouw goedkeuring of routineregel)", 4, 0, Some(0)),
    ("assistent", "Executive Assistant", "Briefings en WhatsApp-meldingen bij budgetten, dalingen en goedkeuringen", 5, 0, Some(0)),
    ("marketing", "Marketing", "Advertenties, social media, e-mailcampagnes en SEO", 6, 0, Some(10_000)),
    ("video", "Video-editing", "Knippen, ondertitels en shorts/reels uit lange video's", 6, 0, Some(0)),
    ("finance", "Finance", "Cashflow, winst per product en prognoses", 6, 0, Some(0)),
    ("boekhouding", "Boekhouding", "Transacties categoriseren en btw-overzicht NL/EU", 6, 0, Some(0)),
    ("facturatie", "Facturatie", "Facturen maken, versturen en herinneringen", 6, 0, Some(0)),
    ("dropshipping", "Dropshipping", "Productonderzoek, leveranciers en ordertracking", 6, 0, Some(2_500)),
    ("klantenservice", "Klantenservice", "E-mail en chat beantwoorden", 6, 0, Some(0)),
    ("stream", "Stream-assistent", "Planning, chatmoderatie en clips", 6, 0, Some(0)),
];

const PLATFORMS: [(&str, &str); 4] = [
    ("meta_ads", "Meta Ads"),
    ("google_ads", "Google Ads"),
    ("tiktok_ads", "TikTok Ads"),
    ("leveranciers", "Leveranciers (inkoop)"),
];

/// Fase 5: meldingen van de Executive Assistant (wachtrij + geschiedenis).
const SCHEMA_V3: &str = "
CREATE TABLE notifications (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    kind        TEXT NOT NULL,
    dedup_key   TEXT NOT NULL UNIQUE,
    text        TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    status      TEXT NOT NULL DEFAULT 'wacht',
    sent_at     TEXT,
    channels    TEXT,
    attempts    INTEGER NOT NULL DEFAULT 0,
    error       TEXT
);
CREATE INDEX notifications_status ON notifications (status);
";

/// Fase 6 (Finance): orderregels uit Shopify, eigen inkoopprijzen en dagrapporten.
const SCHEMA_V4: &str = "
CREATE TABLE shopify_order_lines (
    order_id     TEXT NOT NULL,
    product_id   TEXT,
    title        TEXT NOT NULL,
    quantity     INTEGER NOT NULL,
    total_cents  INTEGER NOT NULL
);
CREATE INDEX shopify_order_lines_order ON shopify_order_lines (order_id);

CREATE TABLE product_costs (
    product_id   TEXT PRIMARY KEY,
    cost_cents   INTEGER NOT NULL CHECK (cost_cents >= 0),
    updated_at   TEXT NOT NULL
);

CREATE TABLE finance_reports (
    day         TEXT PRIMARY KEY,
    text        TEXT NOT NULL,
    created_at  TEXT NOT NULL
);
";

/// Fase 6 (Boekhouding): btw per bestelling en een blijvend kasboek.
const SCHEMA_V5: &str = "
ALTER TABLE shopify_orders ADD COLUMN tax_cents INTEGER NOT NULL DEFAULT 0;
-- Btw-regels als \"tarief:centen;tarief:centen\", bijv. \"21:1234;9:56\".
ALTER TABLE shopify_orders ADD COLUMN tax_lines TEXT NOT NULL DEFAULT '';

CREATE TABLE transactions (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    day          TEXT NOT NULL,
    kind         TEXT NOT NULL CHECK (kind IN ('inkomst', 'uitgave')),
    category     TEXT NOT NULL,
    description  TEXT NOT NULL,
    gross_cents  INTEGER NOT NULL,
    vat_cents    INTEGER NOT NULL DEFAULT 0,
    vat_code     TEXT NOT NULL,
    currency     TEXT NOT NULL DEFAULT 'EUR',
    source       TEXT NOT NULL,
    source_ref   TEXT UNIQUE,
    created_at   TEXT NOT NULL
);
CREATE INDEX transactions_day ON transactions (day);
";

/// Fase 6 (Facturatie): facturen en factuurregels.
const SCHEMA_V6: &str = "
CREATE TABLE invoices (
    id                    INTEGER PRIMARY KEY AUTOINCREMENT,
    number                TEXT UNIQUE,
    customer_name         TEXT NOT NULL,
    customer_email        TEXT NOT NULL,
    customer_address      TEXT NOT NULL DEFAULT '',
    notes                 TEXT NOT NULL DEFAULT '',
    issue_date            TEXT,
    due_date              TEXT,
    status                TEXT NOT NULL,
    task_id               INTEGER,
    approval_id           INTEGER,
    reminder_approval_id  INTEGER,
    sent_at               TEXT,
    paid_at               TEXT,
    reminders             INTEGER NOT NULL DEFAULT 0,
    last_reminder_at      TEXT,
    error                 TEXT,
    created_at            TEXT NOT NULL
);

CREATE TABLE invoice_lines (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    invoice_id   INTEGER NOT NULL REFERENCES invoices(id),
    description  TEXT NOT NULL,
    quantity     INTEGER NOT NULL,
    unit_cents   INTEGER NOT NULL,
    vat_code     TEXT NOT NULL
);
CREATE INDEX invoice_lines_invoice ON invoice_lines (invoice_id);
";

/// Fase 6 (Klantenservice): gelezen klantmails en conceptantwoorden.
const SCHEMA_V7: &str = "
CREATE TABLE support_messages (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    message_key   TEXT NOT NULL UNIQUE,
    message_id    TEXT,
    from_addr     TEXT NOT NULL,
    from_name     TEXT NOT NULL DEFAULT '',
    subject       TEXT NOT NULL,
    received_at   TEXT NOT NULL,
    body          TEXT NOT NULL,
    category      TEXT NOT NULL,
    order_ref     TEXT,
    status        TEXT NOT NULL,
    draft         TEXT NOT NULL DEFAULT '',
    draft_source  TEXT,
    approval_id   INTEGER,
    task_id       INTEGER,
    replied_at    TEXT,
    error         TEXT,
    created_at    TEXT NOT NULL
);
CREATE INDEX support_messages_status ON support_messages (status);

CREATE TABLE support_state (
    id           INTEGER PRIMARY KEY CHECK (id = 1),
    uidvalidity  INTEGER,
    last_uid     INTEGER NOT NULL DEFAULT 0,
    last_check   TEXT,
    last_error   TEXT
);
";

/// Fase 6 (Stream): planning, momenten tijdens een opname, OBS-status en meegelezen chat.
const SCHEMA_V11: &str = "
CREATE TABLE streams (
    id             INTEGER PRIMARY KEY,
    title          TEXT NOT NULL,
    platform       TEXT NOT NULL,
    starts_at      TEXT NOT NULL,
    duration_mins  INTEGER NOT NULL,
    notes          TEXT NOT NULL DEFAULT '',
    checklist      TEXT NOT NULL,
    created_at     TEXT NOT NULL
);

CREATE TABLE stream_markers (
    id           INTEGER PRIMARY KEY,
    session      TEXT NOT NULL,
    offset_secs  REAL NOT NULL,
    at           TEXT NOT NULL,
    label        TEXT NOT NULL DEFAULT '',
    clip_path    TEXT
);

CREATE TABLE obs_state (
    id            INTEGER PRIMARY KEY CHECK (id = 1),
    connected     INTEGER NOT NULL DEFAULT 0,
    streaming     INTEGER NOT NULL DEFAULT 0,
    recording     INTEGER NOT NULL DEFAULT 0,
    stream_secs   REAL NOT NULL DEFAULT 0,
    record_secs   REAL NOT NULL DEFAULT 0,
    dropped_pct   REAL NOT NULL DEFAULT 0,
    congestion    REAL NOT NULL DEFAULT 0,
    record_dir    TEXT,
    session       TEXT,
    last_check    TEXT,
    last_error    TEXT
);

CREATE TABLE stream_chat (
    id        INTEGER PRIMARY KEY,
    channel   TEXT NOT NULL,
    user      TEXT NOT NULL,
    text      TEXT NOT NULL,
    kind      TEXT NOT NULL,
    at        TEXT NOT NULL
);

CREATE TABLE chat_state (
    id            INTEGER PRIMARY KEY CHECK (id = 1),
    channel       TEXT,
    connected_at  TEXT,
    last_error    TEXT
);
";

/// Fase 6 (Video): adressen van productfoto's in Shopify (voor productvideo's).
const SCHEMA_V10: &str = "
CREATE TABLE shopify_product_images (
    product_id  TEXT NOT NULL,
    position    INTEGER NOT NULL,
    url         TEXT NOT NULL,
    PRIMARY KEY (product_id, position)
);
";

/// Fase 6 (Dropshipping): verzendstatus van bestellingen, leveranciers per product en
/// wanneer de gebruiker een bestelling bij de leverancier heeft geplaatst.
const SCHEMA_V9: &str = "
ALTER TABLE shopify_orders ADD COLUMN fulfillment_status TEXT NOT NULL DEFAULT '';
ALTER TABLE shopify_order_lines ADD COLUMN unfulfilled INTEGER NOT NULL DEFAULT 0;
ALTER TABLE shopify_order_lines ADD COLUMN sku TEXT;

CREATE TABLE suppliers (
    product_id      TEXT PRIMARY KEY,
    supplier        TEXT NOT NULL,
    url             TEXT NOT NULL DEFAULT '',
    shipping_cents  INTEGER NOT NULL DEFAULT 0 CHECK (shipping_cents >= 0),
    lead_days       INTEGER CHECK (lead_days BETWEEN 1 AND 90),
    updated_at      TEXT NOT NULL
);

CREATE TABLE dropship_orders (
    order_id    TEXT PRIMARY KEY,
    ordered_at  TEXT NOT NULL,
    note        TEXT NOT NULL DEFAULT ''
);
";

/// Fase 6 (Marketing): SEO-gegevens van producten en advertentiecijfers van Meta (alleen lezen).
const SCHEMA_V8: &str = "
ALTER TABLE shopify_products ADD COLUMN description_len INTEGER NOT NULL DEFAULT 0;
ALTER TABLE shopify_products ADD COLUMN seo_title TEXT;
ALTER TABLE shopify_products ADD COLUMN seo_description TEXT;
ALTER TABLE shopify_products ADD COLUMN media_count INTEGER NOT NULL DEFAULT 0;
ALTER TABLE shopify_products ADD COLUMN media_missing_alt INTEGER NOT NULL DEFAULT 0;

CREATE TABLE ad_account (
    id               INTEGER PRIMARY KEY CHECK (id = 1),
    account_id       TEXT,
    name             TEXT,
    currency         TEXT,
    spend_cap_cents  INTEGER,
    last_sync        TEXT,
    last_attempt     TEXT,
    last_error       TEXT
);

CREATE TABLE ad_campaigns (
    id                  TEXT PRIMARY KEY,
    name                TEXT NOT NULL,
    status              TEXT NOT NULL,
    daily_budget_cents  INTEGER
);

CREATE TABLE ad_insights (
    day                   TEXT NOT NULL,
    campaign_id           TEXT NOT NULL,
    campaign_name         TEXT NOT NULL,
    spend_cents           INTEGER NOT NULL,
    impressions           INTEGER NOT NULL,
    clicks                INTEGER NOT NULL,
    purchases             INTEGER NOT NULL,
    purchase_value_cents  INTEGER NOT NULL,
    PRIMARY KEY (day, campaign_id)
);

CREATE TABLE marketing_advice (
    day          TEXT NOT NULL,
    campaign_id  TEXT NOT NULL,
    kind         TEXT NOT NULL,
    text         TEXT NOT NULL,
    created_at   TEXT NOT NULL,
    PRIMARY KEY (day, campaign_id, kind)
);
";

/// Fase 8 (Marketing Edition): campagnelinks met UTM-codes (lokaal bewaard, zie utm.rs).
const SCHEMA_V12: &str = "
CREATE TABLE utm_links (
    id          INTEGER PRIMARY KEY,
    url         TEXT NOT NULL,
    base        TEXT NOT NULL,
    source      TEXT NOT NULL,
    medium      TEXT NOT NULL,
    campaign    TEXT NOT NULL,
    created_at  TEXT NOT NULL
);
";

/// Fase 8 (Business Edition): urenregistratie en een lopende timer (zie uren.rs).
const SCHEMA_V13: &str = "
CREATE TABLE time_entries (
    id           INTEGER PRIMARY KEY,
    day          TEXT NOT NULL,
    client       TEXT NOT NULL,
    project      TEXT NOT NULL DEFAULT '',
    description  TEXT NOT NULL DEFAULT '',
    minutes      INTEGER NOT NULL,
    rate_cents   INTEGER NOT NULL DEFAULT 0,
    invoice_id   INTEGER,
    created_at   TEXT NOT NULL
);

CREATE TABLE time_timer (
    id           INTEGER PRIMARY KEY CHECK (id = 1),
    client       TEXT NOT NULL,
    project      TEXT NOT NULL DEFAULT '',
    description  TEXT NOT NULL DEFAULT '',
    rate_cents   INTEGER NOT NULL DEFAULT 0,
    started_at   TEXT NOT NULL
);
";

/// ARNET Administratie, fase 1: relaties (klanten en leveranciers) en offertes (zie relaties.rs, offertes.rs).
const SCHEMA_V14: &str = "
CREATE TABLE relations (
    id            INTEGER PRIMARY KEY,
    kind          TEXT NOT NULL,
    name          TEXT NOT NULL,
    contact       TEXT NOT NULL DEFAULT '',
    email         TEXT NOT NULL DEFAULT '',
    phone         TEXT NOT NULL DEFAULT '',
    address       TEXT NOT NULL DEFAULT '',
    kvk           TEXT NOT NULL DEFAULT '',
    vat_id        TEXT NOT NULL DEFAULT '',
    iban          TEXT NOT NULL DEFAULT '',
    payment_days  INTEGER NOT NULL DEFAULT 14,
    notes         TEXT NOT NULL DEFAULT '',
    archived      INTEGER NOT NULL DEFAULT 0,
    created_at    TEXT NOT NULL
);
CREATE UNIQUE INDEX relations_name ON relations (name COLLATE NOCASE);

CREATE TABLE quotes (
    id            INTEGER PRIMARY KEY,
    number        TEXT NOT NULL UNIQUE,
    relation_id   INTEGER NOT NULL REFERENCES relations (id),
    title         TEXT NOT NULL,
    intro         TEXT NOT NULL DEFAULT '',
    valid_until   TEXT NOT NULL,
    status        TEXT NOT NULL,
    invoice_id    INTEGER,
    created_at    TEXT NOT NULL,
    decided_at    TEXT
);

CREATE TABLE quote_lines (
    id           INTEGER PRIMARY KEY,
    quote_id     INTEGER NOT NULL REFERENCES quotes (id) ON DELETE CASCADE,
    description  TEXT NOT NULL,
    quantity     INTEGER NOT NULL,
    unit_cents   INTEGER NOT NULL,
    vat_code     TEXT NOT NULL
);
";

/// ARNET Administratie, fase 2: bankafschriften (zie bank.rs).
const SCHEMA_V15: &str = "
CREATE TABLE bank_accounts (
    iban           TEXT PRIMARY KEY,
    balance_cents  INTEGER,
    balance_day    TEXT,
    updated_at     TEXT NOT NULL
);

CREATE TABLE bank_transactions (
    id                 INTEGER PRIMARY KEY,
    key                TEXT NOT NULL UNIQUE,
    account            TEXT NOT NULL,
    day                TEXT NOT NULL,
    amount_cents       INTEGER NOT NULL,
    counterparty       TEXT NOT NULL DEFAULT '',
    counterparty_iban  TEXT NOT NULL DEFAULT '',
    description        TEXT NOT NULL DEFAULT '',
    reference          TEXT NOT NULL DEFAULT '',
    source             TEXT NOT NULL,
    invoice_id         INTEGER,
    imported_at        TEXT NOT NULL
);
CREATE INDEX bank_transactions_day ON bank_transactions (day);
";

/// ARNET Administratie, fase 3: memoriaalboekingen in het grootboek (zie grootboek.rs).
const SCHEMA_V16: &str = "
CREATE TABLE journal (
    id           INTEGER PRIMARY KEY,
    day          TEXT NOT NULL,
    description  TEXT NOT NULL,
    source       TEXT NOT NULL,
    source_ref   TEXT UNIQUE,
    created_at   TEXT NOT NULL
);

CREATE TABLE journal_lines (
    id            INTEGER PRIMARY KEY,
    journal_id    INTEGER NOT NULL REFERENCES journal (id) ON DELETE CASCADE,
    account       TEXT NOT NULL,
    debit_cents   INTEGER NOT NULL DEFAULT 0,
    credit_cents  INTEGER NOT NULL DEFAULT 0
);
";

/// Creative Studio (B65): opdrachten (maken en downloaden) in één wachtrij, projecten en scènes
/// (storyboard). Gemaakte bestanden staan op schijf; hier alleen de paden.
/// ARNET Browser (B72): bladwijzers, geschiedenis en eigen werkruimtes.
const SCHEMA_V34: &str = "
CREATE TABLE browser_bookmarks (
    id         INTEGER PRIMARY KEY,
    title      TEXT NOT NULL,
    url        TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL
);
CREATE TABLE browser_history (
    id         INTEGER PRIMARY KEY,
    url        TEXT NOT NULL,
    title      TEXT NOT NULL DEFAULT '',
    visited_at TEXT NOT NULL
);
CREATE TABLE browser_workspaces (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL,
    urls       TEXT NOT NULL,
    agent_id   TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL
);
";

/// App-koppelingen (B71): gekoppelde accounts, acties met goedkeuring en webhooks.
const SCHEMA_V33: &str = "
CREATE TABLE app_accounts (
    app          TEXT PRIMARY KEY,
    account      TEXT NOT NULL,
    detail       TEXT NOT NULL DEFAULT '',
    connected_at TEXT NOT NULL
);
CREATE TABLE app_actions (
    id          INTEGER PRIMARY KEY,
    app         TEXT NOT NULL,
    kind        TEXT NOT NULL,
    title       TEXT NOT NULL,
    payload     TEXT NOT NULL,
    status      TEXT NOT NULL CHECK (status IN ('wacht_op_goedkeuring', 'bezig', 'gedaan', 'mislukt', 'onzeker', 'afgewezen')),
    due_at      TEXT,
    result      TEXT,
    error       TEXT,
    approval_id INTEGER NOT NULL UNIQUE REFERENCES approvals(id),
    task_id     INTEGER NOT NULL REFERENCES tasks(id),
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE TABLE app_webhooks (
    slot       INTEGER PRIMARY KEY CHECK (slot BETWEEN 1 AND 5),
    name       TEXT NOT NULL,
    host       TEXT NOT NULL,
    created_at TEXT NOT NULL
);
";

/// Contentkalender (B69): een week aan social-mediaposts per kanaal, als concept.
const SCHEMA_V32: &str = "
CREATE TABLE content_posts (
    id          INTEGER PRIMARY KEY,
    week        TEXT NOT NULL,
    channel     TEXT NOT NULL,
    day         INTEGER NOT NULL CHECK (day BETWEEN 1 AND 7),
    topic       TEXT NOT NULL,
    text        TEXT NOT NULL,
    hashtags    TEXT NOT NULL DEFAULT '[]',
    image_idea  TEXT NOT NULL DEFAULT '',
    status      TEXT NOT NULL CHECK (status IN ('concept', 'gebruikt')),
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    UNIQUE (week, channel, day)
);
";

/// Learning Studio (B68): kennisbronnen van de gebruiker, in stukken (met vector voor zoeken op
/// betekenis), voorgestelde lessen per agent, en instellingen (leren aan/uit, model).
const SCHEMA_V31: &str = "
CREATE TABLE learn_sources (
    id            INTEGER PRIMARY KEY,
    kind          TEXT NOT NULL CHECK (kind IN ('tekst', 'pdf', 'document', 'spreadsheet', 'web', 'youtube', 'audio', 'ervaring')),
    title         TEXT NOT NULL,
    origin        TEXT NOT NULL,
    scope         TEXT NOT NULL CHECK (scope IN ('prive', 'gedeeld', 'organisatie')),
    agents        TEXT NOT NULL DEFAULT '[]',
    content_hash  TEXT NOT NULL UNIQUE,
    quality       INTEGER NOT NULL CHECK (quality BETWEEN 0 AND 100),
    quality_note  TEXT NOT NULL DEFAULT '',
    flagged       INTEGER NOT NULL DEFAULT 0,
    active        INTEGER NOT NULL DEFAULT 1,
    chars         INTEGER NOT NULL,
    analyzed      INTEGER NOT NULL DEFAULT 0,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL
);
CREATE TABLE learn_chunks (
    id           INTEGER PRIMARY KEY,
    source_id    INTEGER NOT NULL REFERENCES learn_sources (id),
    position     INTEGER NOT NULL,
    text         TEXT NOT NULL,
    embedding    BLOB,
    embed_model  TEXT
);
CREATE INDEX learn_chunks_source ON learn_chunks (source_id);
CREATE TABLE learn_lessons (
    id              INTEGER PRIMARY KEY,
    source_id       INTEGER NOT NULL REFERENCES learn_sources (id),
    agent_id        TEXT NOT NULL REFERENCES agents (id),
    title           TEXT NOT NULL,
    content         TEXT NOT NULL,
    kind            TEXT NOT NULL,
    relevance       INTEGER NOT NULL DEFAULT 50,
    status          TEXT NOT NULL CHECK (status IN ('voorgesteld', 'goedgekeurd', 'afgewezen')),
    memory_id       INTEGER,
    improvement_id  INTEGER,
    created_at      TEXT NOT NULL
);
CREATE TABLE learn_state (
    key    TEXT PRIMARY KEY,
    value  TEXT NOT NULL
);
";

const SCHEMA_V30: &str = "
CREATE TABLE studio_projects (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL,
    brief       TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE TABLE studio_scenes (
    id          INTEGER PRIMARY KEY,
    project_id  INTEGER NOT NULL REFERENCES studio_projects (id),
    position    INTEGER NOT NULL DEFAULT 0,
    title       TEXT NOT NULL,
    prompt      TEXT NOT NULL,
    camera      TEXT NOT NULL DEFAULT '',
    seconds     REAL NOT NULL DEFAULT 0,
    image_path  TEXT,
    video_path  TEXT,
    notes       TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE TABLE studio_jobs (
    id          INTEGER PRIMARY KEY,
    project_id  INTEGER REFERENCES studio_projects (id),
    scene_id    INTEGER,
    kind        TEXT NOT NULL CHECK (kind IN ('afbeelding', 'video', 'opschalen', 'montage', 'motor', 'model')),
    model_id    TEXT NOT NULL DEFAULT '',
    params      TEXT NOT NULL DEFAULT '{}',
    state       TEXT NOT NULL CHECK (state IN ('wachtrij', 'bezig', 'klaar', 'mislukt', 'geannuleerd')),
    cancel      INTEGER NOT NULL DEFAULT 0,
    progress    REAL NOT NULL DEFAULT 0,
    message     TEXT NOT NULL DEFAULT '',
    outputs     TEXT NOT NULL DEFAULT '[]',
    created_by  TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    started_at  TEXT,
    finished_at TEXT,
    seconds     REAL
);
CREATE INDEX studio_jobs_state ON studio_jobs (state, kind);
INSERT OR IGNORE INTO agents (id, name, role, phase, auto_limit_cents, hard_limit_cents)
VALUES ('creative', 'Creative Director', 'Storyboards, prompts en beelden/video''s maken in de Creative Studio (lokaal, gratis)', 12, 0, 0);
";

/// Engineering-team (B64): 13 agents voor softwareprojecten van klanten (Developer Edition); geen
/// geld (harde limiet €0). Rollen en standaardinstellingen staan in engineering.rs.
const SCHEMA_V29: &str = "
INSERT OR IGNORE INTO agents (id, name, role, phase, auto_limit_cents, hard_limit_cents) VALUES
    ('eng_lead', 'Engineering-lead', 'Verdeelt klantprojecten over het team, bewaakt samenhang en levert op', 11, 0, 0),
    ('eng_architect', 'Software-architect', 'Structuur, technologiekeuzes en afwegingen van klantprojecten', 11, 0, 0),
    ('eng_frontend', 'Frontend-ontwikkelaar', 'Schermen, gebruiksvriendelijkheid en toegankelijkheid', 11, 0, 0),
    ('eng_backend', 'Backend-ontwikkelaar', 'Servers, API''s en bedrijfslogica', 11, 0, 0),
    ('eng_ai', 'AI-engineer', 'AI-functies, prompts, evaluaties en kosten', 11, 0, 0),
    ('eng_database', 'Database-specialist', 'Datamodel, migraties, prestaties en back-ups', 11, 0, 0),
    ('eng_security', 'Security-specialist', 'Beveiliging: sleutels, rechten, kwetsbaarheden', 11, 0, 0),
    ('eng_qa', 'QA- en testspecialist', 'Tests, kwaliteit en het reproduceren van fouten', 11, 0, 0),
    ('eng_devops', 'DevOps-engineer', 'Bouwen, CI/CD, omgevingen en monitoring', 11, 0, 0),
    ('eng_platform', 'Cross-platform-specialist', 'Werking op Windows, macOS, Linux en mobiel', 11, 0, 0),
    ('eng_integratie', 'Integratiespecialist', 'Koppelingen met externe diensten en API''s', 11, 0, 0),
    ('eng_performance', 'Performance-specialist', 'Snelheid, geheugen en schaalbaarheid', 11, 0, 0),
    ('eng_release', 'Release-manager', 'Versies, wijzigingslijsten en opleveren', 11, 0, 0);
";

/// Verbeterlus (B63): voorstellen voor betere instructies, getest tegen de testset, met wie ze
/// activeerde en of ze zijn teruggedraaid; plus het beleid per agent (alleen door de gebruiker).
const SCHEMA_V28: &str = "
CREATE TABLE improvements (
    id                INTEGER PRIMARY KEY,
    agent_id          TEXT NOT NULL REFERENCES agents (id),
    base_version      INTEGER NOT NULL,
    candidate         TEXT NOT NULL,
    reason            TEXT NOT NULL,
    learned_from      TEXT NOT NULL,
    status            TEXT NOT NULL CHECK (status IN ('voorgesteld', 'aanbevolen', 'afgewezen', 'geactiveerd', 'teruggedraaid')),
    score_before      INTEGER,
    score_after       INTEGER,
    run_before        INTEGER,
    run_after         INTEGER,
    activated_version INTEGER,
    activated_by      TEXT,
    activated_at      TEXT,
    note              TEXT NOT NULL DEFAULT '',
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL
);
CREATE INDEX improvements_agent ON improvements (agent_id, status);
CREATE TABLE improvement_policy (
    agent_id    TEXT PRIMARY KEY REFERENCES agents (id),
    mode        TEXT NOT NULL CHECK (mode IN ('uit', 'voorstellen', 'automatisch')),
    updated_at  TEXT NOT NULL
);
";

/// Geheugen en evaluaties per agent (B62): kennis met bron (alleen goedgekeurd gebruikt), testsets,
/// testrondes met score, kosten en tijd.
const SCHEMA_V27: &str = "
CREATE TABLE agent_memories (
    id          INTEGER PRIMARY KEY,
    agent_id    TEXT REFERENCES agents (id),
    kind        TEXT NOT NULL CHECK (kind IN ('feit', 'les', 'voorkeur', 'project')),
    project     TEXT NOT NULL DEFAULT '',
    title       TEXT NOT NULL,
    content     TEXT NOT NULL,
    source      TEXT NOT NULL,
    approved    INTEGER NOT NULL DEFAULT 0,
    created_by  TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX agent_memories_agent ON agent_memories (agent_id, approved);
CREATE TABLE eval_cases (
    id          INTEGER PRIMARY KEY,
    agent_id    TEXT NOT NULL REFERENCES agents (id),
    name        TEXT NOT NULL,
    prompt      TEXT NOT NULL,
    expected    TEXT NOT NULL,
    method      TEXT NOT NULL CHECK (method IN ('bevat', 'ai-oordeel')),
    created_at  TEXT NOT NULL
);
CREATE TABLE eval_runs (
    id              INTEGER PRIMARY KEY,
    agent_id        TEXT NOT NULL REFERENCES agents (id),
    config_label    TEXT NOT NULL,
    started_at      TEXT NOT NULL,
    finished_at     TEXT,
    cases           INTEGER NOT NULL DEFAULT 0,
    passed          INTEGER NOT NULL DEFAULT 0,
    tokens          INTEGER NOT NULL DEFAULT 0,
    millis          INTEGER NOT NULL DEFAULT 0,
    cost_millicents INTEGER,
    note            TEXT NOT NULL DEFAULT ''
);
CREATE TABLE eval_results (
    id          INTEGER PRIMARY KEY,
    run_id      INTEGER NOT NULL REFERENCES eval_runs (id),
    case_id     INTEGER NOT NULL,
    output      TEXT NOT NULL,
    passed      INTEGER NOT NULL,
    reason      TEXT NOT NULL,
    tokens      INTEGER NOT NULL,
    millis      INTEGER NOT NULL
);
";

/// Takenmotor (B61): werkstromen die agents zelf plannen, met gereedschap uitvoeren, delegeren
/// en controleren. Elke stap staat vast (ook na een herstart).
const SCHEMA_V26: &str = "
CREATE TABLE work_items (
    id                  INTEGER PRIMARY KEY,
    parent_id           INTEGER REFERENCES work_items (id),
    root_id             INTEGER,
    agent_id            TEXT NOT NULL REFERENCES agents (id),
    task_id             INTEGER REFERENCES tasks (id),
    title               TEXT NOT NULL,
    description         TEXT NOT NULL,
    required_outputs    TEXT NOT NULL DEFAULT '',
    acceptance_criteria TEXT NOT NULL DEFAULT '',
    priority            INTEGER NOT NULL DEFAULT 2,
    state               TEXT NOT NULL CHECK (state IN ('QUEUED', 'RUNNING', 'BLOCKED', 'VERIFYING', 'FAILED', 'COMPLETED', 'APPROVAL_REQUIRED', 'CANCELLED')),
    depends_on          TEXT NOT NULL DEFAULT '[]',
    permissions         TEXT NOT NULL DEFAULT '{}',
    attempts            INTEGER NOT NULL DEFAULT 0,
    max_attempts        INTEGER NOT NULL DEFAULT 3,
    steps_used          INTEGER NOT NULL DEFAULT 0,
    result              TEXT,
    evidence            TEXT NOT NULL DEFAULT '[]',
    next_action         TEXT NOT NULL DEFAULT '',
    pending             TEXT,
    approval_id         INTEGER,
    lease_until         TEXT,
    created_by          TEXT NOT NULL,
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL
);
CREATE INDEX work_items_state ON work_items (state, priority);
CREATE TABLE work_steps (
    id          INTEGER PRIMARY KEY,
    item_id     INTEGER NOT NULL REFERENCES work_items (id),
    at          TEXT NOT NULL,
    kind        TEXT NOT NULL,
    tool        TEXT,
    input       TEXT,
    output      TEXT NOT NULL,
    ok          INTEGER NOT NULL
);
CREATE INDEX work_steps_item ON work_steps (item_id);
";

/// Instellingen per agent (B60): model, prompts, autonomie, rechten en budget, met versies;
/// AI-gebruik per agent (tokens en, als de gebruiker prijzen invult, kosten).
const SCHEMA_V25: &str = "
CREATE TABLE agent_configs (
    agent_id    TEXT PRIMARY KEY REFERENCES agents (id),
    version     INTEGER NOT NULL,
    config      TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    updated_by  TEXT NOT NULL
);
CREATE TABLE agent_config_versions (
    id          INTEGER PRIMARY KEY,
    agent_id    TEXT NOT NULL REFERENCES agents (id),
    version     INTEGER NOT NULL,
    config      TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    created_by  TEXT NOT NULL,
    note        TEXT NOT NULL DEFAULT '',
    UNIQUE (agent_id, version)
);
CREATE TABLE ai_usage (
    id               INTEGER PRIMARY KEY,
    agent_id         TEXT NOT NULL,
    day              TEXT NOT NULL,
    created_at       TEXT NOT NULL,
    provider         TEXT NOT NULL,
    model            TEXT NOT NULL,
    input_tokens     INTEGER NOT NULL,
    output_tokens    INTEGER NOT NULL,
    cost_millicents  INTEGER,
    kind             TEXT NOT NULL CHECK (kind IN ('taak', 'test'))
);
CREATE INDEX ai_usage_agent_day ON ai_usage (agent_id, day);
";

/// Fase 10.5: TikTok en Pinterest plaatsen (zie tiktok.rs, pinterest.rs, growth_channels.rs), het
/// groeigeheugen en playbooks (growth_memory.rs). De publicatietabel wordt opnieuw opgebouwd omdat
/// SQLite een CHECK niet kan aanpassen; alle bestaande publicaties blijven bewaard.
const SCHEMA_V24: &str = "
CREATE TABLE growth_publications_new (
    id               INTEGER PRIMARY KEY,
    product_id       INTEGER NOT NULL REFERENCES growth_products (id) ON DELETE CASCADE,
    asset_id         INTEGER NOT NULL REFERENCES growth_assets (id) ON DELETE CASCADE,
    plan_item_id     INTEGER REFERENCES growth_plan_items (id) ON DELETE SET NULL,
    platform         TEXT NOT NULL CHECK (platform IN ('youtube', 'tiktok', 'pinterest')),
    title            TEXT NOT NULL,
    description      TEXT NOT NULL DEFAULT '',
    privacy          TEXT NOT NULL CHECK (privacy IN ('private', 'unlisted', 'public')),
    status           TEXT NOT NULL CHECK (status IN ('wacht_op_goedkeuring', 'afgewezen', 'bezig', 'verwerken', 'geplaatst', 'mislukt', 'onzeker')),
    task_id          INTEGER,
    approval_id      INTEGER UNIQUE,
    external_id      TEXT,
    url              TEXT,
    platform_status  TEXT,
    views            INTEGER,
    likes            INTEGER,
    comments         INTEGER,
    stats_at         TEXT,
    error            TEXT,
    created_at       TEXT NOT NULL,
    updated_at       TEXT NOT NULL,
    published_at     TEXT,
    auto             INTEGER NOT NULL DEFAULT 0,
    target           TEXT,
    link             TEXT,
    UNIQUE (platform, external_id)
);
INSERT INTO growth_publications_new (id, product_id, asset_id, plan_item_id, platform, title, description, privacy, status, task_id, approval_id,
    external_id, url, platform_status, views, likes, comments, stats_at, error, created_at, updated_at, published_at, auto)
SELECT id, product_id, asset_id, plan_item_id, platform, title, description, privacy, status, task_id, approval_id,
    external_id, url, platform_status, views, likes, comments, stats_at, error, created_at, updated_at, published_at, auto
FROM growth_publications;
DROP TABLE growth_publications;
ALTER TABLE growth_publications_new RENAME TO growth_publications;
-- Hetzelfde bestand hooguit één keer per platform (tenzij afgewezen of mislukt): geen dubbele plaatsingen.
CREATE UNIQUE INDEX growth_publications_once ON growth_publications (asset_id, platform) WHERE status NOT IN ('afgewezen', 'mislukt');

CREATE TABLE tiktok_account (
    id               INTEGER PRIMARY KEY CHECK (id = 1),
    open_id          TEXT NOT NULL,
    display_name     TEXT NOT NULL,
    connected_at     TEXT NOT NULL
);

CREATE TABLE pinterest_account (
    id               INTEGER PRIMARY KEY CHECK (id = 1),
    username         TEXT NOT NULL,
    sandbox          INTEGER NOT NULL,
    board_id         TEXT,
    board_name       TEXT,
    connected_at     TEXT NOT NULL
);

-- Groeigeheugen: wat ARNET (of de gebruiker) geleerd heeft. ref voorkomt dubbele lessen (bijv. experiment:5).
CREATE TABLE growth_lessons (
    id          INTEGER PRIMARY KEY,
    product_id  INTEGER REFERENCES growth_products (id) ON DELETE SET NULL,
    source      TEXT NOT NULL CHECK (source IN ('experiment', 'publicaties', 'gebruiker')),
    ref         TEXT UNIQUE,
    title       TEXT NOT NULL,
    detail      TEXT NOT NULL,
    created_at  TEXT NOT NULL
);

ALTER TABLE growth_plan_items ADD COLUMN playbook TEXT NOT NULL DEFAULT 'verkoop';

";

/// Bij schema 24: experimenten die al vóór het groeigeheugen waren afgerond, worden alsnog een les
/// (zelfde tekst als growth_memory::record_experiment). Mag vaker draaien: ref is uniek.
pub(crate) const SCHEMA_V24_BACKFILL: &str = "
INSERT OR IGNORE INTO growth_lessons (product_id, source, ref, title, detail, created_at)
SELECT e.product_id, 'experiment', 'experiment:' || e.id,
       CASE WHEN e.status = 'winnaar' THEN '\"' || e.name || '\": variant ' || v.label || ' wint (' || v.description || ')'
            ELSE '\"' || e.name || '\": geen betrouwbaar verschil tussen de varianten' END,
       'Hypothese: ' || e.hypothesis || ' — ' || e.conclusion,
       COALESCE(e.ended_at, e.created_at)
FROM growth_experiments e LEFT JOIN growth_variants v ON v.id = e.winner_id
WHERE e.status = 'geen_verschil' OR (e.status = 'winnaar' AND v.id IS NOT NULL);
";

/// Fase 10.4: experimenten, trendradar, geplande analyses en autopilot (zie growth_auto.rs).
const SCHEMA_V23: &str = "
CREATE TABLE growth_experiments (
    id               INTEGER PRIMARY KEY,
    product_id       INTEGER NOT NULL REFERENCES growth_products (id) ON DELETE CASCADE,
    name             TEXT NOT NULL,
    hypothesis       TEXT NOT NULL,
    min_per_variant  INTEGER NOT NULL CHECK (min_per_variant >= 30),
    status           TEXT NOT NULL CHECK (status IN ('loopt', 'winnaar', 'geen_verschil', 'gestopt')),
    winner_id        INTEGER,
    conclusion       TEXT NOT NULL DEFAULT '',
    start_day        TEXT NOT NULL,
    created_at       TEXT NOT NULL,
    checked_at       TEXT,
    ended_at         TEXT
);

CREATE TABLE growth_variants (
    id                  INTEGER PRIMARY KEY,
    experiment_id       INTEGER NOT NULL REFERENCES growth_experiments (id) ON DELETE CASCADE,
    label               TEXT NOT NULL,
    description         TEXT NOT NULL,
    campaign            TEXT NOT NULL UNIQUE,
    manual_visitors     INTEGER CHECK (manual_visitors IS NULL OR manual_visitors >= 0),
    manual_conversions  INTEGER CHECK (manual_conversions IS NULL OR manual_conversions >= 0),
    UNIQUE (experiment_id, label)
);

-- GA4-cijfers van experimentlinks (utm_campaign begint met arnet-exp-), vanaf de start van het oudste lopende experiment.
CREATE TABLE ga_experiments (
    campaign   TEXT PRIMARY KEY,
    sessions   INTEGER NOT NULL,
    purchases  INTEGER NOT NULL
);

-- Zoekwoorden uit de vorige periode van gelijke lengte, voor de trendradar.
CREATE TABLE gsc_queries_prev (
    query        TEXT PRIMARY KEY,
    clicks       INTEGER NOT NULL,
    impressions  INTEGER NOT NULL,
    position     REAL NOT NULL
);
ALTER TABLE ga_sync ADD COLUMN gsc_prev_from TEXT;
ALTER TABLE ga_sync ADD COLUMN gsc_prev_to TEXT;
-- Moment waarop de experimentcijfers uit GA4 voor het laatst zijn opgehaald.
ALTER TABLE ga_sync ADD COLUMN exp_sync TEXT;

-- Geplande analyses en autopilot.
CREATE TABLE growth_schedule (
    id             INTEGER PRIMARY KEY CHECK (id = 1),
    last_analysis  TEXT,
    last_autopilot TEXT
);
ALTER TABLE growth_runs ADD COLUMN trigger TEXT NOT NULL DEFAULT 'gebruiker';
ALTER TABLE growth_publications ADD COLUMN auto INTEGER NOT NULL DEFAULT 0;
";

/// Fase 10.3: meten (GA4 en Search Console, alleen lezen; zie measure.rs) en advertentie-acties
/// (Meta-campagne pauzeren, alleen na goedkeuring of bij een vooraf toegestane stop-loss; zie ad_actions.rs).
const SCHEMA_V22: &str = "
CREATE TABLE ga_sync (
    id              INTEGER PRIMARY KEY CHECK (id = 1),
    connected_at    TEXT,
    last_attempt    TEXT,
    last_sync       TEXT,
    last_error      TEXT,
    period_from     TEXT,
    period_to       TEXT,
    p7_from         TEXT,
    p7_to           TEXT,
    p7_sessions     INTEGER,
    p7_purchases    INTEGER,
    p7_revenue_cents INTEGER,
    gsc_from        TEXT,
    gsc_to          TEXT
);

CREATE TABLE ga_traffic (
    source         TEXT NOT NULL,
    medium         TEXT NOT NULL,
    campaign       TEXT NOT NULL,
    sessions       INTEGER NOT NULL,
    engaged        INTEGER NOT NULL,
    purchases      INTEGER NOT NULL,
    revenue_cents  INTEGER NOT NULL
);

CREATE TABLE ga_pages (
    path      TEXT PRIMARY KEY,
    views     INTEGER NOT NULL,
    sessions  INTEGER NOT NULL
);

CREATE TABLE gsc_pages (
    page         TEXT PRIMARY KEY,
    clicks       INTEGER NOT NULL,
    impressions  INTEGER NOT NULL,
    position     REAL NOT NULL
);

CREATE TABLE gsc_queries (
    query        TEXT PRIMARY KEY,
    clicks       INTEGER NOT NULL,
    impressions  INTEGER NOT NULL,
    position     REAL NOT NULL
);

CREATE TABLE ad_actions (
    id               INTEGER PRIMARY KEY,
    campaign_id      TEXT NOT NULL,
    campaign_name    TEXT NOT NULL,
    action           TEXT NOT NULL CHECK (action IN ('pauzeren')),
    reason           TEXT NOT NULL,
    trigger          TEXT NOT NULL CHECK (trigger IN ('gebruiker', 'stop_loss')),
    auto             INTEGER NOT NULL DEFAULT 0,
    status           TEXT NOT NULL CHECK (status IN ('wacht_op_goedkeuring', 'afgewezen', 'bezig', 'uitgevoerd', 'mislukt', 'onzeker')),
    approval_id      INTEGER UNIQUE,
    task_id          INTEGER,
    verified_status  TEXT,
    error            TEXT,
    created_at       TEXT NOT NULL,
    executed_at      TEXT
);
-- Hooguit één open actie per campagne.
CREATE UNIQUE INDEX ad_actions_open ON ad_actions (campaign_id) WHERE status IN ('wacht_op_goedkeuring', 'bezig');
";

/// Fase 10.2: content en plaatsen (zie growth_content.rs). Video's en omslagen per plan-idee,
/// publicaties met goedkeuring en bevestiging door het platform (extern ID), en het YouTube-kanaal.
const SCHEMA_V21: &str = "
ALTER TABLE growth_plan_items ADD COLUMN edited INTEGER NOT NULL DEFAULT 0;

CREATE TABLE growth_assets (
    id            INTEGER PRIMARY KEY,
    product_id    INTEGER NOT NULL REFERENCES growth_products (id) ON DELETE CASCADE,
    plan_item_id  INTEGER REFERENCES growth_plan_items (id) ON DELETE SET NULL,
    kind          TEXT NOT NULL CHECK (kind IN ('video', 'omslag')),
    path          TEXT NOT NULL,
    bytes         INTEGER NOT NULL DEFAULT 0,
    seconds       REAL,
    created_at    TEXT NOT NULL
);

CREATE TABLE growth_publications (
    id               INTEGER PRIMARY KEY,
    product_id       INTEGER NOT NULL REFERENCES growth_products (id) ON DELETE CASCADE,
    asset_id         INTEGER NOT NULL REFERENCES growth_assets (id) ON DELETE CASCADE,
    plan_item_id     INTEGER REFERENCES growth_plan_items (id) ON DELETE SET NULL,
    platform         TEXT NOT NULL CHECK (platform IN ('youtube')),
    title            TEXT NOT NULL,
    description      TEXT NOT NULL DEFAULT '',
    privacy          TEXT NOT NULL CHECK (privacy IN ('private', 'unlisted', 'public')),
    status           TEXT NOT NULL CHECK (status IN ('wacht_op_goedkeuring', 'afgewezen', 'bezig', 'geplaatst', 'mislukt', 'onzeker')),
    task_id          INTEGER,
    approval_id      INTEGER UNIQUE,
    external_id      TEXT UNIQUE,
    url              TEXT,
    platform_status  TEXT,
    views            INTEGER,
    likes            INTEGER,
    comments         INTEGER,
    stats_at         TEXT,
    error            TEXT,
    created_at       TEXT NOT NULL,
    updated_at       TEXT NOT NULL,
    published_at     TEXT
);
-- Dezelfde video hooguit één keer per platform (tenzij afgewezen of mislukt): geen dubbele uploads.
CREATE UNIQUE INDEX growth_publications_once ON growth_publications (asset_id, platform) WHERE status NOT IN ('afgewezen', 'mislukt');

CREATE TABLE youtube_account (
    id             INTEGER PRIMARY KEY CHECK (id = 1),
    channel_id     TEXT NOT NULL,
    channel_title  TEXT NOT NULL,
    connected_at   TEXT NOT NULL
);
";

/// Fase 10.1: Growth Commander (zie growth.rs). Producten om te laten groeien, elke analyse (run) met
/// haar bevindingen en bewijs, en het contentplan zonder budget. Alles lokaal; er wordt niets geplaatst.
const SCHEMA_V20: &str = "
INSERT INTO agents (id, name, role, phase, auto_limit_cents, hard_limit_cents)
VALUES ('growth', 'Growth Commander', 'Zichtbaarheid en groei: onderzoek, diagnose, plan en meten (eerst alleen advies)', 10, 0, 0);

CREATE TABLE growth_products (
    id                    INTEGER PRIMARY KEY,
    shopify_id            TEXT UNIQUE,
    name                  TEXT NOT NULL,
    url                   TEXT NOT NULL DEFAULT '',
    description           TEXT NOT NULL DEFAULT '',
    audience              TEXT NOT NULL DEFAULT '',
    countries             TEXT NOT NULL DEFAULT 'NL',
    price_cents           INTEGER CHECK (price_cents IS NULL OR price_cents >= 0),
    cost_cents            INTEGER CHECK (cost_cents IS NULL OR cost_cents >= 0),
    shipping_cents        INTEGER CHECK (shipping_cents IS NULL OR shipping_cents >= 0),
    goal                  TEXT NOT NULL DEFAULT 'verkoop' CHECK (goal IN ('verkoop', 'bekendheid', 'leads')),
    monthly_budget_cents  INTEGER NOT NULL DEFAULT 0 CHECK (monthly_budget_cents >= 0),
    created_at            TEXT NOT NULL,
    updated_at            TEXT NOT NULL
);

CREATE TABLE growth_runs (
    id           INTEGER PRIMARY KEY,
    product_id   INTEGER NOT NULL REFERENCES growth_products (id) ON DELETE CASCADE,
    status       TEXT NOT NULL CHECK (status IN ('bezig', 'klaar', 'mislukt', 'onderbroken')),
    started_at   TEXT NOT NULL,
    finished_at  TEXT,
    diagnosis    TEXT NOT NULL DEFAULT '',
    summary      TEXT NOT NULL DEFAULT '',
    error        TEXT
);
-- Hooguit één lopende analyse per product (geen dubbele runs).
CREATE UNIQUE INDEX growth_runs_one_running ON growth_runs (product_id) WHERE status = 'bezig';

CREATE TABLE growth_findings (
    id              INTEGER PRIMARY KEY,
    run_id          INTEGER NOT NULL REFERENCES growth_runs (id) ON DELETE CASCADE,
    code            TEXT NOT NULL,
    severity        TEXT NOT NULL CHECK (severity IN ('goed', 'info', 'let_op', 'probleem')),
    certainty       TEXT NOT NULL CHECK (certainty IN ('vastgesteld', 'vermoeden', 'geen_gegevens')),
    title           TEXT NOT NULL,
    detail          TEXT NOT NULL,
    evidence        TEXT NOT NULL DEFAULT '[]',
    recommendation  TEXT NOT NULL DEFAULT ''
);

CREATE TABLE growth_plan_items (
    id          INTEGER PRIMARY KEY,
    product_id  INTEGER NOT NULL REFERENCES growth_products (id) ON DELETE CASCADE,
    day         TEXT NOT NULL,
    channel     TEXT NOT NULL,
    format      TEXT NOT NULL,
    hook        TEXT NOT NULL,
    caption     TEXT NOT NULL,
    cta         TEXT NOT NULL,
    source      TEXT NOT NULL,
    status      TEXT NOT NULL DEFAULT 'concept' CHECK (status IN ('concept', 'geplaatst', 'overgeslagen')),
    created_at  TEXT NOT NULL
);
";

/// Facturen met verlegde btw aan EU-ondernemers (B40): het btw-nummer van de klant staat op de factuur.
const SCHEMA_V19: &str = "
ALTER TABLE invoices ADD COLUMN customer_vat_id TEXT NOT NULL DEFAULT '';
";

/// ARNET Administratie, fase 5: ingediende btw-aangiftes (zie btwaangifte.rs). De gebruiker dient zelf
/// in bij de Belastingdienst; ARNET bewaart wat er is aangegeven om latere wijzigingen te zien.
const SCHEMA_V18: &str = "
CREATE TABLE vat_returns (
    quarter      TEXT PRIMARY KEY,
    filed_at     TEXT NOT NULL,
    payable      INTEGER NOT NULL,
    snapshot     TEXT NOT NULL
);
";

/// ARNET Administratie, fase 4: inkoopfacturen en crediteuren (zie inkoop.rs).
const SCHEMA_V17: &str = "
CREATE TABLE purchase_invoices (
    id            INTEGER PRIMARY KEY,
    relation_id   INTEGER NOT NULL REFERENCES relations (id),
    number        TEXT NOT NULL,
    invoice_date  TEXT NOT NULL,
    due_date      TEXT NOT NULL,
    description   TEXT NOT NULL DEFAULT '',
    attachment    TEXT,
    paid_at       TEXT,
    created_at    TEXT NOT NULL,
    UNIQUE (relation_id, number)
);

CREATE TABLE purchase_lines (
    id           INTEGER PRIMARY KEY,
    purchase_id  INTEGER NOT NULL REFERENCES purchase_invoices (id) ON DELETE CASCADE,
    description  TEXT NOT NULL,
    category     TEXT NOT NULL,
    net_cents    INTEGER NOT NULL,
    vat_code     TEXT NOT NULL,
    vat_cents    INTEGER NOT NULL
);

ALTER TABLE bank_transactions ADD COLUMN purchase_id INTEGER;
";

/// Instellingen delen vanaf schema 35 de atomische herstelcommit met bedrijfsgegevens.
const SCHEMA_V35: &str = "CREATE TABLE settings_state (id INTEGER PRIMARY KEY CHECK(id = 1), payload TEXT NOT NULL);";

/// Herstelverplichtingen reizen in dezelfde commit mee en worden na een crash hervat.
const SCHEMA_V36: &str = "CREATE TABLE restore_log_pending (id TEXT PRIMARY KEY, archive_log TEXT, entry_json TEXT NOT NULL);";

/// Fase 2B+: duurzame, expliciet begrensde en uitsluitend lokale specialistische analyses.
/// Dit zijn geen LLM-werkstromen: de normale (mogelijk betaalde) takenmotor pakt ze niet op.
const SCHEMA_V37: &str = "
CREATE TABLE autonomous_research_steps (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    parent_task_id  INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    agent_id        TEXT NOT NULL REFERENCES agents(id),
    kind            TEXT NOT NULL CHECK(kind IN ('stock_shopify','stock_orders','stock_finance','failure_qa')),
    subject_id      TEXT NOT NULL,
    state           TEXT NOT NULL DEFAULT 'QUEUED' CHECK(state IN ('QUEUED','DONE','BLOCKED')),
    result          TEXT NOT NULL DEFAULT '',
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    UNIQUE(parent_task_id,kind)
);
CREATE INDEX autonomous_research_steps_pending ON autonomous_research_steps(state,id);
CREATE INDEX autonomous_research_steps_parent ON autonomous_research_steps(parent_task_id,state);
";

/// FinOps v2.1: persistent per-request spending reservations shared by both native processes.
/// An uncertain or in-flight request keeps its reservation until explicitly reconciled;
/// a crash can never silently re-credit possibly billed calls.
const SCHEMA_V38: &str = "
CREATE TABLE IF NOT EXISTS ai_budget_reservations (
    id                   INTEGER PRIMARY KEY,
    agent_id             TEXT NOT NULL REFERENCES agents(id),
    day                  TEXT NOT NULL,
    created_at           TEXT NOT NULL,
    provider             TEXT NOT NULL,
    model                TEXT NOT NULL,
    reserved_tokens      INTEGER NOT NULL CHECK (reserved_tokens > 0),
    reserved_millicents  INTEGER CHECK (reserved_millicents IS NULL OR reserved_millicents >= 0),
    status               TEXT NOT NULL DEFAULT 'pending'
                         CHECK (status IN ('pending', 'settled', 'uncertain')),
    settled_usage_id     INTEGER REFERENCES ai_usage(id)
);
CREATE INDEX IF NOT EXISTS ai_budget_reservations_agent_day
    ON ai_budget_reservations (agent_id, day, status);
";

/// FinOps C2: one operator-owned policy shared by all agents; no duplicate router.
const SCHEMA_V39: &str = "
CREATE TABLE IF NOT EXISTS ai_finops_policy (
    id                  INTEGER PRIMARY KEY CHECK (id = 1),
    cents_per_request   INTEGER CHECK (cents_per_request IS NULL OR cents_per_request >= 0),
    cents_per_day       INTEGER CHECK (cents_per_day IS NULL OR cents_per_day >= 0),
    cents_per_month     INTEGER CHECK (cents_per_month IS NULL OR cents_per_month >= 0),
    updated_at          TEXT NOT NULL,
    updated_by          TEXT NOT NULL
);
";


/// FinOps C3: separate, idempotent link and receipt tables, so restored C1/C2 backups
/// migrate without attempting to add duplicate columns to the reservation ledger.
const SCHEMA_V40: &str = "
CREATE TABLE IF NOT EXISTS ai_finops_request_links (
    reservation_id     INTEGER PRIMARY KEY REFERENCES ai_budget_reservations(id),
    provider           TEXT NOT NULL,
    request_id         TEXT NOT NULL,
    kind               TEXT NOT NULL CHECK (kind IN ('taak', 'test')),
    recorded_at        TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS ai_finops_links_provider_id
    ON ai_finops_request_links (provider, request_id);

CREATE TABLE IF NOT EXISTS ai_finops_receipts (
    reservation_id       INTEGER PRIMARY KEY REFERENCES ai_budget_reservations(id),
    provider             TEXT NOT NULL CHECK (provider = 'openrouter'),
    request_id           TEXT NOT NULL,
    model                TEXT NOT NULL,
    billed_microusd      INTEGER NOT NULL CHECK (billed_microusd >= 0),
    prompt_tokens        INTEGER NOT NULL CHECK (prompt_tokens >= 0),
    completion_tokens    INTEGER NOT NULL CHECK (completion_tokens >= 0),
    verified_at          TEXT NOT NULL,
    source               TEXT NOT NULL,
    status               TEXT NOT NULL CHECK (status IN ('verified_usd', 'settled_eur')),
    fx_eur_per_usd_ppm    INTEGER CHECK (fx_eur_per_usd_ppm > 0),
    fx_source            TEXT,
    settled_eur_millicents INTEGER CHECK (settled_eur_millicents >= 0),
    settled_at           TEXT,
    settled_by           TEXT,
    UNIQUE(provider, request_id)
);
";


/// FinOps C4: append-only read-only captures of organization-level provider costs.
/// Values stay in provider USD micro-units; they NEVER alter the EUR reservation
/// or usage ledgers, because organizations can include non-ARNET spend and credits.
const SCHEMA_V41: &str = "
CREATE TABLE IF NOT EXISTS ai_finops_account_cost_snapshots (
    id                  INTEGER PRIMARY KEY,
    provider            TEXT NOT NULL CHECK (provider IN ('openai','anthropic')),
    utc_day             TEXT NOT NULL,
    amount_microusd     INTEGER NOT NULL CHECK (amount_microusd >= 0),
    source              TEXT NOT NULL,
    source_refreshed_at TEXT NOT NULL,
    coverage            TEXT NOT NULL CHECK (coverage IN ('unknown','partial','reported')),
    captured_at         TEXT NOT NULL,
    UNIQUE (provider, utc_day, amount_microusd, source_refreshed_at)
);
CREATE INDEX IF NOT EXISTS ai_finops_account_cost_snapshots_day
    ON ai_finops_account_cost_snapshots (provider, utc_day, id);
";

/// Assistent (B80): bewaarde gesprekken, berichten en de werkstromen die het team voor een
/// gesprek uitvoert. Lokaal, te wissen per gesprek.
const SCHEMA_V42: &str = "
CREATE TABLE IF NOT EXISTS conversations (
    id         INTEGER PRIMARY KEY,
    title      TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS conversation_messages (
    id              INTEGER PRIMARY KEY,
    conversation_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    role            TEXT NOT NULL CHECK (role IN ('gebruiker', 'assistent')),
    content         TEXT NOT NULL,
    created_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS conversation_messages_conv ON conversation_messages (conversation_id, id);
CREATE TABLE IF NOT EXISTS conversation_work (
    conversation_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    message_id      INTEGER NOT NULL,
    work_id         INTEGER NOT NULL,
    reported        INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (conversation_id, work_id)
);
";

/// Gesprek per agent (B82): een gesprek hoort bij ARIA ("aria") of bij één agent.
/// De kolom `agent_id` zelf voegt `open` toe als die nog ontbreekt (veilig bij een herstelde back-up).
const SCHEMA_V43: &str = "
CREATE INDEX IF NOT EXISTS conversations_agent ON conversations (agent_id, updated_at);
";

/// Persoonlijke teams (B87): elke agent hoort bij een starttemplate en heeft een eigen profiel
/// en status. Bestaande agents worden "gemigreerde agentinstanties" van hun eigen template
/// (template_id = id) en blijven actief; er verandert niets aan hun werk, taken of rechten.
/// De kolommen zelf voegt `add_agent_columns` toe (alleen als ze ontbreken).
const SCHEMA_V44: &str = "
UPDATE agents SET template_id = id WHERE template_id = '';
CREATE TABLE IF NOT EXISTS team_setups (
    request_id TEXT PRIMARY KEY,
    created_at TEXT NOT NULL,
    result TEXT NOT NULL
);
";

/// Planner (B89): terugkerende en geplande taken. Elke uitvoering is uniek per (automatisering,
/// gepland moment), zodat twee processen nooit hetzelfde moment allebei starten.
const SCHEMA_V45: &str = "
CREATE TABLE IF NOT EXISTS automations (
    id              INTEGER PRIMARY KEY,
    title           TEXT NOT NULL,
    instruction     TEXT NOT NULL,
    agent_id        TEXT NOT NULL,
    schedule        TEXT NOT NULL,
    timezone        TEXT NOT NULL,
    catch_up        TEXT NOT NULL CHECK (catch_up IN ('overslaan', 'een_keer', 'beperkt')),
    max_cost_cents  INTEGER,
    status          TEXT NOT NULL CHECK (status IN ('actief', 'gepauzeerd', 'geblokkeerd', 'verwijderd')),
    blocked_reason  TEXT NOT NULL DEFAULT '',
    next_run_at     TEXT,
    request_key     TEXT UNIQUE,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS automations_due ON automations (status, next_run_at);
CREATE TABLE IF NOT EXISTS automation_runs (
    id              INTEGER PRIMARY KEY,
    automation_id   INTEGER NOT NULL REFERENCES automations(id),
    scheduled_for   TEXT NOT NULL,
    state           TEXT NOT NULL CHECK (state IN ('gepland', 'bezig', 'wacht_op_goedkeuring', 'geblokkeerd', 'geslaagd', 'mislukt', 'onzeker', 'overgeslagen', 'geannuleerd')),
    work_id         INTEGER,
    result          TEXT NOT NULL DEFAULT '',
    error           TEXT NOT NULL DEFAULT '',
    cost_cents      INTEGER,
    started_at      TEXT,
    finished_at     TEXT,
    UNIQUE (automation_id, scheduled_for)
);
";

/// Command Workspace (B92): "Mijn Taken", de eigen takenlijst van de gebruiker.
/// V52 (B111): gedeeld teambord per hoofdopdracht (zie teambord.rs).
pub const SCHEMA_V52: &str = "
CREATE TABLE IF NOT EXISTS team_board (
    id INTEGER PRIMARY KEY,
    root_id INTEGER NOT NULL,
    key TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('notitie', 'resultaat')),
    content TEXT NOT NULL,
    author TEXT NOT NULL,
    work_item_id INTEGER,
    version INTEGER NOT NULL DEFAULT 1,
    verified INTEGER NOT NULL DEFAULT 0 CHECK (verified IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE (root_id, key)
);
CREATE INDEX IF NOT EXISTS team_board_root ON team_board (root_id);
";

/// V57 (B204): Business Action Orchestrator. Varianten uit Shopify (prijs/voorraad per variant), regels
/// voor routinewerk per agent (autonomie 3: binnen jouw grenzen zonder te vragen), één pauzeknop voor
/// alle automatische schrijfacties, en een sleutel per bedrijfsactie zodat niets twee keer gebeurt.
pub const SCHEMA_V57: &str = "
CREATE TABLE IF NOT EXISTS shopify_variants (
    id                TEXT PRIMARY KEY,
    product_id        TEXT NOT NULL,
    title             TEXT NOT NULL,
    sku               TEXT,
    price_cents       INTEGER,
    inventory         INTEGER,
    inventory_item_id TEXT
);
CREATE INDEX IF NOT EXISTS shopify_variants_product ON shopify_variants (product_id);
CREATE TABLE IF NOT EXISTS routine_rules (
    agent_id       TEXT NOT NULL,
    action         TEXT NOT NULL,
    enabled        INTEGER NOT NULL DEFAULT 0,
    max_change_pct INTEGER NOT NULL DEFAULT 10,
    max_qty_delta  INTEGER NOT NULL DEFAULT 20,
    max_per_day    INTEGER NOT NULL DEFAULT 20,
    updated_at     TEXT NOT NULL,
    PRIMARY KEY (agent_id, action)
);
CREATE TABLE IF NOT EXISTS routine_state (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    paused     INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS business_ops (
    op_key     TEXT PRIMARY KEY,
    action_id  INTEGER NOT NULL,
    agent_id   TEXT NOT NULL,
    action     TEXT NOT NULL,
    routine    INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);
";

/// V60 (B212): voorraad gelijk houden tussen winkels (instelling, pogingen) en het moment van de laatste
/// automatische poging voor bol.com en WooCommerce (eigen tabel: opnieuw migreren blijft veilig).
pub const SCHEMA_V60: &str = "
CREATE TABLE IF NOT EXISTS voorraad_sync (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    enabled    INTEGER NOT NULL DEFAULT 0,
    master     TEXT NOT NULL DEFAULT 'shopify',
    last_run   TEXT,
    last_note  TEXT,
    updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS voorraad_sync_tries (
    try_key TEXT PRIMARY KEY,
    at      TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS kanaal_pogingen (
    kanaal       TEXT PRIMARY KEY,
    last_attempt TEXT NOT NULL
);
";

/// V61 (B208): modelregister — per AI-aanbieder de laatst bekende toestand en de modellen waar het account
/// toegang toe heeft. Gedeeld door de app en de agent-runtime (`modelregister.rs`).
/// V62 (B223): verkopen op bol.com en WooCommerce (per orderregel, één keer), voor het aanvulvoorstel.
pub const SCHEMA_V62: &str = "
CREATE TABLE IF NOT EXISTS channel_sales (
    channel  TEXT NOT NULL,
    line_id  TEXT NOT NULL,
    order_id TEXT NOT NULL,
    at       TEXT NOT NULL,
    day      TEXT NOT NULL,
    sku      TEXT NOT NULL DEFAULT '',
    ean      TEXT NOT NULL DEFAULT '',
    quantity INTEGER NOT NULL,
    seen_at  TEXT NOT NULL,
    PRIMARY KEY (channel, line_id)
);
CREATE INDEX IF NOT EXISTS channel_sales_day ON channel_sales (day);
";

pub const SCHEMA_V61: &str = "
CREATE TABLE IF NOT EXISTS ai_provider_status (
    provider   TEXT PRIMARY KEY,
    status     TEXT NOT NULL,
    message    TEXT NOT NULL DEFAULT '',
    endpoint   TEXT NOT NULL DEFAULT '',
    models     TEXT NOT NULL DEFAULT '[]',
    checked_at TEXT NOT NULL
);
";

/// V59 (B207): WooCommerce-producten en -varianten (momentopname) en de stand van het ophalen.
pub const SCHEMA_V59: &str = "
CREATE TABLE IF NOT EXISTS woo_items (
    id                  TEXT PRIMARY KEY,
    product_id          INTEGER NOT NULL,
    variation_id        INTEGER,
    name                TEXT NOT NULL,
    sku                 TEXT NOT NULL DEFAULT '',
    status              TEXT NOT NULL DEFAULT '',
    regular_price_cents INTEGER,
    on_sale             INTEGER NOT NULL DEFAULT 0,
    manage_stock        INTEGER NOT NULL DEFAULT 0,
    stock               INTEGER
);
CREATE TABLE IF NOT EXISTS woo_sync (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    last_sync  TEXT,
    last_error TEXT
);
";

/// V58 (B206): bol.com-aanbiedingen (momentopname) en de stand van het ophalen.
pub const SCHEMA_V58: &str = "
CREATE TABLE IF NOT EXISTS bol_offers (
    offer_id        TEXT PRIMARY KEY,
    ean             TEXT NOT NULL,
    reference       TEXT NOT NULL DEFAULT '',
    price_cents     INTEGER,
    tiered          INTEGER NOT NULL DEFAULT 0,
    stock           INTEGER,
    corrected_stock INTEGER,
    on_hold         INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS bol_sync (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    last_sync  TEXT,
    last_error TEXT
);
";

/// V53 (B121): online AI-koppeling met eigen inlog (OAuth 2.1, zie mcp_oauth.rs). Apps die zich
/// aanmelden, inlogverzoeken die op "Toestaan" in ARNET wachten, en gehashte toegangssleutels.
/// Autonome ontwikkelaar fase 6 (B171): zelf voorgestelde, geteste vaardigheden (reeksen lees-gereedschap).
pub const SCHEMA_V56: &str = "
CREATE TABLE IF NOT EXISTS vaardigheden (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    naam TEXT NOT NULL,
    versie INTEGER NOT NULL,
    omschrijving TEXT NOT NULL,
    parameters TEXT NOT NULL,
    stappen TEXT NOT NULL,
    test TEXT NOT NULL,
    status TEXT NOT NULL,
    uitslag TEXT NOT NULL DEFAULT '',
    gemaakt_door TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE(naam, versie)
);
";

pub const SCHEMA_V53: &str = "
CREATE TABLE IF NOT EXISTS mcp_oauth_clients (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    redirect_uris TEXT NOT NULL,
    created_at TEXT NOT NULL,
    approved_at TEXT,
    last_used_at TEXT,
    revoked_at TEXT
);
CREATE TABLE IF NOT EXISTS mcp_oauth_requests (
    id TEXT PRIMARY KEY,
    client_id TEXT NOT NULL,
    redirect_uri TEXT NOT NULL,
    state TEXT NOT NULL DEFAULT '',
    code_challenge TEXT NOT NULL,
    match_code TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('wacht', 'toegestaan', 'geweigerd', 'gebruikt', 'verlopen')),
    code_hash TEXT,
    code_expires_at TEXT,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS mcp_oauth_tokens (
    hash TEXT PRIMARY KEY,
    client_id TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('access', 'refresh')),
    expires_at TEXT NOT NULL,
    revoked INTEGER NOT NULL DEFAULT 0 CHECK (revoked IN (0, 1)),
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS mcp_oauth_tokens_client ON mcp_oauth_tokens (client_id);
";

/// Task Commander (B164): eigen skills (herbruikbare opdracht voor één agent, met [velden]) en de
/// werkstroombibliotheek (opgeslagen plannen voor meerdere agents).
pub const SCHEMA_V54: &str = "
CREATE TABLE IF NOT EXISTS skills (
    id           INTEGER PRIMARY KEY,
    name         TEXT NOT NULL,
    agent_id     TEXT NOT NULL,
    instruction  TEXT NOT NULL,
    criteria     TEXT NOT NULL DEFAULT '',
    uses         INTEGER NOT NULL DEFAULT 0,
    last_used_at TEXT,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS workflows (
    id           INTEGER PRIMARY KEY,
    name         TEXT NOT NULL,
    description  TEXT NOT NULL DEFAULT '',
    plan         TEXT NOT NULL,
    uses         INTEGER NOT NULL DEFAULT 0,
    last_used_at TEXT,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL
);
";

/// Universal Software Connector (B165): MCP-servers die de gebruiker toevoegt, en een recht per tool
/// ("uit", "lezen" of "akkoord"; standaard uit). Tokens staan alleen in de keyring.
pub const SCHEMA_V55: &str = "
CREATE TABLE IF NOT EXISTS connector_servers (
    id              INTEGER PRIMARY KEY,
    name            TEXT NOT NULL UNIQUE COLLATE NOCASE,
    kind            TEXT NOT NULL CHECK (kind IN ('programma', 'https')),
    command         TEXT NOT NULL DEFAULT '',
    args            TEXT NOT NULL DEFAULT '[]',
    url             TEXT NOT NULL DEFAULT '',
    token_slot      INTEGER,
    last_checked_at TEXT,
    last_error      TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS connector_tools (
    server_id    INTEGER NOT NULL REFERENCES connector_servers (id),
    name         TEXT NOT NULL,
    description  TEXT NOT NULL DEFAULT '',
    read_only    INTEGER NOT NULL DEFAULT 0 CHECK (read_only IN (0, 1)),
    permission   TEXT NOT NULL DEFAULT 'uit' CHECK (permission IN ('uit', 'lezen', 'akkoord')),
    input_schema TEXT NOT NULL DEFAULT '{}',
    updated_at   TEXT NOT NULL,
    PRIMARY KEY (server_id, name)
);
";

/// V63 (B226): de laatste keer dat een andere AI het werk van een agent overnam (modelregister), zodat de
/// app eerlijk kan tonen welke AI nu echt voor die agent werkt. Eén regel per agent; de regel verdwijnt
/// zodra de eigen keuze van de agent weer werkt.
pub const SCHEMA_V63: &str = "
CREATE TABLE IF NOT EXISTS ai_takeovers (
    agent_id   TEXT PRIMARY KEY,
    from_label TEXT NOT NULL,
    to_label   TEXT NOT NULL,
    reason     TEXT NOT NULL,
    at         TEXT NOT NULL
);
";

/// B230 (Harness 2.0): welk model een agent het laatst gebruikte en waarom (blijft na een herstart).
pub const SCHEMA_V64: &str = "
CREATE TABLE IF NOT EXISTS ai_model_choices (
    agent_id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    model    TEXT NOT NULL,
    reason   TEXT NOT NULL,
    at       TEXT NOT NULL
);
";

/// B230 (Harness 2.0): hoe lang elk gereedschap echt duurde (voor P50/P95 per gereedschap).
pub const SCHEMA_V65: &str = "
CREATE TABLE IF NOT EXISTS tool_timings (
    id   INTEGER PRIMARY KEY,
    tool TEXT NOT NULL,
    ms   INTEGER NOT NULL,
    ok   INTEGER NOT NULL,
    at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS tool_timings_tool ON tool_timings (tool, id);
";

/// B263 (Universal Agent Workspace): gesprekken als sessies vastpinnen en archiveren.
/// De kolommen komen erbij via `add_column_once` (opnieuw migreren, bijv. na een herstelde back-up, mag).
pub const SCHEMA_V66: &str = "
CREATE INDEX IF NOT EXISTS conversation_messages_conv ON conversation_messages (conversation_id, id);
";

/// Kolom toevoegen als die er nog niet is (een migratie mag opnieuw draaien).
fn add_column_once(conn: &Connection, table: &str, column: &str, definition: &str) -> Result<(), String> {
    let has: bool = conn
        .query_row(&format!("SELECT COUNT(*) FROM pragma_table_info('{table}') WHERE name = ?1"), [column], |r| r.get::<_, i64>(0))
        .map_err(err)?
        > 0;
    if !has {
        conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {column} {definition};")).map_err(err)?;
    }
    Ok(())
}

/// B263 (UAW): bijlagen in een sessie. Eerst klaargezet (`conversation_id` leeg), daarna gekoppeld aan
/// het bericht waarmee je ze stuurt. Alleen de gelezen tekst wordt bewaard, nooit het bestand zelf.
pub const SCHEMA_V67: &str = "
CREATE TABLE IF NOT EXISTS conversation_attachments (
    id              INTEGER PRIMARY KEY,
    conversation_id INTEGER REFERENCES conversations(id) ON DELETE CASCADE,
    message_id      INTEGER,
    name            TEXT NOT NULL,
    kind            TEXT NOT NULL,
    text            TEXT NOT NULL,
    chars           INTEGER NOT NULL,
    truncated       INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS conversation_attachments_conv ON conversation_attachments (conversation_id, message_id);
";

/// B263 (UAW): een eigen AI-model per sessie (leeg = het model van de agent). Kolommen via `add_column_once`.
pub const SCHEMA_V68: &str = "";

/// B273: een Studio-opdracht onthoudt welk specialistenwerk hem maakte (`studio_jobs.work_id`), zodat een
/// afbeelding uit een chatopdracht in dát gesprek verschijnt. Kolom via `add_column_once`.
pub const SCHEMA_V69: &str = "";

/// B274: de werkstappen en de redenering bij een antwoord blijven bewaard (ook na een herstart). Hoort bij het
/// antwoordbericht; verdwijnt vanzelf als dat bericht weggaat (wissen, terugzetten).
pub const SCHEMA_V70: &str = "
CREATE TABLE IF NOT EXISTS conversation_turns (
    message_id      INTEGER PRIMARY KEY REFERENCES conversation_messages(id) ON DELETE CASCADE,
    conversation_id INTEGER NOT NULL,
    stages          TEXT NOT NULL DEFAULT '[]',
    thinking        TEXT NOT NULL DEFAULT '',
    ms              INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS conversation_turns_conv ON conversation_turns (conversation_id);
";

/// ARNET-modellen fase 5: regels die veranderen (platformbeleid, advertentieregels, belasting) zijn kennis met een
/// officiële bron en de datum waarop die bron is nagekeken. De kolom komt erbij via `add_column_once`
/// (opnieuw migreren, bijv. na een herstelde back-up, mag); leeg = gewone kennis, geen regel.
pub const SCHEMA_V71: &str = "";

/// Leerlogboek (B287): per stap welk AI-model en welke aanbieder hem maakte, en per opdracht het oordeel van
/// de gebruiker. Kolommen komen erbij via `add_column_once`; bestaande stappen houden een leeg model (onbekend).
pub const SCHEMA_V72: &str = "";

/// Leerbank deel B stap 1 (B290): de lokale lijst met opgeschoonde bijdragen die de gebruiker kan bekijken,
/// weghouden en wissen. Er wordt niets verstuurd; één bijdrage per hoofdopdracht.
pub const SCHEMA_V73: &str = "
CREATE TABLE IF NOT EXISTS leerbank_bijdragen (
    id         INTEGER PRIMARY KEY,
    work_id    INTEGER NOT NULL UNIQUE,
    soort      TEXT NOT NULL,
    status     TEXT NOT NULL,
    reden      TEXT NOT NULL DEFAULT '',
    inhoud     TEXT NOT NULL DEFAULT 'null',
    created_at TEXT NOT NULL
);
";

/// Leerbank: versturen (B291). Per bijdrage de eigen sleutel waarmee hij hooguit één keer aankomt, wanneer hij
/// is verstuurd, met welk account, en de laatste fout. Kolommen komen erbij via `add_column_once`.
pub const SCHEMA_V74: &str = "";

/// B298 (Harness 2.0): kosten en duur per werkstroom (`work_items`) en gemeten reactietijd per
/// AI-aanroep (`ai_usage.duration_ms`) voor modelkeuze op snelheid en kosten.
pub const SCHEMA_V75: &str = "
CREATE INDEX IF NOT EXISTS ai_usage_provider_model_id ON ai_usage (provider, model, id);
";

/// B298: echte regelomzet en valuta in `channel_sales` voor WooCommerce en bol.com (alleen wanneer
/// het kanaal echte prijzen meelevert; NULL = onbekend, nooit €0 verzonnen).
pub const SCHEMA_V76: &str = "
CREATE INDEX IF NOT EXISTS channel_sales_channel_day ON channel_sales (channel, day);
";

/// V77 (B312): Amazon-listings (momentopname) en de stand van het ophalen.
pub const SCHEMA_V77: &str = "
CREATE TABLE IF NOT EXISTS amazon_items (
    sku          TEXT PRIMARY KEY,
    asin         TEXT NOT NULL DEFAULT '',
    name         TEXT NOT NULL DEFAULT '',
    product_type TEXT NOT NULL DEFAULT '',
    status       TEXT NOT NULL DEFAULT '',
    price_cents  INTEGER,
    currency     TEXT NOT NULL DEFAULT 'EUR',
    quantity     INTEGER,
    fba          INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS amazon_sync (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    last_sync  TEXT,
    last_error TEXT
);
";

/// V78 (B321): rechten per winkel (Shopify: toegekende rechten; laatste controle).
pub const SCHEMA_V78: &str = "
CREATE TABLE IF NOT EXISTS shop_caps (
    platform   TEXT PRIMARY KEY,
    scopes     TEXT NOT NULL DEFAULT '',
    error      TEXT,
    checked_at TEXT NOT NULL
);
";

/// V79 (B327): soort gespreksbericht. "opdracht" = een opdracht die ARIA in het scherm uitvoerde en de uitkomst
/// ervan (B311); "gewoon" = al het andere. Zo weet ARNET wat informatie van buiten is en wat een gewoon antwoord.
/// De kolom zelf komt via `add_column_once` (een migratie mag opnieuw draaien, bijv. na een teruggezette back-up).
pub const SCHEMA_V79: &str = "";

/// V80 (B331): gebeurtenissen die zelf werk starten (lage voorraad → werkstroom), aan/uit en wat er gestart is.
pub const SCHEMA_V80: &str = "
CREATE TABLE IF NOT EXISTS event_triggers (
    kind        TEXT PRIMARY KEY,
    enabled     INTEGER NOT NULL DEFAULT 0,
    max_per_day INTEGER NOT NULL DEFAULT 3,
    updated_at  TEXT
);
CREATE TABLE IF NOT EXISTS event_runs (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    kind       TEXT NOT NULL,
    subject    TEXT NOT NULL,
    name       TEXT NOT NULL,
    root_id    INTEGER NOT NULL,
    started_at TEXT NOT NULL,
    error      TEXT
);
CREATE INDEX IF NOT EXISTS event_runs_subject ON event_runs (kind, subject, started_at);
";

/// V81 (B349): voorraad in twee richtingen. Optie (standaard uit) om verkopen in andere winkels ook van de
/// leidende voorraad af te halen, en per verkoopregel (kanaal + regel-ID) dat die al is meegeteld (één keer).
/// `action_id`: de klaargezette wijziging; 0 = werd klaargezet (onderbroken = niet afgehaald); NULL = niets af te halen.
pub const SCHEMA_V81: &str = "
CREATE TABLE IF NOT EXISTS voorraad_aftrek (
    id         INTEGER PRIMARY KEY CHECK (id = 1),
    enabled    INTEGER NOT NULL DEFAULT 0,
    since      TEXT,
    last_run   TEXT,
    last_note  TEXT,
    updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS voorraad_aftrek_regels (
    channel    TEXT NOT NULL,
    line_id    TEXT NOT NULL,
    sku        TEXT NOT NULL,
    quantity   INTEGER NOT NULL,
    master     TEXT NOT NULL,
    action_id  INTEGER,
    counted_at TEXT NOT NULL,
    PRIMARY KEY (channel, line_id)
);
CREATE INDEX IF NOT EXISTS voorraad_aftrek_regels_action ON voorraad_aftrek_regels (action_id);
";

/// V82 (B399): bronregel en brondetails per assistentbericht (koppeling met tijd, administratie,
/// kennisbank, goedgekeurd geheugen, eigen opgave, internet, eigen inschatting).
pub const SCHEMA_V82: &str = "
CREATE TABLE IF NOT EXISTS message_sources (
    message_id    INTEGER PRIMARY KEY REFERENCES conversation_messages(id) ON DELETE CASCADE,
    short_line    TEXT NOT NULL,
    details_json  TEXT NOT NULL,
    created_at    TEXT NOT NULL
);
";

/// V83 (B402, ARIA-feedback): bewaar welk AI-model het assistentbericht schreef (leeg bij vaste antwoorden zonder AI).
pub const SCHEMA_V83: &str = "";

/// V87 (ARIA leert van afwijzen): per patroon (agent, soort goedkeuring, platform, reden, demo of echt) onthouden dat
/// ARNET er al een geheugenvoorstel van maakte. Geheugen wist een gewist of vervallen voorstel echt; zonder deze
/// markering zou hetzelfde voorstel na het wissen steeds terugkomen. De kolommen `reject_reason` en `reject_note` bij
/// `approvals` komen erbij met `add_column_once` (de kolom `reason` blijft voor blokkeer- en limietredenen).
pub const SCHEMA_V87: &str = "
CREATE TABLE IF NOT EXISTS afwijs_patronen (
    sleutel     TEXT PRIMARY KEY,
    agent_id    TEXT NOT NULL,
    memory_id   INTEGER,
    created_at  TEXT NOT NULL
);
";

/// V89 (B517): een goedgekeurde winkelactie kan wachten tot de winkel het nodige recht geeft (`wacht_op_recht`).
/// SQLite kan een CHECK niet aanpassen: de tabel wordt opnieuw gemaakt met dezelfde kolommen en gegevens.
pub const SCHEMA_V89: &str = "
CREATE TABLE app_actions_new (
    id          INTEGER PRIMARY KEY,
    app         TEXT NOT NULL,
    kind        TEXT NOT NULL,
    title       TEXT NOT NULL,
    payload     TEXT NOT NULL,
    status      TEXT NOT NULL CHECK (status IN ('wacht_op_goedkeuring', 'bezig', 'gedaan', 'mislukt', 'onzeker', 'afgewezen', 'wacht_op_recht')),
    due_at      TEXT,
    result      TEXT,
    error       TEXT,
    approval_id INTEGER NOT NULL UNIQUE REFERENCES approvals(id),
    task_id     INTEGER NOT NULL REFERENCES tasks(id),
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
INSERT INTO app_actions_new (id, app, kind, title, payload, status, due_at, result, error, approval_id, task_id, created_at, updated_at)
SELECT id, app, kind, title, payload, status, due_at, result, error, approval_id, task_id, created_at, updated_at FROM app_actions;
DROP TABLE app_actions;
ALTER TABLE app_actions_new RENAME TO app_actions;
";

/// V90 (B541, ARIA kijkt concepten na, ronde 3 optie B): bij een goedkeuring met een tekstconcept bewaart ARNET de uitkomst
/// van één AI-nakijkronde. De kolommen bij `approvals` komen erbij met `add_column_once`: `nakijk_status` (leeg = niet
/// aangemeld; bezig, loopt, ok, punten, niet), `nakijk` (JSON met punten, verbeterde versie en reden), `nakijk_at` (UTC),
/// `nakijk_ai` (1 = er ging een AI-vraag uit; telt voor de daglimiet) en `concept_origineel` (JSON met het oorspronkelijke
/// concept zolang de verbeterde versie in gebruik is, zodat terugzetten kan).
pub const SCHEMA_V90: &str = "";

/// V91 (ARIA's wensen ronde 3, fase C): een herinnering kan een einddatum krijgen (`agent_memories.geldig_tot`, lokale dag
/// JJJJ-MM-DD, leeg = geen einddatum). Na die dag gebruiken ARIA en de agents de herinnering niet meer; in Geheugen staat ze als
/// "verlopen" en kan de gebruiker haar verlengen of wissen. De kolom komt erbij met `add_column_once`.
pub const SCHEMA_V91: &str = "";

/// V92 (B557, ARIA als cockpit voor alle instellingen, `instellingen_cockpit.rs`): elke wijziging die ARIA voorstelt,
/// met oude en nieuwe waarde (JSON), gevolg, risico en uitkomst. Een voorstel (`voorgesteld`) verandert niets; pas de
/// klik van de gebruiker maakt er `toegepast` (na controle) of `mislukt` van. Ook `afgewezen` en `verlopen`.
/// `terug_van` = het nummer van de wijziging die een terugzetvoorstel terugdraait.
pub const SCHEMA_V92: &str = "
CREATE TABLE IF NOT EXISTS instelling_wijzigingen (
    id               INTEGER PRIMARY KEY,
    voorgesteld_at   TEXT NOT NULL,
    voorgesteld_door TEXT NOT NULL,
    besloten_at      TEXT,
    sleutel          TEXT NOT NULL,
    label            TEXT NOT NULL,
    oud              TEXT NOT NULL,
    nieuw            TEXT NOT NULL,
    gevolg           TEXT NOT NULL DEFAULT '',
    risico           TEXT NOT NULL DEFAULT 'laag',
    status           TEXT NOT NULL,
    resultaat        TEXT NOT NULL DEFAULT '',
    terug_van        INTEGER
);
CREATE INDEX IF NOT EXISTS instelling_wijzigingen_tijd ON instelling_wijzigingen(voorgesteld_at);
";

/// V93 is bewust overgeslagen (founder, 17-12: fase D krijgt V94). Gebruik geen V93 meer: een database die al op 94 staat,
/// zou een latere V93 nooit uitvoeren. De volgende nieuwe migratie is V95.
///
/// V94 (ARIA's wensen ronde 3, fase D): (1) welke agent een herinnering gebruikte: per herinnering en agent één regel met
/// een teller en het laatste moment (UTC), geen logboek van elke keer; weg met de herinnering. (2) Meldingen in de
/// briefing die hooguit één keer per week mogen komen (stille week): per soort de lokale dag van de laatste melding.
/// (3) Review M2: vanaf wanneer ARNET gebruik telt (UTC); van daarvóór is niets bekend, dus "nog niet gebruikt sinds …".
pub const SCHEMA_V94: &str = "
CREATE TABLE IF NOT EXISTS geheugen_gebruik (
    memory_id       INTEGER NOT NULL REFERENCES agent_memories(id) ON DELETE CASCADE,
    agent_id        TEXT NOT NULL,
    aantal          INTEGER NOT NULL DEFAULT 0,
    laatst_gebruikt TEXT NOT NULL,
    PRIMARY KEY (memory_id, agent_id)
);
CREATE TABLE IF NOT EXISTS briefing_meldingen (
    sleutel     TEXT PRIMARY KEY,
    dag         TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS geheugen_gebruik_sinds (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    sinds       TEXT NOT NULL
);
INSERT OR IGNORE INTO geheugen_gebruik_sinds (id, sinds) VALUES (1, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'));
";

/// Webshop productafbeeldingen: eigen lokale productfoto's (met voorrang op gesynchroniseerde
/// winkelfoto's) én `image_url` op WooCommerce-producten.
pub const SCHEMA_V95: &str = "
CREATE TABLE IF NOT EXISTS product_local_images (
    product_key TEXT PRIMARY KEY,
    filename    TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
";

/// V96 (Exposure module, Fase 2–5, B256): campagnes, assets, clipper/account-discovery, outreach,
/// dealmodellen (CPM/flat-fee/bundel/affiliate/hybride), clip-verificatie, publicaties en
/// het zelfuitvoerende Groot Exposure-Plan.
pub const SCHEMA_V96: &str = "
CREATE TABLE IF NOT EXISTS exposure_campaigns (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    name                 TEXT NOT NULL,
    product_name         TEXT NOT NULL DEFAULT '',
    website_url          TEXT NOT NULL DEFAULT '',
    utm_base_url         TEXT NOT NULL DEFAULT '',
    niche                TEXT NOT NULL DEFAULT '',
    target_audience      TEXT NOT NULL DEFAULT '',
    language             TEXT NOT NULL DEFAULT 'nl',
    country              TEXT NOT NULL DEFAULT 'NL',
    goal                 TEXT NOT NULL DEFAULT 'bereik',
    preferred_deal_model TEXT NOT NULL DEFAULT 'cpm' CHECK (preferred_deal_model IN ('cpm', 'flat_fee', 'bundle', 'affiliate', 'hybrid')),
    max_budget_cents     INTEGER NOT NULL DEFAULT 0 CHECK (max_budget_cents >= 0),
    spent_cents          INTEGER NOT NULL DEFAULT 0 CHECK (spent_cents >= 0),
    autonomy_mode        TEXT NOT NULL DEFAULT 'handmatig' CHECK (autonomy_mode IN ('handmatig', 'batch', 'limiet_auto')),
    status               TEXT NOT NULL DEFAULT 'concept' CHECK (status IN ('concept', 'actief', 'gepauzeerd', 'afgerond')),
    media_kit_markdown   TEXT NOT NULL DEFAULT '',
    created_at           TEXT NOT NULL,
    updated_at           TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS exposure_assets (
    id                 INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id        INTEGER NOT NULL REFERENCES exposure_campaigns(id) ON DELETE CASCADE,
    kind               TEXT NOT NULL CHECK (kind IN ('video', 'image', 'link', 'generated_clip', 'generated_image')),
    source_path_or_url TEXT NOT NULL,
    title              TEXT NOT NULL DEFAULT '',
    caption            TEXT NOT NULL DEFAULT '',
    hashtags_json      TEXT NOT NULL DEFAULT '[]',
    duration_secs      REAL,
    created_at         TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_exposure_assets_campaign ON exposure_assets(campaign_id);

CREATE TABLE IF NOT EXISTS exposure_prospects (
    id                 INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id        INTEGER NOT NULL REFERENCES exposure_campaigns(id) ON DELETE CASCADE,
    relation_id        INTEGER REFERENCES relations(id) ON DELETE SET NULL,
    platform           TEXT NOT NULL CHECK (platform IN ('tiktok', 'youtube', 'instagram', 'x', 'snapchat', 'reddit')),
    handle             TEXT NOT NULL,
    display_name       TEXT NOT NULL DEFAULT '',
    profile_url        TEXT NOT NULL,
    category           TEXT NOT NULL DEFAULT 'clipper' CHECK (category IN ('clipper', 'theme_page', 'creator', 'pagina', 'community')),
    niche              TEXT NOT NULL DEFAULT '',
    language           TEXT NOT NULL DEFAULT '',
    followers          INTEGER,
    avg_views          INTEGER,
    contact_channel    TEXT NOT NULL DEFAULT 'onbekend' CHECK (contact_channel IN ('email', 'form', 'dm', 'modmail', 'onbekend')),
    contact_value      TEXT NOT NULL DEFAULT '',
    relevance_score    INTEGER NOT NULL DEFAULT 50 CHECK (relevance_score BETWEEN 0 AND 100),
    reason             TEXT NOT NULL DEFAULT '',
    subreddit_rules_ok INTEGER,
    status             TEXT NOT NULL DEFAULT 'gevonden' CHECK (status IN ('gevonden', 'geselecteerd', 'bericht_klaar', 'benaderd', 'reactie_ontvangen', 'tarief_bekend', 'akkoord', 'geplaatst', 'geverifieerd', 'afgewezen', 'opt_out')),
    created_at         TEXT NOT NULL,
    updated_at         TEXT NOT NULL,
    UNIQUE(campaign_id, platform, profile_url)
);
CREATE INDEX IF NOT EXISTS idx_exposure_prospects_campaign ON exposure_prospects(campaign_id, status);

CREATE TABLE IF NOT EXISTS exposure_outreach (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id          INTEGER NOT NULL REFERENCES exposure_campaigns(id) ON DELETE CASCADE,
    prospect_id          INTEGER NOT NULL REFERENCES exposure_prospects(id) ON DELETE CASCADE,
    channel              TEXT NOT NULL CHECK (channel IN ('email', 'form', 'dm', 'modmail')),
    subject              TEXT NOT NULL DEFAULT '',
    body                 TEXT NOT NULL,
    deal_offer_summary   TEXT NOT NULL DEFAULT '',
    approval_id          INTEGER REFERENCES approvals(id) ON DELETE SET NULL,
    status               TEXT NOT NULL DEFAULT 'concept' CHECK (status IN ('concept', 'wacht_goedkeuring', 'verzonden', 'reactie', 'mislukt', 'geannuleerd')),
    follow_up_after_days INTEGER NOT NULL DEFAULT 4,
    next_follow_up_at    TEXT,
    sent_at              TEXT,
    reply_text           TEXT NOT NULL DEFAULT '',
    asked_rate_cents     INTEGER,
    created_at           TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_exposure_outreach_campaign ON exposure_outreach(campaign_id, status);

CREATE TABLE IF NOT EXISTS exposure_deals (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id         INTEGER NOT NULL REFERENCES exposure_campaigns(id) ON DELETE CASCADE,
    prospect_id         INTEGER NOT NULL REFERENCES exposure_prospects(id) ON DELETE CASCADE,
    deal_type           TEXT NOT NULL CHECK (deal_type IN ('cpm', 'flat_fee', 'bundle', 'affiliate', 'hybrid')),
    base_fee_cents      INTEGER NOT NULL DEFAULT 0 CHECK (base_fee_cents >= 0),
    cpm_rate_cents      INTEGER NOT NULL DEFAULT 0 CHECK (cpm_rate_cents >= 0),
    min_views_threshold INTEGER NOT NULL DEFAULT 0 CHECK (min_views_threshold >= 0),
    max_payout_cents    INTEGER NOT NULL DEFAULT 0 CHECK (max_payout_cents >= 0),
    bundle_clip_count   INTEGER NOT NULL DEFAULT 1 CHECK (bundle_clip_count >= 1),
    commission_pct      REAL NOT NULL DEFAULT 0.0 CHECK (commission_pct >= 0.0 AND commission_pct <= 100.0),
    tracking_utm_url    TEXT NOT NULL DEFAULT '',
    coupon_code         TEXT NOT NULL DEFAULT '',
    counting_days       INTEGER NOT NULL DEFAULT 14 CHECK (counting_days >= 1),
    approval_id         INTEGER REFERENCES approvals(id) ON DELETE SET NULL,
    status              TEXT NOT NULL DEFAULT 'voorstel' CHECK (status IN ('voorstel', 'wacht_goedkeuring', 'actief', 'geverifieerd', 'uitbetaald', 'geannuleerd')),
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_exposure_deals_campaign ON exposure_deals(campaign_id, status);

CREATE TABLE IF NOT EXISTS exposure_clip_verifications (
    id                      INTEGER PRIMARY KEY AUTOINCREMENT,
    deal_id                 INTEGER NOT NULL REFERENCES exposure_deals(id) ON DELETE CASCADE,
    clip_url                TEXT NOT NULL,
    is_live                 INTEGER NOT NULL DEFAULT 0,
    has_required_link_or_tag INTEGER NOT NULL DEFAULT 0,
    measured_views          INTEGER,
    calculated_payout_cents INTEGER NOT NULL DEFAULT 0,
    checked_at              TEXT NOT NULL,
    notes                   TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_exposure_verifications_deal ON exposure_clip_verifications(deal_id);

CREATE TABLE IF NOT EXISTS exposure_publications (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id   INTEGER NOT NULL REFERENCES exposure_campaigns(id) ON DELETE CASCADE,
    asset_id      INTEGER REFERENCES exposure_assets(id) ON DELETE SET NULL,
    platform      TEXT NOT NULL CHECK (platform IN ('tiktok', 'instagram', 'facebook', 'youtube', 'x', 'reddit', 'snapchat')),
    route         TEXT NOT NULL DEFAULT 'social_fabriek' CHECK (route IN ('social_fabriek', 'meta_posts', 'growth_channels', 'postiz', 'handmatige_export')),
    title         TEXT NOT NULL DEFAULT '',
    description   TEXT NOT NULL DEFAULT '',
    hashtags_json TEXT NOT NULL DEFAULT '[]',
    utm_url       TEXT NOT NULL DEFAULT '',
    scheduled_at  TEXT,
    approval_id   INTEGER REFERENCES approvals(id) ON DELETE SET NULL,
    external_id   TEXT NOT NULL DEFAULT '',
    external_url  TEXT NOT NULL DEFAULT '',
    status        TEXT NOT NULL DEFAULT 'concept' CHECK (status IN ('concept', 'wacht_goedkeuring', 'gepland', 'verwerken', 'geplaatst', 'prive_sandbox', 'mislukt')),
    error_detail  TEXT NOT NULL DEFAULT '',
    created_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_exposure_publications_campaign ON exposure_publications(campaign_id, platform);

CREATE TABLE IF NOT EXISTS exposure_plans (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    campaign_id       INTEGER NOT NULL REFERENCES exposure_campaigns(id) ON DELETE CASCADE,
    title             TEXT NOT NULL,
    horizon_days      INTEGER NOT NULL DEFAULT 30 CHECK (horizon_days >= 1),
    summary_markdown  TEXT NOT NULL DEFAULT '',
    kpi_targets_json  TEXT NOT NULL DEFAULT '{}',
    status            TEXT NOT NULL DEFAULT 'concept' CHECK (status IN ('concept', 'actief', 'gepauzeerd', 'afgerond')),
    approved_at       TEXT,
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS exposure_plan_steps (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    plan_id     INTEGER NOT NULL REFERENCES exposure_plans(id) ON DELETE CASCADE,
    day_number  INTEGER NOT NULL DEFAULT 1,
    step_kind   TEXT NOT NULL CHECK (step_kind IN ('discovery', 'outreach', 'content', 'publish', 'verify', 'optimize')),
    title       TEXT NOT NULL,
    detail      TEXT NOT NULL DEFAULT '',
    task_id     INTEGER REFERENCES tasks(id) ON DELETE SET NULL,
    status      TEXT NOT NULL DEFAULT 'gepland' CHECK (status IN ('gepland', 'bezig', 'wacht_goedkeuring', 'klaar', 'overgeslagen', 'mislukt')),
    outcome     TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_exposure_plan_steps_plan ON exposure_plan_steps(plan_id, day_number);
";

/// V97 (WhatsApp tweerichtingskoppeling met ARIA):
/// - `whatsapp_messages`: lokaal overzicht inkomende/uitgaande WhatsApp-berichten.
/// - `whatsapp_sessions`: koppelt goedgekeurde E.164-nummers aan ARIA's eigen `conversations`.
/// - `whatsapp_dedup`: deduplicatie van inkomende `message_id`'s (24 uur).
/// - `whatsapp_pending_actions`: wachtende uitvoerende opdrachten met vervaltijd (TTL).
/// - `whatsapp_rate_limits`: schuivend venster voor rate-limiting per afzender.
pub const SCHEMA_V97: &str = "
CREATE TABLE IF NOT EXISTS whatsapp_messages (
    id              INTEGER PRIMARY KEY,
    phone           TEXT NOT NULL,
    customer_name   TEXT NOT NULL DEFAULT '',
    direction       TEXT NOT NULL,
    body            TEXT NOT NULL,
    template_name   TEXT NOT NULL DEFAULT '',
    status          TEXT NOT NULL DEFAULT 'nieuw',
    injection_flag  INTEGER NOT NULL DEFAULT 0,
    external_id     TEXT NOT NULL DEFAULT '',
    created_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS whatsapp_messages_status ON whatsapp_messages (status, created_at);
CREATE TABLE IF NOT EXISTS whatsapp_sessions (
    phone           TEXT PRIMARY KEY,
    conversation_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    display_name    TEXT NOT NULL DEFAULT '',
    updated_at      TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS whatsapp_dedup (
    message_id      TEXT PRIMARY KEY,
    phone           TEXT NOT NULL DEFAULT '',
    received_at     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_whatsapp_dedup_received ON whatsapp_dedup(received_at);
CREATE TABLE IF NOT EXISTS whatsapp_pending_actions (
    phone           TEXT PRIMARY KEY,
    conversation_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    action_kind     TEXT NOT NULL,
    summary         TEXT NOT NULL,
    payload_json    TEXT NOT NULL,
    expires_at      TEXT NOT NULL,
    created_at      TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS whatsapp_rate_limits (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    phone           TEXT NOT NULL,
    created_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_whatsapp_rate_phone_ts ON whatsapp_rate_limits(phone, created_at);
";

/// V98 (Cashflow & Liquiditeitsradar): terugkerende vaste lasten en inkomsten.
pub const SCHEMA_V98: &str = "
CREATE TABLE IF NOT EXISTS recurring_cashflow (
    id           INTEGER PRIMARY KEY,
    title        TEXT NOT NULL,
    kind         TEXT NOT NULL CHECK (kind IN ('uitgave', 'inkomst')),
    category     TEXT NOT NULL DEFAULT 'Overige kosten',
    amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
    frequency    TEXT NOT NULL DEFAULT 'maandelijks' CHECK (frequency IN ('maandelijks', 'kwartaal', 'jaarlijks')),
    day_of_month INTEGER NOT NULL DEFAULT 1 CHECK (day_of_month >= 1 AND day_of_month <= 31),
    active       INTEGER NOT NULL DEFAULT 1,
    notes        TEXT NOT NULL DEFAULT '',
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_recurring_cashflow_active ON recurring_cashflow(active, kind);
";

/// V99 (Als-Dan Bedrijfsregels / Event-Triggers): regels en uitvoeringsgeschiedenis met cooldown.
pub const SCHEMA_V99: &str = "
CREATE TABLE IF NOT EXISTS event_rules (
    id              INTEGER PRIMARY KEY,
    title           TEXT NOT NULL,
    trigger_kind    TEXT NOT NULL CHECK (trigger_kind IN (
                        'voorraad_laag', 'factuur_vervallen', 'inkoop_vervallen',
                        'saldo_laag', 'crm_opvolging', 'dagomzet_doel'
                    )),
    threshold_value INTEGER NOT NULL DEFAULT 0,
    action_kind     TEXT NOT NULL CHECK (action_kind IN ('melding', 'taak', 'goedkeuring')),
    target_agent_id TEXT NOT NULL DEFAULT 'ceo',
    action_note     TEXT NOT NULL DEFAULT '',
    cooldown_hours  INTEGER NOT NULL DEFAULT 24 CHECK (cooldown_hours >= 1 AND cooldown_hours <= 720),
    active          INTEGER NOT NULL DEFAULT 1,
    last_fired_at   TEXT,
    fire_count      INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_event_rules_active ON event_rules(active, trigger_kind);

CREATE TABLE IF NOT EXISTS event_rule_runs (
    id           INTEGER PRIMARY KEY,
    rule_id      INTEGER NOT NULL REFERENCES event_rules(id) ON DELETE CASCADE,
    matched_key  TEXT NOT NULL,
    summary      TEXT NOT NULL,
    outcome      TEXT NOT NULL,
    fired_at     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_event_rule_runs_rule ON event_rule_runs(rule_id, fired_at DESC);
";

/// V100 (Concurrentie-radar, Herinneringen-keten & Terugkerende Facturen / Retainers).
pub const SCHEMA_V100: &str = "
CREATE TABLE IF NOT EXISTS competitor_watches (
    id                INTEGER PRIMARY KEY,
    name              TEXT NOT NULL,
    url               TEXT NOT NULL,
    our_price_cents   INTEGER CHECK (our_price_cents IS NULL OR our_price_cents >= 0),
    last_price_cents  INTEGER,
    prev_price_cents  INTEGER,
    last_stock_status TEXT NOT NULL DEFAULT '',
    last_checked_at   TEXT,
    last_error        TEXT NOT NULL DEFAULT '',
    active            INTEGER NOT NULL DEFAULT 1,
    notes             TEXT NOT NULL DEFAULT '',
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS competitor_snapshots (
    id             INTEGER PRIMARY KEY,
    watch_id       INTEGER NOT NULL REFERENCES competitor_watches(id) ON DELETE CASCADE,
    price_cents    INTEGER,
    stock_status   TEXT NOT NULL DEFAULT '',
    title_snippet  TEXT NOT NULL DEFAULT '',
    checked_at     TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_competitor_snapshots_watch ON competitor_snapshots(watch_id, id DESC);

CREATE TABLE IF NOT EXISTS reminder_log (
    id          INTEGER PRIMARY KEY,
    invoice_id  INTEGER NOT NULL REFERENCES invoices(id) ON DELETE CASCADE,
    stage       INTEGER NOT NULL CHECK (stage IN (1, 2, 3)),
    approval_id INTEGER,
    status      TEXT NOT NULL DEFAULT 'voorgesteld',
    created_at  TEXT NOT NULL,
    UNIQUE(invoice_id, stage)
);
CREATE INDEX IF NOT EXISTS idx_reminder_log_invoice ON reminder_log(invoice_id, stage);

CREATE TABLE IF NOT EXISTS recurring_invoices (
    id                INTEGER PRIMARY KEY,
    relation_id       INTEGER NOT NULL REFERENCES relations(id) ON DELETE CASCADE,
    title             TEXT NOT NULL,
    description       TEXT NOT NULL DEFAULT '',
    amount_cents      INTEGER NOT NULL CHECK (amount_cents > 0),
    vat_code          TEXT NOT NULL DEFAULT 'hoog',
    frequency         TEXT NOT NULL DEFAULT 'maandelijks' CHECK (frequency IN ('maandelijks', 'kwartaal', 'jaarlijks')),
    day_of_month      INTEGER NOT NULL DEFAULT 1 CHECK (day_of_month >= 1 AND day_of_month <= 28),
    next_run_date     TEXT NOT NULL,
    last_generated_at TEXT,
    active            INTEGER NOT NULL DEFAULT 1,
    notes             TEXT NOT NULL DEFAULT '',
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_recurring_invoices_due ON recurring_invoices(active, next_run_date);
";

/// Nieuwste databaseversie.
pub const LATEST: i64 = 100;

const SCHEMA_V46: &str = "
CREATE TABLE IF NOT EXISTS todos (
    id          INTEGER PRIMARY KEY,
    title       TEXT NOT NULL,
    due         TEXT,
    done_at     TEXT,
    created_at  TEXT NOT NULL
);
";

const AGENT_COLUMNS: [(&str, &str); 12] = [
    ("template_id", "TEXT NOT NULL DEFAULT ''"),
    ("template_version", "INTEGER NOT NULL DEFAULT 1"),
    ("personal", "INTEGER NOT NULL DEFAULT 0"),
    ("status", "TEXT NOT NULL DEFAULT 'actief'"),
    ("specialism", "TEXT NOT NULL DEFAULT ''"),
    ("purpose", "TEXT NOT NULL DEFAULT ''"),
    ("avatar", "TEXT NOT NULL DEFAULT ''"),
    ("color", "TEXT NOT NULL DEFAULT ''"),
    ("language", "TEXT NOT NULL DEFAULT ''"),
    ("style", "TEXT NOT NULL DEFAULT ''"),
    ("profile_version", "INTEGER NOT NULL DEFAULT 1"),
    ("created_at", "TEXT NOT NULL DEFAULT ''"),
];

fn add_agent_columns(conn: &Connection) -> Result<(), String> {
    for (name, def) in AGENT_COLUMNS {
        let has: i64 = conn
            .query_row("SELECT COUNT(*) FROM pragma_table_info('agents') WHERE name = ?1", [name], |r| r.get(0))
            .map_err(err)?;
        if has == 0 {
            conn.execute_batch(&format!("ALTER TABLE agents ADD COLUMN {name} {def};")).map_err(err)?;
        }
    }
    Ok(())
}

pub fn open(paths: &Paths) -> Result<Connection, String> {
    fs::create_dir_all(&paths.data_dir)
        .map_err(|e| format!("Kan {} niet aanmaken: {e}", paths.data_dir.display()))?;
    let conn = Connection::open(paths.db_file()).map_err(|e| format!("Kan de database niet openen: {e}"))?;
    conn.busy_timeout(Duration::from_secs(5)).map_err(err)?;
    conn.pragma_update(None, "journal_mode", "WAL").map_err(err)?;
    conn.pragma_update(None, "synchronous", "FULL").map_err(err)?;
    let conn = prepare(conn)?;
    crate::backup::recover_pending_log(paths)?;
    Ok(conn)
}

/// Opent `arnet.db` voor de WhatsApp-webhook (met voorwaartse compatibiliteit voor nieuwere databases).
pub fn open_compat_for_whatsapp(paths: &Paths) -> Result<Connection, String> {
    match open(paths) {
        Ok(conn) => Ok(conn),
        Err(e) if e.contains("nieuwere ARNET-versie") => {
            let conn = Connection::open(paths.db_file()).map_err(|err_db| format!("Kan de database niet openen: {err_db}"))?;
            conn.busy_timeout(Duration::from_secs(5)).map_err(err)?;
            conn.pragma_update(None, "journal_mode", "WAL").map_err(err)?;
            conn.pragma_update(None, "foreign_keys", "ON").map_err(err)?;
            conn.execute_batch(SCHEMA_V97).map_err(err)?;
            Ok(conn)
        }
        Err(e) => Err(e),
    }
}

/// Database in het geheugen, voor tests.
pub fn open_in_memory() -> Result<Connection, String> {
    prepare(Connection::open_in_memory().map_err(err)?)
}

fn prepare(conn: Connection) -> Result<Connection, String> {
    conn.pragma_update(None, "foreign_keys", "ON").map_err(err)?;
    migrate(&conn)?;
    Ok(conn)
}

pub(crate) fn migrate(conn: &Connection) -> Result<(), String> {
    // Opening an already current database is a read operation. In WAL mode it
    // must remain possible while the runtime holds an ordinary write transaction.
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(err)?;
    if version == LATEST { return Ok(()); }
    // Eén writer vanaf de versiecontrole; concurrerende processen lezen geen oude versie.
    let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate).map_err(err)?;
    migrate_locked(&tx)?;
    tx.commit().map_err(err)
}

fn migrate_locked(conn: &Connection) -> Result<(), String> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(err)?;
    if version > LATEST { return Err("Deze database hoort bij een nieuwere ARNET-versie".into()); }
    if version < 1 {
        // Versie 1 is pas voltooid nadat alle standaardagents en platformen zijn ingevoegd.
        // Anders zou een mislukte seed een lege database met user_version=1 achterlaten.
        conn.execute_batch(SCHEMA_V1).map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
        seed(conn)?;
        conn.pragma_update(None, "user_version", 1).map_err(err)?;
    }
    if version < 2 {
        conn.execute_batch(&format!("{SCHEMA_V2} PRAGMA user_version = 2;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 3 {
        conn.execute_batch(&format!("{SCHEMA_V3} PRAGMA user_version = 3;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 4 {
        conn.execute_batch(&format!("{SCHEMA_V4} PRAGMA user_version = 4;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 5 {
        conn.execute_batch(&format!("{SCHEMA_V5} PRAGMA user_version = 5;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 6 {
        conn.execute_batch(&format!("{SCHEMA_V6} PRAGMA user_version = 6;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 7 {
        conn.execute_batch(&format!("{SCHEMA_V7} PRAGMA user_version = 7;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 8 {
        conn.execute_batch(&format!("{SCHEMA_V8} PRAGMA user_version = 8;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 9 {
        conn.execute_batch(&format!("{SCHEMA_V9} PRAGMA user_version = 9;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 10 {
        conn.execute_batch(&format!("{SCHEMA_V10} PRAGMA user_version = 10;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 11 {
        conn.execute_batch(&format!("{SCHEMA_V11} PRAGMA user_version = 11;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 12 {
        conn.execute_batch(&format!("{SCHEMA_V12} PRAGMA user_version = 12;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 13 {
        conn.execute_batch(&format!("{SCHEMA_V13} PRAGMA user_version = 13;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 14 {
        conn.execute_batch(&format!("{SCHEMA_V14} PRAGMA user_version = 14;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 15 {
        conn.execute_batch(&format!("{SCHEMA_V15} PRAGMA user_version = 15;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 16 {
        conn.execute_batch(&format!("{SCHEMA_V16} PRAGMA user_version = 16;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 17 {
        conn.execute_batch(&format!("{SCHEMA_V17} PRAGMA user_version = 17;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 18 {
        conn.execute_batch(&format!("{SCHEMA_V18} PRAGMA user_version = 18;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 19 {
        conn.execute_batch(&format!("{SCHEMA_V19} PRAGMA user_version = 19;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 20 {
        conn.execute_batch(&format!("{SCHEMA_V20} PRAGMA user_version = 20;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 21 {
        conn.execute_batch(&format!("{SCHEMA_V21} PRAGMA user_version = 21;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 22 {
        conn.execute_batch(&format!("{SCHEMA_V22} PRAGMA user_version = 22;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 23 {
        conn.execute_batch(&format!("{SCHEMA_V23} PRAGMA user_version = 23;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 24 {
        conn.execute_batch(&format!("{SCHEMA_V24} {SCHEMA_V24_BACKFILL} PRAGMA user_version = 24;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 25 {
        conn.execute_batch(&format!("{SCHEMA_V25} PRAGMA user_version = 25;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 26 {
        conn.execute_batch(&format!("{SCHEMA_V26} PRAGMA user_version = 26;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 27 {
        conn.execute_batch(&format!("{SCHEMA_V27} PRAGMA user_version = 27;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 28 {
        conn.execute_batch(&format!("{SCHEMA_V28} PRAGMA user_version = 28;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 29 {
        conn.execute_batch(&format!("{SCHEMA_V29} PRAGMA user_version = 29;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 30 {
        conn.execute_batch(&format!("{SCHEMA_V30} PRAGMA user_version = 30;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 31 {
        conn.execute_batch(&format!("{SCHEMA_V31} PRAGMA user_version = 31;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 32 {
        conn.execute_batch(&format!("{SCHEMA_V32} PRAGMA user_version = 32;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 33 {
        conn.execute_batch(&format!("{SCHEMA_V33} PRAGMA user_version = 33;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 34 {
        conn.execute_batch(&format!("{SCHEMA_V34} PRAGMA user_version = 34;"))
            .map_err(|e| format!("Database bijwerken is mislukt: {e}"))?;
    }
    if version < 35 {
        conn.execute_batch(&format!("{SCHEMA_V35} PRAGMA user_version = 35;")).map_err(err)?;
    }
    if version < 36 {
        conn.execute_batch(&format!("{SCHEMA_V36} PRAGMA user_version = 36;")).map_err(err)?;
    }
    if version < 37 {
        conn.execute_batch(&format!("{SCHEMA_V37} PRAGMA user_version = 37;")).map_err(err)?;
    }
    if version < 38 {
        conn.execute_batch(&format!("{SCHEMA_V38} PRAGMA user_version = 38;")).map_err(err)?;
    }
    if version < 39 {
        conn.execute_batch(&format!("{SCHEMA_V39} PRAGMA user_version = 39;")).map_err(err)?;
    }
    if version < 40 {
        conn.execute_batch(&format!("{SCHEMA_V40} PRAGMA user_version = 40;")).map_err(err)?;
    }
    if version < 41 {
        conn.execute_batch(&format!("{SCHEMA_V41} PRAGMA user_version = 41;")).map_err(err)?;
    }
    if version < 42 {
        conn.execute_batch(&format!("{SCHEMA_V42} PRAGMA user_version = 42;")).map_err(err)?;
    }
    if version < 43 {
        let has: bool = conn
            .query_row("SELECT COUNT(*) FROM pragma_table_info('conversations') WHERE name = 'agent_id'", [], |r| r.get::<_, i64>(0))
            .map_err(err)?
            > 0;
        if !has {
            conn.execute_batch("ALTER TABLE conversations ADD COLUMN agent_id TEXT NOT NULL DEFAULT 'aria';").map_err(err)?;
        }
        conn.execute_batch(&format!("{SCHEMA_V43} PRAGMA user_version = 43;")).map_err(err)?;
    }
    if version < 44 {
        add_agent_columns(conn)?;
        conn.execute_batch(&format!("{SCHEMA_V44} PRAGMA user_version = 44;")).map_err(err)?;
    }
    if version < 45 {
        conn.execute_batch(&format!("{SCHEMA_V45} PRAGMA user_version = 45;")).map_err(err)?;
    }
    if version < 46 {
        conn.execute_batch(&format!("{SCHEMA_V46} PRAGMA user_version = 46;")).map_err(err)?;
    }
    if version < 47 {
        conn.execute_batch(include_str!("brain_catalog.sql")).map_err(err)?;
        conn.pragma_update(None, "user_version", 47).map_err(err)?;
    }
    if version < 48 {
        migrate_brain_history(conn)?;
        conn.pragma_update(None, "user_version", 48).map_err(err)?;
    }
    if version < 49 {
        // Isolated public knowledge cache: no private-data export or network sync.
        conn.execute_batch(include_str!("brain_public_cache.sql")).map_err(err)?;
        conn.pragma_update(None, "user_version", 49).map_err(err)?;
    }
    if version < 50 {
        // Only verified public release metadata; private workspace tables are untouched.
        conn.execute_batch(include_str!("brain_public_release_state.sql")).map_err(err)?;
        conn.pragma_update(None, "user_version", 50).map_err(err)?;
    }
    if version < 51 {
        // Signed release bytes are persisted for authenticated offline reads.
        conn.execute_batch(include_str!("brain_public_release_evidence.sql")).map_err(err)?;
        conn.pragma_update(None, "user_version", 51).map_err(err)?;
    }
    if version < 52 {
        conn.execute_batch(&format!("{SCHEMA_V52} PRAGMA user_version = 52;")).map_err(err)?;
    }
    if version < 53 {
        conn.execute_batch(&format!("{SCHEMA_V53} PRAGMA user_version = 53;")).map_err(err)?;
    }
    if version < 54 {
        conn.execute_batch(&format!("{SCHEMA_V54} PRAGMA user_version = 54;")).map_err(err)?;
    }
    if version < 55 {
        conn.execute_batch(&format!("{SCHEMA_V55} PRAGMA user_version = 55;")).map_err(err)?;
    }
    if version < 56 {
        conn.execute_batch(&format!("{SCHEMA_V56} PRAGMA user_version = 56;")).map_err(err)?;
    }
    if version < 57 {
        conn.execute_batch(&format!("{SCHEMA_V57} PRAGMA user_version = 57;")).map_err(err)?;
    }
    if version < 58 {
        conn.execute_batch(&format!("{SCHEMA_V58} PRAGMA user_version = 58;")).map_err(err)?;
    }
    if version < 59 {
        conn.execute_batch(&format!("{SCHEMA_V59} PRAGMA user_version = 59;")).map_err(err)?;
    }
    if version < 60 {
        conn.execute_batch(&format!("{SCHEMA_V60} PRAGMA user_version = 60;")).map_err(err)?;
    }
    if version < 61 {
        conn.execute_batch(&format!("{SCHEMA_V61} PRAGMA user_version = 61;")).map_err(err)?;
    }
    if version < 62 {
        conn.execute_batch(&format!("{SCHEMA_V62} PRAGMA user_version = 62;")).map_err(err)?;
    }
    if version < 63 {
        conn.execute_batch(&format!("{SCHEMA_V63} PRAGMA user_version = 63;")).map_err(err)?;
    }
    if version < 64 {
        conn.execute_batch(&format!("{SCHEMA_V64} PRAGMA user_version = 64;")).map_err(err)?;
    }
    if version < 65 {
        conn.execute_batch(&format!("{SCHEMA_V65} PRAGMA user_version = 65;")).map_err(err)?;
    }
    if version < 66 {
        add_column_once(conn, "conversations", "pinned", "INTEGER NOT NULL DEFAULT 0 CHECK(pinned IN (0, 1))")?;
        add_column_once(conn, "conversations", "archived", "INTEGER NOT NULL DEFAULT 0 CHECK(archived IN (0, 1))")?;
        conn.execute_batch(&format!("{SCHEMA_V66} PRAGMA user_version = 66;")).map_err(err)?;
    }
    if version < 67 {
        conn.execute_batch(&format!("{SCHEMA_V67} PRAGMA user_version = 67;")).map_err(err)?;
    }
    if version < 68 {
        add_column_once(conn, "conversations", "model_provider", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "conversations", "model_name", "TEXT NOT NULL DEFAULT ''")?;
        conn.execute_batch(&format!("{SCHEMA_V68} PRAGMA user_version = 68;")).map_err(err)?;
    }
    if version < 69 {
        add_column_once(conn, "studio_jobs", "work_id", "INTEGER")?;
        conn.execute_batch(&format!("{SCHEMA_V69} PRAGMA user_version = 69;")).map_err(err)?;
    }
    if version < 70 {
        conn.execute_batch(&format!("{SCHEMA_V70} PRAGMA user_version = 70;")).map_err(err)?;
    }
    if version < 71 {
        add_column_once(conn, "agent_memories", "checked_at", "TEXT")?;
        conn.execute_batch(&format!("{SCHEMA_V71} PRAGMA user_version = 71;")).map_err(err)?;
    }
    if version < 72 {
        add_column_once(conn, "work_steps", "provider", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "work_steps", "model", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "work_items", "user_rating", "INTEGER")?;
        add_column_once(conn, "work_items", "user_feedback", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "work_items", "rated_at", "TEXT")?;
        conn.execute_batch(&format!("{SCHEMA_V72} PRAGMA user_version = 72;")).map_err(err)?;
    }
    if version < 73 {
        conn.execute_batch(&format!("{SCHEMA_V73} PRAGMA user_version = 73;")).map_err(err)?;
    }
    if version < 74 {
        add_column_once(conn, "leerbank_bijdragen", "sleutel", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "leerbank_bijdragen", "eigenaar", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "leerbank_bijdragen", "verstuurd_op", "TEXT")?;
        add_column_once(conn, "leerbank_bijdragen", "laatste_fout", "TEXT NOT NULL DEFAULT ''")?;
        conn.execute_batch(&format!("{SCHEMA_V74} PRAGMA user_version = 74;")).map_err(err)?;
    }
    if version < 75 {
        add_column_once(conn, "work_items", "duration_ms", "INTEGER NOT NULL DEFAULT 0")?;
        add_column_once(conn, "work_items", "input_tokens", "INTEGER NOT NULL DEFAULT 0")?;
        add_column_once(conn, "work_items", "output_tokens", "INTEGER NOT NULL DEFAULT 0")?;
        add_column_once(conn, "work_items", "cost_millicents", "INTEGER")?;
        add_column_once(conn, "work_items", "unknown_cost_calls", "INTEGER NOT NULL DEFAULT 0")?;
        add_column_once(conn, "ai_usage", "duration_ms", "INTEGER")?;
        conn.execute_batch(&format!("{SCHEMA_V75} PRAGMA user_version = 75;")).map_err(err)?;
    }
    if version < 76 {
        add_column_once(conn, "channel_sales", "line_total_cents", "INTEGER")?;
        add_column_once(conn, "channel_sales", "currency", "TEXT NOT NULL DEFAULT ''")?;
        conn.execute_batch(&format!("{SCHEMA_V76} PRAGMA user_version = 76;")).map_err(err)?;
    }
    if version < 77 {
        conn.execute_batch(&format!("{SCHEMA_V77} PRAGMA user_version = 77;")).map_err(err)?;
    }
    if version < 78 {
        conn.execute_batch(&format!("{SCHEMA_V78} PRAGMA user_version = 78;")).map_err(err)?;
    }
    if version < 79 {
        add_column_once(conn, "conversation_messages", "soort", "TEXT NOT NULL DEFAULT 'gewoon'")?;
        conn.execute_batch(&format!("{SCHEMA_V79} PRAGMA user_version = 79;")).map_err(err)?;
    }
    if version < 80 {
        conn.execute_batch(&format!("{SCHEMA_V80} PRAGMA user_version = 80;")).map_err(err)?;
    }
    if version < 81 {
        conn.execute_batch(&format!("{SCHEMA_V81} PRAGMA user_version = 81;")).map_err(err)?;
    }
    if version < 82 {
        conn.execute_batch(&format!("{SCHEMA_V82} PRAGMA user_version = 82;")).map_err(err)?;
    }
    if version < 83 {
        add_column_once(conn, "conversation_messages", "model_used", "TEXT NOT NULL DEFAULT ''")?;
        conn.execute_batch(&format!("{SCHEMA_V83} PRAGMA user_version = 83;")).map_err(err)?;
    }
    if version < 84 {
        // B409: concepten als routine. Een automatisering kan haar resultaat als mail klaarzetten bij Goedkeuringen.
        add_column_once(conn, "automations", "concept", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "automations", "concept_to", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "automations", "concept_app", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "automation_runs", "concept_action_id", "INTEGER")?;
        add_column_once(conn, "automation_runs", "concept_note", "TEXT NOT NULL DEFAULT ''")?;
        conn.execute_batch("PRAGMA user_version = 84;").map_err(err)?;
    }
    if version < 85 {
        // B420: lokale sessies. Een sessie kan bij een werkmap op deze computer horen (leeg = geen).
        add_column_once(conn, "conversations", "werkmap", "TEXT NOT NULL DEFAULT ''")?;
        conn.execute_batch("PRAGMA user_version = 85;").map_err(err)?;
    }
    if version < 86 {
        // Fase A (agentbenchmark): een testgeval kan als werkstroom met gereedschap draaien; de uitslag bewaart
        // het spoor, en een ronde zegt of hij alles of alleen de antwoordgevallen draaide.
        add_column_once(conn, "eval_cases", "mode", "TEXT NOT NULL DEFAULT 'antwoord'")?;
        add_column_once(conn, "eval_cases", "tools", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "eval_runs", "scope", "TEXT NOT NULL DEFAULT 'alles'")?;
        // Welke testgevallen (id's) een ronde draaide: achteruitgang vergelijkt alleen dezelfde set.
        add_column_once(conn, "eval_runs", "case_set", "TEXT NOT NULL DEFAULT ''")?;
        add_column_once(conn, "eval_results", "trace", "TEXT NOT NULL DEFAULT ''")?;
        conn.execute_batch("PRAGMA user_version = 86;").map_err(err)?;
    }
    if version < 87 {
        // ARIA leert van afwijzen: de gekozen afwijsreden (vaste code) en een korte eigen toelichting bij "Anders…".
        add_column_once(conn, "approvals", "reject_reason", "TEXT")?;
        add_column_once(conn, "approvals", "reject_note", "TEXT")?;
        conn.execute_batch(&format!("{SCHEMA_V87} PRAGMA user_version = 87;")).map_err(err)?;
    }
    if version < 88 {
        // B514: status per sessie (stipjes in de linkerkolom) en wat je al gelezen hebt; bestaande sessies gelden als gelezen.
        conn.execute_batch(&format!("{} PRAGMA user_version = 88;", crate::sessiegeheugen::SCHEMA)).map_err(err)?;
    }
    if version < 89 {
        conn.execute_batch(&format!("{SCHEMA_V89} PRAGMA user_version = 89;")).map_err(err)?;
    }
    if version < 90 {
        // ARIA kijkt concepten na: uitkomst van de nakijkronde en het originele concept (voor terugzetten).
        add_column_once(conn, "approvals", "nakijk_status", "TEXT")?;
        add_column_once(conn, "approvals", "nakijk", "TEXT")?;
        add_column_once(conn, "approvals", "nakijk_at", "TEXT")?;
        add_column_once(conn, "approvals", "nakijk_ai", "INTEGER NOT NULL DEFAULT 0")?;
        add_column_once(conn, "approvals", "concept_origineel", "TEXT")?;
        conn.execute_batch(&format!("{SCHEMA_V90} PRAGMA user_version = 90;")).map_err(err)?;
    }
    if version < 91 {
        // Einddatum bij een herinnering ("geldig tot"); bestaande herinneringen hebben er geen.
        add_column_once(conn, "agent_memories", "geldig_tot", "TEXT")?;
        conn.execute_batch(&format!("{SCHEMA_V91} PRAGMA user_version = 91;")).map_err(err)?;
    }
    if version < 92 {
        conn.execute_batch(&format!("{SCHEMA_V92} PRAGMA user_version = 92;")).map_err(err)?;
    }
    // V93 bestaat niet (overgeslagen, zie SCHEMA_V94).
    if version < 94 {
        // Wie gebruikte een herinnering, en meldingen die één keer per week mogen komen (fase D).
        conn.execute_batch(&format!("{SCHEMA_V94} PRAGMA user_version = 94;")).map_err(err)?;
    }
    if version < 95 {
        add_column_once(conn, "woo_items", "image_url", "TEXT NOT NULL DEFAULT ''")?;
        conn.execute_batch(&format!("{SCHEMA_V95} PRAGMA user_version = 95;")).map_err(err)?;
    }
    if version < 96 {
        conn.execute_batch(&format!("{SCHEMA_V96} PRAGMA user_version = 96;")).map_err(err)?;
    }
    if version < 97 {
        conn.execute_batch(&format!("{SCHEMA_V97} PRAGMA user_version = 97;")).map_err(err)?;
    }
    if version < 98 {
        conn.execute_batch(&format!("{SCHEMA_V98} PRAGMA user_version = 98;")).map_err(err)?;
    }
    if version < 99 {
        conn.execute_batch(&format!("{SCHEMA_V99} PRAGMA user_version = 99;")).map_err(err)?;
    }
    if version < 100 {
        conn.execute_batch(&format!("{SCHEMA_V100} PRAGMA user_version = 100;")).map_err(err)?;
    }
    Ok(())
}

fn migrate_brain_history(conn: &Connection) -> Result<(), String> {
    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('conversation_messages') WHERE name='display_only')",
        [], |row| row.get(0),
    ).map_err(err)?;
    if exists { return Ok(()); }
    conn.execute_batch("ALTER TABLE conversation_messages ADD COLUMN display_only INTEGER NOT NULL DEFAULT 0 CHECK(display_only IN (0, 1))").map_err(err)?;

    // V47 did not link answers to their questions. Once a Brain turn starts,
    // concurrent replies cannot reliably be attributed. Keep that legacy
    // suffix visible locally, but out of future provider requests.
    let mut stmt = conn.prepare(
        "SELECT conversation_id, id, content FROM conversation_messages
         WHERE role='gebruiker' AND content GLOB '/brain*' ORDER BY id",
    ).map_err(err)?;
    let mut first = std::collections::BTreeMap::new();
    let mut rows = stmt.query([]).map_err(err)?;
    while let Some(row) = rows.next().map_err(err)? {
        let content: String = row.get(2).map_err(err)?;
        if crate::brain::question(&content).is_some() {
            first.entry(row.get::<_, i64>(0).map_err(err)?)
                .or_insert(row.get::<_, i64>(1).map_err(err)?);
        }
    }
    for (conversation, start) in first {
        conn.execute("UPDATE conversation_messages SET display_only=1 WHERE conversation_id=?1 AND id>=?2",
            rusqlite::params![conversation, start]).map_err(err)?;
    }
    Ok(())
}

fn seed(conn: &Connection) -> Result<(), String> {
    for (id, name, role, phase, auto, hard) in AGENTS {
        conn.execute(
            "INSERT INTO agents (id, name, role, phase, auto_limit_cents, hard_limit_cents) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![id, name, role, phase, auto, hard],
        )
        .map_err(err)?;
    }
    for (id, label) in PLATFORMS {
        conn.execute("INSERT INTO platform_limits (platform, label) VALUES (?1, ?2)", rusqlite::params![id, label])
            .map_err(err)?;
    }
    Ok(())
}

pub fn err(e: rusqlite::Error) -> String {
    format!("Databasefout: {e}")
}

/// Datum van vandaag (lokale tijd), voor daglimieten en dagelijkse briefings.
pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Begin van vandaag (00:00 lokale tijd) als UTC-tijd, in dezelfde notatie als `store::now()`.
/// Gebruik dit om tijdstempels (UTC) met "vandaag" te vergelijken: `created_at >= local_day_start()`.
/// Vergelijk nooit `created_at` met `today()`: tussen middernacht en 01:00/02:00 (Nederland) staat
/// UTC nog op gisteren, en dan klopt "vandaag" niet.
pub fn local_day_start() -> String {
    local_day_start_of(chrono::Local::now().date_naive())
}

fn local_day_start_of(day: chrono::NaiveDate) -> String {
    day.and_hms_opt(0, 0, 0)
        .and_then(|t| t.and_local_timezone(chrono::Local).earliest())
        .map(|t| t.with_timezone(&chrono::Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_else(|| format!("{day}T00:00:00Z"))
}

/// Bedrag in de valuta van de winkel: EUR → "€12,50", USD → "$12,50", anders "GBP 12,50".
pub fn money(cents: Cents, currency: &str) -> String {
    match currency {
        "" | "EUR" => euro(cents),
        "USD" => euro(cents).replacen('€', "$", 1),
        "GBP" => euro(cents).replacen('€', "£", 1),
        other => euro(cents).replacen('€', &format!("{other} "), 1),
    }
}

pub fn euro(cents: Cents) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let c = cents.abs();
    // Duizendtallen met een punt, zoals in Nederland gebruikelijk: €1.234,56
    let whole = (c / 100).to_string();
    let mut grouped = String::new();
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    format!("{sign}€{grouped},{:02}", c % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_migration_rolls_back_schema_and_version() {
        let conn = Connection::open_in_memory().unwrap();
        // Laat de laatste migratie falen, nadat alle eerdere stappen zijn uitgevoerd.
        conn.execute("CREATE TABLE settings_state(existing TEXT)", []).unwrap();
        assert!(migrate(&conn).is_err());
        assert!(conn.is_autocommit());
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        let agents: i64 = conn.query_row("SELECT COUNT(*) FROM sqlite_master WHERE name='agents'", [], |r| r.get(0)).unwrap();
        assert_eq!((version, agents), (0, 0));
        conn.execute("DROP TABLE settings_state", []).unwrap();
        migrate(&conn).unwrap();
    }

    #[test]
    fn newer_database_is_never_silently_downgraded() {
        let conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "user_version", 999).unwrap();
        assert!(migrate(&conn).unwrap_err().contains("nieuwere"));
        assert!(conn.is_autocommit());
    }

    #[test]
    fn local_day_start_is_local_midnight_in_utc() {
        let start = local_day_start();
        assert!(start.ends_with('Z') && start.len() == 20, "{start}");
        // Het begin van vandaag ligt nooit na "nu" (beide UTC-tekst, dus vergelijkbaar).
        assert!(start <= crate::store::now(), "{start}");
        // Terug omgerekend naar lokale tijd is het vandaag 00:00.
        let local = chrono::DateTime::parse_from_rfc3339(&start).unwrap().with_timezone(&chrono::Local);
        assert_eq!(local.format("%Y-%m-%d %H:%M").to_string(), format!("{} 00:00", today()));
    }

    #[test]
    fn migration_creates_agents_and_platforms() {
        let conn = open_in_memory().unwrap();
        let agents: i64 = conn.query_row("SELECT COUNT(*) FROM agents", [], |r| r.get(0)).unwrap();
        let platforms: i64 = conn.query_row("SELECT COUNT(*) FROM platform_limits", [], |r| r.get(0)).unwrap();
        assert_eq!((agents, platforms), (26, 4), "12 bedrijfsagents + 13 engineering (B64) + Creative Director (B65)");
        // Opnieuw migreren doet niets dubbel.
        migrate(&conn).unwrap();
        let agents: i64 = conn.query_row("SELECT COUNT(*) FROM agents", [], |r| r.get(0)).unwrap();
        assert_eq!(agents, 26);
    }

    #[test]
    fn database_file_is_reopened_without_reseeding() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        open(&paths).unwrap();
        let conn = open(&paths).unwrap();
        let agents: i64 = conn.query_row("SELECT COUNT(*) FROM agents", [], |r| r.get(0)).unwrap();
        assert_eq!(agents, 26);
    }

    #[test]
    fn current_database_readers_do_not_wait_for_an_existing_writer() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        let writer = open(&paths).unwrap();
        let original: String = writer.query_row("SELECT name FROM agents WHERE id='ceo'", [], |row| row.get(0)).unwrap();
        writer.execute_batch("BEGIN IMMEDIATE; UPDATE agents SET name='Uncommitted' WHERE id='ceo'").unwrap();
        let reader = open(&paths).expect("a current-schema reader must not acquire the migration write lock");
        let visible: String = reader.query_row("SELECT name FROM agents WHERE id='ceo'", [], |row| row.get(0)).unwrap();
        assert_eq!(visible, original, "the reader sees only committed data");
        writer.execute_batch("ROLLBACK").unwrap();
    }

    #[test]
    fn phase3_database_is_upgraded_without_losing_data() {
        // Zoals een database uit Fase 3 eruitzag: alleen schema 1, met een taak en een aangepaste limiet.
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(&format!("{SCHEMA_V1} PRAGMA user_version = 1;")).unwrap();
        seed(&conn).unwrap();
        conn.execute("UPDATE agents SET auto_limit_cents = 5000 WHERE id = 'marketing'", []).unwrap();
        conn.execute(
            "INSERT INTO tasks (agent_id, title, detail, status, demo, created_at, updated_at) \
             VALUES ('ceo', 'Oude taak', '', 'klaar', 1, '2026-10-20T10:00:00', '2026-10-20T10:00:00')",
            [],
        )
        .unwrap();

        // Een oude afgewezen goedkeuring (zonder afwijsreden) blijft na de upgrade staan.
        conn.execute(
            "INSERT INTO approvals (task_id, agent_id, kind, title, detail, status, reason, day, created_at, decided_at, decided_by) \
             VALUES (1, 'ceo', 'actie', 'Oude goedkeuring', '', 'afgewezen', NULL, '2026-10-20', '2026-10-20T10:00:00', '2026-10-20T11:00:00', 'gebruiker')",
            [],
        )
        .unwrap();

        let conn = prepare(conn).unwrap();
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        let tasks: i64 = conn.query_row("SELECT COUNT(*) FROM tasks", [], |r| r.get(0)).unwrap();
        let limit: i64 =
            conn.query_row("SELECT auto_limit_cents FROM agents WHERE id = 'marketing'", [], |r| r.get(0)).unwrap();
        let products: i64 = conn.query_row("SELECT COUNT(*) FROM shopify_products", [], |r| r.get(0)).unwrap();
        let configs: i64 = conn.query_row("SELECT COUNT(*) FROM agent_configs", [], |r| r.get(0)).unwrap();
        let sources: i64 = conn.query_row("SELECT COUNT(*) FROM learn_sources", [], |r| r.get(0)).unwrap();
        assert_eq!((version, tasks, limit, products, configs, sources), (LATEST, 1, 5000, 0, 0, 0));
        // V87 (ARIA leert van afwijzen): afwijsreden en toelichting bestaan en zijn leeg; nog geen patronen.
        let afwijs: i64 = conn.query_row("SELECT COUNT(*) FROM pragma_table_info('approvals') WHERE name IN ('reject_reason', 'reject_note')", [], |r| r.get(0)).unwrap();
        let patronen: i64 = conn.query_row("SELECT COUNT(*) FROM afwijs_patronen", [], |r| r.get(0)).unwrap();
        let met_reden: i64 = conn.query_row("SELECT COUNT(*) FROM approvals WHERE reject_reason IS NOT NULL OR reject_note IS NOT NULL", [], |r| r.get(0)).unwrap();
        let oude: String = conn.query_row("SELECT status FROM approvals WHERE title = 'Oude goedkeuring'", [], |r| r.get(0)).unwrap();
        assert_eq!((afwijs, patronen, met_reden, oude.as_str()), (2, 0, 0, "afgewezen"), "V87: afwijsreden bij goedkeuringen");
        // V90 (B541, ARIA kijkt concepten na): de nakijkkolommen bestaan; een oude goedkeuring is niet aangemeld en telt niet mee.
        let nakijk: i64 = conn.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('approvals') WHERE name IN ('nakijk_status', 'nakijk', 'nakijk_at', 'nakijk_ai', 'concept_origineel')",
            [], |r| r.get(0),
        ).unwrap();
        let (st, ai, orig): (Option<String>, i64, Option<String>) = conn.query_row(
            "SELECT nakijk_status, nakijk_ai, concept_origineel FROM approvals WHERE title = 'Oude goedkeuring'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        ).unwrap();
        assert_eq!((nakijk, st, ai, orig), (5, None, 0, None), "V90: nakijkkolommen bij goedkeuringen");
        // V91 (einddatum bij een herinnering): de kolom bestaat en bestaande kennis heeft geen einddatum.
        let geldig_kolom: i64 = conn.query_row("SELECT COUNT(*) FROM pragma_table_info('agent_memories') WHERE name = 'geldig_tot'", [], |r| r.get(0)).unwrap();
        let met_einddatum: i64 = conn.query_row("SELECT COUNT(*) FROM agent_memories WHERE geldig_tot IS NOT NULL", [], |r| r.get(0)).unwrap();
        assert_eq!((geldig_kolom, met_einddatum), (1, 0), "V91: einddatum bij herinneringen");
        // V90 → V91 met een herinnering erin (B553): een database van versie 90 (zonder de kolom) met een goedgekeurde
        // herinnering; na de upgrade staat die er nog, zonder einddatum.
        let v90 = open_in_memory().unwrap();
        v90.execute(
            "INSERT INTO agent_memories (agent_id, kind, title, content, source, approved, created_by, created_at, updated_at) \
             VALUES (NULL, 'feit', 'Oude herinnering', 'De winkel heet Zonnig', 'gebruiker', 1, 'gebruiker', '2026-10-20T10:00:00', '2026-10-20T10:00:00')",
            [],
        )
        .unwrap();
        v90.execute_batch("ALTER TABLE agent_memories DROP COLUMN geldig_tot; PRAGMA user_version = 90;").unwrap();
        let kolom = |c: &Connection| c.query_row("SELECT COUNT(*) FROM pragma_table_info('agent_memories') WHERE name = 'geldig_tot'", [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(kolom(&v90), 0, "echt een versie-90-database");
        migrate(&v90).unwrap();
        let (inhoud, tot, versie): (String, Option<String>, i64) = v90
            .query_row("SELECT content, geldig_tot, (SELECT user_version FROM pragma_user_version) FROM agent_memories WHERE title = 'Oude herinnering'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap();
        assert_eq!((inhoud.as_str(), tot, versie, kolom(&v90)), ("De winkel heet Zonnig", None, LATEST, 1), "V91: oude herinnering blijft, zonder einddatum");
        // V94 (fase D): een database van versie 91 met een herinnering; na de upgrade staat die er nog, nog door niemand
        // gebruikt, en is er nog geen weekmelding.
        let v91 = open_in_memory().unwrap();
        v91.execute(
            "INSERT INTO agent_memories (agent_id, kind, title, content, source, approved, created_by, created_at, updated_at) \
             VALUES (NULL, 'voorkeur', 'Oude voorkeur', 'Altijd tutoyeren', 'gebruiker', 1, 'gebruiker', '2026-10-20T10:00:00', '2026-10-20T10:00:00')",
            [],
        )
        .unwrap();
        v91.execute_batch("DROP TABLE geheugen_gebruik; DROP TABLE briefing_meldingen; PRAGMA user_version = 91;").unwrap();
        migrate(&v91).unwrap();
        let (oud, gebruik, meldingen, versie): (String, i64, i64, i64) = v91
            .query_row(
                "SELECT content, (SELECT COUNT(*) FROM geheugen_gebruik), (SELECT COUNT(*) FROM briefing_meldingen), (SELECT user_version FROM pragma_user_version) \
                 FROM agent_memories WHERE title = 'Oude voorkeur'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .unwrap();
        assert_eq!((oud.as_str(), gebruik, meldingen, versie), ("Altijd tutoyeren", 0, 0, LATEST), "V94: herinnering blijft, nog niet gebruikt");
        // Review M2: de oude herinnering is van vóór het tellen: Geheugen zegt "nog niet gebruikt sinds <moment>", geen 0.
        let m = crate::geheugen::list(&v91, None).unwrap().into_iter().find(|m| m.title == "Oude voorkeur").unwrap();
        let sinds: String = v91.query_row("SELECT sinds FROM geheugen_gebruik_sinds", [], |r| r.get(0)).unwrap();
        assert!(sinds.ends_with('Z') && sinds.as_str() > "2026-10-20", "{sinds}");
        assert_eq!((m.gebruik, m.gebruik_sinds), (Some(Vec::new()), Some(sinds)));
        let gebruik_fase3: i64 = conn.query_row("SELECT COUNT(*) FROM geheugen_gebruik", [], |r| r.get(0)).unwrap();
        assert_eq!(gebruik_fase3, 0, "V94: tabel bestaat ook na upgrade vanaf fase 3");
        // V86 (fase A): bestaande testgevallen blijven antwoordgevallen.
        let mode_col: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('eval_cases') WHERE name = 'mode')", [], |r| r.get(0)).unwrap();
        assert!(mode_col, "eval_cases.mode ontbreekt na de upgrade");
        // V74 (leerbank versturen): de kolommen voor de sleutel, het tijdstip en de laatste fout bestaan.
        let kolommen: i64 = conn.query_row("SELECT COUNT(*) FROM pragma_table_info('leerbank_bijdragen') WHERE name IN ('sleutel', 'eigenaar', 'verstuurd_op', 'laatste_fout')", [], |r| r.get(0)).unwrap();
        assert_eq!(kolommen, 4);
        // V79 (B327): soort gespreksbericht, met "gewoon" voor bestaande berichten.
        let soort: i64 = conn.query_row("SELECT COUNT(*) FROM pragma_table_info('conversation_messages') WHERE name = 'soort' AND dflt_value = '''gewoon'''", [], |r| r.get(0)).unwrap();
        assert_eq!(soort, 1);
        // V73 (leerbank): de lijst met bijdragen bestaat en is leeg na de upgrade.
        let bijdragen: i64 = conn.query_row("SELECT COUNT(*) FROM leerbank_bijdragen", [], |r| r.get(0)).unwrap();
        assert_eq!(bijdragen, 0);
        // V72 (leerlogboek): stappen kennen hun AI-model en opdrachten het oordeel van de gebruiker; leeg na de upgrade.
        let stamped: i64 = conn.query_row("SELECT COUNT(*) FROM work_steps WHERE provider <> '' OR model <> ''", [], |r| r.get(0)).unwrap();
        let rated: i64 = conn.query_row("SELECT COUNT(*) FROM work_items WHERE user_rating IS NOT NULL OR user_feedback <> '' OR rated_at IS NOT NULL", [], |r| r.get(0)).unwrap();
        assert_eq!((stamped, rated), (0, 0));
        // V71: kennis kan een regel met nagekeken-datum zijn; bestaande kennis is dat niet (leeg).
        let checked: i64 = conn.query_row("SELECT COUNT(*) FROM agent_memories WHERE checked_at IS NOT NULL", [], |r| r.get(0)).unwrap();
        assert_eq!(checked, 0);
        // B164: nieuwe tabellen voor skills en werkstromen, leeg na de upgrade.
        let skills: i64 = conn.query_row("SELECT COUNT(*) FROM skills", [], |r| r.get(0)).unwrap();
        let flows: i64 = conn.query_row("SELECT COUNT(*) FROM workflows", [], |r| r.get(0)).unwrap();
        assert_eq!((skills, flows), (0, 0));
        // B165: connector-tabellen, leeg na de upgrade.
        let servers: i64 = conn.query_row("SELECT COUNT(*) FROM connector_servers", [], |r| r.get(0)).unwrap();
        assert_eq!(servers, 0);
        let oauth: i64 = conn.query_row("SELECT COUNT(*) FROM sqlite_master WHERE name IN ('mcp_oauth_clients', 'mcp_oauth_requests', 'mcp_oauth_tokens')", [], |r| r.get(0)).unwrap();
        assert_eq!(oauth, 3, "V53: tabellen voor de online AI-koppeling");
        // V57–V60 (B204–B212): winkelacties, bol.com, WooCommerce en voorraad gelijk houden.
        let shops: i64 = conn
            .query_row("SELECT COUNT(*) FROM sqlite_master WHERE name IN ('shopify_variants', 'routine_rules', 'business_ops', 'bol_offers', 'woo_items', 'voorraad_sync', 'kanaal_pogingen', 'channel_sales', 'amazon_items', 'shop_caps', 'event_triggers', 'event_runs', 'voorraad_aftrek', 'voorraad_aftrek_regels')", [], |r| r.get(0))
            .unwrap();
        assert_eq!(shops, 14, "V57–V81: tabellen voor winkelacties, voorraad (ook aftrek, B349), verkopen, Amazon, rechten en gebeurtenissen");
        // V81 (B349): verkopen elders van de leidende voorraad afhalen staat na de upgrade uit; niets meegeteld.
        let aftrek: i64 = conn.query_row("SELECT (SELECT COUNT(*) FROM voorraad_aftrek WHERE enabled = 1) + (SELECT COUNT(*) FROM voorraad_aftrek_regels)", [], |r| r.get(0)).unwrap();
        assert_eq!(aftrek, 0, "V81: optie standaard uit");
        // V61 (B208): het modelregister bestaat en is leeg na de upgrade.
        let providers: i64 = conn.query_row("SELECT COUNT(*) FROM ai_provider_status", [], |r| r.get(0)).unwrap();
        assert_eq!(providers, 0, "V61: modelregister");
        let takeovers: i64 = conn.query_row("SELECT COUNT(*) FROM ai_takeovers", [], |r| r.get(0)).unwrap();
        assert_eq!(takeovers, 0, "V63: overnames door een andere AI");
        let choices: i64 = conn.query_row("SELECT COUNT(*) FROM ai_model_choices", [], |r| r.get(0)).unwrap();
        assert_eq!(choices, 0, "V64 (B230): reden van de modelkeuze");
        let timings: i64 = conn.query_row("SELECT COUNT(*) FROM tool_timings", [], |r| r.get(0)).unwrap();
        assert_eq!(timings, 0, "V65 (B230): duur per gereedschap");
        let (pinned, archived): (i64, i64) = conn
            .query_row("SELECT COUNT(*) FILTER (WHERE pinned = 1), COUNT(*) FILTER (WHERE archived = 1) FROM conversations", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
        assert_eq!((pinned, archived), (0, 0), "V66 (B263): sessies vastpinnen en archiveren");
        let attachments: i64 = conn.query_row("SELECT COUNT(*) FROM conversation_attachments", [], |r| r.get(0)).unwrap();
        assert_eq!(attachments, 0, "V67 (B263): bijlagen in sessies");
        let own_model: i64 = conn.query_row("SELECT COUNT(*) FROM conversations WHERE model_provider <> ''", [], |r| r.get(0)).unwrap();
        assert_eq!(own_model, 0, "V68 (B263): model per sessie");
        let linked: i64 = conn.query_row("SELECT COUNT(*) FROM studio_jobs WHERE work_id IS NOT NULL", [], |r| r.get(0)).unwrap();
        assert_eq!(linked, 0, "V69 (B273): Studio-opdracht onthoudt het werk uit het gesprek");
        let turns: i64 = conn.query_row("SELECT COUNT(*) FROM conversation_turns", [], |r| r.get(0)).unwrap();
        assert_eq!(turns, 0, "V70 (B274): werkstappen bij een antwoord");
        let v75_work: i64 = conn
            .query_row("SELECT COUNT(*) FROM pragma_table_info('work_items') WHERE name IN ('duration_ms', 'input_tokens', 'output_tokens', 'cost_millicents', 'unknown_cost_calls')", [], |r| r.get(0))
            .unwrap();
        let v75_usage: i64 = conn
            .query_row("SELECT COUNT(*) FROM pragma_table_info('ai_usage') WHERE name = 'duration_ms'", [], |r| r.get(0))
            .unwrap();
        let v76_sales: i64 = conn
            .query_row("SELECT COUNT(*) FROM pragma_table_info('channel_sales') WHERE name IN ('line_total_cents', 'currency')", [], |r| r.get(0))
            .unwrap();
        assert_eq!((v75_work, v75_usage, v76_sales), (5, 1, 2), "V75/V76 (B298): telemetrie en kanaalomzet");
        let conversations: i64 = conn.query_row("SELECT COUNT(*) FROM conversations", [], |r| r.get(0)).unwrap();
        assert_eq!(conversations, 0, "V42: gesprekken-tabel bestaat na upgrade");
        // V44 (B87): bestaande agents zijn actieve instanties van hun eigen template; niets weg.
        let (tpl, status, personal): (String, String, i64) = conn
            .query_row("SELECT template_id, status, personal FROM agents WHERE id = 'marketing'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap();
        assert_eq!((tpl.as_str(), status.as_str(), personal), ("marketing", "actief", 0));
        let not_active: i64 = conn.query_row("SELECT COUNT(*) FROM agents WHERE status <> 'actief' OR template_id <> id", [], |r| r.get(0)).unwrap();
        assert_eq!(not_active, 0);
        // Opnieuw migreren (bijv. een herstelde back-up) gaat goed en verandert niets.
        conn.execute_batch("PRAGMA user_version = 43;").unwrap();
        migrate(&conn).unwrap();
        let again: i64 = conn.query_row("SELECT COUNT(*) FROM agents WHERE template_id = id AND status = 'actief'", [], |r| r.get(0)).unwrap();
        let total: i64 = conn.query_row("SELECT COUNT(*) FROM agents", [], |r| r.get(0)).unwrap();
        assert_eq!(again, total);
        // V45 (B89): planner-tabellen bestaan, leeg.
        let autos: i64 = conn.query_row("SELECT COUNT(*) FROM automations", [], |r| r.get(0)).unwrap();
        assert_eq!(autos, 0);
        // V46 (B92): eigen takenlijst bestaat, leeg.
        let todos: i64 = conn.query_row("SELECT COUNT(*) FROM todos", [], |r| r.get(0)).unwrap();
        assert_eq!(todos, 0);
        // V56 (B171): vaardighedenregister bestaat, leeg; de versie is de nieuwste.
        let skills: i64 = conn.query_row("SELECT COUNT(*) FROM vaardigheden", [], |r| r.get(0)).unwrap();
        assert_eq!(skills, 0);
        // V96 (Exposure module, B256): alle 9 Exposure-tabellen bestaan en zijn leeg na upgrade.
        let exp_tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN (
                    'exposure_campaigns', 'exposure_assets', 'exposure_prospects',
                    'exposure_outreach', 'exposure_deals', 'exposure_clip_verifications',
                    'exposure_publications', 'exposure_plans', 'exposure_plan_steps'
                )",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(exp_tables, 9, "V96: alle 9 Exposure-tabellen aanwezig");
        // V98 & V99 (Cashflow-radar & Als-Dan Regels)
        let cf_count: i64 = conn.query_row("SELECT COUNT(*) FROM recurring_cashflow", [], |r| r.get(0)).unwrap();
        let er_count: i64 = conn.query_row("SELECT COUNT(*) FROM event_rules", [], |r| r.get(0)).unwrap();
        let err_count: i64 = conn.query_row("SELECT COUNT(*) FROM event_rule_runs", [], |r| r.get(0)).unwrap();
        assert_eq!((cf_count, er_count, err_count), (0, 0, 0), "V98/V99 tabellen aanwezig na upgrade");
        // V100 (Concurrentie-radar, Herinneringen-keten & Abonnementen/Retainers)
        let cw_count: i64 = conn.query_row("SELECT COUNT(*) FROM competitor_watches", [], |r| r.get(0)).unwrap();
        let cs_count: i64 = conn.query_row("SELECT COUNT(*) FROM competitor_snapshots", [], |r| r.get(0)).unwrap();
        let rl_count: i64 = conn.query_row("SELECT COUNT(*) FROM reminder_log", [], |r| r.get(0)).unwrap();
        let ri_count: i64 = conn.query_row("SELECT COUNT(*) FROM recurring_invoices", [], |r| r.get(0)).unwrap();
        assert_eq!((cw_count, cs_count, rl_count, ri_count), (0, 0, 0, 0), "V100 tabellen aanwezig na upgrade");
        let v: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(v, LATEST);
    }

    #[test]
    fn autonomous_research_migration_preserves_existing_tasks() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(&format!("{SCHEMA_V1} PRAGMA user_version = 1;")).unwrap();
        seed(&conn).unwrap();
        conn.execute(
            "INSERT INTO tasks(agent_id,title,detail,status,demo,created_at,updated_at)
             VALUES ('ceo','oude taak','','nieuw',0,'2026-01-01T00:00:00Z','2026-01-01T00:00:00Z')",
            [],
        ).unwrap();
        migrate(&conn).unwrap();
        let (version,count):(i64,i64)=(
            conn.query_row("PRAGMA user_version",[],|r|r.get(0)).unwrap(),
            conn.query_row("SELECT COUNT(*) FROM tasks WHERE title='oude taak'",[],|r|r.get(0)).unwrap(),
        );
        assert_eq!((version,count),(LATEST,1));
        assert_eq!(conn.query_row(
            "SELECT COUNT(*) FROM autonomous_research_steps",[],|r|r.get::<_,i64>(0)
        ).unwrap(),0);
        migrate(&conn).unwrap();
    }

    #[test]
    fn euro_formatting() {
        assert_eq!(euro(123_456), "€1.234,56");
        assert_eq!(euro(123_456_789), "€1.234.567,89");
        assert_eq!(euro(99_999), "€999,99");
        assert_eq!(euro(5), "€0,05");
        assert_eq!(euro(-250), "-€2,50");
        assert_eq!(money(1250, "USD"), "$12,50");
        assert_eq!(money(-1250, "SEK"), "-SEK 12,50");
        assert_eq!(money(5, "EUR"), "€0,05");
    }
}

