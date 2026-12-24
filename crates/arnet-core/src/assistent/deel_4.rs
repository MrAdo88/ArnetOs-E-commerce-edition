/// Kop waarmee een volledig resultaat begint; de app toont alles daaronder uitklapbaar.
pub const FULL_RESULT: &str = "**Volledig resultaat**";

const SUMMARY_SYSTEM: &str = "Je bent de assistent in ARNET. Je team heeft werk afgerond voor de gebruiker. Schrijf één \
duidelijk, natuurlijk bericht in de taal van de oorspronkelijke vraag: begin met de uitkomst, vat samen wat er echt is gedaan \
en gevonden, zeg eerlijk wat niet is gelukt of nog op de gebruiker wacht (bijvoorbeeld een goedkeuring), en eindig zo nodig \
met één voorstel voor de volgende stap. Gebruik alleen wat in de resultaten staat; verzin niets. Geen JSON, geen technische \
termen, geen interne nummers. Korte alinea's; een opsomming met '- ' mag.";

fn state_text(state: &str) -> &'static str {
    match state {
        COMPLETED => "klaar",
        FAILED => "mislukt",
        CANCELLED => "geannuleerd",
        BLOCKED => "loopt vast en heeft iets van jou nodig",
        APPROVAL_REQUIRED => "wacht op jouw goedkeuring",
        _ => "bezig",
    }
}

fn terminal(state: &str) -> bool {
    [COMPLETED, FAILED, CANCELLED].contains(&state)
}

fn waiting(state: &str) -> bool {
    [BLOCKED, APPROVAL_REQUIRED].contains(&state)
}

/// In de agent-runtime: zijn de werkstromen van één assistentbericht klaar, schrijf dan één
/// samenvattend antwoord. Wacht iets op de gebruiker, meld dat één keer. Geeft het aantal berichten.
/// Eén regel per werkstroom met de echte stand (klaar, niet gelukt, gestopt).
fn status_lines(tasks: &[(i64, i64, werk::WorkItem)]) -> String {
    tasks
        .iter()
        .map(|(_, _, t)| {
            let thin = t.state == werk::COMPLETED && incomplete(t);
            let mark = match t.state.as_str() {
                _ if thin => "!",
                werk::COMPLETED => "✓",
                werk::FAILED => "✗",
                _ => "–",
            };
            let state = if thin { "klaar gemeld, maar het resultaat lijkt onvolledig" } else { state_text(&t.state) };
            format!("{mark} {}: {} ({state})", t.agent_name, t.title)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn follow_up(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints) -> Result<usize, String> {
    if emergency_active(paths) {
        return Ok(0);
    }
    let groups: Vec<(i64, i64)> = {
        let mut stmt = conn
            .prepare("SELECT DISTINCT conversation_id, message_id FROM conversation_work WHERE reported < 2 ORDER BY message_id LIMIT 20")
            .map_err(err)?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
        rows
    };
    let mut written = 0;
    for (conversation_id, message_id) in groups {
        let tasks: Vec<(i64, i64, werk::WorkItem)> = {
            let mut stmt = conn
                .prepare("SELECT work_id, reported FROM conversation_work WHERE conversation_id = ?1 AND message_id = ?2 ORDER BY work_id")
                .map_err(err)?;
            let ids: Vec<(i64, i64)> = stmt.query_map(params![conversation_id, message_id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
            ids.into_iter().filter_map(|(w, rep)| crate::brain_core::werk(conn, w).ok().map(|item| (w, rep, item))).collect()
        };
        if tasks.is_empty() {
            continue;
        }
        let all_terminal = tasks.iter().all(|(_, _, t)| terminal(&t.state));
        let settled = tasks.iter().all(|(_, _, t)| terminal(&t.state) || waiting(&t.state));
        if all_terminal {
            let question = conn
                .query_row(
                    "SELECT content FROM conversation_messages WHERE conversation_id = ?1 AND display_only = 0 AND role = 'gebruiker' AND id < ?2 ORDER BY id DESC LIMIT 1",
                    params![conversation_id, message_id],
                    |r| r.get::<_, String>(0),
                )
                .optional()
                .map_err(err)?
                .unwrap_or_default();
            let results = tasks
                .iter()
                .map(|(_, _, t)| {
                    let outcome = t.result.clone().filter(|r| !r.trim().is_empty()).unwrap_or_else(|| t.next_action.clone());
                    format!("- {} ({}): {}\n  Uitkomst: {}", t.agent_name, state_text(&t.state), t.title, shorten(&outcome, 2_000))
                })
                .collect::<Vec<_>>()
                .join("\n");
            // Vroeg de gebruiker om iets te maken/schrijven (of bevestigde hij met "ja, doe maar"),
            // of leverde een specialist een uitgebreid rapport/document op? Dan krijgt hij elk volledig
            // resultaat als aparte kaart, niet alleen een ingekorte samenvatting (B88, B93).
            let explicit_work = wants_work(&question) || asks_team(&question) || consents(&question);
            let deliverables: Vec<String> = tasks
                .iter()
                .filter(|(_, _, t)| t.state == COMPLETED)
                .filter_map(|(_, _, t)| {
                    let body = t.result.as_deref().map(str::trim).filter(|r| !r.is_empty())?;
                    let substantial = body.chars().count() >= 280 || body.contains('\n');
                    if !explicit_work && !substantial {
                        return None;
                    }
                    let title = shorten(&t.title, 80);
                    let head = if title.is_empty() { t.agent_name.clone() } else { format!("{} · {}", t.agent_name, title) };
                    Some(format!("{FULL_RESULT} — {head}\n\n{}", shorten(body, 24_000)))
                })
                .collect();
            let mut prompt = format!("Oorspronkelijke vraag van de gebruiker:\n{question}\n\nResultaten van het team (echte uitkomsten):\n{results}");
            if !deliverables.is_empty() {
                prompt.push_str("\n\n(De volledige tekst staat al onder jouw bericht: herhaal hem niet, vat in 2 tot 4 zinnen samen wat er is gemaakt.)");
            }
            let speaker: String = conn
                .query_row("SELECT agent_id FROM conversations WHERE id = ?1", [conversation_id], |r| r.get(0))
                .optional()
                .map_err(err)?
                .filter(|a: &String| a != ARIA)
                .unwrap_or_else(|| "ceo".into());
            let evidence = tasks.iter().map(|(_, _, t)| format!("{} {}", t.result.clone().unwrap_or_default(), t.next_action)).collect::<Vec<_>>().join("\n");
            // Snelheid (B90): een samenvatting door de AI alleen als er meerdere resultaten
            // samen te voegen zijn. Eén resultaat (of alleen mislukte) toont ARNET zelf, zonder
            // extra modelaanroep.
            let completed = tasks.iter().filter(|(_, _, t)| t.state == COMPLETED).count();
            let summary = if completed < 2 {
                String::new()
            } else {
                match agentconfig::generate(conn, settings, endpoints, &speaker, SUMMARY_SYSTEM, &prompt) {
                    Ok(t) if !t.trim().is_empty() && opdracht::parse_json(&t).is_none() => strip_unproven(t.trim(), &evidence).0,
                    _ => String::new(),
                }
            };
            // De status komt altijd uit de echte werkstromen, nooit uit de AI (B88).
            let status = status_lines(&tasks);
            let mut text = if !summary.is_empty() {
                format!("{status}\n\n{summary}")
            } else if !deliverables.is_empty() {
                status
            } else {
                format!("{status}\n\n{}", plain_results(&tasks))
            };
            for d in &deliverables {
                text.push_str(&format!("\n\n{d}"));
            }
            // B507: programma's geïnstalleerd? Dan zegt ARIA dat het klaar is en vraagt ze of ze ze moet openen en koppelen.
            let nieuw = nog_te_koppelen(conn, settings, conversation_id);
            if !nieuw.is_empty() {
                text.push_str(&format!("\n\n{}", koppel_vraag(&nieuw)));
            }
            add_message(conn, conversation_id, "assistent", &text)?;
            conn.execute("UPDATE conversation_work SET reported = 2 WHERE conversation_id = ?1 AND message_id = ?2", params![conversation_id, message_id]).map_err(err)?;
            #[cfg(not(test))]
            if let Ok(Some(wa_phone)) = crate::whatsapp_aria::phone_for_conversation(conn, conversation_id) {
                let wa_cfg = crate::whatsapp_aria::WhatsAppAriaConfig::from_settings_env_and_keyring(settings);
                if wa_cfg.has_cloud_api_credentials() {
                    let _ = crate::whatsapp::send_whatsapp_text(
                        paths,
                        &wa_cfg.endpoints,
                        &wa_cfg.phone_number_id,
                        &wa_cfg.access_token,
                        &wa_phone,
                        &text,
                    );
                }
            }
            written += 1;
        } else if settled && tasks.iter().any(|(_, rep, t)| *rep == 0 && waiting(&t.state)) {
            let waits = tasks
                .iter()
                .filter(|(_, rep, t)| *rep == 0 && waiting(&t.state))
                .map(|(_, _, t)| format!("- {}: {} ({})", t.agent_name, t.title, if t.next_action.trim().is_empty() { state_text(&t.state).to_string() } else { shorten(&t.next_action, 300) }))
                .collect::<Vec<_>>()
                .join("\n");
            add_message(conn, conversation_id, "assistent", &format!("Het team heeft iets van je nodig voordat het verder kan:\n\n{waits}\n\nKijk bij Goedkeuringen of open het werk bij AI Workspace."))?;
            conn.execute(
                "UPDATE conversation_work SET reported = 1 WHERE conversation_id = ?1 AND message_id = ?2 AND reported = 0 AND work_id IN (SELECT id FROM work_items WHERE state IN (?3, ?4))",
                params![conversation_id, message_id, BLOCKED, APPROVAL_REQUIRED],
            )
            .map_err(err)?;
            written += 1;
        }
    }
    Ok(written)
}

/// Eenvoudige controle zonder AI (B90): een werkstroom die "klaar" meldt met een leeg resultaat
/// of alleen een belofte ("ik ga het maken") is onvolledig — nooit stil als "klaar" melden.
fn incomplete(t: &werk::WorkItem) -> bool {
    let r = t.result.clone().unwrap_or_default();
    let r = r.trim();
    // Elke zin is een belofte voor later ("ik ga het morgen schrijven") → er is nog niets.
    const LATER: [&str; 12] = ["ik ga ", "ik zal ", "we gaan ", "wij gaan ", "i will ", "i'll ", "we will ", "i am going to", "komt eraan", "volgt later", "سوف", "سأ"];
    let only_promises = r
        .split(['.', '!', '\n'])
        .map(|x| x.trim().to_lowercase())
        .filter(|x| !x.is_empty())
        .all(|x| LATER.iter().any(|k| x.contains(k)));
    r.is_empty() || only_promises || strip_unproven(r, "").0.trim().is_empty()
}

fn plain_results(tasks: &[(i64, i64, werk::WorkItem)]) -> String {
    tasks
        .iter()
        .map(|(_, _, t)| {
            let outcome = t.result.clone().filter(|r| !r.trim().is_empty()).unwrap_or_else(|| t.next_action.clone());
            // Eén afgerond resultaat: gewoon helemaal tonen als het kort genoeg is (geen extra AI).
            let limit = if tasks.len() == 1 && t.state == COMPLETED { 1_500 } else { 600 };
            format!("- {} ({}): {}", t.agent_name, state_text(&t.state), shorten(&outcome, limit))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

