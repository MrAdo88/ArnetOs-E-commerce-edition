export type AiProvider = "ollama" | "openai" | "anthropic" | "gemini" | "mistral" | "openrouter" | "groq" | "deepseek" | "xai" | "compatibel";

export interface Settings {
  /** Opaque opslagversie, terugsturen bij wijzigingen. */
  revision?: string;
  ai_provider: AiProvider;
  ai_model: string;
  ollama_url: string;
  /** Vrijwillige lokale AI-beoordeling voor afgeronde interne onderzoeken; standaard uit. */
  autonomous_reasoning_local: boolean;
  /** B230: alleen gratis AI op deze computer (Ollama); geen betaalde of online AI, ook niet als reserve. */
  ai_local_only?: boolean;
  /** ARNET-modellen fase 3: mogen afgeschermde werkverslagen in een trainingsbestand? Standaard uit. */
  training_toestemming?: boolean;
  /** Leerbank deel B (B290, B291): opgeschoonde opdrachten klaarzetten om te delen; standaard uit. Versturen gebeurt alleen per bijdrage, op verzoek. */
  leerbank_delen?: boolean;
  /** Neural FastPath fase 1: ingrijpen bij weinig werkgeheugen; standaard uit (meten gebeurt altijd). */
  geheugen_bescherming?: boolean;
  /** Bij een uitgevallen of te kleine NVIDIA-kaart alleen de processor gebruiken; standaard uit. */
  gpu_beveiliging?: boolean;
  /** Drempels in MB vrij werkgeheugen: normaal, voorzichtig, opruimen, nood. */
  geheugen_drempels_mb?: [number, number, number, number];
  /** Neural FastPath fase 2: overzicht per sessie bijhouden; standaard uit. */
  fastpath_sessie?: boolean;
  /** Uitleg en algemene sjablonen hergebruiken zonder de AI; standaard uit. */
  fastpath_cache?: boolean;
  /** Neural FastPath fase 3: zeker herkende vragen over de eigen stand zonder AI beantwoorden; standaard uit. */
  fastpath_router?: boolean;
  /** Neural FastPath fase 4: lokaal model geladen houden; standaard uit. */
  fastpath_context?: boolean;
  /** Achtergrondwerk wacht even op een lokale vraag van de gebruiker; standaard uit. */
  fastpath_wachtrij?: boolean;
  /** Neural FastPath fase 5: overzichten van de laatste gesprekken vooraf klaarzetten, zonder AI; standaard uit. */
  fastpath_voorspelling?: boolean;
  /** Grenzen van de antwoordcache: aantal, MB en dagen. */
  fastpath_cache_max?: number;
  fastpath_cache_mb?: number;
  fastpath_cache_dagen?: number;
  /** ARIA kijkt concepten na (ronde 3, optie B): één AI-nakijkronde per tekstconcept bij Goedkeuringen; standaard uit. */
  aria_nakijken?: boolean;
  /** Hoeveel concepten ARIA per dag nakijkt (1 tot 500, standaard 20). */
  aria_nakijken_daglimiet?: number;
  /** Lokaal (Ollama-)model per rol voor modelkeuze "auto": klein = Dunky, midden = The Mule, groot = Dark Horse. Leeg = ARNET kiest zelf. */
  ai_rol_klein?: string;
  ai_rol_midden?: string;
  ai_rol_groot?: string;
  /** Eigen OpenAI-compatibele AI (aanbieder "compatibel"), bijv. "http://localhost:1234/v1". */
  ai_compat_url: string;
  supabase_url: string;
  /** Proxy op een bedrijfsnetwerk, bijv. "http://proxy.bedrijf.nl:8080" (leeg = geen). */
  proxy_url: string;
  /** Map met softwareprojecten voor het engineering-team (leeg = ~/Projecten). */
  projects_dir: string;
  /** Lokale broncodemap van ArnetOS zelf (B245); leeg = automatisch herkennen. */
  arnet_source_dir?: string;
  /** B381: zonder lokale map de broncode alleen lezen via GitHub (`eigenaar/repo`, leeg = uit) en de tak. */
  arnet_source_github?: string;
  arnet_source_github_branch?: string;
  /** Map voor de AI-modellen van de Creative Studio (leeg = gegevensmap van ARNET). */
  studio_models_dir: string;
  studio_output_dir: string;
  studio_low_memory: boolean;
  demo_mode: boolean;
  shopify_shop: string;
  shopify_client_id: string;
  whatsapp_phone: string;
  whatsapp_twoway_enabled?: boolean;
  whatsapp_allowed_numbers?: string;
  whatsapp_public_url?: string;
  whatsapp_webhook_port?: number;
  aria_confirmation_ttl_secs?: number;
  notify_desktop: boolean;
  quiet_from: number;
  quiet_until: number;
  notify_approvals: boolean;
  notify_budget: boolean;
  notify_sales: boolean;
  notify_stock: boolean;
  notify_briefing: boolean;
  notify_tax: boolean;
  company_name: string;
  company_address: string;
  company_kvk: string;
  company_vat_id: string;
  company_iban: string;
  company_email: string;
  invoice_payment_days: number;
  smtp_host: string;
  smtp_port: number;
  smtp_username: string;
  support_enabled: boolean;
  imap_host: string;
  imap_port: number;
  support_ai: boolean;
  notify_support: boolean;
  meta_ad_account_id: string;
  /** Growth Commander: OAuth-client-ID (Desktop-app) uit het eigen Google Cloud-project */
  youtube_client_id: string;
  ga4_property_id: string;
  search_console_site: string;
  /** Stop-loss: uitgaven per Meta-campagne in 7 dagen (centen), 0 = uit */
  stop_loss_cents: number;
  /** Minimale ROAS × 100 (100 = 1,0) */
  stop_loss_min_roas_pct: number;
  stop_loss_auto_pause: boolean;
  /** Groei-werkstand */
  growth_mode: GrowthMode;
  /** Autopilot: video's per dag (0–5) */
  growth_autopilot_max_per_day: number;
  tiktok_client_key: string;
  pinterest_app_id: string;
  /** Pins in de testomgeving (sandbox) */
  pinterest_sandbox: boolean;
  /** Microsoft-app (Entra, desktop): toepassings-ID (B71). */
  microsoft_client_id: string;
  /** Facebook-pagina-ID voor posts (B71). */
  meta_page_id: string;
  /** Welkomstwizard gezien of overgeslagen (alleen nieuwe gebruikers krijgen hem). */
  welcome_done: boolean;
  /** Eenvoudige weergave: alleen de belangrijkste pagina's in het menu. */
  simple_view: boolean;
  /** AI-koppeling (MCP, B72): externe assistenten mogen ARNET-gereedschap gebruiken. Standaard uit. */
  mcp_enabled: boolean;
  /** "lezen", "taken", "voorstellen" */
  mcp_scopes: string[];
  /** Online-variant (HTTP op 127.0.0.1 met toegangssleutel). */
  mcp_http_enabled: boolean;
  mcp_http_port: number;
  /** Spraakherkenning voor gesprekken (B177): "snel" of "nauwkeurig". */
  voice_stt_mode: "snel" | "nauwkeurig";
  /** Vast taalmodel ("base", "small", "turbo"); leeg = automatisch. */
  voice_stt_model: string;
  /** Spraakherkenning op de videokaart (B183); standaard uit. */
  voice_stt_gpu?: boolean;
  /** Online spraakherkenning via OpenAI (B388); standaard uit, alleen aan te zetten met een OpenAI-sleutel. */
  voice_stt_online?: boolean;
  /** Transcriptiemodel van OpenAI; leeg = gpt-4o-mini-transcribe. */
  voice_stt_online_model?: string;
  /** Harde maandgrens in minuten opname (standaard 60); daarboven lokaal. */
  voice_stt_online_max_min?: number;
  /** Stem voor ARIA (B177): "lokaal" (gratis) of "elevenlabs" (betaald, optioneel). */
  voice_tts_provider: "lokaal" | "elevenlabs";
  /** Bevestigd dat ElevenLabs geld kost; zonder dit nooit een aanvraag. */
  elevenlabs_ok: boolean;
  elevenlabs_voice_id: string;
  /** Harde maandgrens in tekens. */
  elevenlabs_max_chars: number;
  /** Publiek https-adres van de online koppeling (B121); leeg = alleen op deze computer. */
  mcp_public_url: string;
  /** Zoekmachine van ARNET Browser. */
  browser_engine: string;
  marketing_ai: boolean;
  notify_marketing: boolean;
  dropship_stale_days: number;
  dropship_min_margin_pct: number;
  promised_delivery_days: number;
  notify_dropship: boolean;
  obs_enabled: boolean;
  obs_url: string;
  twitch_channel: string;
  notify_stream: boolean;
  subtitle_model: "base" | "small" | "turbo";
  /** Uitgezette onderdelen van koppelingen (B99), bijv. "google.mail". */
  apps_off: string[];
  /** ARIA-acties (B102): niveau 1 navigeren (schermen, websites, mappen). */
  aria_navigeren: boolean;
  /** Niveau 2: lezen via koppelingen als je erom vraagt. */
  aria_lezen: boolean;
  /** Programma's die ARIA mag starten (B123). */
  aria_apps_allowed: string[];
  /** Mappen die de gebruiker voor agents heeft vrijgegeven (B258). */
  computer_folders: ComputerFolder[];
  /** Programma's die agents in een vrijgegeven map mogen draaien (B261). */
  computer_programs: string[];
  /** Bediening met muis en toetsenbord (B268); standaard uit. */
  computer_control: boolean;
  /** Niveau 3 (B126): ARIA mag opdrachten aan je agents geven. */
  aria_opdrachten: boolean;
  /** B129: projectmappen, kopiëren/verplaatsen/hernoemen, programma's sluiten (standaard uit). */
  aria_beheren: boolean;
  /** B156: plaats voor "wat voor weer is het?" als je er geen noemt. Leeg = ARIA vraagt het. */
  weer_plaats: string;
}

export type SecretName =
  | "openai_api_key"
  | "anthropic_api_key"
  | "gemini_api_key"
  | "mistral_api_key"
  | "openrouter_api_key"
  | "groq_api_key"
  | "deepseek_api_key"
  | "xai_api_key"
  | "compatibel_api_key"
  | "google_workspace_refresh_token"
  | "microsoft_refresh_token"
  | "meta_page_token"
  | "n8n_base_url"
  | "n8n_api_key"
  | "notion_token"
  | "webhook_url_1"
  | "webhook_url_2"
  | "webhook_url_3"
  | "webhook_url_4"
  | "webhook_url_5"
  | "connector_token_1"
  | "connector_token_2"
  | "connector_token_3"
  | "connector_token_4"
  | "connector_token_5"
  | "serverpakket_geheim"
  | "mcp_access_token"
  | "brave_search_api_key"
  | "github_token"
  | "arnet_broncode_github_token"
  | "bol_client_id"
  | "bol_client_secret"
  | "woo_url"
  | "woo_consumer_key"
  | "woo_consumer_secret"
  | "amazon_client_id"
  | "amazon_client_secret"
  | "amazon_refresh_token"
  | "amazon_seller_id"
  | "amazon_marketplace"
  | "supabase_anon_key"
  | "shopify_client_secret"
  | "shopify_access_token"
  | "callmebot_api_key"
  | "whatsapp_access_token"
  | "whatsapp_phone_number_id"
  | "whatsapp_verify_token"
  | "whatsapp_app_secret"
  | "smtp_password"
  | "meta_access_token"
  | "obs_password"
  | "youtube_client_secret"
  | "youtube_refresh_token"
  | "google_measure_refresh_token"
  | "meta_manage_token"
  | "tiktok_client_secret"
  | "tiktok_refresh_token"
  | "pinterest_app_secret"
  | "pinterest_refresh_token"
  | "supabase_refresh_token"
  | "elevenlabs_api_key";

/** ARNET-account (Supabase, zelfde accounts en organisaties als Business OS). */
export interface Account {
  user_id: string;
  email: string;
  signed_in_at: string;
}

export interface AccountOrganization {
  id: string;
  name: string;
  role: "owner" | "admin" | "member" | "viewer" | string;
}

export interface AccountStatus {
  signed_in: boolean;
  account: Account | null;
  organizations: AccountOrganization[];
  message: string | null;
}

export interface SecretStatus {
  name: SecretName;
  label: string;
  stored: boolean;
}

export interface EmergencyStop {
  active: boolean;
  since: string | null;
  reason: string | null;
}

export interface LogEntry {
  time: string;
  actor: string;
  action: string;
  detail: string;
}

export interface CheckResult {
  ok: boolean;
  message: string;
  models: string[];
}

// --- Fase 3: agents, taken, goedkeuringen ---

export interface Kpi {
  done: number;
  failed: number;
  rejected: number;
  open: number;
  failure_rate: number;
  spent_today_cents: number;
  /** Voorbeeldtaken uit de demo-modus; die tellen hierboven niet mee. */
  demo_tasks: number;
}

export interface Agent {
  id: string;
  name: string;
  role: string;
  phase: number;
  auto_limit_cents: number;
  hard_limit_cents: number | null;
  kpi: Kpi;
  signal: string | null;
  /** Persoonlijk team (B87): starttemplate, eigen profiel en status. */
  template_id: string;
  template_version: number;
  personal: boolean;
  status: "actief" | "gepauzeerd" | "gearchiveerd" | "sjabloon";
  specialism: string;
  purpose: string;
  avatar: string;
  color: string;
  language: "" | "nl" | "en" | "ar";
  style: "" | "zakelijk" | "vriendelijk" | "kort";
  profile_version: number;
}

export type AgentProfileKeys = "template_id" | "template_version" | "personal" | "status" | "specialism" | "purpose" | "avatar" | "color" | "language" | "style" | "profile_version";

export interface Platform {
  platform: string;
  label: string;
  hard_limit_cents: number | null;
  spent_today_cents: number;
}

export type TaskStatus = "nieuw" | "bezig" | "wacht_op_goedkeuring" | "klaar" | "mislukt" | "afgewezen" | "geblokkeerd";

export interface Task {
  id: number;
  agent_id: string;
  agent_name: string;
  title: string;
  detail: string;
  status: TaskStatus;
  demo: boolean;
  result: string | null;
  created_at: string;
  updated_at: string;
}

export type ApprovalStatus = "wacht" | "goedgekeurd" | "automatisch" | "afgewezen" | "geblokkeerd";

export interface Approval {
  id: number;
  task_id: number;
  agent_id: string;
  agent_name: string;
  kind: "uitgave" | "actie";
  title: string;
  detail: string;
  amount_cents: number | null;
  platform: string | null;
  platform_label: string | null;
  status: ApprovalStatus;
  reason: string | null;
  created_at: string;
  decided_at: string | null;
  decided_by: string | null;
  executed_at: string | null;
  /** Waarom de gebruiker afwees (ARIA leert van afwijzen); leeg = geen reden of niet afgewezen. Oudere kern: ontbreekt. */
  reject_reason?: RejectReason | null;
  /** Korte eigen toelichting bij "Anders…". */
  reject_note?: string | null;
  /** Alleen in de uitkomst van een afwijzing: nummer van het geheugenvoorstel dat deze afwijzing deed ontstaan. */
  memory_proposal?: number | null;
  /** ARIA kijkt concepten na: uitkomst bij een tekstconcept. Leeg = niet aangemeld (uit, geen tekst of een uitgave). Oudere kern: ontbreekt. */
  nakijk?: ConceptReview | null;
  /** Voorbeeld uit de demo-modus: er gebeurt niets echt en het telt niet mee voor echte uitgaven. */
  demo: boolean;
  /** Goedkeuren geldt voor de hele opdracht (werk op de computer), tenzij "Alleen deze stap". Oudere kern: ontbreekt. */
  hele_opdracht?: boolean;
  /** B520: ARNET heeft dit mailconcept zelf gecontroleerd (vaste regels, geen AI). Oudere kern of geen mail: ontbreekt. */
  controle?: Controle | null;
}

/** B520: uitkomst van ARNET's vaste controle, gelijk aan `conceptcontrole::Controle` in de kern. */
export interface Controle {
  punten: { ok: boolean; tekst: string }[];
  let_op: number;
}

/** Status van ARIA's nakijkronde: bezig/loopt (ARIA kijkt dit na…), ok (in orde), punten, niet (niet nagekeken, met reden). */
export type ConceptReviewStatus = "bezig" | "loopt" | "ok" | "punten" | "niet";

/** Uitkomst van ARIA's nakijkronde, gelijk aan `nakijken::Nakijk` in de kern. */
export interface ConceptReview {
  status: ConceptReviewStatus;
  /** Hooguit 3 punten, elk met de voorkeur of regel waarop het steunt. */
  punten: { punt: string; regel: string }[];
  /** Verbeterde versie (alleen als die geen nieuwe getallen, bedragen of beloftes bevat). */
  verbeterd: string | null;
  /** Waarom niet nagekeken, of waarom de verbeterde versie is weggelaten. */
  reden: string | null;
  at: string | null;
  /** De verbeterde versie staat nu in het concept; terugzetten kan. */
  vervangen: boolean;
}

/** Vaste afwijsredenen, gelijk aan `afwijsredenen::REDENEN` in de kern. */
export const REJECT_REASONS = ["te_streng", "te_lang", "te_kort", "klopt_niet", "niet_nu", "anders"] as const;
export type RejectReason = (typeof REJECT_REASONS)[number];
/** Alleen deze redenen kunnen een patroon (en dus een geheugenvoorstel) maken; "niet nu" en "anders" niet. */
export const REJECT_PATTERN_REASONS: readonly RejectReason[] = ["te_streng", "te_lang", "te_kort", "klopt_niet"];
/** Max. lengte van de eigen toelichting bij "Anders…". */
export const REJECT_NOTE_MAX = 120;

export interface RuntimeStatus {
  version: string;
  pid: number;
  started_at: string;
  last_tick: string;
  tick_seconds: number;
  paused: boolean;
  demo_mode: boolean;
  last_error: string | null;
}

export interface RuntimeInfo {
  alive: boolean;
  status: RuntimeStatus | null;
}

export interface Briefing {
  day: string;
  source: string;
  text: string;
  created_at: string;
}

// --- Fase 4: Shopify (alleen lezen) ---

export interface ShopInfo {
  name: string;
  currency: string;
  domain: string;
}

export interface ShopSummary {
  shop_name: string | null;
  currency: string | null;
  last_sync: string | null;
  last_error: string | null;
  revenue_today_cents: number;
  orders_today: number;
  revenue_last_7_days: number[];
  low_stock: string[];
  product_count: number;
}

export interface ShopProduct {
  id: string;
  title: string;
  status: string;
  inventory: number | null;
  tracks_inventory: boolean;
  price_cents: number | null;
  image_url?: string | null;
  has_local_image?: boolean;
}

/** B204: variant zoals bij de laatste synchronisatie gelezen. */
export interface ShopVariant {
  id: string;
  product_id: string;
  product_title: string;
  product_status: string;
  title: string;
  sku: string | null;
  price_cents: number | null;
  inventory: number | null;
  inventory_item_id: string | null;
}

/** B204: routineregel (autonomie 3: binnen deze grenzen zonder te vragen). */
export interface BusinessRule {
  agent_id: string;
  action: string;
  enabled: boolean;
  max_change_pct: number;
  max_qty_delta: number;
  max_per_day: number;
  updated_at: string;
}

export interface BusinessOpRow {
  op_key: string;
  agent_id: string;
  action: string;
  routine: boolean;
  created_at: string;
  title: string;
  status: AppAction["status"];
  result: string | null;
  error: string | null;
}

export interface BusinessOverview {
  paused: boolean;
  actions: [string, string][];
  rules: BusinessRule[];
  recent: BusinessOpRow[];
}

/** B415 (vervolg B397): één gecontroleerde winkelactie uit de nacontrole (alleen lezen). */
export interface RecheckItem {
  action_id: number;
  app: string;
  title: string;
  routine: boolean;
  outcome: "bevestigd" | "opgewaardeerd" | "afwijking" | "overgeslagen";
  detail: string;
}

/** B415: uitkomst van `business_recheck_now`. */
export interface RecheckReport {
  checked: number;
  confirmed: number;
  promoted: number;
  mismatches: number;
  skipped: number;
  items: RecheckItem[];
}

export interface BusinessProposed {
  action: AppAction;
  /** Waarom het geen routine is (wacht op jou); null = routine. */
  waits_because: string | null;
}

/** B206: bol.com-aanbieding (momentopname). */
export interface BolOffer {
  offer_id: string;
  ean: string;
  reference: string;
  price_cents: number | null;
  /** Staffelprijzen: ARNET past de prijs dan niet aan. */
  tiered: boolean;
  stock: number | null;
  corrected_stock: number | null;
  on_hold: boolean;
}

/** B207: WooCommerce-product of -variant (momentopname). */
export interface WooItem {
  /** "p:12" of "v:12:34". */
  id: string;
  product_id: number;
  variation_id: number | null;
  name: string;
  sku: string;
  status: string;
  regular_price_cents: number | null;
  /** Actieve aanbiedingsprijs: ARNET past de gewone prijs dan niet aan. */
  on_sale: boolean;
  manage_stock: boolean;
  stock: number | null;
  image_url?: string | null;
  has_local_image?: boolean;
}

/** B312: Amazon-listing (momentopname). */
export interface AmazonItem {
  sku: string;
  asin: string;
  name: string;
  product_type: string;
  status: string;
  price_cents: number | null;
  currency: string;
  /** Voorraad bij eigen verzending; null = FBA of onbekend. */
  quantity: number | null;
  /** Verzending door Amazon: voorraad niet aan te passen. */
  fba: boolean;
}

/** B321: rechten per winkel. state: ja | nee | onbekend. */
export interface ShopRight {
  action: string;
  state: "ja" | "nee" | "onbekend";
  hint: string;
}

export interface ShopRights {
  platform: string;
  name: string;
  connected: boolean;
  rights: ShopRight[];
  checked_at: string | null;
  note: string;
}

/** B414 (vervolg B396): vijf eerlijke standen van een koppelingscontrole (alleen lezen). */
export type ConnectionStand =
  | "niet_gekoppeld"
  | "sleutel_niet_getest"
  | "werkt"
  | "werkt_rechten_ontbreken"
  | "werkt_niet";

/** B414: uitkomst per koppeling uit `connections_check_now`. */
export interface ConnectionCheckResult {
  naam: string;
  stand: ConnectionStand;
  detail: string;
  actie: string;
}

/** Proefwijziging met de echte winkel (B351). state: "ja", "nee" of "nog niet". */
export interface ProofStep {
  action_id: number;
  approval_id: number;
  title: string;
  status: string;
  result: string | null;
  error: string | null;
  created_at: string;
  routine: boolean;
  approval: string;
}

export interface ProofCheck {
  code: string;
  label: string;
  state: "ja" | "nee" | "nog niet";
}

export interface Proof {
  up: ProofStep | null;
  back: ProofStep | null;
  checks: ProofCheck[];
  can_start: boolean;
  can_revert: boolean;
  /** Eindtest D: testproduct als concept. */
  product: ProofStep | null;
  can_start_product: boolean;
  evidence: string;
}

/** Gebeurtenis: lage voorraad zet het team in (B331). Standaard uit. */
export interface EventConfig {
  enabled: boolean;
  max_per_day: number;
  updated_at: string | null;
}

/** B348: een zakelijke gebeurtenis die een conceptopdracht klaarzet. `agent` leeg = niet in deze editie. */
export interface EventKind {
  kind: string;
  name: string;
  enabled: boolean;
  max_per_day: number;
  updated_at: string | null;
  agent: string;
}

/** B401 (ARIA-feedback): één zelfstandig uitgevoerde routine, automatisering, gebeurtenis of daglimiet-goedkeuring van vandaag. */
export interface SelfDoneItem {
  category: string;
  title: string;
  why: string;
  status: string;
  at: string;
}

/** B401: dagoverzicht "Dit deed ik zelf" met pauze- en noodstopstatus. */
export interface SelfDoneSummary {
  day: string;
  paused: boolean;
  emergency_stop: boolean;
  items: SelfDoneItem[];
}

export interface EventRun {
  id: number;
  kind: string;
  subject: string;
  name: string;
  /** 0 = niet gestart (zie error). */
  root_id: number;
  started_at: string;
  error: string | null;
}

/** B355: de echte stand van een mailkaart. Bij "afgewezen" en "mislukt" mag er een nieuwe kaart. */
export type EventMailStatus =
  | "wordt_klaargezet"
  | "wacht_op_goedkeuring"
  | "goedgekeurd"
  | "bezig"
  | "gedaan"
  | "onzeker"
  | "mislukt"
  | "afgewezen"
  | "onbekend";

/** B355: werk uit een zakelijke gebeurtenis; `mail_action_id` = de laatste mailkaart (0 = wordt klaargezet). */
export interface EventMailWork {
  run_id: number;
  kind: string;
  name: string;
  work_id: number;
  state: WorkState;
  mail_action_id: number | null;
  mail_status: EventMailStatus | null;
}

/** B355: wat het formulier vooraf invult (aanpasbaar). `apps`: gekoppelde mail-apps, de eerste is de standaard. */
export interface EventMailConcept {
  work_id: number;
  kind: string;
  to: string;
  subject: string;
  body: string;
  apps: string[];
}

/** B407 (ARIA-feedback): proactief voorstel om een nu uitgeschakelde gebeurtenis aan te zetten, op basis van echte gegevens. */
export interface EventSuggestion {
  key: string;
  kind: string;
  name: string;
  why: string;
  what_it_does: string;
  max_per_day: number;
}

/** B407: resultaat van het in één keer bij Goedkeuringen zetten van alle klare gebeurtenis-mailconcepten (verstuurt nooit iets). */
export interface ConceptBundleResult {
  queued: number;
  skipped: string[];
}

/** Bedrijfscontext per winkel (B322). `null` = geen gegevens, nooit 0. */
export interface ShopSales {
  orders: number;
  units: number;
  revenue_cents: number | null;
  currency: string;
}

export interface ShopGoal {
  id: number;
  title: string;
  content: string;
}

export interface ShopContextShop {
  platform: string;
  name: string;
  connected: boolean;
  last_sync: string | null;
  last_error: string | null;
  products: number | null;
  sales: ShopSales | null;
  sales_note: string;
  top: [string, number][];
  low_stock: string[];
  low_stock_count: number;
  waiting: number;
  done_7d: number;
  failed_7d: number;
  rights: ShopRight[];
  goals: ShopGoal[];
}

export interface ShopContext {
  shops: ShopContextShop[];
  goals: ShopGoal[];
  restock: number;
  paused: boolean;
}

export interface AmazonStatus {
  configured: boolean;
  marketplace: string;
  last_sync: string | null;
  last_error: string | null;
  items: number;
}

export interface WooStatus {
  configured: boolean;
  last_sync: string | null;
  last_error: string | null;
  items: number;
}

/** B222: aanvulvoorstel (alleen advies; ARNET bestelt niets). */
export interface RestockSuggestion {
  variant_id: string;
  name: string;
  sku: string | null;
  stock: number;
  sold_30d: number;
  per_day_x100: number;
  days_left: number | null;
  lead_days: number;
  lead_assumed: boolean;
  supplier: string | null;
  supplier_url: string | null;
  order_qty: number;
  reason: string;
}

/** B212: voorraad gelijk houden tussen winkels. */
export interface StockSyncConfig {
  enabled: boolean;
  /** shopify | bol | woo */
  master: string;
  last_run: string | null;
  last_note: string | null;
}

/** B349: verkopen in andere winkels ook van de leidende voorraad afhalen (standaard uit). */
export interface StockDeductConfig {
  enabled: boolean;
  /** Vanaf dit moment (UTC) tellen verkopen mee. */
  since: string | null;
  last_run: string | null;
  last_note: string | null;
}

export interface StockSyncDiff {
  sku: string;
  platform: string;
  item: string;
  name: string;
  current: number;
  target: number;
}

export interface StockSyncPlan {
  master: string;
  diffs: StockSyncDiff[];
  in_sync: number;
  skipped: string[];
}

export interface StockSyncOutcome {
  routine: number;
  waiting: number;
  skipped: string[];
}

export interface BolStatus {
  configured: boolean;
  last_sync: string | null;
  last_error: string | null;
  offers: number;
}

export interface ShopOrder {
  id: string;
  name: string;
  created_at: string;
  financial_status: string;
  cancelled: boolean;
  total_cents: number;
}

// --- Fase 5: Executive Assistant ---

export type NotificationStatus = "wacht" | "verstuurd" | "mislukt" | "vervallen";

export interface Notification {
  id: number;
  kind: string;
  text: string;
  created_at: string;
  status: NotificationStatus;
  sent_at: string | null;
  channels: string | null;
  attempts: number;
  error: string | null;
}

export interface ChannelResult {
  channel: string;
  ok: boolean;
  message: string;
}

/** B398: resultaat van een directe signaalcontrole via de Executive Assistant. */
export interface SignalCheckReport {
  collected: number;
  sent: number;
  pending: number;
  waiting: string | null;
  channels_configured: boolean;
  emergency_stop: boolean;
  highlights: string[];
}

/** B398: resultaat van het direct versturen van de actuele briefing via WhatsApp / bureaublad. */
export interface BriefingSendReport {
  briefing: Briefing;
  channels: ChannelResult[];
}

// --- Fase 6: Finance-agent ---

export interface FinanceDay {
  day: string;
  revenue_cents: number;
  orders: number;
  spend_cents: number;
}

export interface ProductProfit {
  product_id: string | null;
  title: string;
  units: number;
  revenue_cents: number;
  cost_cents: number | null;
  profit_cents: number | null;
  margin_pct: number | null;
}

export interface Forecast {
  avg_daily_cents: number;
  next_7_cents: number;
  next_30_cents: number;
  trend_pct: number | null;
}

export interface FinanceOverview {
  currency: string;
  last_sync: string | null;
  days: FinanceDay[];
  revenue_cents: number;
  orders: number;
  spend_cents: number;
  gross_profit_cents: number | null;
  products: ProductProfit[];
  products_without_cost: number;
  forecast: Forecast;
}

export interface FinanceReport {
  day: string;
  text: string;
  created_at: string;
}

// --- Cashflow & Liquiditeitsradar ---

export type RecurringKind = "uitgave" | "inkomst";
export type RecurringFrequency = "maandelijks" | "kwartaal" | "jaarlijks";

export interface NewRecurringItem {
  title: string;
  kind: RecurringKind;
  category: string;
  amount_cents: number;
  frequency: RecurringFrequency;
  day_of_month: number;
  notes: string;
}

export interface RecurringItem {
  id: number;
  title: string;
  kind: RecurringKind;
  category: string;
  amount_cents: number;
  monthly_cents: number;
  frequency: RecurringFrequency;
  day_of_month: number;
  active: boolean;
  notes: string;
  created_at: string;
  updated_at: string;
}

export interface BankSuggestion {
  counterparty: string;
  kind: RecurringKind;
  avg_amount_cents: number;
  occurrences: number;
  months_seen: number;
  typical_day: number;
  last_day: string;
}

export interface VatReserve {
  quarter: string;
  deadline: string;
  payable_cents: number;
  filed: boolean;
}

export interface CrmPipelineSummary {
  open_deals: number;
  total_cents: number;
  weighted_cents: number;
}

export interface CashflowEvent {
  date: string;
  label: string;
  kind: RecurringKind;
  source: "factuur" | "inkoop" | "btw" | "vast";
  amount_cents: number;
  overdue: boolean;
}

export interface CashflowPeriod {
  label: string;
  from_date: string;
  to_date: string;
  in_cents: number;
  out_cents: number;
  net_cents: number;
  closing_balance_cents: number | null;
  events: CashflowEvent[];
}

export interface CashflowAlert {
  severity: "gevaar" | "waarschuwing" | "info";
  title: string;
  detail: string;
}

export interface CashflowOverview {
  horizon_days: number;
  generated_date: string;
  bank_balance_cents: number | null;
  bank_balance_day: string | null;
  open_receivables_cents: number;
  open_receivables_count: number;
  overdue_receivables_cents: number;
  overdue_receivables_count: number;
  open_payables_cents: number;
  open_payables_count: number;
  overdue_payables_cents: number;
  overdue_payables_count: number;
  vat_reserve: VatReserve;
  free_cash_cents: number | null;
  monthly_fixed_in_cents: number;
  monthly_fixed_out_cents: number;
  monthly_net_fixed_cents: number;
  runway_months: number | null;
  projected_in_cents: number;
  projected_out_cents: number;
  projected_net_cents: number;
  projected_end_balance_cents: number | null;
  lowest_balance_cents: number | null;
  lowest_balance_date: string | null;
  periods: CashflowPeriod[];
  alerts: CashflowAlert[];
  recurring: RecurringItem[];
  bank_suggestions: BankSuggestion[];
  crm_pipeline: CrmPipelineSummary;
}

export interface WhatIfInput {
  horizon_days: number;
  extra_monthly_cost_cents: number;
  extra_monthly_income_cents: number;
  one_time_cost_cents: number;
  receivables_pct_delta: number;
}

export interface WhatIfResult {
  horizon_days: number;
  baseline_end_balance_cents: number | null;
  simulated_end_balance_cents: number | null;
  baseline_lowest_cents: number | null;
  simulated_lowest_cents: number | null;
  baseline_net_cents: number;
  simulated_net_cents: number;
  delta_net_cents: number;
  baseline_runway_months: number | null;
  simulated_runway_months: number | null;
  goes_negative: boolean;
  summary: string;
}

// --- Als-Dan Bedrijfsregels (Event-Triggers) ---

export type EventTriggerKind =
  | "voorraad_laag"
  | "factuur_vervallen"
  | "inkoop_vervallen"
  | "saldo_laag"
  | "crm_opvolging"
  | "dagomzet_doel";

export type EventActionKind = "melding" | "taak" | "goedkeuring";

export interface NewEventRule {
  title: string;
  trigger_kind: EventTriggerKind;
  threshold_value: number;
  action_kind: EventActionKind;
  target_agent_id: string;
  action_note: string;
  cooldown_hours: number;
}

export interface EventRule {
  id: number;
  title: string;
  trigger_kind: EventTriggerKind;
  threshold_value: number;
  action_kind: EventActionKind;
  target_agent_id: string;
  action_note: string;
  cooldown_hours: number;
  active: boolean;
  last_fired_at: string | null;
  fire_count: number;
  created_at: string;
  updated_at: string;
  condition_summary: string;
}

export interface EventRuleRun {
  id: number;
  rule_id: number;
  rule_title: string;
  matched_key: string;
  summary: string;
  outcome: string;
  fired_at: string;
}

export interface RuleEvalReport {
  evaluated_rules: number;
  fired_count: number;
  skipped_cooldown: number;
  runs: EventRuleRun[];
}

// --- Klant-RFM & Win-Back Radar ---

export type RfmSegment = "kampioen" | "loyaal" | "groeier" | "risico" | "slapend" | "nieuw";

export interface CustomerRfm {
  key: string;
  relation_id: number | null;
  name: string;
  email: string;
  orders_count: number;
  total_revenue_cents: number;
  avg_order_cents: number;
  last_order_date: string;
  days_since_last: number;
  open_invoices_count: number;
  open_deals_count: number;
  r_score: number;
  f_score: number;
  m_score: number;
  segment: RfmSegment;
  segment_label: string;
  recommended_action: string;
}

export interface SegmentSummary {
  segment: RfmSegment;
  label: string;
  count: number;
  revenue_cents: number;
}

export interface CustomerRadarOverview {
  generated_date: string;
  total_customers: number;
  repeat_customers: number;
  repeat_rate_pct: number | null;
  total_revenue_cents: number;
  top_customer_share_pct: number | null;
  at_risk_count: number;
  at_risk_revenue_cents: number;
  segments: SegmentSummary[];
  customers: CustomerRfm[];
}

// --- Fase 6: Boekhouding-agent ---

export type VatCode = "hoog" | "laag" | "nul" | "buitenland" | "verlegd" | "verlegd_buiten_eu" | "geen";
export type TxKind = "inkomst" | "uitgave";

export interface Transaction {
  id: number;
  day: string;
  kind: TxKind;
  category: string;
  description: string;
  gross_cents: number;
  vat_cents: number;
  vat_code: VatCode;
  currency: string;
  source: "shopify" | "agent" | "handmatig" | "factuur" | "bank" | "inkoop";
}

export interface VatLine {
  base_cents: number;
  vat_cents: number;
}

export interface CategoryTotal {
  kind: TxKind;
  category: string;
  gross_cents: number;
  count: number;
}

export interface VatOverview {
  quarter: string;
  from: string;
  until: string;
  deadline: string;
  r1a: VatLine;
  r1b: VatLine;
  r1e: VatLine;
  foreign: VatLine;
  r3b: VatLine;
  r4a: VatLine;
  r4b: VatLine;
  r5b: number;
  payable_cents: number;
  categories: CategoryTotal[];
  unchecked_expenses: number;
  other_currency: number;
  other_currency_code: string | null;
}

/** Btw-aangifte per rubriek (zie crates/arnet-core/src/btwaangifte.rs); bedragen in hele euro's. */
export interface VatBox {
  code: string;
  label: string;
  base: number | null;
  vat: number | null;
  base_cents: number;
  vat_cents: number;
  /** false = ARNET boekt dit (nog) niet */
  tracked: boolean;
}

export interface VatReturn {
  quarter: string;
  from: string;
  until: string;
  deadline: string;
  ended: boolean;
  rubrieken: VatBox[];
  r5a: number;
  r5b: number;
  r5c: number;
  payable_cents: number;
  warnings: string[];
  filed: { filed_at: string; payable: number } | null;
  changes: { code: string; what: string; filed: number; now: number }[];
  correction: number;
  suppletie_required: boolean;
  /** Opgaaf ICP: per btw-nummer, uit facturen met verlegde btw */
  icp: { vat_id: string; name: string; amount: number; amount_cents: number }[];
}

export interface ManualEntry {
  day: string;
  kind: TxKind;
  description: string;
  gross_cents: number;
  vat_code: VatCode;
  category: string;
}

export interface BookkeepingMeta {
  quarters: string[];
  categories: string[];
}

// --- Fase 6: Facturatie-agent ---

export type InvoiceStatus = "concept" | "wacht" | "verstuurd" | "betaald";

export interface InvoiceLine {
  description: string;
  quantity: number;
  unit_cents: number;
  /** verlegd = aan een ondernemer in een ander EU-land, zonder btw (rubriek 3b); geen = vrijgesteld van btw (bijv. CRKBO-onderwijs) */
  vat_code: "hoog" | "laag" | "nul" | "verlegd" | "geen";
}

export interface InvoiceTotals {
  net_cents: number;
  vat: [string, number, number][];
  total_cents: number;
}

export interface Invoice {
  id: number;
  number: string | null;
  customer_name: string;
  customer_email: string;
  customer_address: string;
  notes: string;
  issue_date: string | null;
  due_date: string | null;
  status: InvoiceStatus;
  sent_at: string | null;
  paid_at: string | null;
  reminders: number;
  error: string | null;
  created_at: string;
  lines: InvoiceLine[];
  totals: InvoiceTotals;
  /** Btw-nummer van de klant (verplicht bij verlegde btw) */
  customer_vat_id: string;
}

export interface NewInvoice {
  customer_name: string;
  customer_email: string;
  customer_address: string;
  notes: string;
  lines: InvoiceLine[];
  customer_vat_id?: string;
}

// --- Fase 6: Klantenservice-agent ---

export type SupportStatus = "nieuw" | "concept" | "wacht" | "beantwoord" | "genegeerd" | "onzeker";

export interface SupportMessage {
  id: number;
  from_addr: string;
  from_name: string;
  subject: string;
  received_at: string;
  body: string;
  category: string;
  order_ref: string | null;
  status: SupportStatus;
  draft: string;
  draft_source: string | null;
  replied_at: string | null;
  error: string | null;
}

export interface SupportState {
  configured: boolean;
  last_error: string | null;
}

export interface AdAccount {
  account_id: string | null;
  name: string | null;
  currency: string;
  /** Uitgavenlimiet op het advertentieaccount zelf (null = geen). */
  spend_cap_cents: number | null;
  last_sync: string | null;
  last_error: string | null;
}

export interface CampaignStats {
  id: string;
  name: string;
  status: string;
  daily_budget_cents: number | null;
  spend_cents: number;
  clicks: number;
  purchases: number;
  value_cents: number;
  roas: number | null;
}

export interface Advice {
  campaign_id: string;
  kind: "pauzeren" | "verhogen";
  text: string;
}

export interface MarketingOverview {
  account: AdAccount | null;
  campaigns: CampaignStats[];
  spend_cents: number;
  value_cents: number;
  store_revenue_cents: number | null;
  blended_roas: number | null;
  advice: Advice[];
}

export interface SeoIssue {
  product_id: string;
  title: string;
  issues: string[];
}

export interface Concept {
  kind: "social" | "email";
  subject: string | null;
  text: string;
  source: string;
}

export interface Supplier {
  supplier: string;
  url: string;
  shipping_cents: number;
  lead_days: number | null;
}

export interface ProductCheck {
  product_id: string;
  title: string;
  price_cents: number | null;
  cost_cents: number | null;
  supplier: Supplier | null;
  ad_cost_cents: number | null;
  margin_cents: number | null;
  margin_pct: number | null;
  issues: string[];
}

export interface OpenLine {
  product_id: string | null;
  title: string;
  sku: string | null;
  quantity: number;
  supplier: string | null;
  url: string | null;
  cost_cents: number | null;
}

export type DropshipState = "nog_bestellen" | "besteld" | "stil" | "te_laat";

export interface OpenOrder {
  id: string;
  name: string;
  created_at: string;
  age_days: number;
  fulfillment_status: string;
  lines: OpenLine[];
  ordered_at: string | null;
  note: string;
  state: DropshipState;
  warning: string | null;
}

export interface PurchaseLine {
  title: string;
  sku: string | null;
  quantity: number;
  url: string | null;
  cost_cents: number | null;
  orders: string[];
}

export interface PurchaseList {
  supplier: string | null;
  lines: PurchaseLine[];
  total_cents: number;
}

export interface DropshipOrders {
  orders: OpenOrder[];
  purchase_lists: PurchaseList[];
}

export interface VideoResult {
  path: string;
  seconds: number;
  detail: string;
  caption: string | null;
}

export interface VideoFile {
  path: string;
  name: string;
  size_bytes: number;
  modified: string;
}

export interface VideoStatus {
  ffmpeg: boolean;
  folder: string;
}

export interface ObsStatus {
  enabled: boolean;
  connected: boolean;
  streaming: boolean;
  recording: boolean;
  stream_secs: number;
  record_secs: number;
  dropped_pct: number;
  congestion: number;
  record_dir: string | null;
  session: string | null;
  last_check: string | null;
  last_error: string | null;
}

export interface CheckItem {
  text: string;
  done: boolean;
}

export type StreamPlatform = "twitch" | "youtube" | "tiktok" | "instagram" | "anders";

export interface PlannedStream {
  id: number;
  title: string;
  platform: StreamPlatform;
  starts_at: string;
  duration_mins: number;
  notes: string;
  checklist: CheckItem[];
}

export interface NewStream {
  title: string;
  platform: StreamPlatform;
  starts_at: string;
  duration_mins: number;
  notes: string;
}

export interface StreamMarker {
  id: number;
  session: string;
  offset_secs: number;
  at: string;
  label: string;
  clip_path: string | null;
}

export interface StreamSession {
  session: string;
  markers: StreamMarker[];
}

export interface ChatMessage {
  id: number;
  user: string;
  text: string;
  kind: "vraag" | "ongepast" | "spam" | "normaal";
  at: string;
}

export interface StreamChat {
  channel: string | null;
  connected_at: string | null;
  last_error: string | null;
  messages: ChatMessage[];
}

export interface StreamOverview {
  obs: ObsStatus;
  upcoming: PlannedStream[];
  sessions: StreamSession[];
  chat: StreamChat;
}

export interface ModelStatus<Id extends string = "base" | "small" | "turbo"> {
  id: Id;
  label: string;
  size: number;
  installed: boolean;
  downloading: number | null;
}

export interface SubtitleStatus {
  models: ModelStatus[];
  chosen: "base" | "small" | "turbo";
  program: boolean;
}

export interface SubtitleResult {
  srt_path: string;
  video: VideoResult | null;
  text: string;
  cues: number;
}

export interface BackupInfo {
  path: string;
  size_bytes: number;
  created_at: string;
}

/** Welke ARNET OS-editie er draait (uit /etc/arnet-os/editie). */
export interface Edition {
  id: string;
  name: string;
  version: string;
  /** Pagina's in het menu, in volgorde */
  pages: string[];
  /** Agents die deze editie toont */
  agents: string[];
}

/** Editie kiezen in ARNET Desktop (Instellingen); op ARNET OS hoort hij bij de installatie. */
export interface EditionOptions {
  choosable: boolean;
  choices: { id: string; name: string }[];
}

/** Developer Edition: werkplek (alleen lezen, zie crates/arnet-core/src/devtools.rs). */
export interface DevTool {
  id: string;
  name: string;
  /** null = niet geïnstalleerd */
  version: string | null;
}

export interface DevProject {
  name: string;
  path: string;
  branch: string | null;
  /** Gewijzigde of nieuwe bestanden; null = geen git-project */
  changes: number | null;
}

export interface DevDatabase {
  id: string;
  name: string;
  installed: boolean;
  active: boolean;
  port: number;
  start: string;
}

export interface DevOverview {
  tools: DevTool[];
  projects_dir: string;
  projects: DevProject[];
  databases: DevDatabase[];
}

/** Design Edition: studio (zie crates/arnet-core/src/designtools.rs). */
export interface DesignFile {
  name: string;
  path: string;
  /** Map binnen Ontwerpen (leeg = Ontwerpen zelf) */
  folder: string;
  kind: string;
  bytes: number;
  modified: string;
  web_ready: boolean;
}

export interface StudioOverview {
  tools: DevTool[];
  design_dir: string;
  files: DesignFile[];
}

export interface WebExport {
  original_bytes: number;
  files: { path: string; bytes: number }[];
}

/** Education Edition: lessen (zie crates/arnet-core/src/edutools.rs). */
export interface LessonFile {
  name: string;
  path: string;
  /** Map binnen Lessen, meestal de cursus (leeg = Lessen zelf) */
  folder: string;
  kind: string;
  bytes: number;
  modified: string;
  handout_ready: boolean;
}

export interface LessonsOverview {
  tools: DevTool[];
  lessons_dir: string;
  files: LessonFile[];
}

/** Gemaakt bestand (hand-out of QR-code) */
export interface Made {
  path: string;
  bytes: number;
}

/** Media Edition: producties (zie crates/arnet-core/src/mediatools.rs). */
export interface MediaFile {
  name: string;
  path: string;
  /** Map binnen Producties, meestal de serie of klant (leeg = Producties zelf) */
  folder: string;
  kind: string;
  bytes: number;
  modified: string;
  podcast_ready: boolean;
}

export interface MediaOverview {
  tools: DevTool[];
  media_dir: string;
  files: MediaFile[];
}

/** Resultaat van "Podcast klaar" (luidheid in LUFS) */
export interface Podcast {
  path: string;
  bytes: number;
  seconds: number;
  loudness_before: number;
  loudness_after: number;
}

/** Campagnelink met UTM-codes (zie crates/arnet-core/src/utm.rs). */
export interface NewUtmLink {
  base: string;
  source: string;
  medium: string;
  campaign: string;
  term: string;
  content: string;
}

export interface UtmLink {
  id: number;
  url: string;
  base: string;
  source: string;
  medium: string;
  campaign: string;
  created_at: string;
}

/** Urenregistratie (zie crates/arnet-core/src/uren.rs). */
export interface NewTimeEntry {
  day: string;
  client: string;
  project: string;
  description: string;
  minutes: number;
  /** Uurtarief excl. btw in centen; 0 = niet declarabel */
  rate_cents: number;
}

export interface TimeEntry extends NewTimeEntry {
  id: number;
  /** Factuur (concept of verstuurd) waarop deze uren staan */
  invoice_id: number | null;
}

export interface TimerStart {
  client: string;
  project: string;
  description: string;
  rate_cents: number;
}

export interface RunningTimer extends TimerStart {
  started_at: string;
}

export interface HoursSummary {
  week_start: string;
  week_minutes: number;
  week_billable_minutes: number;
  unbilled: { client: string; minutes: number; amount_cents: number }[];
  unbilled_cents: number;
  timer: RunningTimer | null;
}

export interface InvoiceHoursRequest {
  client: string;
  customer_email: string;
  customer_address: string;
  vat_code: "hoog" | "laag" | "nul" | "geen";
}

/** ARNET Administratie: relaties (zie crates/arnet-core/src/relaties.rs). */
export type RelationKind = "klant" | "leverancier" | "beide";

export interface RelationInput {
  kind: RelationKind;
  name: string;
  contact: string;
  email: string;
  phone: string;
  address: string;
  kvk: string;
  vat_id: string;
  iban: string;
  payment_days: number;
  notes: string;
}

export interface Relation extends RelationInput {
  id: number;
  archived: boolean;
}

/** Offertes (zie crates/arnet-core/src/offertes.rs). */
export type QuoteStatus = "concept" | "verstuurd" | "geaccepteerd" | "afgewezen" | "gefactureerd";

export interface NewQuote {
  relation_id: number;
  title: string;
  intro: string;
  valid_days: number;
  lines: InvoiceLine[];
}

export interface Quote {
  id: number;
  number: string;
  relation_id: number;
  relation_name: string;
  title: string;
  intro: string;
  created_on: string;
  valid_until: string;
  status: QuoteStatus;
  expired: boolean;
  invoice_id: number | null;
  lines: InvoiceLine[];
  totals: InvoiceTotals;
}

/** Bankafschriften (zie crates/arnet-core/src/bank.rs). */
export interface BankTx {
  id: number;
  account: string;
  day: string;
  /** Positief = bij, negatief = af */
  amount_cents: number;
  counterparty: string;
  counterparty_iban: string;
  description: string;
  reference: string;
  source: string;
  invoice_id: number | null;
  invoice_number: string | null;
  /** Gekoppelde inkoopfactuur (afschrijving) */
  purchase_id: number | null;
  purchase_label: string | null;
  booked: boolean;
}

export interface BankImportReport {
  format: string;
  read: number;
  new: number;
  duplicates: number;
  matched: [string, number][];
}

export interface BankSummary {
  accounts: { iban: string; balance_cents: number | null; balance_day: string | null }[];
  open_in: number;
  open_out: number;
  last_day: string | null;
}

/** Inkoopfacturen (zie crates/arnet-core/src/inkoop.rs). */
export interface PurchaseLineInput {
  description: string;
  category: string;
  /** Bedrag zonder btw */
  net_cents: number;
  vat_code: VatCode;
  /** Leeg = ARNET rekent het uit */
  vat_cents?: number | null;
}

export interface NewPurchase {
  relation_id: number;
  number: string;
  invoice_date: string;
  due_date?: string | null;
  description: string;
  lines: PurchaseLineInput[];
  /** PDF (base64) */
  attachment?: string | null;
}

export interface Purchase {
  id: number;
  relation_id: number;
  supplier: string;
  supplier_iban: string;
  number: string;
  invoice_date: string;
  due_date: string;
  description: string;
  has_attachment: boolean;
  paid_at: string | null;
  lines: (PurchaseLineInput & { vat_cents: number })[];
  net_cents: number;
  vat_cents: number;
  /** Te betalen (bij verlegde btw zonder die btw) */
  total_cents: number;
  overdue: boolean;
}

export interface PurchaseSummary {
  open_count: number;
  open_cents: number;
  overdue_count: number;
  overdue_cents: number;
  due_soon_count: number;
  due_soon_cents: number;
  /** 0–30, 31–60, 61–90, ouder dan 90 dagen */
  aging_cents: [number, number, number, number];
}

export interface PurchaseSuggestion {
  number: string | null;
  invoice_date: string | null;
  due_date: string | null;
  total_cents: number | null;
  vat_cents: number | null;
  iban: string | null;
  relation_id: number | null;
}

/** Grootboek (zie crates/arnet-core/src/grootboek.rs). */
export type AccountKind = "activa" | "passiva" | "opbrengst" | "kosten";

export interface LedgerLine {
  account: string;
  debit_cents: number;
  credit_cents: number;
}

export interface LedgerEntry {
  day: string;
  description: string;
  source: string;
  journal_id: number | null;
  lines: LedgerLine[];
}

export interface NewJournal {
  day: string;
  description: string;
  lines: LedgerLine[];
}

export interface AccountTotal {
  account: string;
  name: string;
  kind: AccountKind;
  debit_cents: number;
  credit_cents: number;
  balance_cents: number;
}

export interface ProfitLoss {
  from: string;
  until: string;
  revenue: AccountTotal[];
  costs: AccountTotal[];
  revenue_cents: number;
  costs_cents: number;
  result_cents: number;
}

export interface BalanceSheet {
  at: string;
  activa: AccountTotal[];
  passiva: AccountTotal[];
  result_cents: number;
  activa_cents: number;
  passiva_cents: number;
}

export interface LedgerCard {
  account: string;
  name: string;
  opening_cents: number;
  lines: { day: string; description: string; source: string; debit_cents: number; credit_cents: number; balance_cents: number }[];
  closing_cents: number;
}

export interface BankCheck {
  statement_cents: number | null;
  statement_day: string | null;
  ledger_cents: number;
  difference_cents: number | null;
}

/** Aanbevolen app van Flathub voor deze editie (zie crates/arnet-core/src/aanbevolen.rs). */
export interface RecommendedApp {
  /** Flathub-id, bijv. "org.zotero.Zotero" */
  id: string;
  name: string;
  purpose: string;
  license: string;
  installed: boolean;
}

// --- Growth Commander (zie crates/arnet-core/src/growth.rs) ---

export type GrowthGoal = "verkoop" | "bekendheid" | "leads";

export interface GrowthProduct {
  id: number;
  shopify_id: string | null;
  name: string;
  url: string;
  description: string;
  audience: string;
  countries: string;
  price_cents: number | null;
  cost_cents: number | null;
  shipping_cents: number | null;
  goal: GrowthGoal;
  monthly_budget_cents: number;
  created_at: string;
  updated_at: string;
}

export interface GrowthProductInput {
  shopify_id: string | null;
  name: string;
  url: string;
  description: string;
  audience: string;
  countries: string;
  price_cents: number | null;
  cost_cents: number | null;
  shipping_cents: number | null;
  goal: GrowthGoal;
  monthly_budget_cents: number;
}

export interface GrowthEconomics {
  currency: string;
  price_cents: number | null;
  price_source: "shopify" | "handmatig" | null;
  price_ex_vat_cents: number | null;
  cost_cents: number | null;
  shipping_cents: number | null;
  payment_fee_cents: number | null;
  margin_cents: number | null;
  margin_pct: number | null;
  break_even_cpa_cents: number | null;
  break_even_roas: number | null;
  assumptions: string[];
  missing: string[];
}

export interface GrowthEvidence {
  source: string;
  metric: string;
  value: string;
  period: string;
  as_of: string | null;
}

export interface GrowthFinding {
  code: string;
  severity: "goed" | "info" | "let_op" | "probleem";
  certainty: "vastgesteld" | "vermoeden" | "geen_gegevens";
  title: string;
  detail: string;
  evidence: GrowthEvidence[];
  recommendation: string;
}

export interface GrowthRun {
  id: number;
  product_id: number;
  status: "bezig" | "klaar" | "mislukt" | "onderbroken";
  started_at: string;
  finished_at: string | null;
  diagnosis: string;
  diagnosis_text: string;
  summary: string;
  error: string | null;
  trigger: "gebruiker" | "gepland";
}

export interface GrowthPlanItem {
  id: number;
  day: string;
  channel: string;
  format: string;
  hook: string;
  caption: string;
  cta: string;
  source: string;
  status: "concept" | "geplaatst" | "overgeslagen";
  edited: boolean;
  playbook: string;
}

export interface GrowthChannel {
  id: string;
  name: string;
  kind: "meten" | "adverteren" | "organisch" | "maken";
  status: "verbonden_lezen" | "verbonden_plaatsen" | "niet_gekoppeld" | "lokaal" | "handmatig" | "volgt";
  note: string;
}

export interface GrowthOverview {
  product: GrowthProduct;
  mode: string;
  economics: GrowthEconomics;
  latest: GrowthRun | null;
  findings: GrowthFinding[];
  runs: GrowthRun[];
  plan: GrowthPlanItem[];
  assets: GrowthAsset[];
  publications: GrowthPublication[];
}

export interface GrowthAsset {
  id: number;
  product_id: number;
  plan_item_id: number | null;
  kind: "video" | "omslag";
  path: string;
  bytes: number;
  seconds: number | null;
  created_at: string;
}

export type YoutubePrivacy = "private" | "unlisted" | "public";

export interface GrowthPublication {
  id: number;
  product_id: number;
  asset_id: number;
  plan_item_id: number | null;
  platform: GrowthPlatform;
  title: string;
  description: string;
  privacy: YoutubePrivacy;
  status: "wacht_op_goedkeuring" | "afgewezen" | "bezig" | "verwerken" | "geplaatst" | "mislukt" | "onzeker";
  approval_id: number | null;
  external_id: string | null;
  url: string | null;
  platform_status: string | null;
  views: number | null;
  likes: number | null;
  comments: number | null;
  stats_at: string | null;
  error: string | null;
  created_at: string;
  published_at: string | null;
  /** Door de autopilot aangevraagd en goedgekeurd */
  auto: boolean;
  /** Pinterest: bord-ID */
  target: string | null;
  /** Pinterest: link onder de pin (met UTM) */
  link: string | null;
}

export type GrowthPlatform = "youtube" | "tiktok" | "pinterest";

export interface GrowthCalendarEntry {
  day: string;
  product_id: number;
  product_name: string;
  kind: "idee" | "publicatie";
  title: string;
  channel: string;
  status: string;
  url: string | null;
}

export interface YoutubeAccount {
  channel_id: string;
  channel_title: string;
  connected_at: string;
}

export interface YoutubeState {
  client_id: string;
  secret_saved: boolean;
  account: YoutubeAccount | null;
}

// --- Growth Commander 10.3 (zie crates/arnet-core/src/measure.rs en ad_actions.rs) ---

export interface MeasureTraffic {
  source: string;
  medium: string;
  campaign: string;
  sessions: number;
  engaged: number;
  purchases: number;
  revenue_cents: number;
}

export interface MeasureSearchRow {
  key: string;
  clicks: number;
  impressions: number;
  position: number;
}

export interface MeasureComparison {
  from: string;
  to: string;
  store_orders: number | null;
  meta_purchases: number | null;
  ga4_purchases: number | null;
  ga4_sessions: number | null;
  warnings: string[];
}

export interface MeasureOverview {
  connected: boolean;
  last_sync: string | null;
  last_error: string | null;
  period_from: string | null;
  period_to: string | null;
  gsc_from: string | null;
  gsc_to: string | null;
  traffic: MeasureTraffic[];
  queries: MeasureSearchRow[];
  comparison: MeasureComparison | null;
}

export interface AdAction {
  id: number;
  campaign_id: string;
  campaign_name: string;
  action: "pauzeren";
  reason: string;
  trigger: "gebruiker" | "stop_loss";
  auto: boolean;
  status: "wacht_op_goedkeuring" | "afgewezen" | "bezig" | "uitgevoerd" | "mislukt" | "onzeker";
  approval_id: number | null;
  verified_status: string | null;
  error: string | null;
  created_at: string;
  executed_at: string | null;
}

export interface StopLossHit {
  campaign_id: string;
  campaign_name: string;
  spend_cents: number;
  value_cents: number;
  roas_pct: number;
}

// --- Growth Commander 10.4 ---

export type GrowthMode = "adviseur" | "geassisteerd" | "autopilot";

export interface ExperimentVariant {
  id: number;
  label: string;
  description: string;
  campaign: string;
  link: string | null;
  visitors: number | null;
  conversions: number | null;
  source: "ga4" | "handmatig" | "geen";
  rate_pct: number | null;
}

export interface ExperimentVerdict {
  state: "geen_gegevens" | "te_weinig_gegevens" | "geen_duidelijk_verschil" | "winnaar" | "geen_verschil";
  text: string;
  p_value: number | null;
  winner: string | null;
}

export interface Experiment {
  id: number;
  product_id: number;
  product_name: string;
  name: string;
  hypothesis: string;
  min_per_variant: number;
  status: "loopt" | "winnaar" | "geen_verschil" | "gestopt";
  winner_id: number | null;
  conclusion: string;
  start_day: string;
  created_at: string;
  checked_at: string | null;
  ended_at: string | null;
  variants: ExperimentVariant[];
  verdict: ExperimentVerdict;
}

export interface NewExperiment {
  product_id: number;
  name: string;
  hypothesis: string;
  variants: string[];
  min_per_variant: number;
}

export interface TrendSignal {
  source: "zoekwoorden" | "verkoop";
  key: string;
  direction: "stijgt" | "daalt" | "nieuw";
  now: number;
  before: number;
  unit: "vertoningen" | "stuks";
  period_now: string;
  period_before: string;
  text: string;
}

export interface TrendRadar {
  signals: TrendSignal[];
  notes: string[];
}

// --- Growth Commander 10.5 ---

export interface Playbook {
  id: string;
  name: string;
  goal: string;
  description: string;
  cta: string;
  steps: [number, string, string, string][];
}

export interface TiktokAccount {
  open_id: string;
  display_name: string;
  connected_at: string;
}

export interface TiktokState {
  client_key: string;
  secret_saved: boolean;
  account: TiktokAccount | null;
}

/** B350: cijfers van TikTok en Instagram (alleen lezen). `null` = onbekend (niet gegeven), nooit 0. */
export interface SocialChannel<T> {
  poging_op: string;
  opgehaald_op: string | null;
  fout: string | null;
  cijfers: T | null;
}

export interface TiktokStats {
  account: string;
  volgers: number | null;
  volgend: number | null;
  likes: number | null;
  aantal_videos: number | null;
  profiel_fout: string | null;
  videos: { id: string; titel: string; geplaatst_op: string | null; link: string | null; weergaven: number | null; likes: number | null; reacties: number | null; gedeeld: number | null }[];
  videos_fout: string | null;
}

export interface InstagramStats {
  account: string;
  volgers: number | null;
  volgend: number | null;
  aantal_posts: number | null;
  profiel_fout: string | null;
  posts: { id: string; tekst: string; soort: string; geplaatst_op: string | null; link: string | null; likes: number | null; reacties: number | null }[];
  posts_fout: string | null;
}

export interface SocialStats {
  tiktok_gekoppeld: boolean;
  instagram_gekoppeld: boolean;
  stand: { tiktok: SocialChannel<TiktokStats> | null; instagram: SocialChannel<InstagramStats> | null };
  /** Alleen in de demo-backend: voorbeeldcijfers, niet echt. */
  demo?: boolean;
}

export interface PinterestBoard {
  id: string;
  name: string;
}

export interface PinterestAccount {
  username: string;
  sandbox: boolean;
  board_id: string | null;
  board_name: string | null;
  connected_at: string;
}

export interface PinterestState {
  app_id: string;
  secret_saved: boolean;
  sandbox: boolean;
  account: PinterestAccount | null;
}

export interface Lesson {
  id: number;
  product_id: number | null;
  product_name: string | null;
  source: "experiment" | "publicaties" | "gebruiker";
  title: string;
  detail: string;
  created_at: string;
}

export interface Insight {
  text: string;
  basis: string;
}

export interface GrowthMemory {
  lessons: Lesson[];
  insights: Insight[];
  note: string | null;
}

/** Een bewaarde PDF (factuur of offerte) en of het openen in het PDF-programma gestart is. */
export interface SavedPdf {
  path: string;
  opened: boolean;
}

export type CommandPlan = { kind: "factuur" | "groeiplan" | "klantmail" } & Record<string, unknown>;

/** Opdrachtbalk: wat de AI begreep (de gebruiker kiest daarna Uitvoeren of Annuleren). Zonder
 * `plan` was het een vraag en is `summary` het antwoord (alleen gelezen, niets uit te voeren). */
export interface CommandProposal {
  summary: string;
  /** Gaat ongewijzigd terug naar `commandExecute`; de kern controleert alles opnieuw. */
  plan: CommandPlan | null;
}

export interface CommandOutcome {
  message: string;
  /** Pagina waar het concept staat: "Facturen", "Groei" of "Klantenservice". */
  page: string;
}

/** Automatische updates van ARNET Desktop (alleen ondertekende versies, installeren na een klik). */
export interface UpdateInfo {
  /** Updates ingesteld in deze versie van de app? */
  configured: boolean;
  current: string;
  /** Nieuwere versie, als die er is. */
  version: string | null;
  notes: string | null;
  /** Kan deze installatie zichzelf bijwerken? (niet bij een Linux-.deb) */
  can_install: boolean;
  download_url: string;
}

/** Welke proxy ARNET nu gebruikt (een wachtwoord in het adres wordt nooit getoond). */
export interface ProxyStatus {
  source: "instelling" | "omgeving" | "systeem" | "geen";
  proxy: string | null;
  /** PAC-bestand van het systeem; dat voert ARNET niet uit. */
  pac: string | null;
}

/** Instellingen per agent (B60). */
export interface ModelChoice {
  /** "standaard" = de AI uit Instellingen */
  provider: string;
  /** Leeg = model uit Instellingen of de standaard van de aanbieder */
  model: string;
}

export interface AgentConfig {
  autonomy: number;
  model: {
    primary: ModelChoice;
    fallback: ModelChoice | null;
    temperature: number | null;
    max_output_tokens: number | null;
    timeout_secs: number;
    effort: string | null;
    max_retries: number;
    /** P2 stap 3 (B78): eerst een gratis lokaal model (Ollama) vóór de betaalde hoofd-AI. */
    local_first?: ModelChoice | null;
    /** Mag een betaalde AI het overnemen als de vorige keus faalt? Standaard nee. */
    allow_paid_fallback?: boolean;
  };
  prompts: { system: string; role: string; goals: string; style: string; escalation: string; prohibited: string[] };
  /** Gereedschap → toegestane handelingen */
  tools: Record<string, string[]>;
  budget: {
    tokens_per_day: number | null;
    tokens_per_month: number | null;
    cents_per_day: number | null;
    cents_per_month: number | null;
    cents_per_request: number | null;
    price_input_cents_per_mtok: number | null;
    price_output_cents_per_mtok: number | null;
  };
  /** B153: van welke andere agents deze agent de goedgekeurde kennis mag gebruiken. Standaard niemand. */
  kennis_van: string[];
}

export interface StoredAgentConfig {
  agent_id: string;
  /** 0 = nog nooit gewijzigd */
  version: number;
  config: AgentConfig;
  updated_at: string | null;
  updated_by: string | null;
}

export interface AgentConfigVersion {
  version: number;
  created_at: string;
  created_by: string;
  note: string;
}

export interface AgentUsage {
  calls_today: number;
  tokens_today: number;
  tokens_month: number;
  /** null = onbekend (prijs niet ingevuld), nooit €0 verzinnen */
  cents_today: number | null;
  cents_month: number | null;
}

export interface AiCapabilities {
  temperature: boolean;
  max_output_tokens: boolean;
  effort: boolean;
}

export interface FinopsPolicy {
  cents_per_request: number | null;
  cents_per_day: number | null;
  cents_per_month: number | null;
}

export interface FinopsReservation {
  id: number;
  agent_id: string;
  day: string;
  created_at: string;
  provider: string;
  model: string;
  reserved_tokens: number;
  reserved_millicents: number | null;
  status: "pending" | "uncertain";
}

/** P2 stap 2: openbare referentie (OpenRouter) met kenmerken en een voorstel in eurocent. */
export interface ModelReference {
  openrouter_id: string;
  price: PublicPriceReference;
  context_length: number | null;
  supports_tools: boolean;
  supports_structured_output: boolean;
  suggested_input_cents_per_mtok: number;
  suggested_output_cents_per_mtok: number;
  eur_per_usd: number;
}
export interface PublicPriceReference {
  provider: string;
  model: string;
  currency: "USD";
  input_usd_per_million: string;
  output_usd_per_million: string;
  checked_at: string;
  source: string;
}


/** C3: a retained link to a provider generation and any verified USD receipt. */
export interface FinopsReconcileCandidate {
  reservation_id: number;
  agent_id: string;
  day: string;
  model: string;
  reservation_status: string;
  provider_request_id: string;
  reserved_millicents: number | null;
  receipt_status: "verified_usd" | "settled_eur" | null;
  billed_microusd: number | null;
  verified_at: string | null;
  settled_eur_millicents: number | null;
}

export interface FinopsVerifiedReceipt {
  reservation_id: number;
  provider: "openrouter";
  provider_request_id: string;
  model: string;
  billed_microusd: number;
  prompt_tokens: number;
  completion_tokens: number;
  verified_at: string;
  source: string;
  status: "verified_usd" | "settled_eur";
  fx_eur_per_usd_ppm: number | null;
  fx_source: string | null;
  settled_eur_millicents: number | null;
  settled_at: string | null;
  settled_by: string | null;
}

/** Daily organization-level USD cost statements (NOT per-agent invoices). */
export interface FinopsAccountCostSnapshot {
  id: number;
  provider: "openai" | "anthropic";
  utc_day: string;
  amount_microusd: number;
  source: string;
  source_refreshed_at: string;
  coverage: "unknown" | "partial" | "reported";
  captured_at: string;
  revision_detected: boolean;
}

export interface FinopsAccountCostCapture {
  snapshot: FinopsAccountCostSnapshot;
  previously_reported_microusd: number | null;
  delta_microusd: number | null;
  stored_new: boolean;
}

/** C5: local integrity diagnostics, explicitly NOT a production certificate. */
export interface FinopsAuditFinding {
  code: string;
  severity: "block" | "warning";
  count: number;
  explanation: string;
  next_action: string;
}
export interface FinopsAuditReport {
  checked_at: string;
  scope: "local_sqlite_only";
  ledger_state: "no_local_discrepancies" | "requires_attention";
  release_gate: "native_and_real_provider_acceptance_required";
  blockers: FinopsAuditFinding[];
  warnings: FinopsAuditFinding[];
}

export interface AgentSettingsBundle {
  stored: StoredAgentConfig;
  versions: AgentConfigVersion[];
  usage: AgentUsage;
  autonomy_levels: [number, string, string][];
  tools: { id: string; label: string }[];
  ops: { id: string; label: string }[];
  capabilities: Record<string, AiCapabilities>;
  default_provider: string;
}

export interface AgentTestResult {
  text: string;
  provider: string;
  model: string;
  input_tokens: number;
  output_tokens: number;
  millis: number;
  cost_cents: number | null;
}

/** Takenmotor (B61): een werkstroom die een agent zelf plant, uitvoert en laat controleren. */
export type WorkState = "QUEUED" | "RUNNING" | "BLOCKED" | "VERIFYING" | "FAILED" | "COMPLETED" | "APPROVAL_REQUIRED" | "CANCELLED";

export interface WorkItem {
  id: number;
  parent_id: number | null;
  root_id: number;
  agent_id: string;
  agent_name: string;
  task_id: number | null;
  title: string;
  description: string;
  required_outputs: string;
  acceptance_criteria: string;
  priority: number;
  state: WorkState;
  depends_on: number[];
  permissions: Record<string, string[]> | null;
  attempts: number;
  max_attempts: number;
  steps_used: number;
  result: string | null;
  evidence: string[];
  next_action: string;
  approval_id: number | null;
  created_by: string;
  created_at: string;
  updated_at: string;
  /** B247 (Harness 2.0): gemeten totale uitvoertijd (ms), tokens en kosten (duizendsten van een cent; null = onbekend). */
  duration_ms?: number;
  input_tokens?: number;
  output_tokens?: number;
  cost_millicents?: number | null;
}

/** Werk dat te lang stil staat (B112). */
/** Meta (B128): advertentieaccount om uit te kiezen, en wat de sleutel kan. */
export interface AdAccountChoice {
  account_id: string;
  name: string;
  currency: string;
  active: boolean;
}
export interface MetaTokenCheck {
  user: string;
  ads_read: boolean;
  extra: string[];
}
/** Dagoverzicht van het team (B126, kern werk::today). */
export interface DayItem {
  id: number;
  agent: string;
  title: string;
  state: string;
  note: string;
  evidence: number;
}
export interface WorkToday {
  done: DayItem[];
  failed: DayItem[];
  waiting: DayItem[];
  busy: DayItem[];
}

export interface StalledWork {
  item_id: number;
  title: string;
  agent_name: string;
  state: string;
  minutes: number;
  reason: string;
}

/** Teambord (B111): gedeelde notities en deelresultaten van één hoofdopdracht. */
export interface BoardEntry {
  id: number;
  root_id: number;
  key: string;
  kind: "notitie" | "resultaat";
  content: string;
  author: string;
  work_item_id: number | null;
  version: number;
  verified: boolean;
  updated_at: string;
}

/** Live Shell (B159): één regel van wat ARNET doet; al afgeschermd en schoongemaakt in de kern. */
export interface ShellLine {
  key: string;
  /** UTC-tijdstip uit de kern. */
  at: string;
  text: string;
}

/** B234: één regel in het register van al het gereedschap. */
export interface ToolEntry {
  id: string;
  source: "agents" | "ai_koppeling" | "connector" | "aria";
  name: string;
  description: string;
  risk: "laag" | "midden" | "hoog";
  external_write: boolean;
  permission: string;
  available: boolean;
  verification: string;
}
/** Neural FastPath fase 1 (`resourcemonitor.rs`). Leeg (null) = niet te meten, nooit 0. */
export interface ResourceMonitor {
  ram_totaal_mb: number | null;
  ram_vrij_mb: number | null;
  cpu_pct: number | null;
  gpu: { status: "gezond" | "uitgevallen" | "geen" | "onbekend"; naam: string | null; vram_totaal_mb: number | null; vram_vrij_mb: number | null; belasting_pct: number | null; uitleg: string };
  modellen: { name: string; size_mb: number; vram_mb: number; expires_at: string }[] | null;
  cache_bytes: number;
  /** Antwoordcache en sessieoverzichten op de schijf (fase 2). */
  opslag: { antwoorden: number; treffers: number; sessies: number; bytes: number };
  /** Wat FastPath opleverde sinds ARNET startte; `null` = nog niet gemeten. */
  cijfers: { vaste_antwoorden: number; cache_raak: number; cache_mis: number; herkennen_us: number | null; sessie_us: number | null; klaargezet: number; klaar_gebruikt: number };
  inferentie_actief: number;
  achtergrond_bezig: number;
  achtergrond_wachtrij: number;
  niveau: "normaal" | "voorzichtig" | "geen_voorspelling" | "opruimen" | "nood" | null;
  melding: string;
  bescherming: boolean;
  alleen_processor: boolean;
  drempels_mb: [number, number, number, number];
  laatste_antwoord: { model: string; laden_ms: number; prompt_tokens: number; prompt_ms: number; schrijf_tokens: number; schrijven_ms: number; eerste_token_ms: number | null } | null;
}
/** Neural FastPath fase 2 (`fastpath.rs`): wat ARIA het laatst vond. Nooit bevestigingen, goedkeuringen of formulieren. */
export interface SessieVerwijzingen {
  bestanden: AriaFoundFile[];
  links: { text: string; url: string }[];
  gebruikt: string | null;
}
export interface SessieOverzicht {
  gesprek: number;
  laatste_bericht: number;
  eerste_vraag: string;
  laatste_vragen: string[];
  laatste_antwoord: string;
  besluiten: { bericht: number; tekst: string }[];
  open_werk: { id: number; titel: string; agent: string; stand: string }[];
  verwijzingen: SessieVerwijzingen;
}
/** B230: echte duur per gereedschap (laatste 200 keer), in milliseconden. */
export interface ToolLatency {
  tool: string;
  count: number;
  p50_ms: number;
  p95_ms: number;
  failed: number;
}
/** Brain Core fase 5: welk AI-model hoeveel stappen van een opdracht deed. */
export interface WorkOverviewModel {
  aanbieder: string;
  model: string;
  stappen: number;
}

/** Brain Core fase 5: het overzicht van een hele opdracht (hoofdopdracht met al haar stappen). */
export interface WorkOverview {
  id: number;
  titel: string;
  status: WorkState;
  afgerond: boolean;
  /** Hoofdopdracht plus stappen. */
  opdrachten: number;
  gestart: string;
  bijgewerkt: string;
  /** Van start tot laatste wijziging, in seconden (inclusief wachten op goedkeuring); null = onbekend. */
  doorlooptijd_s: number | null;
  /** Gemeten werktijd van AI en gereedschap samen. */
  werktijd_ms: number;
  input_tokens: number;
  output_tokens: number;
  /** Duizendsten van een cent; null = minstens één AI-aanroep zonder bekende prijs (nooit als 0 tonen). */
  kosten_millicents: number | null;
  modellen: WorkOverviewModel[];
  stappen: number;
  mislukte_stappen: number;
}

export interface WorkStep {
  id: number;
  at: string;
  kind: string;
  tool: string | null;
  input: string | null;
  output: string;
  ok: boolean;
  /** Leerlogboek (B287): aanbieder en model waarvan het antwoord tot deze stap leidde; leeg = geen of onbekend. */
  provider: string;
  model: string;
}

/** Een opgeschoonde bijdrage in de lokale lijst van de leerbank (B290, arnet-core/leerbank.rs). */
export interface LeerbankBijdrage {
  id: number;
  work_id: number;
  /** "voorbeeld" (vraag, stappen en resultaat) of "vraag" (alleen de vraag). */
  soort: string;
  /** "klaar", "verstuurd", "weggehouden" (door de gebruiker) of "afgekeurd" (door het filter). */
  status: string;
  reden: string;
  inhoud: Record<string, unknown> | null;
  created_at: string;
  /** Wanneer de bijdrage bij de leerbank is aangekomen (alleen bij "verstuurd"). */
  verstuurd_op: string | null;
  /** Waarom de laatste poging mislukte (leeg = geen fout). */
  laatste_fout: string;
  /** Een poging tot versturen met onzekere uitkomst: opnieuw versturen kan veilig. */
  onzeker: boolean;
}

export interface LeerbankOverzicht {
  aan: boolean;
  /** Versturen bestaat (B291), alleen met de hand per bijdrage. */
  versturen_bestaat: boolean;
  bijdragen: LeerbankBijdrage[];
}

/** Het oordeel van de gebruiker over een afgeronde hoofdopdracht (B287): 1 = goed, -1 = niet goed. */
export interface WorkRating {
  rating: number;
  feedback: string;
  at: string;
}

/** AI-codeerhulp (B180, arnet-core/codeerhulp.rs). */
export interface CodeerHulp {
  id: string;
  naam: string;
  wat: string;
  licentie: string;
  soort: "terminal" | "extensie" | "handleiding";
  geinstalleerd: boolean;
  detail: string;
  kan_installeren: boolean;
  nodig: string;
  opdracht: string;
}

/** Ontwikkelactiviteit (B167, arnet-core/ontwikkeling.rs): alleen echte gegevens. */
export type DevSoort = "onderzoek" | "repository" | "download" | "analyse" | "wijziging" | "voorstel" | "test" | "vaardigheid" | "akkoord" | "fout";

export interface DevStap {
  item_id: number;
  titel: string;
  agent: string;
  tool: string;
  soort: DevSoort;
  wat: string;
  ok: boolean;
  herstel: boolean;
  uitkomst: string;
  at: string;
}

export interface DevActivity {
  stappen: DevStap[];
  actief: { id: number; titel: string; agent: string; state: string; laatste: string }[];
  werkkopieen: string[];
  downloads: { project: string; repo: string; licentie: string; opgehaald: string }[];
  vaardigheden: { naam: string; versie: number; status: string; uitslag: string }[];
  wacht_op_akkoord: number;
  /** Lopende downloads met voortgang (B182); totaal 0 = onbekend. */
  downloads_bezig: { repo: string; ontvangen: number; totaal: number; sinds: string }[];
}

/** Command Workspace (B92): echte dashboardcijfers; null = niet gekoppeld of geen vergelijking. */
export interface DashboardKpis {
  shop_linked: boolean;
  currency: string | null;
  last_shop_sync: string | null;
  revenue_30d: number | null;
  orders_30d: number | null;
  revenue_prev_30d: number | null;
  orders_prev_30d: number | null;
  revenue_series: { day: string; cents: number }[];
  analytics_linked: boolean;
  conversion_pct: number | null;
  conversion_period: string | null;
  automations_active: number;
  automations_total: number;
  /** AI-kosten deze maand in eurocent; null = onbekend (nooit €0 tonen). */
  ai_cents_month: number | null;
  /** Maandgrens voor alle agents samen; null = geen grens. */
  ai_budget_month: number | null;
}

/** "Mijn Taken" (B92): eigen takenlijst van de gebruiker. */
export interface Todo {
  id: number;
  title: string;
  due: string | null;
  done_at: string | null;
  created_at: string;
}

export interface FileEntry {
  path: string;
  name: string;
  folder: string;
  size: number;
  modified: string;
}

export interface FilesOverview {
  root: string;
  exists: boolean;
  files: FileEntry[];
  more: boolean;
}

export interface WorkspaceInfo {
  id: string;
  name: string;
  kinds: string[];
  created_at: string;
}

export interface WorkspaceOverview {
  /** De workspace waarmee de app nu werkt. */
  current: string;
  /** Gekozen voor de volgende start (anders dan current = herstart nodig). */
  chosen: string;
  items: WorkspaceInfo[];
}

/** Achtergrondwerking (B91): beide standaard uit. */
export interface BackgroundChoices {
  doorwerken: boolean;
  starten_bij_inloggen: boolean;
}

export interface BackgroundStatus {
  /** "app" (in dit venster), "dienst" (aparte achtergronddienst) of "geen". */
  runtime: "app" | "dienst" | "geen";
  noodstop: boolean;
  keuzes: BackgroundChoices;
  last_gap_from: string | null;
  last_gap_to: string | null;
  /** Uitleg in gewone taal: wanneer automatiseringen wel en niet draaien. */
  uitleg: string;
}

/** Planner (B89): een terugkerende of geplande taak voor één agent. */
export type ScheduleKind = "eenmalig" | "dagelijks" | "werkdagen" | "wekelijks" | "maandelijks";
export type CatchUp = "overslaan" | "een_keer" | "beperkt";
export type RunState = "gepland" | "bezig" | "wacht_op_goedkeuring" | "geblokkeerd" | "geslaagd" | "mislukt" | "onzeker" | "overgeslagen" | "geannuleerd";

export interface Schedule {
  kind: ScheduleKind;
  /** "08:00" */
  time: string;
  /** Wekelijks: 1 (ma) t/m 7 (zo). */
  days: number[];
  day_of_month: number;
  /** Eenmalig: "2026-11-10". */
  date: string;
}

export interface NewAutomation {
  title: string;
  instruction: string;
  agent_id: string;
  schedule: Schedule;
  timezone: string;
  catch_up: CatchUp;
  /** Kostenlimiet per uitvoering in eurocent; null = alleen de budgetten van de agent. */
  max_cost_cents: number | null;
  /** B409: wat er met het resultaat gebeurt. Leeg/ontbrekend = alleen bewaren bij Taken. */
  concept?: ConceptKeuze;
}

/** B409: een automatisering kan haar resultaat als mail klaarzetten bij Goedkeuringen (nooit vanzelf versturen). */
export interface ConceptKeuze {
  /** "" = bewaren bij Taken; "mail" = als mail klaarzetten bij Goedkeuringen. */
  soort: "" | "mail";
  /** Vaste ontvanger. */
  aan: string;
  /** "google" (Gmail) of "microsoft" (Outlook); leeg als soort leeg is. */
  app: "" | "google" | "microsoft";
}

/** Begin van de titel van een conceptkaart van een routine (B409); Goedkeuringen bundelt deze kaarten. */
export const CONCEPT_TITEL = "Concept van routine";

export interface AutomationRun {
  id: number;
  automation_id: number;
  scheduled_for: string;
  state: RunState;
  work_id: number | null;
  result: string;
  error: string;
  /** null = onbekend (betaalde AI zonder prijs), nooit als €0 tonen. */
  cost_cents: number | null;
  started_at: string | null;
  finished_at: string | null;
  /** B409: de klaargezette conceptkaart (actie bij Goedkeuringen); 0 = lukte niet. */
  concept_action_id?: number | null;
  /** B409: wat er met het concept gebeurde, in gewone taal. */
  concept_note?: string;
}

export interface Automation extends NewAutomation {
  id: number;
  agent_name: string;
  status: "actief" | "gepauzeerd" | "geblokkeerd";
  blocked_reason: string;
  /** Volgende uitvoering (UTC) of null als er geen meer komt. */
  next_run_at: string | null;
  last_run: AutomationRun | null;
  /** "Iedere werkdag om 08:00 (Europe/Amsterdam)" */
  description: string;
}

/** B341: voorstel van ARIA om een echt terugkerende afgeronde opdracht om te zetten in een automatisering. */
export interface WorkflowSuggestion {
  key: string;
  title: string;
  instruction: string;
  agent_id: string;
  agent_name: string;
  count: number;
  window_days: number;
  reason: string;
  schedule: Schedule;
  schedule_label: string;
  last_run_at: string;
}

export interface NewWork {
  agent_id: string;
  title: string;
  description: string;
  required_outputs: string;
  acceptance_criteria: string;
  priority: number;
}

export interface WorkTool {
  id: string;
  category: string;
  op: string;
  description: string;
}

/** Geheugen (B62): kennis per agent of gedeeld; agent-voorstellen tellen pas na goedkeuring. */
export type MemoryKind = "feit" | "les" | "voorkeur" | "project";

export interface Memory {
  id: number;
  agent_id: string | null;
  kind: MemoryKind;
  project: string;
  title: string;
  content: string;
  source: string;
  approved: boolean;
  created_by: string;
  created_at: string;
  updated_at: string;
  /** Alleen bij een regel die verandert (belasting, wetgeving, platformbeleid, advertentieregels): de dag
   * (JJJJ-MM-DD) waarop de officiële bron voor het laatst is nagekeken. Leeg = gewone kennis. */
  checked_at?: string | null;
  /** Einddatum (fase C): de laatste lokale dag (JJJJ-MM-DD) waarop deze herinnering geldt. Leeg = geen einddatum. */
  geldig_tot?: string | null;
  /** Na de einddatum: niet meer gebruikt door ARIA en de agents; in Geheugen "verlopen" (kern: `geheugen::is_verlopen`). */
  verlopen?: boolean;
  /** Fase D: welke agents deze herinnering meekregen naar hun taalmodel (`geheugen::Gebruik`). Ontbreekt = niet opgehaald;
   * lege lijst = nog door geen enkele agent gebruikt. */
  gebruik?: MemoryGebruik[];
  /** Review M2: voor herinneringen van vóór de telling (SCHEMA_V94): sinds wanneer er geteld wordt. */
  gebruik_sinds?: string | null;
}

/** Fase D: één agent die een herinnering gebruikte: hoe vaak en wanneer laatst (UTC). */
export interface MemoryGebruik {
  agent_id: string;
  naam: string;
  aantal: number;
  laatst_gebruikt: string;
}

export interface NewMemory {
  agent_id: string | null;
  kind: MemoryKind;
  project: string;
  title: string;
  content: string;
  source: string;
  /** Gevuld = dit is een regel die verandert; dan is de bron een https-adres. */
  checked_at?: string | null;
  /** Optionele einddatum ("geldig tot", JJJJ-MM-DD); niet vóór vandaag, behalve de datum die er al stond. */
  geldig_tot?: string | null;
}

/** Evaluaties (B62): vaste testvragen per agent om instellingen eerlijk te vergelijken. */
export type EvalMethod = "bevat" | "ai-oordeel";

/** Fase A (agentbenchmark): alleen een antwoord, of een echte werkstroom met lees-gereedschap.
 *  Fase B: "kennis" meet of ARNET bij de vraag de juiste kennis terugvindt (zonder AI). */
export type EvalMode = "antwoord" | "werkstroom" | "kennis";

export interface EvalCase {
  id: number;
  agent_id: string;
  name: string;
  prompt: string;
  expected: string;
  method: EvalMethod;
  created_at: string;
  mode: EvalMode;
  /** Werkstroom: gereedschap dat met succes gebruikt moet worden (komma's), leeg = vrij. */
  tools: string;
}

export interface EvalRun {
  id: number;
  agent_id: string;
  config_label: string;
  started_at: string;
  finished_at: string | null;
  cases: number;
  passed: number;
  score: number;
  tokens: number;
  millis: number;
  cost_cents: number | null;
  note: string;
  /** "alles", of "antwoorden" (concept of vergelijking door de verbeterlus: zonder werkstroomgevallen). */
  scope: "alles" | "antwoorden";
  /** Id's van de gedraaide testgevallen; achteruitgang vergelijkt alleen dezelfde set. */
  case_set: string;
}

/** Eén stap uit het spoor van een werkstroomgeval. */
export interface EvalSpoorStap {
  soort: string;
  gereedschap: string | null;
  ok: boolean;
  uitkomst: string;
  model: string;
}

export interface EvalResult {
  case_id: number;
  case_name: string;
  output: string;
  passed: boolean;
  reason: string;
  tokens: number;
  millis: number;
  /** Alleen bij een werkstroomgeval: wat de agent stap voor stap deed. */
  spoor: EvalSpoorStap[];
}

export interface EvalOverview {
  cases: EvalCase[];
  runs: EvalRun[];
  regression: string | null;
}

/** B427: team-overzicht van evaluatiescores en achteruitgangen per agent (alleen lezen). */
export interface AgentEvalSummary {
  agent_id: string;
  agent_name: string;
  total_cases: number;
  answer_cases: number;
  workflow_cases: number;
  knowledge_cases: number;
  runs_count: number;
  latest_run_id: number | null;
  latest_score: number | null;
  latest_config: string | null;
  latest_at: string | null;
  best_score: number | null;
  regression: string | null;
}

/** B427: één testgeval vergeleken tussen opgeslagen model en alternatief model. */
export interface ModelCompareCase {
  case_id: number;
  case_name: string;
  mode: string;
  baseline_passed: boolean;
  candidate_passed: boolean;
  baseline_reason: string;
  candidate_reason: string;
  baseline_ms: number;
  candidate_ms: number;
  changed: boolean;
}

/** B427: eerlijke A/B-vergelijking van twee modellen op dezelfde testgevallen (zonder opgeslagen instellingen te wijzigen). */
export interface ModelCompareReport {
  agent_id: string;
  agent_name: string;
  baseline_label: string;
  candidate_label: string;
  baseline_run: EvalRun;
  candidate_run: EvalRun;
  score_delta: number;
  duration_delta_ms: number;
  tokens_delta: number;
  cases: ModelCompareCase[];
}

/** Verbeterlus (B63): betere instructies voorstellen, testen, activeren of terugdraaien. */
export type ImprovementStatus = "voorgesteld" | "aanbevolen" | "afgewezen" | "geactiveerd" | "teruggedraaid";
export type ImprovePolicy = "uit" | "voorstellen" | "automatisch";

export interface Improvement {
  id: number;
  agent_id: string;
  base_version: number;
  candidate: { role: string; goals: string; style: string };
  reason: string;
  learned_from: string[];
  status: ImprovementStatus;
  score_before: number | null;
  score_after: number | null;
  activated_version: number | null;
  activated_by: string | null;
  activated_at: string | null;
  note: string;
  created_at: string;
  updated_at: string;
}

export interface ImproveOverview {
  items: Improvement[];
  policy: ImprovePolicy;
  modes: { id: ImprovePolicy; label: string }[];
  failures: string[];
}

/** Creative Studio (B65): lokaal afbeeldingen en video's maken. */
export interface CreativeGpu {
  name: string;
  vendor: string;
  vram_mb: number | null;
}

export interface CreativeHardware {
  os: string;
  arch: string;
  gpus: CreativeGpu[];
  ram_mb: number | null;
  free_disk_mb: number | null;
  unified_memory: boolean;
}

export type CreativeTier = "processor" | "laag" | "midden" | "hoog";

export interface CreativePreset {
  width: number;
  height: number;
  steps: number;
  frames: number;
}

export interface CreativeModelFile {
  role: string;
  file: string;
  url: string;
  size: number;
  sha256: string;
}

export interface CreativeModel {
  id: string;
  name: string;
  kind: "afbeelding" | "video" | "opschalen";
  description: string;
  license: string;
  commercial: boolean;
  license_note: string;
  min_vram_mb: number;
  cpu_ok: boolean;
  caps: string[];
  cfg_scale: number;
  sampler: string | null;
  flow_shift: number | null;
  fps: number;
  low: CreativePreset;
  medium: CreativePreset;
  high: CreativePreset;
  files: CreativeModelFile[];
}

export interface CreativeModelStatus {
  model: CreativeModel;
  installed: boolean;
  missing_bytes: number;
  total_bytes: number;
  fits: boolean;
  fit_note: string;
}

export interface CreativeEngine {
  version: string;
  variant: string;
  cli: string;
  installed_at: string;
}

export interface CreativeChoice {
  id: string;
  label: string;
}

export interface CreativeOverview {
  hardware: CreativeHardware;
  tier: CreativeTier;
  variant: string;
  engine: CreativeEngine | null;
  engine_license: string;
  models: CreativeModelStatus[];
  models_dir: string;
  output_dir: string;
  styles: CreativeChoice[];
  camera: CreativeChoice[];
  motion: CreativeChoice[];
  montage: CreativeChoice[];
}

export interface CreativeParams {
  prompt: string;
  negative: string;
  preset: "laag" | "midden" | "hoog";
  width: number | null;
  height: number | null;
  steps: number | null;
  cfg_scale: number | null;
  seed: number | null;
  count: number;
  style: string;
  init_image: string | null;
  strength: number | null;
  mask: string | null;
  frames: number | null;
  camera: string;
  motion: string;
}

export type CreativeJobKind = "afbeelding" | "video" | "opschalen" | "montage" | "motor" | "model";
export type CreativeJobState = "wachtrij" | "bezig" | "klaar" | "mislukt" | "geannuleerd";

export interface CreativeJob {
  id: number;
  project_id: number | null;
  scene_id: number | null;
  kind: CreativeJobKind;
  model_id: string;
  params: Record<string, unknown>;
  state: CreativeJobState;
  progress: number;
  message: string;
  outputs: string[];
  created_by: string;
  created_at: string;
  started_at: string | null;
  finished_at: string | null;
  seconds: number | null;
}

export interface CreativeAsset {
  path: string;
  kind: "afbeelding" | "video";
  job_id: number;
  project_id: number | null;
  prompt: string;
  model_id: string;
  created_at: string;
  exists: boolean;
}

export interface CreativeProject {
  id: number;
  name: string;
  brief: string;
  created_at: string;
  updated_at: string;
}

export interface CreativeScene {
  id: number;
  project_id: number;
  position: number;
  title: string;
  prompt: string;
  camera: string;
  seconds: number;
  image_path: string | null;
  video_path: string | null;
  notes: string;
}

export interface CreativeMontage {
  action: string;
  inputs: string[];
  start: number;
  end: number;
  width: number;
  height: number;
  fps: number;
  audio: string | null;
  title: string;
}

export interface CreativePublication {
  titels: string[];
  beschrijving: string;
  hashtags: string[];
}

// ---- Kant-en-klare taken (B69) ----

export interface QuickField {
  id: string;
  label: string;
  placeholder: string;
  long: boolean;
  required: boolean;
}

export interface QuickTask {
  id: string;
  agent_id: string;
  title: string;
  description: string;
  fields: QuickField[];
  benchmark: boolean;
  uses_data: boolean;
}

export interface QuickResult {
  task_id: string;
  agent_id: string;
  title: string;
  text: string;
  task_ref: number;
}

export interface OllamaModel {
  name: string;
  size_mb: number;
  modified: string;
  parameters: string;
  quantization: string;
}
export interface OllamaStatus {
  running: boolean;
  version: string | null;
  models: OllamaModel[];
  loaded: { name: string; size_mb: number; vram_mb: number; expires_at: string }[];
  message: string;
}
export interface ModelRecommendation {
  name: string;
  description: string;
  approx_mb: number;
  needs_mb: number;
  fit: "aanrader" | "past" | "zwaar" | "te_groot";
  installed: boolean;
}
export interface Billing {
  mode: "gratis" | "gemengd" | "betaald";
  default_provider: string;
  paid: { agent: string; provider: string; role: string }[];
  explanation: string;
}
/** GGUF integrity was checked during import; generation rechecks its hash. */
export interface ArnetLlmRuntimeInfo {
  installed: boolean;
  supported: boolean;
  release: string;
  platform: string;
  archive_name: string;
  archive_sha256: string;
  binary_sha256: string | null;
  message: string;
}
export interface ArnetLlmAdvice {
  name: string;
  required_mb: number;
  usable_mb: number | null;
  fit: "recommended" | "fits" | "heavy" | "too_large" | "unknown";
  can_preview: boolean;
  reason: string;
}
export interface ArnetLlmPlan {
  hardware: CreativeHardware;
  runtime: ArnetLlmRuntimeInfo;
  engine_mode: string;
  notes: string;
  models: ArnetLlmAdvice[];
}
/** Vaste catalogus gratis modellen (B76): vaste versie, grootte en SHA-256. */
export interface ArnetLlmCatalogEntry {
  id: string;
  name: string;
  summary: string;
  file: string;
  url: string;
  size: number;
  sha256: string;
  license: string;
  license_url: string;
  installed: boolean;
  advice: ArnetLlmAdvice;
  can_download: boolean;
}
export interface ArnetLlmCatalogProgress {
  id: string;
  done: number;
  total: number;
  running: boolean;
  error: string | null;
}
/** Gemeten op deze computer voor één run; null = niet gemeten (nooit 0). */
export interface ArnetLlmMetrics {
  total_ms: number;
  first_output_ms: number | null;
  prompt_tokens_per_s: number | null;
  generation_tokens_per_s: number | null;
  peak_memory_mb: number | null;
}
export interface ArnetLlmPreview {
  model: string;
  text: string;
  elapsed_ms: number;
  estimated_memory_mb: number;
  engine_mode: string;
  /** Ontbreekt bij een oudere kern. */
  metrics?: ArnetLlmMetrics;
}
export interface ArnetLlmModel {
  name: string;
  sha256: string;
  size_bytes: number;
  registered_at: string;
  verified_at_import: boolean;
  license_acknowledged: boolean;
}
export interface AiConnectOverview {
  billing: Billing;
  ollama: OllamaStatus;
  hardware: CreativeHardware;
  recommendations: ModelRecommendation[];
  /** B253: waarschuwing over de snelheid zonder videokaart (null = niets te melden). */
  speed_note?: string | null;
  /** B346: ARNET's eigen model (proefversie), toe te voegen uit een bestand. */
  dunky?: EigenModel;
}
/** B346: een ARNET-model dat als los bestand komt (niet uit de Ollama-bibliotheek). */
export interface EigenModel {
  naam: string;
  bestand: string;
  sha256: string;
  bytes: number;
  uitleg: string;
  /** Waar het bestand te downloaden is. */
  download: string;
}
export interface PullProgress {
  name: string;
  status: string;
  completed: number;
  total: number;
  done: boolean;
  error: string | null;
}
export interface Benchmark {
  model: string;
  tokens_per_second: number;
  load_seconds: number;
  total_seconds: number;
  answer: string;
}

// ---- ARNET Browser (B72) ----
export interface BrowserTab {
  label: string;
  url: string;
  title: string;
  private: boolean;
  profile: string;
  /** De pagina laadt nog: `url` kan dan nog het gevraagde adres zijn, niet waar de site uitkomt. */
  loading?: boolean;
}
/** Download uit de ARNET Browser (voortgang in Activiteit). `total` 0 = grootte onbekend. */
export interface BrowserDownload {
  id: number;
  url: string;
  name: string;
  path: string;
  received: number;
  total: number;
  state: "bezig" | "klaar" | "mislukt";
  started_at: string;
}
/** Plek van het ingebouwde tabblad in het venster (CSS-pixels). */
export interface EmbedBounds {
  x: number;
  y: number;
  width: number;
  height: number;
}
export interface Bookmark {
  id: number;
  title: string;
  url: string;
  created_at: string;
}
export interface Visit {
  id: number;
  url: string;
  title: string;
  visited_at: string;
}
export interface BrowserWorkspace {
  id: string;
  name: string;
  urls: string[];
  agent_id: string;
  builtin: boolean;
}
export interface PageAnswer {
  agent: string;
  text: string;
  note: string;
}

/** Instelling voor één AI-app op deze computer (B120, uit de kern `mcp_clients`). */
export interface McpClient {
  id: string;
  name: string;
  /** "json", "toml" of "opdracht" */
  kind: string;
  place: string;
  steps: string[];
  text: string;
}

export interface McpInfo {
  exe: string;
  config: string;
  clients: McpClient[];
}

/** Online koppeling via Tailscale Funnel (B121, kern `tunnel`). */
export interface TunnelStatus {
  installed: boolean;
  running: boolean;
  url: string;
  online: boolean;
  message: string;
  action_url: string;
}

/** Inlogverzoek van een AI-app dat op Toestaan wacht (B121). */
export interface McpPending {
  id: string;
  client_name: string;
  redirect_host: string;
  match_code: string;
  created_at: string;
}

/** Gekoppelde AI-app (online, B121). */
export interface McpOAuthClient {
  id: string;
  name: string;
  redirect_hosts: string[];
  created_at: string;
  approved_at: string | null;
  last_used_at: string | null;
}

/** Uitkomst van "Test verbinding" (B120). */
export interface McpSelfTest {
  ok: boolean;
  protocol: string;
  tools: string[];
  message: string;
}

// ---- App-koppelingen (B71) ----
export type AppId = "google" | "microsoft" | "meta" | "notion" | "webhook" | "shopify" | "bol" | "woo" | "amazon";
export interface AppAccount {
  app: AppId;
  account: string;
  detail: string;
  connected_at: string;
}
export interface AppAction {
  id: number;
  app: AppId;
  kind: string;
  title: string;
  payload: Record<string, unknown>;
  status: "wacht_op_goedkeuring" | "bezig" | "gedaan" | "mislukt" | "onzeker" | "afgewezen" | "wacht_op_recht";
  due_at: string | null;
  result: string | null;
  error: string | null;
  approval_id: number;
  task_id: number;
  created_at: string;
  updated_at: string;
}
export interface AppWebhook {
  slot: number;
  name: string;
  host: string;
  created_at: string;
}
export interface AppsOverview {
  accounts: AppAccount[];
  actions: AppAction[];
  webhooks: AppWebhook[];
  instagram: string | null;
}
export interface MailItem {
  app: AppId;
  id: string;
  thread: string;
  from: string;
  from_address: string;
  subject: string;
  date: string;
  snippet: string;
}
export interface EventItem {
  app: AppId;
  id: string;
  title: string;
  start: string;
  end: string;
  location: string;
  all_day: boolean;
}
export interface FileItem {
  app: AppId;
  id: string;
  name: string;
  mime: string;
  modified: string;
  size: number | null;
}
export interface NotionPage {
  id: string;
  title: string;
  url: string;
  edited: string;
}
export interface Listed<T> {
  items: T[];
  warnings: string[];
}

// ---- Bronnen zoeken (K7) ----
export type ResearchOrigin = "openalex" | "crossref" | "arxiv";
/** ARNET Brain V61: publiek doorzoekbare, read-only kennis.
 * Geen privégeheugen en geen impliciete claim van onafhankelijke feitencontrole. */
export interface PublicKnowledgeHit {
  id: string;
  topic: string;
  title: string;
  category: "rekenen" | "natuur" | "biologie" | "technologie" | "ecommerce" | "administratie" | "marketing" | "openbaar";
  explanation: string;
  origin: "bundled-starter" | "signed-public-cache";
  source_url: string | null;
  license: string | null;
  reviewed_at: string | null;
  release_id: string | null;
  revision: number | null;
}

/** V65: immutable public study question, never personal knowledge or AI-generated. */
export interface PublicPracticeQuestion {
  id: string;
  topic: string;
  category: "rekenen" | "natuur" | "biologie" | "technologie" | "ecommerce" | "administratie" | "marketing";
  question: string;
  options: [string, string, string];
  correct_index: number;
  explanation: string;
  origin: "bundled-starter";
}

export interface ResearchSource {
  origin: ResearchOrigin;
  title: string;
  authors: string[];
  year: number | null;
  doi: string;
  url: string;
  venue: string;
  summary: string;
  open_access: boolean;
}
export interface ResearchResult {
  sources: ResearchSource[];
  /** Bronnen die niet meededen, met de reden. */
  warnings: string[];
}
export interface ResearchAnswer {
  text: string;
  cited: number[];
  /** Verwijzingen naar bronnen die niet bestaan. */
  unknown_refs: number[];
}
export interface FlashCard {
  front: string;
  back: string;
}

// ---- Contentkalender (B69) ----
export interface ContentPost {
  id: number;
  /** Maandag van de week, JJJJ-MM-DD. */
  week: string;
  channel: string;
  /** 1 = maandag … 7 = zondag. */
  day: number;
  topic: string;
  text: string;
  hashtags: string[];
  image_idea: string;
  /** "concept" of "gebruikt" (door de gebruiker zelf geplaatst; ARNET plaatst niets). */
  status: "concept" | "gebruikt";
  created_at: string;
  updated_at: string;
}

// ---- Learning Studio (B68) ----

export type LearnScope = "prive" | "gedeeld" | "organisatie";
export type LearnLessonStatus = "voorgesteld" | "goedgekeurd" | "afgewezen";

export interface LearnSource {
  id: number;
  kind: string;
  title: string;
  origin: string;
  scope: LearnScope;
  agents: string[];
  quality: number;
  quality_note: string;
  flagged: boolean;
  active: boolean;
  chars: number;
  chunks: number;
  embedded: number;
  analyzed: boolean;
  created_at: string;
  updated_at: string;
}

export interface LearnLesson {
  id: number;
  source_id: number;
  source_title: string;
  agent_id: string;
  title: string;
  content: string;
  kind: string;
  relevance: number;
  status: LearnLessonStatus;
  memory_id: number | null;
  improvement_id: number | null;
  created_at: string;
}

export interface LearnHit {
  source_id: number;
  source_title: string;
  origin: string;
  text: string;
  score: number;
}

export interface LearnStatus {
  enabled: boolean;
  embed_model: string;
  sources: number;
  chunks: number;
  embedded: number;
  lessons_waiting: number;
}

export interface LearnOverview {
  status: LearnStatus;
  sources: LearnSource[];
  lessons: LearnLesson[];
  kinds: { id: string; label: string }[];
  scopes: { id: LearnScope; label: string }[];
  default_embed_model: string;
}

/** kind: tekst, ervaring, bestand (pdf/docx/csv/xlsx/geluid), web of youtube. */
export interface NewLearnSource {
  kind: string;
  title: string;
  text: string;
  file: string;
  url: string;
  scope: LearnScope;
  agents: string[];
}

/** Weergave-voorkeuren (B73, eigen bestand naast de instellingen; zie arnet-core/weergave.rs). */
export type ThemeChoice = "donker" | "licht" | "systeem";
export type HomeBlock = "vandaag" | "agents" | "activiteit" | "snelstart" | "aanbevolen" | "bedrijf" | "systeem" | "browser";
/** Eigen keuzes in de aanpas-studio; "" of -1 = zoals het gekozen personage. */
export interface AvatarCustom {
  skin: string;
  hair: string;
  eye: string;
  cloth: string;
  accent: string;
  hair_style: "" | "short" | "long" | "curly" | "braids" | "bun" | "hijab";
  hair_variant: number;
  outfit: number;
  glasses: number;
  headphones: number;
  earrings: number;
  beard: number;
}
export type FontChoice = "inter" | "atkinson" | "lexend" | "jakarta" | "systeem";
export type ReadingSpaceChoice = "normaal" | "ruim";
export type ChatColorsChoice = "neon" | "contrast" | "rustig";

export interface Weergave {
  theme: ThemeChoice;
  density: "ruim" | "compact";
  /** Tekstgrootte in de hele app (B211); standaard "groot". */
  text_size: "normaal" | "groot" | "extra";
  /** Lettertype (B574, 100% lokaal/offline); standaard "inter". */
  font_family?: FontChoice;
  /** Regel- en alinea-afstand in chat en lange teksten (B574); standaard "ruim". */
  reading_space?: ReadingSpaceChoice;
  /** Kleurrollen in de chat met behoud van neongroen voor eigen tekst (B574); standaard "neon". */
  chat_colors?: ChatColorsChoice;
  sidebar_collapsed: boolean;
  /** Rechterbalk ingeklapt (B82). */
  rail_collapsed: boolean;
  pinned: string[];
  motion: boolean;
  /** Avataranimaties (B74) */
  avatar_motion: boolean;
  /** Avatar van ARIA uit de Avatar Collection; "" = het vaste portret. */
  aria_avatar?: string;
  /** Hoe ARIA getoond wordt (B228): "2d" vast portret, "2.5d" levend met diepte, "3d" personage; "" = zoals voorheen (3D als er een personage gekozen is). */
  aria_weergave?: "" | "2d" | "2.5d" | "3d";
  /** Kwaliteit van de 3D-weergave (B229); standaard automatisch. */
  visual_kwaliteit?: "auto" | "eco" | "balanced" | "ultra";
  /** Startscherm (Welcome Hub, B256) bij het openen; standaard aan. */
  startup_hub?: boolean;
  hidden_blocks: HomeBlock[];
  block_order: HomeBlock[];
  display_name: string;
  assistant_name: string;
  /** Spraak (B83): antwoord voorlezen na een gesproken vraag. */
  voice_reply: boolean;
  /** Gekozen stem ("" = automatisch in de taal van het antwoord). */
  voice_id: string;
  /** Spreektempo 0,5–2. */
  voice_speed: number;
  voice_lang: "auto" | "nl" | "en" | "ar";
  /** Uitleg over de microfoon gezien en bevestigd. */
  voice_mic_ok: boolean;
  /** Onderbreken met je stem (B183): microfoon luistert ook terwijl ARIA spreekt. Standaard uit. */
  voice_barge_in?: boolean;
  /** Meeschrijven met Kroko NL (B375): tussentekst tijdens het praten. Standaard uit. */
  voice_live_kroko?: boolean;
  /** Eigen stem en tempo per agent (sleutel = agent-id of "aria"). */
  voice_profiles: Record<string, VoiceProfile>;
  /** Voice Library (B178). */
  voice_library: Record<string, LibraryVoice>;
  voice_default: string;
  /** Aanpas-studio (B109): eigen uiterlijk per agent-id of "aria", bovenop het gekozen personage. */
  avatar_custom?: Record<string, AvatarCustom>;
  /** Teams fase C (B100): taal van de interface ("" = nog niet gekozen; dan Nederlands). */
  ui_language: "" | UiLang;
  /** Voorkeurstaal voor gesprekken ("" = gelijk aan de interface). */
  chat_language: "" | UiLang;
  /** Taal van zakelijke content ("" = gelijk aan de interface). */
  content_language: "" | UiLang;
  /** IANA-tijdzone ("" = die van de computer). */
  timezone: string;
}

export type UiLang = "nl" | "en" | "ar";

/** Aanmeldmethoden die het Supabase-project echt aanbiedt (B100). */
export interface AuthOptions {
  configured: boolean;
  email: boolean;
  signup: boolean;
  providers: ("apple" | "google" | "github")[];
  message: string | null;
}

export interface SignUpResult {
  needs_confirmation: boolean;
  status: AccountStatus;
}

/** Starttemplate voor het team (B87/B100). */
export interface TeamTemplate {
  id: string;
  name: string;
  role: string;
  in_team: number;
}

export interface AgentProfile {
  name: string;
  specialism: string;
  purpose: string;
  avatar: string;
  color: string;
  language: "" | UiLang;
  style: "" | "zakelijk" | "vriendelijk" | "kort";
}

export interface OpenWork {
  tasks: number;
  work: number;
  automations: number;
}

export interface TeamSlot {
  slot: string;
  template_id: string;
  profile: AgentProfile;
}

export type WorkspaceKind = "webshop" | "dienstverlening" | "marketing" | "content" | "software" | "onderzoek" | "persoonlijk" | "anders";
export type OnboardingGoal = "verkopen" | "klanten" | "marketing" | "content" | "administratie" | "software" | "onderzoek" | "planning";

export interface OnboardingDraft {
  step: number;
  company: string;
  about: string;
  aim: string;
  works: "" | "alleen" | "samen";
  time_sinks: string;
  kinds: WorkspaceKind[];
  goals: OnboardingGoal[];
  route: "" | "voorstel" | "startteam" | "zelf";
  preset: string;
  team: TeamSlot[];
  ai: "" | "lokaal" | "aanbieder" | "later";
  automations: string[];
  key: string;
  /** Werkwijze (B113): "" = niets wijzigen; voorzichtig = autonomie 1, gewoon = 2, zelfstandig = 3. */
  work_mode?: "" | "voorzichtig" | "gewoon" | "zelfstandig";
  /** Bij geld altijd eerst vragen (automatische limiet 0). null = niets wijzigen. */
  money_ask?: boolean | null;
  /** Meldingen: "" = niets wijzigen. */
  notify?: "" | "alles" | "belangrijk" | "geen";
  /** Stille uren [van, tot] (0–23). null = niets wijzigen. */
  quiet?: [number, number] | null;
}

export interface OnboardingState {
  draft: OnboardingDraft;
  finished: boolean;
  finished_at: string;
}

export interface TeamSuggestion {
  template_id: string;
  why: string;
}

export interface TeamPreset {
  id: string;
  templates: string[];
}

export interface AutomationIdea {
  id: string;
  title: string;
  instruction: string;
  template_id: string;
  schedule: Schedule;
  needs: string;
}

export interface OnboardingFinished {
  agents: Agent[];
  automations: Automation[];
  missing: string[];
  set_aside: string[];
}

export interface VoiceProfile {
  /** "" = de standaardstem. */
  voice_id: string;
  speed: number;
  /** Stemprofiel uit de Voice Library (B178); "" = de standaard. */
  library?: string;
}

/** Voice Library (B178): instellingen van één stemprofiel. */
export interface LibraryVoice {
  elevenlabs_voice_id: string;
  model: string;
  stability: number;
  similarity: number;
  style: number;
  local_voice: string;
}
/** Stem en instellingen voor één ElevenLabs-zin. */
export interface VoiceOpts {
  voice_id: string;
  model: string;
  stability: number | null;
  similarity: number | null;
  style: number | null;
}
export interface VoiceModelInfo {
  id: string;
  name: string;
  realtime: boolean;
  note: string;
  languages: string[];
}
export interface VoiceLibraryProfile {
  id: string;
  name: string;
  character: string;
  gender: string;
  model: string;
  design_prompt: string;
}
export interface VoiceRoute {
  provider: "elevenlabs" | "lokaal" | "geen";
  voice: string;
  model: string;
  reason: string;
}
export interface VoiceLibraryOverview {
  models: VoiceModelInfo[];
  profiles: { profile: VoiceLibraryProfile; design_prompt: string; settings: LibraryVoice; routes: [string, VoiceRoute][]; rights: string }[];
  elevenlabs_blocked: string | null;
  has_key: boolean;
  month_chars: number;
  max_chars: number;
  default_profile: string;
  local_engine: string;
  not_supported: string[];
}
export interface DesignPreview {
  generated_voice_id: string;
  audio_base64: string;
  media_type: string;
  duration_secs: number;
}

/** Spraak (B83): wat er op deze computer klaarstaat (arnet-core/spraak.rs). */
export interface VoiceInfo {
  id: string;
  label: string;
  lang: string;
  /** Downloadgrootte in bytes (0 = ingebouwd). */
  size: number;
  license: string;
  installed: boolean;
}
/** B224: echte voortgang van een lopende spraakdownload (bytes). */
export interface DownloadProgress {
  file: string;
  done: number;
  total: number;
}
export interface SpeechStatus {
  stt_program: boolean;
  stt_models: ModelStatus<"base" | "small" | "turbo" | "parakeet">[];
  stt_ready: boolean;
  tts_engine: "piper" | "macos" | "geen";
  tts_engine_installed: boolean;
  tts_engine_size: number;
  voices: VoiceInfo[];
  tts_ready: boolean;
  /** Spraakdetectie Silero VAD (B366); null waar Sherpa-ONNX niet bestaat. */
  vad?: ModelStatus<"vad"> | null;
  /** Meeschrijven met Kroko-ASR NL (B375, optioneel); null waar Sherpa-ONNX niet bestaat. */
  kroko?: ModelStatus<"kroko"> | null;
  /** Het meeschrijfprogramma arnet-kroko zit in deze versie van de app. */
  kroko_program?: boolean;
  /** Onderbreken op spraakdetectie kan (B377): arnet-vad, spraakdetectie en Sherpa-ONNX zijn er. */
  barge_vad?: boolean;
}


/** Alleen lokaal opgesteld, op feiten gecontroleerd conceptadvies. */
export interface LocalAdvice {
  hypothese: string;
  zekerheid: "laag" | "middel" | "hoog";
  bewijs: string[];
  alternatieven: string[];
  aanbevelingen: string[];
}

/** Assistent (B80): één gesprek, een team erachter. */
export interface AssistantConversation {
  id: number;
  /** "aria" of het id van één agent (B82). */
  agent_id: string;
  title: string;
  created_at: string;
  updated_at: string;
  /** Vastgepind bovenaan de sessielijst (B263). */
  pinned?: boolean;
  /** Gearchiveerd: niet in de gewone lijst, wel te zoeken (B263). */
  archived?: boolean;
  /** Eigen AI voor deze sessie (B263); leeg = het model van de agent. */
  model_provider?: string;
  model_name?: string;
  /** B420: lokale sessie: de werkmap op deze computer waar ARIA in deze sessie werkt (leeg = geen). */
  werkmap?: string;
}
export interface MessageSource {
  soort: string;
  label: string;
  detail: string;
}

export interface MessageSources {
  short_line: string;
  items: MessageSource[];
}

export interface AssistantMessage {
  id: number;
  role: "gebruiker" | "assistent";
  content: string;
  created_at: string;
  /** B399 (ARIA-feedback fase 5): bronregel + details bij cijfers en feiten; afwezig bij groeten/uitleg. */
  sources?: MessageSources | null;
  /** B402 (ARIA-feedback): welk AI-model dit antwoord schreef (afwezig bij vaste antwoorden zonder AI). */
  model_used?: string | null;
}
export interface AssistantTeamTask {
  work_id: number;
  /** Het assistentbericht waarin het werk is uitgezet. */
  message_id: number;
  agent_id: string;
  agent_name: string;
  title: string;
  state: string;
  /** 0 = nog niet gemeld, 1 = wachtstatus gemeld, 2 = eindresultaat in het gesprek geplaatst. */
  reported?: number;
}
/** Bijlage in een sessie (B263): ARNET bewaart alleen de gelezen tekst, nooit het bestand. */
export interface AssistantAttachment {
  id: number;
  /** Het bericht waarmee hij is gestuurd; leeg zolang hij alleen klaarstaat. */
  message_id: number | null;
  name: string;
  kind: string;
  chars: number;
  truncated: boolean;
  /** Zinnen die op een poging tot sturen lijken (gemeld, nooit uitgevoerd). */
  warnings?: string[];
}
/** Beeld dat het team vanuit een gesprek in de Studio maakt (B273): de echte stand van de Studio-opdracht. */
export interface AssistantImage {
  job_id: number;
  work_id: number;
  /** Het assistentbericht waarin het werk is uitgezet. */
  message_id: number;
  kind: string;
  prompt: string;
  /** wachtrij, bezig, klaar, mislukt of geannuleerd */
  state: string;
  /** 0–1 */
  progress: number;
  message: string;
  outputs: string[];
}
/** Bewaarde werkstappen en redenering bij één antwoord (B274); blijft na een herstart. */
export interface AssistantTurn {
  message_id: number;
  stages: { kind: string; detail: string; at: number }[];
  thinking: string;
  ms: number;
}
export interface AssistantView {
  conversation: AssistantConversation;
  messages: AssistantMessage[];
  team: AssistantTeamTask[];
  /** Bijlagen in deze sessie (B263): naam en soort, niet de tekst. */
  attachments?: AssistantAttachment[];
  /** Beelden die het team vanuit dit gesprek maakt (B273). */
  images?: AssistantImage[];
  /** Bewaarde werkstappen per antwoord (B274). */
  turns?: AssistantTurn[];
  /** Handeling uit de vaste lijst die de AI in deze beurt aanvroeg (opdrachtzin voor de ARIA-router). */
  action?: string | null;
  /** B382: voorgestelde wijziging in de lokale broncode (eerst diff, dan pas "Toepassen"). */
  code_wijziging?: { bestand: string; oud: string; nieuw: string; reden: string } | null;
  /** B404: voorgestelde terminalopdracht (eerst de exacte opdracht tonen, dan pas "Uitvoeren"). */
  terminal_opdracht?: { opdracht: string; map?: string | null; reden: string } | null;
  /** B420: in een lokale sessie: voorgestelde wijziging in de werkmap (eerst diff, dan pas "Toepassen"). */
  werkmap_wijziging?: { bestand: string; oud: string; nieuw: string; reden: string } | null;
  /** B513: een website bouwen of klonen (eerst tonen wat ARIA maakt, dan pas "Bevestigen"). */
  website?: WebsiteOpdracht | null;
}

/** B513: wat ARIA wil bouwen of klonen (`assistent::WebsiteOpdracht`). */
export interface WebsiteOpdracht {
  soort: "bouwen" | "klonen";
  naam: string;
  opdracht: string;
  url?: string | null;
  paginas?: number | null;
}

/** B513: wat er gemaakt is (`websitebouwer::WebsiteResultaat`). */
export interface WebsiteResultaat {
  map: string;
  start: string;
  bestanden: string[];
  melding: string;
  waarschuwingen: string[];
}

/** ARIA-acties (B102): vaste doelen uit de kern. */
export interface AriaFolder {
  id: string;
  name: string;
  aliases: string[];
  available: boolean;
}
export interface AriaDestination {
  id: string;
  name: string;
  aliases: string[];
  subs: { id: string; aliases: string[] }[];
}
export interface AriaTargets {
  folders: AriaFolder[];
  destinations: AriaDestination[];
  apps: { id: string; name: string; aliases: string[] }[];
  /** Geïnstalleerde programma's (B123); ARIA start ze alleen na "Toestaan". */
  installed?: { id: string; name: string; aliases: string[]; project?: string[] }[];
  /** Soorten bestanden die je bij naam kunt vragen (B124): [woord, extensies]. */
  file_kinds?: [string, string[]][];
  /** Het team (B126): [id, naam]. */
  agents?: [string, string][];
}
/** Uitkomst van een programma starten (B123). */
export interface AriaLaunchResult {
  /** "gestart" (gezien), "draaide_al", "doorgegeven" of "toestemming". */
  status: string;
  name: string;
  message: string;
}
/** B129: één bestand in een ARIA-bestandsactie. */
export interface AriaItem {
  source: string;
  target: string;
  /** "gekopieerd", "verplaatst", "hernoemd", "teruggezet", "overgeslagen" of "mislukt". */
  state: string;
  error: string;
}
/** B129 (v4): gestructureerd resultaat van een ARIA-actie, met taaknummer voor het logboek. */
export interface AriaActionReport {
  task_id: string;
  action: string;
  tool: string;
  /** "toegestaan", "bevestigen", "uit" of "noodstop". */
  permission: string;
  /** "klaar", "deels", "mislukt" of "niet_uitgevoerd". */
  state: string;
  verified: boolean;
  message: string;
  error: string;
  audit_ref: string;
  folder: string;
  items: AriaItem[];
}
export interface AriaCloseResult {
  /** "gesloten", "draait_nog", "draaide_niet", "toestemming" of "bevestigen". */
  status: string;
  name: string;
  message: string;
}
/** B131: wat ARIA van een webpagina las (openbare versie). */
export interface AriaPageRead {
  url: string;
  final_url: string;
  redirected_elsewhere: boolean;
  login_required: boolean;
  title: string;
  headings: string[];
  text: string;
  /** Veilige openbare links op de pagina (B245). */
  links?: { text: string; url: string }[];
  /** B407: meta-omschrijving van de pagina. */
  description?: string;
  /** B407: leesbare hoofdtekst zonder menu's ("# " koppen, "• " lijstjes). */
  content?: string;
  /** B407: tabellen op de pagina (rijen met cellen; de eerste rij is de kop). */
  tables?: string[][][];
  /** Zinnen die de pagina gebruikt om een AI te sturen: alleen gemeld, nooit uitgevoerd. */
  warnings: string[];
  note: string;
}

/** B245: hardware-detectie voor ARIA. */
export interface AriaHardwareReport {
  os: string;
  arch: string;
  cpu_name: string | null;
  cpu_cores: number;
  gpus: { name: string; vendor: string; vram_mb: number | null }[];
  ram_mb: number | null;
  free_disk_mb: number | null;
  unified_memory: boolean;
  usable_vram_mb: number | null;
  tier: "processor" | "laag" | "midden" | "hoog";
  summary: string;
}

/** B245: status van de lokale ArnetOS-broncode (software-awareness). */
export interface ArnetSourceStatus {
  found: boolean;
  root: string;
  version: string;
  branch: string;
  core_modules: number;
  ui_pages: number;
  dirty_files: number;
  summary: string;
  error: string;
}

/** B245: resultaat van een directe codewijziging in ArnetOS (met diff + automatische back-up). */
export interface ArnetCodeEditReport {
  task_id: string;
  path: string;
  permission: "toegestaan" | "bevestigen" | "noodstop" | "geblokkeerd" | string;
  state: "klaar" | "niet_uitgevoerd" | "mislukt" | string;
  verified: boolean;
  sensitive_warning: string;
  diff: string;
  backup_id: string;
  message: string;
  error: string;
}

export interface ArnetCodeBackup {
  backup_id: string;
  path: string;
  existed: boolean;
  reason: string;
  created_at: string;
}
/** B132: uitkomst van invullen of versturen in de ARNET Browser. */
export interface AriaFormResult {
  /** "ingevuld", "niet_gecontroleerd", "geweigerd", "niet_gevonden", "geen_velden", "bevestigen", "verstuurd" of "mislukt". */
  status: string;
  field: string;
  form: number;
  message: string;
  fields: string[];
}
/** B133: wat ARIA met een app kan, met de echte stand. */
/** B151: hoeveel kennis per agent; agent_id null = gedeeld. */
export interface MemoryCount {
  agent_id: string | null;
  naam: string;
  goedgekeurd: number;
  voorstellen: number;
}

/** B148/B248: AI-verbruik per model; kosten null = onbekende prijs (nooit 0); p50_ms null = niet gemeten. */
export interface AiModelUsage {
  provider: string;
  model: string;
  aanroepen: number;
  input_tokens: number;
  output_tokens: number;
  kosten_millicents: number | null;
  onbekende_kosten: number;
  agents: number;
  gemiddeld_tokens: number;
  p50_ms?: number | null;
}

/** B144: licenties en vermeldingen van derden, ingebakken in het programma. */
export interface Licenses {
  notices: string;
  openjarvis_license: string;
  inventaris: string;
  onderdelen: number | null;
}

/** ARNET Server-pakket (B176): zelf gehoste programma's in containers. */
export interface ServerService {
  id: string;
  name: string;
  purpose: string;
  license: string;
  url: string;
  download_mb: number;
  included: boolean;
  reason: string;
}
export interface ServerPackStatus {
  runtime: string;
  runtime_note: string;
  /** state: "niet_geinstalleerd", "gestopt", "start_op", "draait" of "onbekend". */
  services: { service: ServerService; state: string }[];
}

/** Universal Software Connector (B165): een MCP-server die de gebruiker toevoegt. */
export interface ConnectorTool {
  name: string;
  description: string;
  /** Zegt de server dat deze tool alleen leest (ARNET kan dat niet controleren). */
  read_only: boolean;
  /** "uit", "lezen" of "akkoord". */
  permission: string;
  input_schema: string;
}
export interface ConnectorServer {
  id: number;
  name: string;
  kind: "programma" | "https";
  command: string;
  args: string[];
  url: string;
  token_slot: number | null;
  last_checked_at: string | null;
  last_error: string | null;
  tools: ConnectorTool[];
}
export interface NewConnector {
  name: string;
  kind: "programma" | "https";
  command: string;
  args: string[];
  url: string;
  token_slot: number | null;
}

/** Task Commander (B164): een plan voor meerdere agents dat de gebruiker zelf goedkeurt en start. */
export interface CommanderStep {
  key: string;
  agent: string;
  title: string;
  description: string;
  criteria: string;
  /** Stappen die eerst klaar moeten zijn. */
  after: string[];
}
export interface CommanderPlan {
  goal: string;
  coordinator: string;
  steps: CommanderStep[];
}
/** Uitkomst van commanderPropose (B245): óf een plan om aan te passen en starten, óf een direct antwoord zonder AI. */
export interface CommanderProposal {
  plan?: CommanderPlan | null;
  answer?: string | null;
}
export interface CommanderStarted {
  root: WorkItem;
  steps: WorkItem[];
}
/** Skill Engine (B164): herbruikbare opdracht voor één agent met [velden]. */
export interface CommanderSkill {
  id: number;
  name: string;
  agent_id: string;
  instruction: string;
  criteria: string;
  uses: number;
  last_used_at: string | null;
  fields: string[];
}
/** Workflow Library (B164): ingebouwd ("ingebouwd:<naam>") of eigen (nummer). */
export interface CommanderWorkflow {
  id: string;
  name: string;
  description: string;
  plan: CommanderPlan;
  builtin: boolean;
  uses: number;
  fields: string[];
  available: boolean;
  missing: string[];
}

/** Softwareregister (B161): alle software die ARNET kent, met de echte stand (uit de kern). */
export interface SoftwareEntry {
  id: string;
  name: string;
  category: string;
  /** "koppeling", "webhook", "iso", "flathub" of "computer". */
  route: string;
  /** "verbonden", "sleutel_aanwezig", "niet_gekoppeld", "geblokkeerd", "uit", "webhook_klaar", "geen_webhook", "geinstalleerd" of "niet_gevonden". */
  status: string;
  detail: string;
  /** mark: "iso", "aanbevolen", "koppeling" of "webhook". */
  editions: { edition: string; mark: string }[];
  tool: string;
  agents: { agent: string; name: string; access: "lezen" | "schrijven" }[];
  ai: string;
}
export interface SoftwareRegistry {
  edition: string;
  counts: { total: number; installed: number; connected: number; key_only: number; for_edition: number };
  entries: SoftwareEntry[];
  editions: [string, string][];
  tools: [string, string][];
  agents: { id: string; name: string; tools: Record<string, "lezen" | "schrijven"> }[];
}

export interface AriaCapability {
  id: string;
  name: string;
  kind: string;
  /** "lokaal", "verbonden", "sleutel_aanwezig", "niet_gekoppeld", "uit" of "geblokkeerd". */
  status: string;
  detail: string;
  operations: { name: string; write: boolean; confirm: boolean; needs: string; allowed: boolean }[];
  limits: string;
  cancel: boolean;
  next: string;
  /** B150: kan deze koppeling hier worden ingetrokken (account en sleutels weg)? */
  kan_intrekken: boolean;
}
/** B139: welk lokaal model "auto" laatst voor een agent koos, en waarom. */
export interface AriaModelChoice {
  agent: string;
  model: string;
  reden: string;
  time: string;
}
/** B136: één regel uit wat ARIA laatst deed. */
export interface AriaHistoryItem {
  time: string;
  action: string;
  outcome: string;
  detail: string;
  task_id: string;
}
/** B135: wat ARIA uit een document las. */
/** B156: weer van Open-Meteo, met bron en tijdstip van ophalen. */
export interface AriaWeather {
  plaats: string;
  land: string;
  dag: number;
  datum: string;
  temp_nu: number | null;
  temp_min: number | null;
  temp_max: number | null;
  regenkans: number | null;
  omschrijving: string;
  bron: string;
  bron_url: string;
  opgehaald: string;
}
/** B159: zoeken op internet (Brave Search met eigen sleutel, anders Wikipedia). */
export interface AriaWebSearch {
  vraag: string;
  aanbieder: string;
  treffers: { titel: string; url: string; fragment: string; tijd: string | null }[];
  opgehaald: string;
}
/** B410: opzoeken zoals een chatassistent: genummerde bronnen die ARNET op de achtergrond las (geen browser). */
export interface AriaWebResearch {
  vraag: string;
  aanbieder: string;
  /** B418: `afbeeldingen` = foto's van wat de pagina laat zien (bijv. het product). */
  bronnen: { nr: number; titel: string; url: string; tekst: string; alleen_fragment: boolean; waarschuwingen: string[]; afbeeldingen?: { url: string; alt: string }[] }[];
  opgehaald: string;
}
/** Terugkijken en zoeken in eerdere gesprekken en uitkomsten (alleen lezen binnen ARNET). */
/** B514: de status van een sessie (stipje naast de naam in de linkerkolom). */
export type SessieStatusSoort = "bezig" | "goedkeuring" | "ongelezen" | "stil";
export interface SessieStatus {
  id: number;
  status: SessieStatusSoort;
  /** Waar de sessie op jouw klik wacht (alleen bij "goedkeuring"). */
  wacht: string;
}
/** B514: het korte, gedeelde geheugen van een sessie, dat elke andere sessie mag lezen. */
export interface SessieGeheugen {
  id: number;
  titel: string;
  agent_id: string;
  /** De laatste vraag van de gebruiker (kort). */
  bezig_met: string;
  /** Waar hij op wacht, of het begin van het laatste antwoord (kort). */
  laatste_stap: string;
  status: SessieStatusSoort;
  bijgewerkt: string;
}

export interface PastConversationHit {
  conversation_id: number;
  title: string;
  agent_id: string;
  message_id: number;
  role: string;
  created_at: string;
  date_label: string;
  snippet: string;
  archived: boolean;
}
/** B156: laatste nieuws (NOS, Tweakers), per bericht bron, link en tijd. */
export interface AriaNews {
  onderwerp: string;
  berichten: { titel: string; link: string; bron: string; tijd: string | null }[];
  mislukt: string[];
  opgehaald: string;
}
/** B156: samenvatting van (of antwoord uit) een document. */
export interface AriaDocSummary {
  name: string;
  text: string;
  partial: boolean;
  warnings: string[];
}
export interface AriaDocRead {
  name: string;
  kind: string;
  text: string;
  words: number;
  truncated: boolean;
  warnings: string[];
}
/** B141: wat werkt goed bij een agent en waarom mislukten taken. */
export interface AriaAgentExperience {
  agent: string;
  werkwijzen: { tools: string[]; keer: number; geslaagd: number; voorbeelden: string[] }[];
  faalredenen: { tool: string; soort: string; keer: number }[];
}
export interface AriaFoundFile {
  name: string;
  path: string;
  folder: string;
  modified: number | null;
}
export interface AriaPageState {
  host: string;
  login_required: boolean;
}

export interface AnalysisPreview {
  task_id: number;
  provider: string;
  model: string;
  endpoint: string;
  title: string;
  evidence: string;
}

/** Eigen woorden voor de spraakherkenning (B371). */
export interface VoiceWords {
  own: string[];
  /** Woorden die bij de volgende vraag meegaan (max. 50, belangrijkste eerst). */
  used: string[];
  /** De hint zoals Whisper hem krijgt bij een opname van minstens 3 s; leeg = geen hint. */
  hint: string;
  /** Keuze: woordenlijst als hint aan Whisper meegeven (standaard aan). */
  whisper_hint: boolean;
  /** Keuze: namen van klanten en leveranciers meenemen (standaard aan). */
  relaties: boolean;
  parakeet_installed: boolean;
  /** Parakeet kan eigen woorden gebruiken (tokenbestand aanwezig). */
  parakeet_ready: boolean;
  tokenizer_size: number;
}

/** Spraakherkenning met meetgegevens (B177). */
export interface Transcript {
  text: string;
  /** "base", "small", "turbo" of "parakeet". */
  model: string;
  /** "sherpa-parakeet", "sherpa-parakeet-blijvend" (B373), "whisper-server", "whisper-server-gpu" of "whisper-cli". */
  engine: string;
  /** Rekentijd in de kern (ms). */
  ms: number;
  /** Leeg, of wat er eerst misging voordat deze motor het overnam (B362), bijv. "Parakeet TDT v3 mislukte (…); Whisper gebruikt". */
  fallback?: string;
  /** De tekst zoals de motor hem gaf, als de nacorrectie met eigen woorden iets veranderde (B371). */
  corrected_from?: string;
  /** Spraakdetectie (B366): "silero", "" (niet geïnstalleerd) of "mislukt: …". */
  vad?: string;
  /** Online herkenning (B388): "" (uit), "openai" (gebruikt) of "mislukt: …" (lokaal nam het over). */
  online?: string;
}

/** ElevenLabs (B177). */
export interface ElevenStats {
  first_chunk_ms: number;
  bytes: number;
  chars: number;
  sample_rate: number;
  month_chars: number;
}
/** Verbruik van online spraakherkenning deze maand (B388). */
export interface OnlineSttUsage {
  /** "2026-11" */
  month: string;
  /** Seconden opname naar OpenAI (gelukt, of time-out: mogelijk gerekend). */
  seconds: number;
}

export interface ElevenUsage {
  month: string;
  chars: number;
}

/** B211: één regel per agent in het agentscherm. */
export type PermissionPreset = "aanbevolen" | "beperkt" | "ontwikkelaar" | "aangepast";
export interface AgentLine {
  id: string;
  name: string;
  role: string;
  avatar: string;
  status: "actief" | "gepauzeerd" | "gearchiveerd" | "sjabloon";
  autonomy: number;
  /** "standaard" = het model uit Instellingen. */
  provider: string;
  model: string;
  uses_default_model: boolean;
  /** Nam een andere AI de laatste taak over? null = de agent werkt met zijn eigen keuze (B226). */
  takeover: { from_label: string; to_label: string; reason: string; at: string } | null;
  /** B230: welk model de laatste taak deed en waarom (bewaard). null = nog geen taak. */
  last_choice: { provider: string; model: string; reason: string; at: string } | null;
  preset: PermissionPreset;
  tools: Record<string, string[]>;
}
export interface AgentPresets {
  current: PermissionPreset;
  recommended: Record<string, string[]>;
  limited: Record<string, string[]>;
  /** B234: aanbevolen plus code-rechten; uitvoeren blijft altijd met goedkeuring. */
  developer: Record<string, string[]>;
}
export interface AgentBulkResult {
  changed: string[];
  kept: string[];
  unchanged: string[];
}
/** B517: een agent instellen vanuit de chat met ARIA (zie crates/arnet-core/src/aria_instellingen.rs). */
export type AgentWijziging =
  | { soort: "recht"; gereedschap: string; handeling: string; aan: boolean }
  | { soort: "profiel"; profiel: string }
  | { soort: "model"; aanbieder: string; model: string };
/** B545: een opgeslagen login (crates/arnet-core/src/inloggegevens.rs). Wachtwoord en code komen nooit terug naar de interface. */
export interface Inlog {
  id: string;
  naam: string;
  herkenning: string[];
  gebruikersnaam: string;
  heeft_wachtwoord: boolean;
  heeft_code: boolean;
}
/** Wat de gebruiker invult. Wachtwoord/code leeg = het bestaande houden. */
export interface NieuweInlog {
  id?: string;
  naam: string;
  herkenning: string;
  gebruikersnaam: string;
  wachtwoord?: string;
  code?: string;
  code_wissen?: boolean;
}
/** B517 stap 3: opdracht om ontbrekende Shopify-rechten aan te zetten (crates/arnet-core/src/winkelrechten.rs). */
export interface ShopifyRechtOpdracht {
  agent_id: string;
  agent: string;
  rechten: string[];
  titel: string;
  beschrijving: string;
}
export interface AgentWijzigingUitkomst {
  agent_id: string;
  agent: string;
  wat: string;
  nu: string;
  straks: string;
  verandert: boolean;
}
/** B557: ARIA als cockpit voor alle instellingen (`instellingen_cockpit.rs`). */
/** B567: er staat al een voorstel open voor deze instelling (wacht op Bevestigen). */
export interface InstellingWacht {
  id: number;
  straks: string;
}
export interface InstellingOptie {
  sleutel: string;
  label: string;
  aan: boolean;
  wijzigbaar: boolean;
  uitleg: string | null;
  wacht?: InstellingWacht | null;
}
export interface InstellingRij {
  sleutel: string;
  label: string;
  waarde: string;
  /** "aanuit", "getal", "tekst", "lijst", "keuze", "rechten" (schakelaars in `opties`) of "agent" (samenvatting). */
  soort: string;
  aan: boolean | null;
  keuzes: string[];
  opties: InstellingOptie[];
  wijzigbaar: boolean;
  uitleg: string | null;
  wacht?: InstellingWacht | null;
}
export interface InstellingenOverzicht {
  onderwerp: string;
  titel: string;
  rijen: InstellingRij[];
}
export interface InstellingWijziging {
  /** 0 = er verandert niets (niets vastgelegd). */
  id: number;
  sleutel: string;
  label: string;
  nu: string;
  straks: string;
  gevolg: string;
  risico: "laag" | "midden" | "hoog" | string;
  goedkeuring: boolean;
  verandert: boolean;
  status: "voorgesteld" | "toegepast" | "mislukt" | "afgewezen" | "verlopen" | "vervangen" | string;
  resultaat: string;
  voorgesteld_at: string;
  voorgesteld_door: string;
  besloten_at: string | null;
  terug_van: number | null;
}
/** Modelregister (B208): de toestand van één AI-aanbieder. Alleen AVAILABLE is echt gecontroleerd en werkt. */
export type AiRegisterStatus = "AVAILABLE" | "UNVERIFIED" | "UNCONFIGURED" | "OFFLINE" | "AUTH_FAILED" | "QUOTA_EXCEEDED" | "BUDGET_BLOCKED" | "CAPABILITY_MISMATCH" | "DISABLED";
export interface AiRegisterEntry {
  provider: string;
  label: string;
  status: AiRegisterStatus;
  message: string;
  models: string[];
  /** Leeg = nog nooit gecontroleerd. */
  checked_at: string;
}
/** Een agent met een AI die niet kan werken, en waar hij naartoe kan (B213). */
export interface ModelReassignment {
  agent_id: string;
  name: string;
  from_provider: string;
  from_model: string;
  reason: string;
  /** null = wordt niet omgezet (zie skipped). */
  to: { provider: string; model: string } | null;
  to_label: string;
  paid: boolean;
  skipped: string;
}

/** Een map die voor agents is vrijgegeven (B258): lezen, en met `schrijven` ook wijzigen na goedkeuring per actie. */
export interface ComputerFolder {
  path: string;
  schrijven: boolean;
}

export interface ComputerOverview {
  folders: ComputerFolder[];
  /** Bekende mappen op deze computer als voorstel: [naam, pad]. */
  suggestions: [string, string][];
  programs: ComputerProgram[];
  /** Bediening met muis en toetsenbord (B268). */
  control: { enabled: boolean; supported: boolean; reason: string };
}

/** Een programma dat agents mogen draaien als de gebruiker het toestaat (B261). */
export interface ComputerProgram {
  id: string;
  name: string;
  /** De toegestane opdrachten, in gewone taal. */
  commands: string;
  allowed: boolean;
}

/** Een bewaarde oude versie of een "verwijderd" bestand (B259). */
export interface ComputerBackup {
  name: string;
  original: string;
  made_at: string;
  size: number;
}

/** Exposure module (Fase 1 & 2): open-source tools, campagnes, assets en deal-calculator. */
export type ExposureDealModel = "cpm" | "flat_fee" | "bundle" | "affiliate" | "hybrid";
export type ExposureAutonomyMode = "handmatig" | "batch" | "limiet_auto";
export type ExposureCampaignStatus = "concept" | "actief" | "gepauzeerd" | "afgerond";
export type ExposureAssetKind = "video" | "image" | "link" | "generated_clip" | "generated_image";

export interface ExposureToolStatus {
  id: string;
  name: string;
  github_url: string;
  license: string;
  category: string;
  purpose: string;
  install_method: string;
  approx_mb: number;
  status: "gereed" | "niet_geinstalleerd" | "gestopt" | "docker_uit" | "geblokkeerd" | string;
  version: string;
  location: string;
  detail: string;
}

export interface ExposureToolsReport {
  venv_path: string;
  python_found: boolean;
  python_version: string;
  docker_found: boolean;
  docker_running: boolean;
  ready_count: number;
  total_count: number;
  tools: ExposureToolStatus[];
}

export interface ExposureMediaMetadata {
  platform: string;
  id: string;
  title: string;
  uploader: string;
  channel_url: string;
  webpage_url: string;
  view_count: number | null;
  like_count: number | null;
  comment_count: number | null;
  duration_secs: number | null;
  description: string;
}

export interface ExposureCampaign {
  id: number;
  name: string;
  product_name: string;
  website_url: string;
  utm_base_url: string;
  niche: string;
  target_audience: string;
  language: string;
  country: string;
  goal: string;
  preferred_deal_model: ExposureDealModel | string;
  max_budget_cents: number;
  spent_cents: number;
  autonomy_mode: ExposureAutonomyMode | string;
  status: ExposureCampaignStatus | string;
  media_kit_markdown: string;
  created_at: string;
  updated_at: string;
}

export interface ExposureCampaignInput {
  name: string;
  product_name?: string;
  website_url?: string;
  niche?: string;
  target_audience?: string;
  language?: string;
  country?: string;
  goal?: string;
  preferred_deal_model?: ExposureDealModel | string;
  max_budget_cents?: number;
  autonomy_mode?: ExposureAutonomyMode | string;
  status?: ExposureCampaignStatus | string;
}

export interface ExposureAsset {
  id: number;
  campaign_id: number;
  kind: ExposureAssetKind | string;
  source_path_or_url: string;
  title: string;
  caption: string;
  hashtags: string[];
  duration_secs: number | null;
  created_at: string;
}

export interface ExposureAssetInput {
  kind: ExposureAssetKind | string;
  source_path_or_url: string;
  title?: string;
  caption?: string;
  hashtags?: string[];
  duration_secs?: number | null;
}

export interface ExposureCampaignCounts {
  assets: number;
  prospects: number;
  outreach_sent: number;
  deals_active: number;
  publications_live: number;
  plan_steps_done: number;
  plan_steps_total: number;
  outreach_total?: number;
  outreach_replied?: number;
  outreach_due_followups?: number;
  deals_total?: number;
  deals_committed_cents?: number;
  verified_views_total?: number;
  verified_payout_cents?: number;
  publications_total?: number;
}

export interface ExposureCampaignOverview {
  campaign: ExposureCampaign;
  assets: ExposureAsset[];
  counts: ExposureCampaignCounts;
  remaining_budget_cents: number;
}

export interface ExposureDealCalcInput {
  deal_type: ExposureDealModel | string;
  base_fee_cents?: number;
  cpm_rate_cents?: number;
  min_views_threshold?: number;
  max_payout_cents?: number;
  bundle_clip_count?: number;
  commission_pct?: number;
  measured_views?: number;
  attributed_revenue_cents?: number;
}

export interface ExposureDealCalcResult {
  deal_type: string;
  payout_cents: number;
  capped: boolean;
  threshold_met: boolean;
  effective_cpm_cents: number | null;
  summary: string;
}

/** Exposure Fase 3: Discovery, Outreach, Deals & Clip-Verificatie. */
export type ExposurePlatform = "tiktok" | "youtube" | "instagram" | "x" | "snapchat" | "reddit";
export type ExposureProspectCategory = "clipper" | "theme_page" | "creator" | "pagina" | "community";

export interface ExposureProspect {
  id: number;
  campaign_id: number;
  relation_id: number | null;
  platform: ExposurePlatform | string;
  handle: string;
  display_name: string;
  profile_url: string;
  category: ExposureProspectCategory | string;
  niche: string;
  language: string;
  followers: number | null;
  avg_views: number | null;
  contact_channel: "email" | "form" | "dm" | "modmail" | "onbekend" | string;
  contact_value: string;
  relevance_score: number;
  reason: string;
  subreddit_rules_ok: boolean | null;
  status: string;
  created_at: string;
  updated_at: string;
}

export interface ExposureNewProspectInput {
  platform: ExposurePlatform | string;
  handle: string;
  display_name?: string;
  profile_url: string;
  category?: ExposureProspectCategory | string;
  niche?: string;
  language?: string;
  followers?: number | null;
  avg_views?: number | null;
  contact_channel?: string;
  contact_value?: string;
  relevance_score?: number;
  reason?: string;
  subreddit_rules_ok?: boolean | null;
}

export interface ExposureDiscoverRequest {
  campaign_id: number;
  platforms?: string[];
  query?: string;
  max_per_platform?: number;
}

export interface ExposureDiscoverReport {
  added: number;
  skipped_duplicates: number;
  providers_used: string[];
  warnings: string[];
  prospects: ExposureProspect[];
}

export interface ExposureOutreach {
  id: number;
  campaign_id: number;
  prospect_id: number;
  prospect_handle: string;
  prospect_platform: string;
  channel: string;
  subject: string;
  body: string;
  deal_offer_summary: string;
  approval_id: number | null;
  status: string;
  follow_up_after_days: number;
  next_follow_up_at: string | null;
  sent_at: string | null;
  reply_text: string;
  asked_rate_cents: number | null;
  created_at: string;
}

export interface ExposureDraftBatchInput {
  campaign_id: number;
  prospect_ids: number[];
  deal_offer_summary?: string;
  follow_up_after_days?: number;
  tone?: "dm_vlot" | "email_zakelijk" | "reddit_community" | "";
}

export interface ExposureDraftBatchResult {
  created: number;
  skipped_opt_out: number;
  items: ExposureOutreach[];
}

export interface ExposureOutreachReplyInput {
  reply_text: string;
  asked_rate_cents?: number | null;
  opt_out?: boolean;
}

export interface ExposureDeal {
  id: number;
  campaign_id: number;
  prospect_id: number;
  prospect_handle: string;
  prospect_platform: string;
  deal_type: ExposureDealModel | string;
  base_fee_cents: number;
  cpm_rate_cents: number;
  min_views_threshold: number;
  max_payout_cents: number;
  bundle_clip_count: number;
  commission_pct: number;
  tracking_utm_url: string;
  coupon_code: string;
  counting_days: number;
  approval_id: number | null;
  status: string;
  created_at: string;
  updated_at: string;
}

export interface ExposureNewDealInput {
  prospect_id: number;
  deal_type: ExposureDealModel | string;
  base_fee_cents?: number;
  cpm_rate_cents?: number;
  min_views_threshold?: number;
  max_payout_cents?: number;
  bundle_clip_count?: number;
  commission_pct?: number;
  coupon_code?: string;
  counting_days?: number;
}

export interface ExposureClipVerification {
  id: number;
  deal_id: number;
  clip_url: string;
  is_live: boolean;
  has_required_link_or_tag: boolean;
  measured_views: number | null;
  calculated_payout_cents: number;
  checked_at: string;
  notes: string;
}

export interface ExposureVerifyClipInput {
  clip_url: string;
  use_ytdlp?: boolean;
  required_keyword?: string;
  manual_is_live?: boolean;
  manual_has_link?: boolean;
  manual_views?: number | null;
  attributed_revenue_cents?: number;
  notes?: string;
}

/** Exposure Fase 4: Eigen Social Publicatie & Zelfstandige Content-Fabriek. */
export type ExposureOwnPlatform = "tiktok" | "instagram" | "facebook" | "youtube" | "x" | "reddit" | "snapchat";

export interface ExposureOwnChannelStatus {
  platform: ExposureOwnPlatform | string;
  label: string;
  connected: boolean;
  route: string;
  account_name: string;
  detail: string;
}

export interface ExposurePublication {
  id: number;
  campaign_id: number;
  asset_id: number | null;
  platform: ExposureOwnPlatform | string;
  route: string;
  title: string;
  description: string;
  hashtags: string[];
  utm_url: string;
  scheduled_at: string | null;
  approval_id: number | null;
  external_id: string;
  external_url: string;
  status: string;
  error_detail: string;
  created_at: string;
}

export interface ExposureNewPublicationInput {
  asset_id?: number | null;
  platform: ExposureOwnPlatform | string;
  route?: string | null;
  title?: string;
  description: string;
  hashtags?: string[];
  scheduled_at?: string | null;
}

export interface ExposureClipBuildInput {
  source_video_path: string;
  title?: string;
  max_seconds?: number;
  crop_mode?: "center_crop" | "blur_pad";
  trim_silences_auto_editor?: boolean;
  burn_subtitles?: boolean;
}

export interface ExposureClipBuildResult {
  asset: ExposureAsset;
  output_path: string;
  auto_edited: boolean;
  detail: string;
}

export interface ExposureManualExportPack {
  publication_id: number;
  export_dir: string;
  caption_file: string;
  detail: string;
}

/** Exposure Fase 5: Groot Exposure-Plan & Autonome Uitvoering. */
export interface ExposurePlan {
  id: number;
  campaign_id: number;
  title: string;
  horizon_days: number;
  summary_markdown: string;
  kpi_targets: Record<string, unknown>;
  status: string;
  approved_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface ExposurePlanStep {
  id: number;
  plan_id: number;
  day_number: number;
  step_kind: string;
  title: string;
  detail: string;
  task_id: number | null;
  status: string;
  outcome: string;
  created_at: string;
  updated_at: string;
}

export interface ExposurePlanDetail {
  plan: ExposurePlan;
  steps: ExposurePlanStep[];
}

export interface ExposurePlanTickResult {
  executed: boolean;
  step: ExposurePlanStep | null;
  message: string;
}

export interface ExposureQuickLaunchInput {
  name: string;
  product_name?: string;
  website_url?: string;
  niche?: string;
  target_audience?: string;
  goal?: string;
  preferred_deal_model?: ExposureDealModel | string;
  max_budget_cents?: number;
  promo_media_kind?: "video" | "image" | "link" | null;
  promo_media_path_or_url?: string;
  extra_notes?: string;
  horizon_days?: number;
}

export interface ExposureQuickLaunchResult {
  campaign: ExposureCampaign;
  assets_created: number;
  posts_created: number;
  plan: ExposurePlanDetail;
}

// --- Concurrentie- & Prijsbewaker ---
export interface NewCompetitorWatch {
  name: string;
  url: string;
  our_price_cents: number | null;
  notes?: string;
}

export interface CompetitorWatch {
  id: number;
  name: string;
  url: string;
  our_price_cents: number | null;
  last_price_cents: number | null;
  prev_price_cents: number | null;
  price_delta_cents: number | null;
  gap_vs_us_cents: number | null;
  last_stock_status: string;
  last_checked_at: string | null;
  last_error: string;
  active: boolean;
  notes: string;
  created_at: string;
  updated_at: string;
}

export interface CompetitorSnapshot {
  id: number;
  watch_id: number;
  price_cents: number | null;
  stock_status: string;
  title_snippet: string;
  checked_at: string;
}

// --- Slimme Betalingsherinneringen-keten ---
export interface ReminderCandidate {
  invoice_id: number;
  invoice_number: string;
  customer_name: string;
  customer_email: string;
  due_date: string;
  days_overdue: number;
  total_cents: number;
  last_stage: number;
  next_stage: number | null;
  next_stage_label: string;
}

export interface ReminderHistoryRow {
  id: number;
  invoice_id: number;
  invoice_number: string;
  customer_name: string;
  stage: number;
  approval_id: number | null;
  status: string;
  created_at: string;
}

export interface ReminderChainOverview {
  generated_date: string;
  overdue_count: number;
  overdue_total_cents: number;
  actionable_count: number;
  candidates: ReminderCandidate[];
  history: ReminderHistoryRow[];
}

// --- Wekelijkse CEO-Scorecard ---
export interface ScorecardPillar {
  id: string;
  label: string;
  score: number | null;
  tone: "goed" | "let_op" | "actie" | "onbekend" | string;
  summary: string;
  target_page: string;
}

export interface TopAction {
  priority: number;
  title: string;
  detail: string;
  target_page: string;
}

export interface CeoScorecard {
  generated_date: string;
  overall_score: number | null;
  overall_label: string;
  measured_pillars: number;
  total_pillars: number;
  pillars: ScorecardPillar[];
  top_actions: TopAction[];
  whatsapp_text: string;
}

// --- Terugkerende Facturen / Abonnementen (Retainers) ---
export interface NewRetainer {
  relation_id: number;
  title: string;
  description?: string;
  amount_cents: number;
  vat_code: "hoog" | "laag" | "nul" | "verlegd" | "geen";
  frequency: "maandelijks" | "kwartaal" | "jaarlijks";
  day_of_month: number;
  next_run_date?: string;
  notes?: string;
}

export interface Retainer {
  id: number;
  relation_id: number;
  relation_name: string;
  relation_email: string;
  title: string;
  description: string;
  amount_cents: number;
  monthly_cents: number;
  vat_code: string;
  frequency: string;
  day_of_month: number;
  next_run_date: string;
  last_generated_at: string | null;
  active: boolean;
  notes: string;
  created_at: string;
  updated_at: string;
}
