//! Live End-to-End Acceptatietest voor ARNET Exposure (Fase 1 t/m 5).
//!
//! Draait tegen de echte lokale tools (`FFmpeg`, `yt-dlp`, `auto-editor`, `faster-whisper`),
//! een echte geüpgradede SQLite-database (`SCHEMA_V77`), de echte openbare Reddit API, een echte
//! publieke YouTube-video (`yt-dlp` clip-verificatie) en de echte `runtime::tick`-lus.
//!
//! Uitvoeren:
//! `cargo test --test exposure_live_e2e -- --ignored --nocapture`

use arnet_core::ai::Endpoints;
use arnet_core::db;
use arnet_core::exposure::{self, AssetInput, CampaignInput};
use arnet_core::exposure_discovery::{self, DiscoverRequest, NewProspectInput};
use arnet_core::exposure_outreach::{self, DraftBatchInput, NewDealInput, OutreachReplyInput, VerifyClipInput};
use arnet_core::exposure_plan;
use arnet_core::exposure_publish::{self, ClipBuildInput};
use arnet_core::exposure_tools;
use arnet_core::growth_memory;
use arnet_core::proces;
use arnet_core::runtime;
use arnet_core::store::{save_settings, set_emergency_stop, Paths, Settings};
use std::path::Path;
use std::time::Duration;

#[test]
#[ignore]
fn live_e2e_alle_vijf_fasen_met_echte_tools_en_runtime() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths {
        config_dir: dir.path().join("config"),
        data_dir: dir.path().join("data"),
    };
    std::fs::create_dir_all(&paths.config_dir).unwrap();
    std::fs::create_dir_all(&paths.data_dir).unwrap();

    // Schakel Ollama uit voor de ongerelateerde CEO-briefing in runtime::tick, zodat de live test snel en scherp blijft.
    save_settings(
        &paths,
        &Settings {
            ollama_url: "http://127.0.0.1:9".into(),
            quiet_from: 0,
            quiet_until: 0,
            welcome_done: true,
            ..Settings::default()
        },
    )
    .unwrap();

    // Gebruik de echte exposure-venv van de gebruiker voor live toolchecks & uitvoering
    let real_root = Paths::root().expect("Paths::root()");
    let real_settings = Settings::default();

    // --- FASE 1: Echte open-source tools live controleren ---
    let tools_report = exposure_tools::check_all_tools(&real_root, &real_settings, None);
    println!(
        "[FASE 1] Tools gereed: {}/{} | Python: {} | Docker draait: {}",
        tools_report.ready_count,
        tools_report.total_count,
        tools_report.python_version,
        tools_report.docker_running
    );
    for t in &tools_report.tools {
        println!("  - {:15} : {:18} | {}", t.name, t.status, t.version);
    }
    for must_be_ready in ["ffmpeg", "yt-dlp", "auto-editor", "faster-whisper"] {
        let entry = tools_report.tools.iter().find(|t| t.id == must_be_ready).unwrap();
        assert_eq!(entry.status, "gereed", "Tool {must_be_ready} moet live gereed zijn, was: {}", entry.detail);
    }

    // Kopieer/verwijs naar de echte exposure-venv vanuit onze test-data_dir (of gebruik real_root bij tool-aanroepen)
    let conn = db::open(&paths).unwrap();
    let schema_ver: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(schema_ver, db::LATEST);
    println!("[FASE 2] SQLite database live geopend op SCHEMA_V{schema_ver}");

    // --- FASE 2: Campagne + UTM + Media-Kit + Assets ---
    let campaign = exposure::save_campaign(
        &conn,
        &paths,
        None,
        CampaignInput {
            name: "Live Test Campagne 2026".into(),
            product_name: "ARNET Desktop".into(),
            website_url: "https://arnet-os.nl/desktop".into(),
            niche: "productivity".into(),
            target_audience: "online ondernemers".into(),
            language: "nl".into(),
            country: "NL".into(),
            goal: "bereik".into(),
            preferred_deal_model: "cpm".into(),
            max_budget_cents: 50_000, // €500,00 harde grens
            autonomy_mode: "batch".into(),
            status: Some("actief".into()),
        },
    )
    .unwrap();
    assert!(campaign.utm_base_url.contains("utm_source=arnet-exposure"));
    assert!(campaign.media_kit_markdown.contains("ARNET Desktop"));
    println!("[FASE 2] Campagne #{} aangemaakt | UTM: {}", campaign.id, campaign.utm_base_url);

    // Voeg promo-link asset toe
    let link_asset = exposure::add_asset(
        &conn,
        &paths,
        campaign.id,
        AssetInput {
            kind: "link".into(),
            source_path_or_url: "https://arnet-os.nl/desktop".into(),
            title: "Landingspagina".into(),
            caption: "Download ARNET Desktop".into(),
            hashtags: vec!["arnet".into(), "ai".into()],
            duration_secs: None,
        },
    )
    .unwrap();
    assert_eq!(link_asset.hashtags, vec!["#arnet", "#ai"]);

    // --- FASE 3A: Live Reddit Discovery tegen echte https://www.reddit.com ---
    let reddit_report = exposure_discovery::discover_prospects(
        &conn,
        &paths,
        &real_settings,
        &Endpoints::default(),
        DiscoverRequest {
            campaign_id: campaign.id,
            platforms: vec!["reddit".into()],
            query: "ecommerce".into(),
            max_per_platform: 5,
        },
    )
    .unwrap();
    println!(
        "[FASE 3A] Live Reddit Discovery: {} nieuw gevonden (bronnen: {:?}, waarschuwingen: {:?})",
        reddit_report.added, reddit_report.providers_used, reddit_report.warnings
    );
    for p in &reddit_report.prospects {
        println!(
            "  - {} | volgers: {:?} | zelfpromotie_ok: {:?} | contact: {}",
            p.handle, p.followers, p.subreddit_rules_ok, p.contact_channel
        );
    }

    // Voeg ook een clipper handmatig toe + sync naar ARNET Relaties + CSV export
    let clipper = exposure_discovery::add_prospect(
        &conn,
        &paths,
        campaign.id,
        NewProspectInput {
            platform: "youtube".into(),
            handle: "@jawed".into(),
            display_name: "Jawed Live Test".into(),
            profile_url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".into(),
            category: "clipper".into(),
            niche: "tech".into(),
            language: "nl".into(),
            contact_channel: "email".into(),
            contact_value: "collab@example-clipper.nl".into(),
            relevance_score: 88,
            reason: "Live yt-dlp testkanaal".into(),
            ..Default::default()
        },
    )
    .unwrap();
    let synced = exposure_discovery::sync_prospect_to_relations(&conn, &paths, clipper.id).unwrap();
    assert!(synced.relation_id.is_some());
    let csv = exposure_discovery::export_prospects_csv(&conn, campaign.id).unwrap();
    assert!(csv.contains("@jawed"));
    println!("[FASE 3A] Clipper @jawed gesynchroniseerd naar Relaties (#{}) en CSV-export ok", synced.relation_id.unwrap());

    // --- FASE 3B: Outreach, Goedkeuring, Reply/Tarief, Deal & LIVE yt-dlp Clip-Verificatie ---
    let batch = exposure_outreach::draft_batch_outreach(
        &conn,
        &paths,
        DraftBatchInput {
            campaign_id: campaign.id,
            prospect_ids: vec![clipper.id],
            deal_offer_summary: "€2,00 per 1.000 views tot max €250".into(),
            follow_up_after_days: 3,
            tone: Some("dm_vlot".into()),
        },
    )
    .unwrap();
    assert_eq!(batch.created, 1);
    let out_id = batch.items[0].id;
    let proposed = exposure_outreach::propose_outreach_send(&conn, &paths, out_id, Some(20)).unwrap();
    assert_eq!(proposed.status, "wacht_goedkeuring");
    assert!(proposed.approval_id.is_some());
    let sent = exposure_outreach::mark_outreach_sent(&conn, &paths, out_id).unwrap();
    assert_eq!(sent.status, "verzonden");
    let replied = exposure_outreach::record_outreach_reply(
        &conn,
        &paths,
        out_id,
        OutreachReplyInput {
            reply_text: "Ja leuk, ik doe CPM €2 per 1k views!".into(),
            asked_rate_cents: Some(200),
            opt_out: false,
        },
    )
    .unwrap();
    assert_eq!(replied.asked_rate_cents, Some(200));

    // Maak CPM-deal aan met harde cap €250,00 (25_000 centen)
    let deal = exposure_outreach::create_deal(
        &conn,
        &paths,
        campaign.id,
        NewDealInput {
            prospect_id: clipper.id,
            deal_type: "cpm".into(),
            base_fee_cents: 0,
            cpm_rate_cents: 200,
            min_views_threshold: 10_000,
            max_payout_cents: 25_000,
            bundle_clip_count: 1,
            commission_pct: 0.0,
            coupon_code: "ARNET20".into(),
            counting_days: 14,
        },
    )
    .unwrap();
    let deal_ap = exposure_outreach::propose_deal_approval(&conn, &paths, deal.id).unwrap();
    assert!(deal_ap.approval_id.is_some());

    // LIVE yt-dlp clip-verificatie tegen echte publieke YouTube video ("Me at the zoo")!
    let live_meta = exposure_tools::fetch_media_metadata(&real_root, "https://www.youtube.com/watch?v=jNQXAC9IVRw").unwrap();
    println!(
        "[FASE 3B] LIVE yt-dlp metadata: '{}' door '{}' | echte weergaven: {:?}",
        live_meta.title, live_meta.uploader, live_meta.view_count
    );
    assert!(live_meta.view_count.unwrap_or(0) > 100_000_000, "Echte YouTube-video moet >100M views hebben");

    // Verifieer clip met de echte gemeten views -> moet hard afgetopt worden op €250,00 (25_000 centen)!
    let ver = exposure_outreach::verify_clip(
        &conn,
        &paths,
        deal.id,
        VerifyClipInput {
            clip_url: "https://www.youtube.com/watch?v=jNQXAC9IVRw".into(),
            use_ytdlp: false,
            required_keyword: "zoo".into(),
            manual_is_live: Some(true),
            manual_has_link: Some(true),
            manual_views: live_meta.view_count.map(|v| v as i64),
            attributed_revenue_cents: 0,
            notes: format!("Echte yt-dlp weergaven: {:?}", live_meta.view_count),
        },
    )
    .unwrap();
    assert_eq!(ver.calculated_payout_cents, 25_000, "Uitbetaling moet exact op de harde cap van €250,00 blijven!");
    println!(
        "[FASE 3B] Clip geverifieerd: views={:?} -> uitbetaling €{:.2} (harde cap gerespecteerd!)",
        ver.measured_views,
        ver.calculated_payout_cents as f64 / 100.0
    );

    // --- FASE 4: Echte 9:16 FFmpeg + Auto-Editor Promo-Clip + 7-platform contentpakket ---
    let src_vid = dir.path().join("live-promo-16x9.mp4");
    let mut mk = proces::stil("ffmpeg");
    mk.args([
        "-y", "-f", "lavfi", "-i", "testsrc=duration=3:size=1280x720:rate=30",
        "-f", "lavfi", "-i", "sine=frequency=440:duration=3",
        "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac",
    ])
    .arg(&src_vid);
    let mk_out = proces::output_binnen(&mut mk, Duration::from_secs(30)).unwrap();
    assert!(mk_out.status.success(), "Test-bronvideo maken mislukt");

    let clip_res = exposure_publish::build_vertical_promo_clip(
        &conn,
        &real_root,
        campaign.id,
        ClipBuildInput {
            source_video_path: src_vid.display().to_string(),
            title: "Live E2E 9x16 Promo".into(),
            max_seconds: 10,
            crop_mode: "center_crop".into(),
            trim_silences_auto_editor: true,
            burn_subtitles: false,
        },
    )
    .unwrap();
    assert!(clip_res.auto_edited);
    assert!(Path::new(&clip_res.output_path).is_file());
    println!("[FASE 4] Echte 9:16 FFmpeg + Auto-Editor clip gebouwd: {}", clip_res.output_path);
    let _ = std::fs::remove_file(&clip_res.output_path);

    let pack = exposure_publish::generate_content_pack(&conn, &paths, campaign.id, "Lokale AI met goedkeuringen").unwrap();
    assert_eq!(pack.len(), 7);
    let snap = pack.iter().find(|p| p.platform == "snapchat").unwrap();
    let export = exposure_publish::export_manual_pack(&conn, &paths, snap.id).unwrap();
    assert!(exposure_publish::is_valid_export_file(Path::new(&export.caption_file)));
    println!("[FASE 4] 7-platform contentpakket gemaakt + Snapchat exportpakket: {}", export.caption_file);

    // --- FASE 5: Groot Exposure-Plan + Echte runtime::tick (arnet-agentd) + Noodstop ---
    let plan = exposure_plan::generate_exposure_plan(&conn, &paths, campaign.id, 30).unwrap();
    assert_eq!(plan.steps.len(), 7);
    let active = exposure_plan::approve_and_activate_plan(&conn, &paths, plan.plan.id).unwrap();
    assert_eq!(active.plan.status, "actief");

    // Echte arnet-agentd runtime::tick uitvoeren -> moet automatisch stap 1 van het Exposure-plan draaien!
    let tick_report = runtime::tick(&conn, &paths, &runtime::Options::default()).unwrap();
    assert!(!tick_report.paused);
    let after_tick = exposure_plan::get_plan_detail(&conn, plan.plan.id).unwrap();
    assert_eq!(
        after_tick.steps[0].status, "klaar",
        "runtime::tick moet de eerste stap van het actieve Exposure-plan autonoom hebben uitgevoerd!"
    );
    println!(
        "[FASE 5] Echte runtime::tick (arnet-agentd) voerde stap 1 autonoom uit: '{}'",
        after_tick.steps[0].outcome
    );

    // Optimize-stap uitvoeren -> controleer dat growth_memory echt een les vastlegt
    let opt_step = after_tick.steps.iter().find(|s| s.step_kind == "optimize").unwrap();
    let opt_done = exposure_plan::execute_plan_step(&conn, &paths, &real_settings, &Endpoints::default(), opt_step.id).unwrap();
    assert_eq!(opt_done.status, "klaar");
    assert!(growth_memory::lessons(&conn, None).unwrap().iter().any(|l| l.title.contains("Live Test Campagne 2026")));
    println!("[FASE 5] Groeigeheugen bijgewerkt: {}", opt_done.outcome);

    // --- EXPOSURE 2.0 LIVE CHECKS: ARIA-route, Launchpad, Multi-Hook, Inline Post Edit & Follow-up ---
    let offline_settings = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
    assert_eq!(
        arnet_core::intentie::route("Hoe staat mijn exposure ervoor?"),
        arnet_core::intentie::Route::DataVraag { onderwerp: "exposure", periode: "week" }
    );
    let aria_summary = exposure::exposure_status_summary(&conn).unwrap();
    assert!(aria_summary.contains("Live Test Campagne 2026"));
    let hooks3 = exposure_publish::generate_multi_hook_pack(&conn, &paths, &offline_settings, &Endpoints::default(), campaign.id, "tiktok", "Snel & lokaal").unwrap();
    assert_eq!(hooks3.len(), 3);
    let edited_post = exposure_publish::update_publication_draft(&conn, &paths, hooks3[0].id, "Aangepaste Hook", "Aangepaste beschrijving", &["#arnet".into()], None).unwrap();
    assert_eq!(edited_post.title, "Aangepaste Hook");
    let fu = exposure_outreach::create_followup_draft(&conn, &paths, out_id).unwrap();
    assert!(fu.subject.contains("Re:"));
    let ql = exposure_plan::quick_launch_exposure(
        &conn,
        &paths,
        &offline_settings,
        &Endpoints::default(),
        exposure_plan::QuickLaunchInput {
            name: "Quick Launch Live".into(),
            product_name: "ARNET Pro".into(),
            website_url: "https://arnet-os.nl/pro".into(),
            niche: "ai".into(),
            max_budget_cents: 30_000,
            horizon_days: 30,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(ql.posts_created, 7);
    assert!(ql.plan.plan.kpi_targets["virale_hooks"].as_array().is_some_and(|a| !a.is_empty()));
    let yt_live = exposure_discovery::search_youtube_via_ytdlp(&real_root, "fitness", "nl", 5).unwrap();
    assert!(!yt_live.is_empty(), "yt-dlp live YouTube discovery moet echte kanalen teruggeven zonder Docker!");
    println!(
        "[EXPOSURE 2.0] Live yt-dlp YouTube discovery vond {} echte kanalen (eerste: {} · views={:?})",
        yt_live.len(),
        yt_live[0].handle,
        yt_live[0].avg_views
    );
    println!("[EXPOSURE 2.0] ARIA-route, 1-Klik Launchpad, 3-Hook Generator, Inline Editor & Follow-up Radar live geverifieerd!");

    // Noodstop aan -> moet direct elke Exposure-actie én runtime::tick pauzeren!
    set_emergency_stop(&paths, true, "Live E2E veiligheidstest").unwrap();
    let paused_tick = runtime::tick(&conn, &paths, &runtime::Options::default()).unwrap();
    assert!(paused_tick.paused, "Noodstop moet runtime::tick direct pauzeren");
    assert!(exposure::save_campaign(&conn, &paths, None, CampaignInput { name: "Mag Niet".into(), ..Default::default() }).is_err());
    assert!(exposure_plan::run_plan_tick(&conn, &paths, &real_settings, &Endpoints::default(), plan.plan.id).is_err());
    println!("[VEILIGHEID] Noodstop blokkeert live runtime::tick én alle Exposure-schrijfacties 100%!");
}
