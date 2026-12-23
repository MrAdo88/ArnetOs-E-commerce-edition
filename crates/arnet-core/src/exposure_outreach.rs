//! ARNET Exposure — Geautomatiseerde Outreach, Tariefaanvraag, Deals & Clip-Verificatie (Fase 3).
//!
//! Veiligheid & platformregels (`CLAUDE.md §3`):
//! - Geen enkel bericht met `[tussen haken]` mag ter goedkeuring of verzending worden aangeboden.
//! - Accounts met status `opt_out` worden hard geblokkeerd voor alle nieuwe outreach.
//! - Daglimiet op verzonden/aangevraagde outreach per campagne (standaard 20/dag, gemeten met
//!   `db::local_day_start()`).
//! - Elke uitgaande outreach en elke financiële deal gaat via `approvals::request` (`approvals.rs`)
//!   met een echte taak (`tasks.rs`) en actielogboek (`append_log`).
//! - Voor DM/contactformulier genereert ARNET een veilige `BrowserWorkflowRequest` met strikte
//!   domein-allowlist en automatische inlog-/CAPTCHA-overdracht (nooit CAPTCHA's omzeilen!).
//! - Uitbetalingen bij CPM/hybride/flat-fee/bundel/affiliate deals worden berekend via
//!   `exposure::calculate_deal_payout` en overschrijden nooit het budget- of dealplafond.

use crate::approvals::{self, Request as ApprovalRequest};
use crate::db::{self, err, euro, Cents};
use crate::exposure::{self, calculate_deal_payout, DealCalcInput, ExposureCampaign};
use crate::exposure_discovery::{self, ExposureProspect};
use crate::exposure_tools;
use crate::store::{append_log, emergency_active, now, Paths};
use crate::tasks;
use crate::utm::{self, NewLink};
use chrono::{Duration, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

pub const OUTREACH_AGENT: &str = "marketing";
pub const DEFAULT_DAILY_OUTREACH_LIMIT: i64 = 20;
pub const OUTREACH_CHANNELS: [&str; 4] = ["email", "form", "dm", "modmail"];
pub const DEAL_STATUSES: [&str; 6] = ["voorstel", "wacht_goedkeuring", "actief", "geverifieerd", "uitbetaald", "geannuleerd"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposureOutreach {
    pub id: i64,
    pub campaign_id: i64,
    pub prospect_id: i64,
    pub prospect_handle: String,
    pub prospect_platform: String,
    pub channel: String,
    pub subject: String,
    pub body: String,
    pub deal_offer_summary: String,
    pub approval_id: Option<i64>,
    pub status: String,
    pub follow_up_after_days: i64,
    pub next_follow_up_at: Option<String>,
    pub sent_at: Option<String>,
    pub reply_text: String,
    pub asked_rate_cents: Option<Cents>,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DraftBatchInput {
    pub campaign_id: i64,
    pub prospect_ids: Vec<i64>,
    #[serde(default)]
    pub deal_offer_summary: String,
    #[serde(default = "default_followup_days")]
    pub follow_up_after_days: i64,
    /// Optionele toonkeuze: `"dm_vlot"` | `"email_zakelijk"` | `"reddit_community"` | `None` (automatisch op kanaal).
    #[serde(default)]
    pub tone: Option<String>,
}

fn default_followup_days() -> i64 {
    4
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DraftBatchResult {
    pub created: usize,
    pub skipped_opt_out: usize,
    pub items: Vec<ExposureOutreach>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OutreachReplyInput {
    pub reply_text: String,
    #[serde(default)]
    pub asked_rate_cents: Option<Cents>,
    #[serde(default)]
    pub opt_out: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposureDeal {
    pub id: i64,
    pub campaign_id: i64,
    pub prospect_id: i64,
    pub prospect_handle: String,
    pub prospect_platform: String,
    pub deal_type: String,
    pub base_fee_cents: Cents,
    pub cpm_rate_cents: Cents,
    pub min_views_threshold: i64,
    pub max_payout_cents: Cents,
    pub bundle_clip_count: i64,
    pub commission_pct: f64,
    pub tracking_utm_url: String,
    pub coupon_code: String,
    pub counting_days: i64,
    pub approval_id: Option<i64>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NewDealInput {
    pub prospect_id: i64,
    pub deal_type: String,
    #[serde(default)]
    pub base_fee_cents: Cents,
    #[serde(default)]
    pub cpm_rate_cents: Cents,
    #[serde(default)]
    pub min_views_threshold: i64,
    #[serde(default)]
    pub max_payout_cents: Cents,
    #[serde(default = "default_one")]
    pub bundle_clip_count: i64,
    #[serde(default)]
    pub commission_pct: f64,
    #[serde(default)]
    pub coupon_code: String,
    #[serde(default = "default_counting_days")]
    pub counting_days: i64,
}

fn default_one() -> i64 {
    1
}
fn default_counting_days() -> i64 {
    14
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposureClipVerification {
    pub id: i64,
    pub deal_id: i64,
    pub clip_url: String,
    pub is_live: bool,
    pub has_required_link_or_tag: bool,
    pub measured_views: Option<i64>,
    pub calculated_payout_cents: Cents,
    pub checked_at: String,
    pub notes: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct VerifyClipInput {
    pub clip_url: String,
    /// `true` = haal echte live metadata op via `yt-dlp`; `false` = handmatige/geteste verificatie.
    #[serde(default)]
    pub use_ytdlp: bool,
    #[serde(default)]
    pub required_keyword: String,
    #[serde(default)]
    pub manual_is_live: Option<bool>,
    #[serde(default)]
    pub manual_has_link: Option<bool>,
    #[serde(default)]
    pub manual_views: Option<i64>,
    #[serde(default)]
    pub attributed_revenue_cents: Cents,
    #[serde(default)]
    pub notes: String,
}

const SELECT_OUTREACH: &str = "SELECT o.id, o.campaign_id, o.prospect_id, p.handle, p.platform, o.channel, o.subject, o.body, o.deal_offer_summary, o.approval_id, o.status, o.follow_up_after_days, o.next_follow_up_at, o.sent_at, o.reply_text, o.asked_rate_cents, o.created_at FROM exposure_outreach o JOIN exposure_prospects p ON p.id = o.prospect_id";

const SELECT_DEALS: &str = "SELECT d.id, d.campaign_id, d.prospect_id, p.handle, p.platform, d.deal_type, d.base_fee_cents, d.cpm_rate_cents, d.min_views_threshold, d.max_payout_cents, d.bundle_clip_count, d.commission_pct, d.tracking_utm_url, d.coupon_code, d.counting_days, d.approval_id, d.status, d.created_at, d.updated_at FROM exposure_deals d JOIN exposure_prospects p ON p.id = d.prospect_id";

fn outreach_row(r: &Row) -> rusqlite::Result<ExposureOutreach> {
    Ok(ExposureOutreach {
        id: r.get(0)?,
        campaign_id: r.get(1)?,
        prospect_id: r.get(2)?,
        prospect_handle: r.get(3)?,
        prospect_platform: r.get(4)?,
        channel: r.get(5)?,
        subject: r.get(6)?,
        body: r.get(7)?,
        deal_offer_summary: r.get(8)?,
        approval_id: r.get(9)?,
        status: r.get(10)?,
        follow_up_after_days: r.get(11)?,
        next_follow_up_at: r.get(12)?,
        sent_at: r.get(13)?,
        reply_text: r.get(14)?,
        asked_rate_cents: r.get(15)?,
        created_at: r.get(16)?,
    })
}

fn deal_row(r: &Row) -> rusqlite::Result<ExposureDeal> {
    Ok(ExposureDeal {
        id: r.get(0)?,
        campaign_id: r.get(1)?,
        prospect_id: r.get(2)?,
        prospect_handle: r.get(3)?,
        prospect_platform: r.get(4)?,
        deal_type: r.get(5)?,
        base_fee_cents: r.get(6)?,
        cpm_rate_cents: r.get(7)?,
        min_views_threshold: r.get(8)?,
        max_payout_cents: r.get(9)?,
        bundle_clip_count: r.get(10)?,
        commission_pct: r.get(11)?,
        tracking_utm_url: r.get(12)?,
        coupon_code: r.get(13)?,
        counting_days: r.get(14)?,
        approval_id: r.get(15)?,
        status: r.get(16)?,
        created_at: r.get(17)?,
        updated_at: r.get(18)?,
    })
}

fn verification_row(r: &Row) -> rusqlite::Result<ExposureClipVerification> {
    let is_live: i64 = r.get(3)?;
    let has_link: i64 = r.get(4)?;
    Ok(ExposureClipVerification {
        id: r.get(0)?,
        deal_id: r.get(1)?,
        clip_url: r.get(2)?,
        is_live: is_live != 0,
        has_required_link_or_tag: has_link != 0,
        measured_views: r.get(5)?,
        calculated_payout_cents: r.get(6)?,
        checked_at: r.get(7)?,
        notes: r.get(8)?,
    })
}

/// Detecteert niet-ingevulde `[placeholders]` zodat ze nooit naar buiten gaan.
pub fn has_placeholder(text: &str) -> bool {
    let mut open = None;
    for (i, ch) in text.char_indices() {
        if ch == '[' {
            open = Some(i);
        } else if ch == ']' {
            if let Some(start) = open {
                if i > start + 1 {
                    return true;
                }
            }
            open = None;
        }
    }
    false
}

/// Schrijft een natuurlijk, gepersonaliseerd tarief- & promo-verzoek op maat van het account en de gekozen toon.
pub fn build_personalized_message(
    campaign: &ExposureCampaign,
    prospect: &ExposureProspect,
    deal_offer_summary: &str,
) -> (String, String) {
    build_personalized_message_with_tone(campaign, prospect, deal_offer_summary, None)
}

pub fn build_personalized_message_with_tone(
    campaign: &ExposureCampaign,
    prospect: &ExposureProspect,
    deal_offer_summary: &str,
    tone: Option<&str>,
) -> (String, String) {
    let product = if campaign.product_name.trim().is_empty() {
        campaign.name.as_str()
    } else {
        campaign.product_name.as_str()
    };
    let link_line = if !campaign.utm_base_url.trim().is_empty() {
        format!("\nLink: {}", campaign.utm_base_url)
    } else if !campaign.website_url.trim().is_empty() {
        format!("\nLink: {}", campaign.website_url)
    } else {
        String::new()
    };
    let offer = if !deal_offer_summary.trim().is_empty() {
        deal_offer_summary.trim().to_string()
    } else {
        exposure::deal_model_label(&campaign.preferred_deal_model).to_string()
    };
    let is_en = prospect.language.eq_ignore_ascii_case("en") || campaign.language.eq_ignore_ascii_case("en");
    let chosen_tone = tone
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| match prospect.contact_channel.as_str() {
            "modmail" => "reddit_community",
            "email" => "email_zakelijk",
            _ => "dm_vlot",
        });

    if chosen_tone == "reddit_community" {
        let subject = if is_en {
            format!("Mod approval / sponsor inquiry for {product} in {}", prospect.handle)
        } else {
            format!("Vraag aan mods over sponsor/promo voor {product} in {}", prospect.handle)
        };
        let body = if is_en {
            format!(
                "Hi {} mods,\n\n\
                 Before posting anything, we want to respectfully check your community rules. \
                 We run {product} ({}) and would love to know if sponsored posts, AMA's or giveaways are allowed in {} and what the guidelines/rates are.{link_line}\n\n\
                 Thanks for your time!",
                prospect.handle,
                if campaign.niche.is_empty() { "our niche" } else { &campaign.niche },
                prospect.handle
            )
        } else {
            format!(
                "Hoi moderators van {},\n\n\
                 We willen jullie communityregels netjes respecteren voordat we iets delen. \
                 We bouwen aan {product} en vragen ons af of een gesponsorde post, waardevolle demo of actie in {} mogelijk is, en wat jullie voorwaarden of tarieven daarvoor zijn.{link_line}\n\n\
                 Alvast bedankt voor jullie reactie!",
                prospect.handle, prospect.handle
            )
        };
        return (subject, body);
    }

    if chosen_tone == "dm_vlot" {
        let subject = if is_en {
            format!("Quick collab / promo question ({product})")
        } else {
            format!("Korte promo / clipper vraag ({product})")
        };
        let body = if is_en {
            format!(
                "Hey {}! Love your {} clips ({}). We're promoting {product} and looking for clippers/pages to push it.{link_line}\n\n\
                 Open to a paid promo or clipping deal ({offer})? What do you charge per clip/post?\n\
                 (No interest? Just let me know and I won't follow up.)",
                prospect.display_name, prospect.platform, prospect.handle
            )
        } else {
            format!(
                "Hey {}! Sterke content op {} ({}). We willen {product} hard laten groeien en zoeken clippers/pagina's voor promo.{link_line}\n\n\
                 Sta je open voor een betaalde promo of clipper-deal ({offer})? Wat vraag jij per clip/post?\n\
                 (Geen interesse? Zeg het gerust, dan stuur ik niets meer.)",
                prospect.display_name, prospect.platform, prospect.handle
            )
        };
        return (subject, body);
    }

    if is_en {
        let subject = format!("Promo / clipping inquiry for {product} ({})", prospect.handle);
        let body = format!(
            "Hi {},\n\n\
             I came across your {} account ({}) and really like your content style. \
             We're currently looking for strong clippers and niche pages to promote {product}.{link_line}\n\n\
             Are you open to a paid promo or clipping collaboration? We work with {offer}, \
             and I'd love to hear what you charge for a clip, post, or shoutout (and your conditions).\n\n\
             If you prefer not to receive collab messages, just let me know and I'll remove you right away.\n\n\
             Best regards",
            prospect.display_name, prospect.platform, prospect.handle
        );
        (subject, body)
    } else {
        let subject = format!("Samenwerking / promo aanvraag voor {product} ({})", prospect.handle);
        let body = format!(
            "Hoi {},\n\n\
             Ik zag je {}-account ({}) voorbijkomen en je stijl past supergoed bij {product}.{link_line}\n\n\
             Ik wil graag extra exposure voor {product} en vroeg me af of je openstaat voor een promo, clip of shoutout op jouw account. \
             Wij denken aan: {offer}. Wat vraag jij hiervoor en wat zijn je mogelijkheden/tarieven?\n\n\
             Heb je hier geen interesse in? Laat het gerust even weten, dan stuur ik je geen vervolgbericht meer.\n\n\
             Groeten",
            prospect.display_name, prospect.platform, prospect.handle
        );
        (subject, body)
    }
}

pub fn get_outreach(conn: &Connection, id: i64) -> Result<ExposureOutreach, String> {
    conn.query_row(&format!("{SELECT_OUTREACH} WHERE o.id = ?1"), [id], outreach_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Outreach-bericht #{id} niet gevonden"))
}

pub fn list_outreach(conn: &Connection, campaign_id: i64) -> Result<Vec<ExposureOutreach>, String> {
    let mut stmt = conn
        .prepare(&format!("{SELECT_OUTREACH} WHERE o.campaign_id = ?1 ORDER BY o.id DESC"))
        .map_err(err)?;
    let rows = stmt.query_map([campaign_id], outreach_row).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

/// Telt hoeveel outreach-berichten vandaag (lokale tijd → UTC grens via `db::local_day_start`) al zijn aangevraagd of verzonden.
pub fn outreach_today_count(conn: &Connection, campaign_id: i64) -> Result<i64, String> {
    let start = db::local_day_start();
    conn.query_row(
        "SELECT COUNT(*) FROM exposure_outreach
         WHERE campaign_id = ?1
           AND status IN ('wacht_goedkeuring', 'verzonden', 'reactie')
           AND created_at >= ?2",
        params![campaign_id, start],
        |r| r.get(0),
    )
    .map_err(err)
}

pub fn draft_batch_outreach(
    conn: &Connection,
    paths: &Paths,
    input: DraftBatchInput,
) -> Result<DraftBatchResult, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: outreach opstellen is geblokkeerd".into());
    }
    let campaign = exposure::get_campaign(conn, input.campaign_id)?;
    let follow_days = input.follow_up_after_days.clamp(1, 30);
    let mut created = 0usize;
    let mut skipped_opt_out = 0usize;
    let mut items = Vec::new();

    for pid in input.prospect_ids {
        let p = exposure_discovery::get_prospect(conn, pid)?;
        if p.campaign_id != campaign.id {
            continue;
        }
        if p.status == "opt_out" {
            skipped_opt_out += 1;
            continue;
        }
        let channel = if OUTREACH_CHANNELS.contains(&p.contact_channel.as_str()) {
            p.contact_channel.as_str()
        } else if p.platform == "reddit" {
            "modmail"
        } else {
            "dm"
        };
        let (subject, body) = build_personalized_message_with_tone(
            &campaign,
            &p,
            &input.deal_offer_summary,
            input.tone.as_deref(),
        );
        let ts = now();
        conn.execute(
            "INSERT INTO exposure_outreach
             (campaign_id, prospect_id, channel, subject, body, deal_offer_summary, status, follow_up_after_days, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'concept', ?7, ?8)",
            params![campaign.id, p.id, channel, subject, body, input.deal_offer_summary.trim(), follow_days, ts],
        )
        .map_err(err)?;
        let oid = conn.last_insert_rowid();
        conn.execute(
            "UPDATE exposure_prospects SET status = 'bericht_klaar', updated_at = ?1 WHERE id = ?2 AND status IN ('gevonden', 'geselecteerd')",
            params![ts, p.id],
        )
        .map_err(err)?;
        items.push(get_outreach(conn, oid)?);
        created += 1;
    }

    append_log(
        paths,
        OUTREACH_AGENT,
        "Exposure outreach-concepten opgesteld",
        &format!("campagne #{}, gemaakt: {created}, overgeslagen (opt-out): {skipped_opt_out}", campaign.id),
    )?;
    Ok(DraftBatchResult { created, skipped_opt_out, items })
}

pub fn update_outreach_draft(
    conn: &Connection,
    paths: &Paths,
    outreach_id: i64,
    subject: &str,
    body: &str,
) -> Result<ExposureOutreach, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: bericht aanpassen is geblokkeerd".into());
    }
    let current = get_outreach(conn, outreach_id)?;
    if current.status != "concept" {
        return Err("Alleen conceptberichten kunnen worden aangepast".into());
    }
    let body_clean = body.trim();
    if body_clean.is_empty() {
        return Err("Het bericht mag niet leeg zijn".into());
    }
    conn.execute(
        "UPDATE exposure_outreach SET subject = ?1, body = ?2 WHERE id = ?3",
        params![subject.trim(), body_clean, outreach_id],
    )
    .map_err(err)?;
    get_outreach(conn, outreach_id)
}

/// Biedt een outreach-bericht aan via `approvals.rs` (met harde placeholder-, opt-out- en daglimietcontrole).
pub fn propose_outreach_send(
    conn: &Connection,
    paths: &Paths,
    outreach_id: i64,
    daily_limit: Option<i64>,
) -> Result<ExposureOutreach, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: outreach versturen is geblokkeerd".into());
    }
    let o = get_outreach(conn, outreach_id)?;
    if o.status != "concept" {
        return Err("Dit outreach-bericht staat niet meer in concept".into());
    }
    let p = exposure_discovery::get_prospect(conn, o.prospect_id)?;
    if p.status == "opt_out" {
        return Err(format!("{} staat op opt-out en mag nooit meer benaderd worden", p.handle));
    }
    if has_placeholder(&o.subject) || has_placeholder(&o.body) {
        return Err("Vul eerst alle tekst tussen [haken] in voordat dit bericht ter goedkeuring mag".into());
    }
    let limit = daily_limit.unwrap_or(DEFAULT_DAILY_OUTREACH_LIMIT).clamp(1, 100);
    let today_used = outreach_today_count(conn, o.campaign_id)?;
    if today_used >= limit {
        return Err(format!(
            "Daglimiet voor outreach bereikt ({today_used}/{limit} vandaag). Probeer het morgen opnieuw om spamblokkades te voorkomen."
        ));
    }

    let task = tasks::create(
        conn,
        OUTREACH_AGENT,
        &format!("Exposure outreach naar {} ({})", p.handle, p.platform),
        &format!("Kanaal: {}\nOnderwerp: {}\n\n{}", o.channel, o.subject, o.body),
        false,
    )?;
    let approval = approvals::request(
        conn,
        paths,
        ApprovalRequest {
            task_id: task.id,
            agent_id: OUTREACH_AGENT,
            kind: approvals::ACTIE,
            title: &format!("Promo-aanvraag sturen naar {} ({})", p.handle, p.platform),
            detail: &format!("Kanaal: {} ({})\nOnderwerp: {}", o.channel, p.contact_value, o.subject),
            amount_cents: None,
            platform: None,
        },
    )?;

    conn.execute(
        "UPDATE exposure_outreach SET approval_id = ?1, status = 'wacht_goedkeuring' WHERE id = ?2",
        params![approval.id, outreach_id],
    )
    .map_err(err)?;
    append_log(
        paths,
        OUTREACH_AGENT,
        "Exposure outreach ter goedkeuring aangeboden",
        &format!("outreach #{outreach_id} naar {} via {} (goedkeuring #{})", p.handle, o.channel, approval.id),
    )?;
    get_outreach(conn, outreach_id)
}

/// Markeert een goedgekeurd outreach-bericht als verzonden en plant de automatische follow-up datum.
pub fn mark_outreach_sent(conn: &Connection, paths: &Paths, outreach_id: i64) -> Result<ExposureOutreach, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: verzendstatus bijwerken is geblokkeerd".into());
    }
    let o = get_outreach(conn, outreach_id)?;
    let p = exposure_discovery::get_prospect(conn, o.prospect_id)?;
    if p.status == "opt_out" {
        return Err("Account staat op opt-out".into());
    }
    let ts = now();
    let follow_at = (Utc::now() + Duration::days(o.follow_up_after_days.max(1)))
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string();
    conn.execute(
        "UPDATE exposure_outreach SET status = 'verzonden', sent_at = ?1, next_follow_up_at = ?2 WHERE id = ?3",
        params![ts, follow_at, outreach_id],
    )
    .map_err(err)?;
    conn.execute(
        "UPDATE exposure_prospects SET status = 'benaderd', updated_at = ?1 WHERE id = ?2",
        params![ts, p.id],
    )
    .map_err(err)?;
    append_log(paths, OUTREACH_AGENT, "Exposure outreach verzonden", &format!("{} via {}", p.handle, o.channel))?;
    get_outreach(conn, outreach_id)
}

/// Legt het antwoord en gevraagde tarief (of opt-out) van een clipper/account vast.
pub fn record_outreach_reply(
    conn: &Connection,
    paths: &Paths,
    outreach_id: i64,
    input: OutreachReplyInput,
) -> Result<ExposureOutreach, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: reactie vastleggen is geblokkeerd".into());
    }
    let o = get_outreach(conn, outreach_id)?;
    if let Some(rate) = input.asked_rate_cents {
        if rate < 0 {
            return Err("Gevraagd tarief kan niet negatief zijn".into());
        }
    }
    let ts = now();
    conn.execute(
        "UPDATE exposure_outreach
         SET status = 'reactie', reply_text = ?1, asked_rate_cents = ?2, next_follow_up_at = NULL
         WHERE id = ?3",
        params![input.reply_text.trim(), input.asked_rate_cents, outreach_id],
    )
    .map_err(err)?;
    let new_prospect_status = if input.opt_out {
        "opt_out"
    } else if input.asked_rate_cents.is_some() {
        "tarief_bekend"
    } else {
        "reactie_ontvangen"
    };
    conn.execute(
        "UPDATE exposure_prospects SET status = ?1, updated_at = ?2 WHERE id = ?3",
        params![new_prospect_status, ts, o.prospect_id],
    )
    .map_err(err)?;
    append_log(
        paths,
        "gebruiker",
        "Exposure reactie vastgelegd",
        &format!(
            "{}: status {new_prospect_status}{}",
            o.prospect_handle,
            input.asked_rate_cents.map(|c| format!(", gevraagd tarief: {}", euro(c))).unwrap_or_default()
        ),
    )?;
    get_outreach(conn, outreach_id)
}

/// Geeft verzonden berichten waarvan de follow-up datum is verstreken zonder reactie.
pub fn due_followups(conn: &Connection, campaign_id: i64) -> Result<Vec<ExposureOutreach>, String> {
    let cutoff = now();
    let mut stmt = conn
        .prepare(&format!(
            "{SELECT_OUTREACH}
             WHERE o.campaign_id = ?1
               AND o.status = 'verzonden'
               AND o.next_follow_up_at IS NOT NULL
               AND o.next_follow_up_at <= ?2
               AND p.status <> 'opt_out'
             ORDER BY o.next_follow_up_at ASC"
        ))
        .map_err(err)?;
    let rows = stmt.query_map(params![campaign_id, cutoff], outreach_row).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

/// Zet met één klik een beleefd opvolg-concept klaar voor een eerder verzonden outreach-bericht (Follow-up Radar).
pub fn create_followup_draft(conn: &Connection, paths: &Paths, outreach_id: i64) -> Result<ExposureOutreach, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: follow-up opstellen is geblokkeerd".into());
    }
    let orig = get_outreach(conn, outreach_id)?;
    let prospect = exposure_discovery::get_prospect(conn, orig.prospect_id)?;
    if prospect.status == "opt_out" {
        return Err("Dit account staat op opt-out en mag geen follow-up meer ontvangen".into());
    }
    let campaign = exposure::get_campaign(conn, orig.campaign_id)?;
    let product = if campaign.product_name.trim().is_empty() {
        campaign.name.as_str()
    } else {
        campaign.product_name.as_str()
    };
    let is_en = prospect.language.eq_ignore_ascii_case("en") || campaign.language.eq_ignore_ascii_case("en");
    let subject = if is_en {
        format!("Re: {} (quick follow-up)", orig.subject)
    } else {
        format!("Re: {} (korte herinnering)", orig.subject)
    };
    let body = if is_en {
        format!(
            "Hi {},\n\n\
             Just a quick friendly bump on my earlier message about promoting {product}. \
             Are you open to sharing your rate for a clip/post? If not, no worries at all — just let me know and I won't follow up again.\n\n\
             Best regards",
            prospect.display_name
        )
    } else {
        format!(
            "Hoi {},\n\n\
             Even een korte, vriendelijke herinnering op mijn eerdere berichtje over promo voor {product}. \
             Mocht je nog plek hebben, dan hoor ik graag wat je tarief is. Geen interesse? Geen probleem — laat het even weten, dan stuur ik niets meer.\n\n\
             Groeten",
            prospect.display_name
        )
    };
    let ts = now();
    conn.execute(
        "INSERT INTO exposure_outreach
         (campaign_id, prospect_id, channel, subject, body, deal_offer_summary, status, follow_up_after_days, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'concept', ?7, ?8)",
        params![orig.campaign_id, orig.prospect_id, orig.channel, subject, body, orig.deal_offer_summary, orig.follow_up_after_days, ts],
    )
    .map_err(err)?;
    let new_id = conn.last_insert_rowid();
    conn.execute("UPDATE exposure_outreach SET next_follow_up_at = NULL WHERE id = ?1", [outreach_id])
        .map_err(err)?;
    append_log(paths, OUTREACH_AGENT, "Exposure follow-up concept gemaakt", &format!("voor {} (opvolging van #{outreach_id})", prospect.handle))?;
    get_outreach(conn, new_id)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BrowserStepInput {
    pub kind: String,
    pub url: String,
    pub field: String,
    pub value: String,
    pub label: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BrowserWorkflowRequest {
    pub title: String,
    pub allowed_domains: Vec<String>,
    pub steps: Vec<BrowserStepInput>,
}

/// Bouwt een veilige Browser-workflow voor DM / contactformulier-assistentie
/// (strikte domein-allowlist + automatische overdracht bij inloggen of CAPTCHA).
pub fn build_browser_handover_workflow(
    prospect: &ExposureProspect,
    outreach: &ExposureOutreach,
) -> Result<BrowserWorkflowRequest, String> {
    let target_url = if outreach.channel == "modmail" && prospect.contact_value.starts_with("https://") {
        prospect.contact_value.clone()
    } else {
        prospect.profile_url.clone()
    };
    let domain = crate::browser::host(&target_url);
    if domain.is_empty() {
        return Err("Kon domein van profiel-URL niet lezen".into());
    }
    Ok(BrowserWorkflowRequest {
        title: format!("Exposure {} naar {}", outreach.channel.to_uppercase(), prospect.handle),
        allowed_domains: vec![domain],
        steps: vec![
            BrowserStepInput {
                kind: "open".into(),
                url: target_url,
                field: String::new(),
                value: String::new(),
                label: format!("Open {} ({}) — log zelf in bij inlogscherm of CAPTCHA", prospect.handle, prospect.platform),
            },
            BrowserStepInput {
                kind: "fill".into(),
                url: String::new(),
                field: "bericht".into(),
                value: outreach.body.clone(),
                label: "Conceptbericht klaarzetten (versturen altijd pas na jouw bevestiging)".into(),
            },
        ],
    })
}

// --- Deals & Live Clip-Verificatie ---

pub fn get_deal(conn: &Connection, id: i64) -> Result<ExposureDeal, String> {
    conn.query_row(&format!("{SELECT_DEALS} WHERE d.id = ?1"), [id], deal_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Exposure-deal #{id} niet gevonden"))
}

pub fn list_deals(conn: &Connection, campaign_id: i64) -> Result<Vec<ExposureDeal>, String> {
    let mut stmt = conn
        .prepare(&format!("{SELECT_DEALS} WHERE d.campaign_id = ?1 ORDER BY d.id DESC"))
        .map_err(err)?;
    let rows = stmt.query_map([campaign_id], deal_row).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

pub fn create_deal(
    conn: &Connection,
    paths: &Paths,
    campaign_id: i64,
    input: NewDealInput,
) -> Result<ExposureDeal, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: deal aanmaken is geblokkeerd".into());
    }
    let campaign = exposure::get_campaign(conn, campaign_id)?;
    let prospect = exposure_discovery::get_prospect(conn, input.prospect_id)?;
    if prospect.campaign_id != campaign.id {
        return Err("Dit account hoort niet bij deze campagne".into());
    }
    if !exposure::DEAL_MODELS.contains(&input.deal_type.as_str()) {
        return Err("Onbekend dealmodel".into());
    }
    if input.base_fee_cents < 0 || input.cpm_rate_cents < 0 || input.max_payout_cents < 0 {
        return Err("Bedragen mogen niet negatief zijn".into());
    }
    let exposure_cap = if input.max_payout_cents > 0 { input.max_payout_cents } else { input.base_fee_cents };
    if campaign.max_budget_cents > 0 && campaign.spent_cents.saturating_add(exposure_cap) > campaign.max_budget_cents {
        return Err(format!(
            "Deze deal ({}) overschrijdt het resterende campagnebudget ({})",
            euro(exposure_cap),
            euro((campaign.max_budget_cents - campaign.spent_cents).max(0))
        ));
    }

    let tracking_utm_url = if campaign.website_url.trim().is_empty() {
        String::new()
    } else {
        utm::build(&NewLink {
            base: campaign.website_url.clone(),
            source: prospect.platform.clone(),
            medium: prospect.category.clone(),
            campaign: format!("exp-{}", utm::clean_value(&campaign.name)),
            term: String::new(),
            content: utm::clean_value(prospect.handle.trim_start_matches('@')),
        })?
    };

    let ts = now();
    conn.execute(
        "INSERT INTO exposure_deals
         (campaign_id, prospect_id, deal_type, base_fee_cents, cpm_rate_cents, min_views_threshold,
          max_payout_cents, bundle_clip_count, commission_pct, tracking_utm_url, coupon_code,
          counting_days, status, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 'voorstel', ?13, ?13)",
        params![
            campaign.id,
            prospect.id,
            input.deal_type,
            input.base_fee_cents,
            input.cpm_rate_cents,
            input.min_views_threshold.max(0),
            input.max_payout_cents,
            input.bundle_clip_count.max(1),
            input.commission_pct.clamp(0.0, 100.0),
            tracking_utm_url,
            input.coupon_code.trim(),
            input.counting_days.max(1),
            ts,
        ],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(
        paths,
        "gebruiker",
        "Exposure deal aangemaakt",
        &format!("deal #{id} met {} ({}, plafond: {})", prospect.handle, input.deal_type, euro(exposure_cap)),
    )?;
    get_deal(conn, id)
}

/// Vraagt verplichte financiële goedkeuring aan in `approvals.rs` voordat een betaalde deal actief wordt.
pub fn propose_deal_approval(conn: &Connection, paths: &Paths, deal_id: i64) -> Result<ExposureDeal, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: deal-goedkeuring is geblokkeerd".into());
    }
    let d = get_deal(conn, deal_id)?;
    if d.status != "voorstel" {
        return Err("Alleen een deal in status 'voorstel' kan ter goedkeuring worden aangeboden".into());
    }
    let cap = if d.max_payout_cents > 0 { d.max_payout_cents } else { d.base_fee_cents };
    let task = tasks::create(
        conn,
        OUTREACH_AGENT,
        &format!("Exposure deal {} met {}", d.deal_type, d.prospect_handle),
        &format!(
            "Platform: {}\nDealtype: {}\nBasis: {}\nCPM: {}/1.000\nHarde cap: {}\nUTM: {}",
            d.prospect_platform,
            d.deal_type,
            euro(d.base_fee_cents),
            euro(d.cpm_rate_cents),
            euro(cap),
            d.tracking_utm_url
        ),
        false,
    )?;
    let approval = approvals::request(
        conn,
        paths,
        ApprovalRequest {
            task_id: task.id,
            agent_id: OUTREACH_AGENT,
            kind: if cap > 0 { approvals::UITGAVE } else { approvals::ACTIE },
            title: &format!("Clipper-deal goedkeuren: {} ({})", d.prospect_handle, d.deal_type),
            detail: &format!("Maximaal bedrag (cap): {} — platform: {}", euro(cap), d.prospect_platform),
            amount_cents: if cap > 0 { Some(cap) } else { None },
            platform: None,
        },
    )?;
    let new_status = if approval.status == approvals::AUTOMATISCH { "actief" } else { "wacht_goedkeuring" };
    conn.execute(
        "UPDATE exposure_deals SET approval_id = ?1, status = ?2, updated_at = ?3 WHERE id = ?4",
        params![approval.id, new_status, now(), deal_id],
    )
    .map_err(err)?;
    get_deal(conn, deal_id)
}

pub fn update_deal_status(conn: &Connection, paths: &Paths, deal_id: i64, status: &str) -> Result<ExposureDeal, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: dealstatus wijzigen is geblokkeerd".into());
    }
    if !DEAL_STATUSES.contains(&status) {
        return Err(format!("Onbekende dealstatus '{status}'"));
    }
    let d = get_deal(conn, deal_id)?;
    let ts = now();
    conn.execute("UPDATE exposure_deals SET status = ?1, updated_at = ?2 WHERE id = ?3", params![status, ts, deal_id])
        .map_err(err)?;
    if status == "actief" {
        conn.execute(
            "UPDATE exposure_prospects SET status = 'akkoord', updated_at = ?1 WHERE id = ?2",
            params![ts, d.prospect_id],
        )
        .map_err(err)?;
    }
    append_log(paths, "gebruiker", "Exposure dealstatus gewijzigd", &format!("deal #{deal_id}: {} -> {status}", d.status))?;
    get_deal(conn, deal_id)
}

pub fn list_verifications(conn: &Connection, deal_id: i64) -> Result<Vec<ExposureClipVerification>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, deal_id, clip_url, is_live, has_required_link_or_tag, measured_views, calculated_payout_cents, checked_at, notes
             FROM exposure_clip_verifications WHERE deal_id = ?1 ORDER BY id DESC",
        )
        .map_err(err)?;
    let rows = stmt.query_map([deal_id], verification_row).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

/// Verifieert een geplaatste clip (optioneel live via `yt-dlp`) en berekent de exacte uitbetaling met cap.
pub fn verify_clip(
    conn: &Connection,
    paths: &Paths,
    deal_id: i64,
    input: VerifyClipInput,
) -> Result<ExposureClipVerification, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: clip-verificatie is geblokkeerd".into());
    }
    let deal = get_deal(conn, deal_id)?;
    let safe_url = exposure_tools::validate_public_https_url(&input.clip_url)?;

    let (is_live, has_link, measured_views, auto_note) = if input.use_ytdlp {
        match exposure_tools::fetch_media_metadata(paths, &safe_url) {
            Ok(meta) => {
                let hay = format!("{} {}", meta.title, meta.description).to_ascii_lowercase();
                let kw = input.required_keyword.trim().to_ascii_lowercase();
                let has_kw = if kw.is_empty() { true } else { hay.contains(&kw) };
                (
                    true,
                    has_kw,
                    meta.view_count.map(|v| v as i64),
                    format!("Live gecontroleerd via yt-dlp (kanaal: {})", meta.uploader),
                )
            }
            Err(e) => (false, false, None, format!("Niet live geverifieerd via yt-dlp: {e}")),
        }
    } else {
        (
            input.manual_is_live.unwrap_or(true),
            input.manual_has_link.unwrap_or(true),
            input.manual_views,
            "Handmatig gecontroleerd".into(),
        )
    };

    let calc = if is_live && has_link {
        calculate_deal_payout(&DealCalcInput {
            deal_type: deal.deal_type.clone(),
            base_fee_cents: deal.base_fee_cents,
            cpm_rate_cents: deal.cpm_rate_cents,
            min_views_threshold: deal.min_views_threshold,
            max_payout_cents: deal.max_payout_cents,
            bundle_clip_count: deal.bundle_clip_count,
            commission_pct: deal.commission_pct,
            measured_views: measured_views.unwrap_or(0),
            attributed_revenue_cents: input.attributed_revenue_cents,
        })?
    } else {
        exposure::DealCalcResult {
            deal_type: deal.deal_type.clone(),
            payout_cents: 0,
            capped: false,
            threshold_met: false,
            effective_cpm_cents: None,
            summary: "Geen uitbetaling: clip staat niet live of mist verplichte link/tag.".into(),
        }
    };

    let notes = if input.notes.trim().is_empty() {
        format!("{auto_note}. {}", calc.summary)
    } else {
        format!("{auto_note}. {} ({})", calc.summary, input.notes.trim())
    };
    let ts = now();
    conn.execute(
        "INSERT INTO exposure_clip_verifications
         (deal_id, clip_url, is_live, has_required_link_or_tag, measured_views, calculated_payout_cents, checked_at, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            deal.id,
            safe_url,
            if is_live { 1 } else { 0 },
            if has_link { 1 } else { 0 },
            measured_views,
            calc.payout_cents,
            ts,
            notes,
        ],
    )
    .map_err(err)?;
    let vid = conn.last_insert_rowid();

    if is_live && has_link {
        conn.execute(
            "UPDATE exposure_deals SET status = 'geverifieerd', updated_at = ?1 WHERE id = ?2 AND status IN ('actief', 'voorstel')",
            params![ts, deal.id],
        )
        .map_err(err)?;
        conn.execute(
            "UPDATE exposure_prospects SET status = 'geverifieerd', updated_at = ?1 WHERE id = ?2",
            params![ts, deal.prospect_id],
        )
        .map_err(err)?;
    }

    append_log(
        paths,
        OUTREACH_AGENT,
        "Exposure clip geverifieerd",
        &format!(
            "deal #{}, live: {is_live}, link/tag: {has_link}, views: {:?}, uitbetaling: {}",
            deal.id,
            measured_views,
            euro(calc.payout_cents)
        ),
    )?;

    conn.query_row(
        "SELECT id, deal_id, clip_url, is_live, has_required_link_or_tag, measured_views, calculated_payout_cents, checked_at, notes
         FROM exposure_clip_verifications WHERE id = ?1",
        [vid],
        verification_row,
    )
    .map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::exposure::{save_campaign, CampaignInput};
    use crate::exposure_discovery::{add_prospect, update_prospect_status, NewProspectInput};

    fn setup() -> (tempfile::TempDir, Paths, Connection, i64, i64) {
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
                name: "Hoodie Drop".into(),
                product_name: "Arnet Hoodie".into(),
                website_url: "https://arnet.nl/hoodie".into(),
                preferred_deal_model: "cpm".into(),
                max_budget_cents: 30_000,
                ..Default::default()
            },
        )
        .unwrap();
        let p = add_prospect(
            &conn,
            &paths,
            c.id,
            NewProspectInput {
                platform: "tiktok".into(),
                handle: "@clipkoning".into(),
                display_name: "Clip Koning".into(),
                profile_url: "https://www.tiktok.com/@clipkoning".into(),
                category: "clipper".into(),
                contact_channel: "email".into(),
                contact_value: "deals@clipkoning.nl".into(),
                ..Default::default()
            },
        )
        .unwrap();
        (dir, paths, conn, c.id, p.id)
    }

    #[test]
    fn outreach_batch_placeholder_daglimiet_optout_en_reply() {
        let (_dir, paths, conn, cid, pid) = setup();
        let batch = draft_batch_outreach(
            &conn,
            &paths,
            DraftBatchInput {
                campaign_id: cid,
                prospect_ids: vec![pid],
                deal_offer_summary: "€2,50 per 1.000 views tot max €200".into(),
                follow_up_after_days: 3,
                tone: None,
            },
        )
        .unwrap();
        assert_eq!(batch.created, 1);
        let oid = batch.items[0].id;
        assert!(batch.items[0].body.contains("@clipkoning"));
        assert!(batch.items[0].body.contains("Arnet Hoodie"));

        // Placeholder blokkeert verzending
        update_outreach_draft(&conn, &paths, oid, "Promo", "Hoi, check [vul in]!").unwrap();
        assert!(propose_outreach_send(&conn, &paths, oid, Some(10)).unwrap_err().contains("[haken]"));

        // Geldige tekst -> goedkeuring aangemaakt
        update_outreach_draft(&conn, &paths, oid, "Promo Arnet Hoodie", "Hoi Clip Koning, wat vraag je voor een promo?").unwrap();
        let proposed = propose_outreach_send(&conn, &paths, oid, Some(1)).unwrap();
        assert_eq!(proposed.status, "wacht_goedkeuring");
        assert!(proposed.approval_id.is_some());

        // Tweede bericht op dezelfde dag overschrijdt daglimiet van 1
        let b2 = draft_batch_outreach(
            &conn,
            &paths,
            DraftBatchInput { campaign_id: cid, prospect_ids: vec![pid], deal_offer_summary: String::new(), follow_up_after_days: 3, tone: None },
        )
        .unwrap();
        assert!(propose_outreach_send(&conn, &paths, b2.items[0].id, Some(1)).unwrap_err().contains("Daglimiet"));

        // Verzonden + reactie met tarief
        let sent = mark_outreach_sent(&conn, &paths, oid).unwrap();
        assert_eq!(sent.status, "verzonden");
        let replied = record_outreach_reply(
            &conn,
            &paths,
            oid,
            OutreachReplyInput { reply_text: "Ik vraag €150 per video".into(), asked_rate_cents: Some(15_000), opt_out: false },
        )
        .unwrap();
        assert_eq!(replied.asked_rate_cents, Some(15_000));
        assert_eq!(exposure_discovery::get_prospect(&conn, pid).unwrap().status, "tarief_bekend");

        // Opt-out blokkeert nieuwe outreach
        update_prospect_status(&conn, &paths, pid, "opt_out").unwrap();
        let b3 = draft_batch_outreach(
            &conn,
            &paths,
            DraftBatchInput { campaign_id: cid, prospect_ids: vec![pid], deal_offer_summary: String::new(), follow_up_after_days: 3, tone: None },
        )
        .unwrap();
        assert_eq!(b3.created, 0);
        assert_eq!(b3.skipped_opt_out, 1);
    }

    #[test]
    fn deal_budget_plafond_goedkeuring_en_clip_verificatie() {
        let (_dir, paths, conn, cid, pid) = setup();
        // Budget is €300 (30_000 centen) -> deal van €400 wordt geweigerd!
        assert!(create_deal(
            &conn,
            &paths,
            cid,
            NewDealInput {
                prospect_id: pid,
                deal_type: "cpm".into(),
                base_fee_cents: 0,
                cpm_rate_cents: 250,
                min_views_threshold: 5_000,
                max_payout_cents: 40_000,
                bundle_clip_count: 1,
                commission_pct: 0.0,
                coupon_code: String::new(),
                counting_days: 14,
            },
        )
        .unwrap_err()
        .contains("overschrijdt"));

        // Deal van max €200 past binnen €300 budget
        let deal = create_deal(
            &conn,
            &paths,
            cid,
            NewDealInput {
                prospect_id: pid,
                deal_type: "cpm".into(),
                base_fee_cents: 0,
                cpm_rate_cents: 250,
                min_views_threshold: 10_000,
                max_payout_cents: 20_000,
                bundle_clip_count: 1,
                commission_pct: 0.0,
                coupon_code: "CLIP10".into(),
                counting_days: 14,
            },
        )
        .unwrap();
        assert!(deal.tracking_utm_url.contains("utm_content=clipkoning"));

        let approved_req = propose_deal_approval(&conn, &paths, deal.id).unwrap();
        assert!(approved_req.approval_id.is_some());

        // Clip verificatie met 100.000 views @ €2,50/1k = €250 -> hard afgetopt op €200 (20_000)
        let ver = verify_clip(
            &conn,
            &paths,
            deal.id,
            VerifyClipInput {
                clip_url: "https://www.tiktok.com/@clipkoning/video/999999".into(),
                use_ytdlp: false,
                required_keyword: String::new(),
                manual_is_live: Some(true),
                manual_has_link: Some(true),
                manual_views: Some(100_000),
                attributed_revenue_cents: 0,
                notes: "Link in bio gecontroleerd".into(),
            },
        )
        .unwrap();
        assert_eq!(ver.calculated_payout_cents, 20_000);
        assert!(ver.is_live && ver.has_required_link_or_tag);
        assert_eq!(list_verifications(&conn, deal.id).unwrap().len(), 1);
    }
}
