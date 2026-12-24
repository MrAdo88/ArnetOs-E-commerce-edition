//! ARNET Exposure — Groot Exposure-Plan & Zelfstandige Uitvoering (Fase 5).
//!
//! Sluit 100% aan op **Eén Brein (B208)**:
//! - Leest bestaande lessen uit `growth_memory::lessons` zodat elk nieuw Exposure-plan voortbouwt
//!   op wat eerder werkte.
//! - Zet na goedkeuring elke stap om in echte ARNET-taken (`tasks.rs`) en voert stappen veilig
//!   en deterministisch uit via `exposure_discovery`, `exposure_outreach`, `exposure_publish` en
//!   `growth_memory`.
//! - Noodstop (`emergency_active`) stopt elke plan- en uitvoeringsstap direct.
//! - Schrijfacties naar buiten (outreach versturen, posts plaatsen, betaalde deals) blijven
//!   altijd achter `approvals.rs`!

use crate::ai::Endpoints;
use crate::db::{err, euro};
use crate::exposure::{self, ExposureCampaign};
use crate::exposure_discovery::{self, DiscoverRequest};
use crate::exposure_outreach::{self, DraftBatchInput};
use crate::exposure_publish;
use crate::growth_memory;
use crate::store::{append_log, emergency_active, now, Paths, Settings};
use crate::tasks;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const PLAN_AGENT: &str = "growth";
pub const PLAN_STATUSES: [&str; 4] = ["concept", "actief", "gepauzeerd", "afgerond"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposurePlan {
    pub id: i64,
    pub campaign_id: i64,
    pub title: String,
    pub horizon_days: i64,
    pub summary_markdown: String,
    pub kpi_targets: Value,
    pub status: String,
    pub approved_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposurePlanStep {
    pub id: i64,
    pub plan_id: i64,
    pub day_number: i64,
    /// "discovery" | "outreach" | "content" | "publish" | "verify" | "optimize"
    pub step_kind: String,
    pub title: String,
    pub detail: String,
    pub task_id: Option<i64>,
    /// "gepland" | "bezig" | "wacht_goedkeuring" | "klaar" | "overgeslagen" | "mislukt"
    pub status: String,
    pub outcome: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposurePlanDetail {
    pub plan: ExposurePlan,
    pub steps: Vec<ExposurePlanStep>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PlanTickResult {
    pub executed: bool,
    pub step: Option<ExposurePlanStep>,
    pub message: String,
}

fn plan_row(r: &Row) -> rusqlite::Result<ExposurePlan> {
    let kpi_raw: String = r.get(5)?;
    Ok(ExposurePlan {
        id: r.get(0)?,
        campaign_id: r.get(1)?,
        title: r.get(2)?,
        horizon_days: r.get(3)?,
        summary_markdown: r.get(4)?,
        kpi_targets: serde_json::from_str(&kpi_raw).unwrap_or_else(|_| json!({})),
        status: r.get(6)?,
        approved_at: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}

fn step_row(r: &Row) -> rusqlite::Result<ExposurePlanStep> {
    Ok(ExposurePlanStep {
        id: r.get(0)?,
        plan_id: r.get(1)?,
        day_number: r.get(2)?,
        step_kind: r.get(3)?,
        title: r.get(4)?,
        detail: r.get(5)?,
        task_id: r.get(6)?,
        status: r.get(7)?,
        outcome: r.get(8)?,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

pub fn list_plans(conn: &Connection, campaign_id: i64) -> Result<Vec<ExposurePlan>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, campaign_id, title, horizon_days, summary_markdown, kpi_targets_json, status, approved_at, created_at, updated_at
             FROM exposure_plans WHERE campaign_id = ?1 ORDER BY id DESC",
        )
        .map_err(err)?;
    let rows = stmt.query_map([campaign_id], plan_row).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn get_plan_detail(conn: &Connection, plan_id: i64) -> Result<ExposurePlanDetail, String> {
    let plan = conn
        .query_row(
            "SELECT id, campaign_id, title, horizon_days, summary_markdown, kpi_targets_json, status, approved_at, created_at, updated_at
             FROM exposure_plans WHERE id = ?1",
            [plan_id],
            plan_row,
        )
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Exposure-plan #{plan_id} niet gevonden"))?;
    let mut stmt = conn
        .prepare(
            "SELECT id, plan_id, day_number, step_kind, title, detail, task_id, status, outcome, created_at, updated_at
             FROM exposure_plan_steps WHERE plan_id = ?1 ORDER BY day_number ASC, id ASC",
        )
        .map_err(err)?;
    let steps = stmt
        .query_map([plan_id], step_row)
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    Ok(ExposurePlanDetail { plan, steps })
}

/// Genereert een compleet, realistisch 14- of 30-dagen Groot Exposure-Plan (met leerpunten uit `growth_memory`).
pub fn generate_exposure_plan(
    conn: &Connection,
    paths: &Paths,
    campaign_id: i64,
    horizon_days: i64,
) -> Result<ExposurePlanDetail, String> {
    generate_exposure_plan_with_ai(conn, paths, None, None, campaign_id, horizon_days)
}

#[derive(Clone, Debug, Deserialize, Default)]
pub struct QuickLaunchInput {
    pub name: String,
    #[serde(default)]
    pub product_name: String,
    #[serde(default)]
    pub website_url: String,
    #[serde(default)]
    pub niche: String,
    #[serde(default)]
    pub target_audience: String,
    #[serde(default)]
    pub goal: String,
    #[serde(default)]
    pub preferred_deal_model: String,
    #[serde(default)]
    pub max_budget_cents: i64,
    #[serde(default)]
    pub promo_media_kind: Option<String>,
    #[serde(default)]
    pub promo_media_path_or_url: String,
    #[serde(default)]
    pub extra_notes: String,
    #[serde(default)]
    pub horizon_days: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QuickLaunchResult {
    pub campaign: ExposureCampaign,
    pub assets_created: usize,
    pub posts_created: usize,
    pub plan: ExposurePlanDetail,
}

/// 1-Klik Exposure Launchpad: maakt campagne + promo-asset + 7-platform contentpakket + Groot Exposure-Plan in één keer klaar.
pub fn quick_launch_exposure(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    endpoints: &Endpoints,
    input: QuickLaunchInput,
) -> Result<QuickLaunchResult, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: Launchpad starten is geblokkeerd".into());
    }
    let campaign = exposure::save_campaign(
        conn,
        paths,
        None,
        exposure::CampaignInput {
            name: input.name.clone(),
            product_name: input.product_name.clone(),
            website_url: input.website_url.clone(),
            niche: input.niche.clone(),
            target_audience: input.target_audience.clone(),
            goal: if input.goal.trim().is_empty() { "bereik".into() } else { input.goal.clone() },
            preferred_deal_model: if input.preferred_deal_model.trim().is_empty() { "cpm".into() } else { input.preferred_deal_model.clone() },
            max_budget_cents: input.max_budget_cents.max(0),
            autonomy_mode: "batch".into(),
            status: Some("actief".into()),
            ..Default::default()
        },
    )?;

    let mut assets_created = 0usize;
    let media_src = input.promo_media_path_or_url.trim();
    if !media_src.is_empty() {
        let kind = input
            .promo_media_kind
            .as_deref()
            .filter(|k| ["video", "image", "link"].contains(k))
            .unwrap_or_else(|| {
                let lower = media_src.to_ascii_lowercase();
                if lower.starts_with("http://") || lower.starts_with("https://") {
                    "link"
                } else if lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg") || lower.ends_with(".webp") {
                    "image"
                } else {
                    "video"
                }
            });
        exposure::add_asset(
            conn,
            paths,
            campaign.id,
            exposure::AssetInput {
                kind: kind.into(),
                source_path_or_url: media_src.into(),
                title: format!("Hoofd-promo — {}", if campaign.product_name.is_empty() { &campaign.name } else { &campaign.product_name }),
                caption: input.extra_notes.trim().to_string(),
                hashtags: vec![],
                duration_secs: None,
            },
        )?;
        assets_created += 1;
    }

    let posts = exposure_publish::generate_content_pack(conn, paths, campaign.id, &input.extra_notes)?;
    let days = if input.horizon_days > 0 && input.horizon_days <= 14 { 14 } else { 30 };
    let plan = generate_exposure_plan_with_ai(conn, paths, Some(settings), Some(endpoints), campaign.id, days)?;
    let fresh_campaign = exposure::get_campaign(conn, campaign.id)?;

    append_log(
        paths,
        PLAN_AGENT,
        "Exposure Launchpad afgerond",
        &format!("campagne #{} met {} asset(s), {} posts en {}-dagen plan", fresh_campaign.id, assets_created, posts.len(), days),
    )?;
    Ok(QuickLaunchResult {
        campaign: fresh_campaign,
        assets_created,
        posts_created: posts.len(),
        plan,
    })
}

/// Genereert een rijk 14- of 30-dagen Groot Exposure-Plan met virale hooks, budgetverdeling,
/// kanaalfocus en optionele ARNET Brain AI-verrijking (automatische eerlijke offline fallback).
pub fn generate_exposure_plan_with_ai(
    conn: &Connection,
    paths: &Paths,
    settings: Option<&Settings>,
    endpoints: Option<&Endpoints>,
    campaign_id: i64,
    horizon_days: i64,
) -> Result<ExposurePlanDetail, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: Exposure-plan genereren is geblokkeerd".into());
    }
    let c: ExposureCampaign = exposure::get_campaign(conn, campaign_id)?;
    let days = if horizon_days <= 14 { 14 } else { 30 };
    let product = if c.product_name.trim().is_empty() { c.name.as_str() } else { c.product_name.as_str() };
    let niche = if c.niche.trim().is_empty() { "jouw niche" } else { c.niche.as_str() };
    let audience = if c.target_audience.trim().is_empty() { "jouw doelgroep" } else { c.target_audience.as_str() };
    let lessons = growth_memory::lessons(conn, None).unwrap_or_default();
    let lesson_block = if lessons.is_empty() {
        "- Nog geen eerdere lessen in het groeigeheugen; dit plan legt automatisch de eerste metingen vast.\n".to_string()
    } else {
        lessons
            .iter()
            .take(4)
            .map(|l| format!("- **{}**: {}\n", l.title, l.detail))
            .collect::<String>()
    };

    // Optioneel echte AI-verrijking via ARNET Brain (virale hooks + pijnpunten + invalshoeken)
    let ai_strategy: Option<Value> = match (settings, endpoints) {
        (Some(s), Some(ep)) => {
            let sys = "Je bent een ervaren Nederlandse social-growth & clipper-campagne strateeg. \
                       Antwoord UITSLUITEND met geldig JSON met exact deze velden: \
                       {\"pijnpunten\":[\"...\",\"...\",\"...\"],\"virale_hooks\":[\"...\",\"...\",\"...\",\"...\",\"...\"],\"strategie_kern\":\"...\"}. \
                       Verzin NOOIT prijzen, neppe cijfers of valse beloftes.";
            let prompt = format!(
                "Product/Merk: {product}\nCampagne: {}\nNiche: {niche}\nDoelgroep: {audience}\nDoel: {}\nDealmodel: {}\nHorizon: {days} dagen",
                c.name, c.goal, c.preferred_deal_model
            );
            crate::agentconfig::generate_json(conn, s, ep, PLAN_AGENT, sys, &prompt)
                .ok()
                .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
                .filter(|v| v["virale_hooks"].as_array().is_some_and(|a| !a.is_empty()))
        }
        _ => None,
    };

    let ai_generated = ai_strategy.is_some();
    let viral_hooks: Vec<String> = ai_strategy
        .as_ref()
        .and_then(|v| v["virale_hooks"].as_array())
        .map(|arr| arr.iter().filter_map(|x| x.as_str().map(str::trim).filter(|s| !s.is_empty()).map(ToString::to_string)).take(6).collect())
        .filter(|v: &Vec<String>| !v.is_empty())
        .unwrap_or_else(|| {
            vec![
                format!("Stop met scrollen als je met {niche} bezig bent — kijk hoe {product} dit oplost"),
                format!("Waarom bijna iedereen in {niche} dezelfde fout maakt (en de snellere manier met {product})"),
                format!("30 seconden demo van {product} voor {audience}: geen praatjes, direct resultaat"),
                format!("Dit had ik maanden eerder willen weten over {product}"),
                format!("Eerlijk getest: wat doet {product} echt in de praktijk?"),
            ]
        });
    let pain_points: Vec<String> = ai_strategy
        .as_ref()
        .and_then(|v| v["pijnpunten"].as_array())
        .map(|arr| arr.iter().filter_map(|x| x.as_str().map(str::trim).filter(|s| !s.is_empty()).map(ToString::to_string)).take(4).collect())
        .filter(|v: &Vec<String>| !v.is_empty())
        .unwrap_or_else(|| {
            vec![
                format!("Weinig organisch bereik in {niche} zonder groot eigen publiek"),
                "Te veel tijd kwijt aan losse promo zonder meetbare UTM-link".to_string(),
                "Onzekerheid over wat clippers/accounts vragen en wat echt views oplevert".to_string(),
            ]
        });
    let strategy_core: String = ai_strategy
        .as_ref()
        .and_then(|v| v["strategie_kern"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| {
            format!(
                "Combineer eigen dagelijkse 9:16 korte video's voor {product} met een brede golf clippers en niche-pagina's onder een strikt budgetplafond."
            )
        });

    let target_prospects = if days == 30 { 40 } else { 20 };
    let target_posts = if days == 30 { 28 } else { 14 };
    let budget_split = vec![
        json!({"label": "CPM / Clipper-deals (prestatiegericht)", "pct": 60, "cents": (c.max_budget_cents * 60) / 100}),
        json!({"label": "Theme pages & niche-shoutouts", "pct": 25, "cents": (c.max_budget_cents * 25) / 100}),
        json!({"label": "Reserve voor winnende opschaling (golf 2)", "pct": 15, "cents": c.max_budget_cents - ((c.max_budget_cents * 85) / 100)}),
    ];
    let kpis = json!({
        "doel_gevonden_clippers": target_prospects,
        "doel_eigen_posts": target_posts,
        "voorkeur_dealmodel": c.preferred_deal_model,
        "budgetplafond_centen": c.max_budget_cents,
        "horizon_dagen": days,
        "ai_generated": ai_generated,
        "strategie_kern": strategy_core,
        "pijnpunten": pain_points,
        "virale_hooks": viral_hooks,
        "budget_verdeling": budget_split,
        "let_op": "Dit zijn vooraf gekozen streefdoelen en strategie-voorstellen, geen behaalde resultaten."
    });

    let hooks_md = viral_hooks
        .iter()
        .enumerate()
        .map(|(i, h)| format!("{}. \"{h}\"\n", i + 1))
        .collect::<String>();

    let summary = format!(
        "# Groot Exposure-Plan ({days} dagen) — {product}\n\n\
         **Kernstrategie:** {strategy_core}\n\n\
         ## 1. Positionering & Aanpak\n\
         - **Campagne:** {} ({niche}, doel: {})\n\
         - **Eigen kanalen:** TikTok, Instagram, Facebook, YouTube Shorts, X, Reddit en Snapchat (export)\n\
         - **Externe bereikmotor:** Clippers, theme pages, creators en communities met dealmodel **{}**\n\
         - **Hard budgetplafond:** {}\n\n\
         ## 2. Virale Video-Hooks ({})\n\
         {hooks_md}\n\
         ## 3. Meegewogen leerpunten uit het ARNET Groeigeheugen\n\
         {lesson_block}\n\
         ## 4. Uitvoeringsfasen\n\
         1. **Content & Media-Kit klaarzetten:** 7-platform contentpakket + 9:16 promo-clips.\n\
         2. **Discovery-golf:** doelgericht {target_prospects} clippers en niche-accounts opsporen over alle 6 platforms.\n\
         3. **Gecontroleerde Outreach:** gepersonaliseerde tariefaanvragen opstellen en via Goedkeuringen versturen binnen daglimieten.\n\
         4. **Eigen Publicatie-ritme:** conceptposts ter goedkeuring aanbieden en inplannen ({target_posts} posts doel).\n\
         5. **Clip-Verificatie & Bijsturing:** live clips controleren via `yt-dlp`, CPM-uitbetalingen aftoppen op het plafond en leerpunten vastleggen in `growth_memory`.\n",
        c.name,
        c.goal,
        exposure::deal_model_label(&c.preferred_deal_model),
        if c.max_budget_cents > 0 { euro(c.max_budget_cents) } else { "€0,00 (organisch / in overleg)".into() },
        if ai_generated { "opgesteld door ARNET Brain AI" } else { "offline niche-sjabloon" },
    );

    let title = format!("{days}-dagen Exposure-plan voor {product}");
    let ts = now();
    conn.execute(
        "INSERT INTO exposure_plans (campaign_id, title, horizon_days, summary_markdown, kpi_targets_json, status, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'concept', ?6, ?6)",
        params![c.id, title, days, summary, kpis.to_string(), ts],
    )
    .map_err(err)?;
    let plan_id = conn.last_insert_rowid();

    let steps: Vec<(i64, &str, &str, String)> = vec![
        (1, "content", "7-platform contentpakket genereren", format!("Maak direct conceptposts voor TikTok, Instagram, Facebook, YouTube, X, Reddit en Snapchat voor {product}.")),
        (2, "discovery", "Clippers & grote accounts opsporen (golf 1)", format!("Zoek actief naar clippers, theme pages en communities in niche '{niche}' op alle 6 platforms.")),
        (3, "outreach", "Gepersonaliseerde tariefaanvragen opstellen", format!("Schrijf voor alle gevonden accounts een natuurlijk promo- en tariefverzoek met dealmodel {}.", c.preferred_deal_model)),
        (4, "publish", "Eerste eigen posts ter goedkeuring aanbieden", "Zet alle complete conceptposts (zonder [placeholders]) klaar bij Goedkeuringen om te plaatsen.".into()),
        (if days == 30 { 10 } else { 7 }, "verify", "Clip-verificatie & reactiestand controleren", "Controleer actieve clipper-deals, openstaande follow-ups en gemeten weergaven.".into()),
        (if days == 30 { 18 } else { 11 }, "discovery", "Tweede discovery-golf in winnende sub-niche", format!("Breid de lijst uit met extra accounts rond '{product}' voor breder bereik.")),
        (days, "optimize", "Resultaten meten & lessen opslaan in groeigeheugen", "Sla echte cijfers en leerpunten op in growth_memory zodat het volgende plan nog sterker wordt.".into()),
    ];

    for (day, kind, stitle, detail) in steps {
        conn.execute(
            "INSERT INTO exposure_plan_steps (plan_id, day_number, step_kind, title, detail, status, outcome, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 'gepland', '', ?6, ?6)",
            params![plan_id, day, kind, stitle, detail, ts],
        )
        .map_err(err)?;
    }

    append_log(paths, PLAN_AGENT, "Groot Exposure-Plan opgesteld", &format!("plan #{plan_id} ({days} dagen) voor campagne #{}", c.id))?;
    get_plan_detail(conn, plan_id)
}

/// Keurt het Exposure-plan goed en zet alle stappen direct om in echte taken in de ARNET-takenmotor (`tasks.rs`).
pub fn approve_and_activate_plan(conn: &Connection, paths: &Paths, plan_id: i64) -> Result<ExposurePlanDetail, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: plan activeren is geblokkeerd".into());
    }
    let detail = get_plan_detail(conn, plan_id)?;
    let ts = now();
    conn.execute(
        "UPDATE exposure_plans SET status = 'actief', approved_at = COALESCE(approved_at, ?1), updated_at = ?1 WHERE id = ?2",
        params![ts, plan_id],
    )
    .map_err(err)?;
    conn.execute(
        "UPDATE exposure_campaigns SET status = 'actief', updated_at = ?1 WHERE id = ?2",
        params![ts, detail.plan.campaign_id],
    )
    .map_err(err)?;

    for step in &detail.steps {
        if step.task_id.is_none() {
            let task = tasks::create(
                conn,
                PLAN_AGENT,
                &format!("[Exposure dag {}] {}", step.day_number, step.title),
                &step.detail,
                false,
            )?;
            conn.execute(
                "UPDATE exposure_plan_steps SET task_id = ?1, updated_at = ?2 WHERE id = ?3",
                params![task.id, ts, step.id],
            )
            .map_err(err)?;
        }
    }

    append_log(paths, "gebruiker", "Groot Exposure-Plan goedgekeurd & geactiveerd", &format!("plan #{plan_id}: {}", detail.plan.title))?;
    get_plan_detail(conn, plan_id)
}

pub fn set_plan_status(conn: &Connection, paths: &Paths, plan_id: i64, status: &str) -> Result<ExposurePlanDetail, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: planstatus wijzigen is geblokkeerd".into());
    }
    if !PLAN_STATUSES.contains(&status) {
        return Err(format!("Onbekende planstatus '{status}'"));
    }
    let _ = get_plan_detail(conn, plan_id)?;
    conn.execute("UPDATE exposure_plans SET status = ?1, updated_at = ?2 WHERE id = ?3", params![status, now(), plan_id])
        .map_err(err)?;
    append_log(paths, "gebruiker", "Exposure-plan status gewijzigd", &format!("plan #{plan_id} -> {status}"))?;
    get_plan_detail(conn, plan_id)
}

fn get_step(conn: &Connection, step_id: i64) -> Result<ExposurePlanStep, String> {
    conn.query_row(
        "SELECT id, plan_id, day_number, step_kind, title, detail, task_id, status, outcome, created_at, updated_at
         FROM exposure_plan_steps WHERE id = ?1",
        [step_id],
        step_row,
    )
    .optional()
    .map_err(err)?
    .ok_or_else(|| format!("Planstap #{step_id} niet gevonden"))
}

/// Voert één concrete stap van een actief Exposure-plan veilig uit (en werkt de gekoppelde taak bij).
pub fn execute_plan_step(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    endpoints: &Endpoints,
    step_id: i64,
) -> Result<ExposurePlanStep, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: uitvoeren van het Exposure-plan is geblokkeerd".into());
    }
    let step = get_step(conn, step_id)?;
    let detail = get_plan_detail(conn, step.plan_id)?;
    if detail.plan.status != "actief" {
        return Err("Activeer en keur eerst het Exposure-plan goed voordat stappen worden uitgevoerd".into());
    }
    let cid = detail.plan.campaign_id;
    let campaign = exposure::get_campaign(conn, cid)?;

    let (new_status, outcome) = match step.step_kind.as_str() {
        "content" => {
            let created = exposure_publish::generate_content_pack(conn, paths, cid, "")?;
            ("klaar", format!("{} platform-specifieke conceptposts aangemaakt voor alle 7 kanalen.", created.len()))
        }
        "discovery" => {
            let report = exposure_discovery::discover_prospects(
                conn,
                paths,
                settings,
                endpoints,
                DiscoverRequest {
                    campaign_id: cid,
                    platforms: exposure_discovery::PLATFORMS.iter().map(|s| (*s).to_string()).collect(),
                    query: String::new(),
                    max_per_platform: 6,
                },
            )?;
            let warn = if report.warnings.is_empty() {
                String::new()
            } else {
                format!(" (meldingen: {})", report.warnings.join("; "))
            };
            ("klaar", format!("{} nieuwe accounts/clippers gevonden ({} al bekend).{warn}", report.added, report.skipped_duplicates))
        }
        "outreach" => {
            let prospects = exposure_discovery::list_prospects(conn, cid, None, None)?;
            let target_ids: Vec<i64> = prospects
                .iter()
                .filter(|p| p.status == "gevonden" || p.status == "geselecteerd")
                .map(|p| p.id)
                .collect();
            if target_ids.is_empty() {
                ("klaar", "Geen nieuwe niet-benaderde accounts openstaand voor conceptberichten.".into())
            } else {
                let batch = exposure_outreach::draft_batch_outreach(
                    conn,
                    paths,
                    DraftBatchInput {
                        campaign_id: cid,
                        prospect_ids: target_ids,
                        deal_offer_summary: exposure::deal_model_label(&campaign.preferred_deal_model).into(),
                        follow_up_after_days: 4,
                        tone: None,
                    },
                )?;
                (
                    "wacht_goedkeuring",
                    format!(
                        "{} gepersonaliseerde tariefaanvragen klaargezet ({} opt-out overgeslagen). Klaar voor goedkeuring onder Outreach & Deals.",
                        batch.created, batch.skipped_opt_out
                    ),
                )
            }
        }
        "publish" => {
            let pubs = exposure_publish::list_publications(conn, cid)?;
            let mut proposed = 0usize;
            for p in pubs.iter().filter(|p| p.status == "concept" && p.platform != "snapchat") {
                if exposure_publish::propose_publication(conn, paths, p.id).is_ok() {
                    proposed += 1;
                }
            }
            if proposed > 0 {
                (
                    "wacht_goedkeuring",
                    format!("{proposed} eigen posts aangeboden bij Goedkeuringen (Snapchat blijft als eerlijk exportpakket staan)."),
                )
            } else {
                ("klaar", "Geen openstaande conceptposts om aan te bieden bij Goedkeuringen.".into())
            }
        }
        "verify" => {
            let deals = exposure_outreach::list_deals(conn, cid)?;
            let due = exposure_outreach::due_followups(conn, cid)?;
            (
                "klaar",
                format!(
                    "Stand gecontroleerd: {} deal(s) geregistreerd, {} follow-up(s) klaar om op te volgen.",
                    deals.len(),
                    due.len()
                ),
            )
        }
        "optimize" => {
            let ov = exposure::campaign_overview(conn, cid)?;
            let lesson_title = format!("Exposure-les: {}", campaign.name);
            let lesson_detail = format!(
                "Stand na uitvoering: {} assets, {} gevonden accounts, {} verzonden outreach, {} actieve deals, {} eigen posts.",
                ov.counts.assets,
                ov.counts.prospects,
                ov.counts.outreach_sent,
                ov.counts.deals_active,
                ov.counts.publications_live
            );
            let _ = growth_memory::add_note(conn, paths, None, &lesson_title, &lesson_detail);
            ("klaar", format!("Echte uitkomsten opgeslagen in het groeigeheugen ({lesson_detail})."))
        }
        other => ("overgeslagen", format!("Onbekend staptype: {other}")),
    };

    let ts = now();
    conn.execute(
        "UPDATE exposure_plan_steps SET status = ?1, outcome = ?2, updated_at = ?3 WHERE id = ?4",
        params![new_status, outcome, ts, step.id],
    )
    .map_err(err)?;

    if let Some(tid) = step.task_id {
        let task_st = if new_status == "wacht_goedkeuring" { tasks::WACHT } else { tasks::KLAAR };
        let _ = conn.execute(
            "UPDATE tasks SET status = ?1, detail = detail || ?2, updated_at = ?3 WHERE id = ?4",
            params![task_st, format!("\nUitkomst: {outcome}"), ts, tid],
        );
    }

    // Controleer of alle stappen van dit plan klaar/afgehandeld zijn
    let remaining: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM exposure_plan_steps WHERE plan_id = ?1 AND status IN ('gepland', 'bezig')",
            [step.plan_id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if remaining == 0 {
        let _ = conn.execute(
            "UPDATE exposure_plans SET status = 'afgerond', updated_at = ?1 WHERE id = ?2",
            params![ts, step.plan_id],
        );
    }

    append_log(paths, PLAN_AGENT, "Exposure-planstap uitgevoerd", &format!("stap #{}: {} -> {new_status}", step.id, step.title))?;
    get_step(conn, step.id)
}

/// Autonome tick (voor `arnet-agentd` of 1-klik "Volgende stap uitvoeren"): voert max. 1 open stap uit.
pub fn run_plan_tick(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    endpoints: &Endpoints,
    plan_id: i64,
) -> Result<PlanTickResult, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: autonome uitvoering is gepauzeerd".into());
    }
    let detail = get_plan_detail(conn, plan_id)?;
    if detail.plan.status != "actief" {
        return Ok(PlanTickResult {
            executed: false,
            step: None,
            message: format!("Plan staat op '{}' (niet actief).", detail.plan.status),
        });
    }
    let Some(next) = detail.steps.into_iter().find(|s| s.status == "gepland") else {
        return Ok(PlanTickResult {
            executed: false,
            step: None,
            message: "Alle geplande stappen van dit Exposure-plan zijn al uitgevoerd.".into(),
        });
    };
    let done = execute_plan_step(conn, paths, settings, endpoints, next.id)?;
    Ok(PlanTickResult {
        executed: true,
        message: format!("Stap '{}' uitgevoerd: {}", done.title, done.outcome),
        step: Some(done),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::exposure::{save_campaign, CampaignInput};
    use crate::exposure_discovery::{add_prospect, NewProspectInput};
    use crate::store::set_emergency_stop;

    fn setup() -> (tempfile::TempDir, Paths, Connection, i64) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("c"), data_dir: dir.path().join("d") };
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.data_dir).unwrap();
        let conn = db::open(&paths).unwrap();
        let c = save_campaign(
            &conn,
            &paths,
            None,
            CampaignInput {
                name: "Mega Launch".into(),
                product_name: "Arnet Pro".into(),
                website_url: "https://arnet.nl/pro".into(),
                niche: "ai productivity".into(),
                max_budget_cents: 100_000,
                ..Default::default()
            },
        )
        .unwrap();
        (dir, paths, conn, c.id)
    }

    #[test]
    fn groot_exposure_plan_genereren_activeren_en_autonoom_uitvoeren() {
        let (_dir, paths, conn, cid) = setup();
        // Voeg alvast 1 clipper toe zodat de outreach-stap direct een echt concept maakt
        add_prospect(
            &conn,
            &paths,
            cid,
            NewProspectInput {
                platform: "tiktok".into(),
                handle: "@aiclips".into(),
                display_name: "AI Clips".into(),
                profile_url: "https://www.tiktok.com/@aiclips".into(),
                category: "clipper".into(),
                contact_channel: "email".into(),
                contact_value: "hi@aiclips.io".into(),
                ..Default::default()
            },
        )
        .unwrap();

        let plan = generate_exposure_plan(&conn, &paths, cid, 30).unwrap();
        assert_eq!(plan.plan.status, "concept");
        assert_eq!(plan.steps.len(), 7);

        // Uitvoeren vóór goedkeuring wordt geweigerd
        assert!(execute_plan_step(&conn, &paths, &Settings::default(), &Endpoints::default(), plan.steps[0].id).is_err());

        // Goedkeuren & activeren koppelt echte taken
        let active = approve_and_activate_plan(&conn, &paths, plan.plan.id).unwrap();
        assert_eq!(active.plan.status, "actief");
        assert!(active.steps.iter().all(|s| s.task_id.is_some()));

        // Stap 1 (content): maakt 7 conceptposts aan
        let tick1 = run_plan_tick(&conn, &paths, &Settings::default(), &Endpoints::default(), plan.plan.id).unwrap();
        assert!(tick1.executed);
        assert_eq!(exposure_publish::list_publications(&conn, cid).unwrap().len(), 7);

        // Stap 3 (outreach) direct uitvoeren -> maakt echt outreach-concept aan
        let outreach_step = active.steps.iter().find(|s| s.step_kind == "outreach").unwrap();
        let done_out = execute_plan_step(&conn, &paths, &Settings::default(), &Endpoints::default(), outreach_step.id).unwrap();
        assert_eq!(done_out.status, "wacht_goedkeuring");
        assert_eq!(exposure_outreach::list_outreach(&conn, cid).unwrap().len(), 1);

        // Stap 4 (publish) -> biedt 6 niet-Snapchat posts aan bij Goedkeuringen
        let pub_step = active.steps.iter().find(|s| s.step_kind == "publish").unwrap();
        let done_pub = execute_plan_step(&conn, &paths, &Settings::default(), &Endpoints::default(), pub_step.id).unwrap();
        assert_eq!(done_pub.status, "wacht_goedkeuring");

        // Stap 7 (optimize) -> slaat echte les op in growth_memory
        let opt_step = active.steps.iter().find(|s| s.step_kind == "optimize").unwrap();
        let done_opt = execute_plan_step(&conn, &paths, &Settings::default(), &Endpoints::default(), opt_step.id).unwrap();
        assert_eq!(done_opt.status, "klaar");
        assert!(growth_memory::lessons(&conn, None).unwrap().iter().any(|l| l.title.contains("Mega Launch")));

        // Noodstop blokkeert ticks
        set_emergency_stop(&paths, true, "test").unwrap();
        assert!(run_plan_tick(&conn, &paths, &Settings::default(), &Endpoints::default(), plan.plan.id).unwrap_err().contains("noodstop"));
    }
}
