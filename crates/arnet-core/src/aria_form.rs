//! ARIA vult een formulier in de ARNET Browser in (B132, ARIA Computer Control v4 fase B).
//!
//! "Vul het zoekveld in met blauwe schoenen", "typ Jan Jansen in het veld naam": ARIA zoekt het veld
//! op de open pagina, vult de waarde in en **controleert daarna wat er echt in het veld staat**.
//! Er wordt **nooit vanzelf verstuurd**: versturen kan alleen na een klik op Bevestigen.
//!
//! Regels (niet onderhandelbaar):
//! - Nooit wachtwoorden, inlogcodes, betaalgegevens, IBAN, BSN of pincodes: zulke velden weigert
//!   ARIA altijd, ook als de gebruiker het vraagt (die vult ze zelf in).
//! - De waarde komt alleen uit de zin van de gebruiker, niet uit de pagina of een AI.
//! - ARIA leest geen ingevulde waarden van de pagina terug naar ARNET; alleen "klopt / klopt niet".
//! - Het script krijgt de waarde als JSON-tekst (geen code van buiten), en controleert vlak voor het
//!   invullen of het veld nog hetzelfde is (naam en soort), anders gebeurt er niets.
//!
//! Dit bestand levert de scripts en de keuzes; de app voert ze uit in het tabblad (`eval` met
//! antwoord) en geeft het antwoord terug.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FormField {
    /// Volgnummer van het veld op de pagina (zoals het lijst-script het telde).
    pub key: String,
    pub label: String,
    /// "text", "search", "email", "tel", "url", "number", "textarea", "select", "password", …
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub autocomplete: String,
    /// Welk formulier (volgnummer), -1 als het veld niet in een formulier staat.
    #[serde(default)]
    pub form: i64,
    /// Wachtwoord-, betaal- of andere gevoelige velden: ARIA vult ze nooit in.
    #[serde(default)]
    pub sensitive: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct FormResult {
    /// "ingevuld" (gecontroleerd), "niet_gecontroleerd", "geweigerd", "niet_gevonden", "geen_velden",
    /// "bevestigen" (versturen wacht op de gebruiker), "verstuurd" (doorgegeven) of "mislukt".
    pub status: String,
    pub field: String,
    pub form: i64,
    pub message: String,
    /// De namen van de velden die ARIA zag (om uit te kiezen).
    pub fields: Vec<String>,
}

const MAX_VALUE: usize = 500;

const SENSITIVE_WORDS: &[&str] = &[
    "password", "wachtwoord", "passwort", "pincode", "pin-code", "cvc", "cvv", "kaartnummer", "card number", "cardnumber", "creditcard", "credit card",
    "iban", "rekeningnummer", "bsn", "burgerservicenummer", "sofinummer", "verificatiecode", "inlogcode", "one-time", "2fa", "otp",
];

/// Is dit een veld dat ARIA nooit invult?
pub fn is_sensitive(kind: &str, label: &str, name: &str, autocomplete: &str) -> bool {
    let ac = autocomplete.to_lowercase();
    if kind.eq_ignore_ascii_case("password") || ac.starts_with("cc-") || ac.contains("password") || ac == "one-time-code" {
        return true;
    }
    let text = format!("{} {}", label.to_lowercase(), name.to_lowercase());
    SENSITIVE_WORDS.iter().any(|w| text.contains(w))
}

/// Script dat de zichtbare invulvelden van de pagina oplijst (JSON). Geeft geen ingevulde waarden terug.
pub const LIST_SCRIPT: &str = r#"(() => {
  try {
    const out = [];
    const els = Array.from(document.querySelectorAll('input,textarea,select'));
    els.forEach((el, i) => {
      const type = (el.tagName === 'INPUT' ? (el.getAttribute('type') || 'text') : el.tagName).toLowerCase();
      if (['hidden', 'submit', 'button', 'reset', 'image', 'file', 'checkbox', 'radio', 'range', 'color'].includes(type)) return;
      const r = el.getBoundingClientRect();
      const st = getComputedStyle(el);
      if (!(r.width > 0 && r.height > 0) || st.visibility === 'hidden' || st.display === 'none' || el.disabled || el.readOnly) return;
      let label = '';
      if (el.id) { const l = document.querySelector('label[for="' + CSS.escape(el.id) + '"]'); if (l) label = l.innerText; }
      if (!label) { const l = el.closest('label'); if (l) label = l.innerText; }
      label = (label || el.getAttribute('aria-label') || el.getAttribute('placeholder') || el.getAttribute('title') || el.getAttribute('name') || el.id || '').replace(/\s+/g, ' ').trim().slice(0, 80);
      out.push({ key: String(i), label, kind: type, name: (el.getAttribute('name') || '').slice(0, 60), autocomplete: (el.getAttribute('autocomplete') || '').slice(0, 40), form: el.form ? Array.from(document.forms).indexOf(el.form) : -1 });
    });
    return JSON.stringify(out.slice(0, 50));
  } catch (e) { return JSON.stringify({ error: String(e) }); }
})()"#;

/// Het antwoord van `eval` uitpakken: soms een JSON-tekst in een JSON-tekst.
pub fn unwrap_eval(raw: &str) -> String {
    let t = raw.trim();
    if t.starts_with('"') {
        if let Ok(s) = serde_json::from_str::<String>(t) {
            return s;
        }
    }
    t.to_string()
}

/// De velden uit het antwoord van het lijst-script; gevoelige velden worden gemarkeerd.
pub fn parse_fields(raw: &str) -> Result<Vec<FormField>, String> {
    let text = unwrap_eval(raw);
    let mut fields: Vec<FormField> = serde_json::from_str(&text).map_err(|_| "De pagina gaf geen leesbare lijst met velden".to_string())?;
    fields.truncate(50);
    for f in &mut fields {
        f.label = f.label.chars().filter(|c| !c.is_control()).take(80).collect();
        f.kind = f.kind.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(20).collect::<String>().to_lowercase();
        f.sensitive = is_sensitive(&f.kind, &f.label, &f.name, &f.autocomplete);
    }
    Ok(fields)
}

fn simple(s: &str) -> String {
    s.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Welk veld bedoelt de gebruiker? ("zoekveld", "zoeken", "search", "naam", "e-mail", …)
pub fn choose<'a>(fields: &'a [FormField], wanted: &str) -> Option<&'a FormField> {
    let w = simple(wanted).replace("zoekveld", "zoek").replace("zoekbalk", "zoek").replace("search box", "search").replace("search field", "search").replace("veld", "").replace("field", "").trim().to_string();
    let w = w.strip_prefix("het ").or_else(|| w.strip_prefix("de ")).or_else(|| w.strip_prefix("the ")).unwrap_or(&w).trim().to_string();
    if fields.len() == 1 && (w.is_empty() || ["dit", "het", "this", "it"].contains(&w.as_str())) {
        return fields.first();
    }
    if w.is_empty() {
        return None;
    }
    let is_search = ["zoek", "zoeken", "search", "find"].contains(&w.as_str());
    let is_mail = ["e mail", "email", "mail", "e mailadres", "emailadres", "mailadres"].contains(&w.as_str());
    let is_phone = ["telefoon", "telefoonnummer", "phone", "tel"].contains(&w.as_str());
    let score = |f: &FormField| -> u32 {
        let (l, n) = (simple(&f.label), simple(&f.name));
        if l == w || n == w {
            return 100;
        }
        if (is_search && (f.kind == "search" || l.contains("zoek") || l.contains("search") || n == "q" || n.contains("search") || n.contains("query")))
            || (is_mail && (f.kind == "email" || l.contains("mail") || n.contains("mail")))
            || (is_phone && (f.kind == "tel" || l.contains("telefoon") || l.contains("phone") || n.contains("phone") || n.contains("tel")))
        {
            return 80;
        }
        if !w.is_empty() && (l.contains(&w) || n.contains(&w)) {
            return 60;
        }
        0
    };
    let best = fields.iter().map(|f| (score(f), f)).filter(|(s, _)| *s > 0).max_by_key(|(s, _)| *s)?;
    // Twee velden even goed: niet gokken.
    let ties = fields.iter().filter(|f| score(f) == best.0).count();
    if ties > 1 {
        return None;
    }
    Some(best.1)
}

/// Controleert de waarde die de gebruiker zei.
pub fn clean_value(value: &str) -> Result<String, String> {
    let v = value.trim();
    if v.is_empty() || v.chars().count() > MAX_VALUE || v.chars().any(|c| c.is_control() && c != '\n') {
        return Err(format!("Geef een waarde van 1 tot {MAX_VALUE} tekens"));
    }
    Ok(v.to_string())
}

/// Script dat één veld invult en controleert. Waarde en naam gaan erin als JSON-tekst.
pub fn fill_script(field: &FormField, value: &str) -> Result<String, String> {
    if field.sensitive {
        return Err("Dit is een gevoelig veld (wachtwoord, betaalgegevens of iets dergelijks): dat vult ARIA nooit in".into());
    }
    let idx: usize = field.key.parse().map_err(|_| "Onbekend veld".to_string())?;
    let value = serde_json::to_string(&clean_value(value)?).map_err(|e| e.to_string())?;
    let name = serde_json::to_string(&field.name).map_err(|e| e.to_string())?;
    let kind = serde_json::to_string(&field.kind).map_err(|e| e.to_string())?;
    Ok(format!(
        r#"(() => {{
  try {{
    const el = Array.from(document.querySelectorAll('input,textarea,select'))[{idx}];
    if (!el) return JSON.stringify({{ ok: false, error: 'weg' }});
    const type = (el.tagName === 'INPUT' ? (el.getAttribute('type') || 'text') : el.tagName).toLowerCase();
    const ac = (el.getAttribute('autocomplete') || '').toLowerCase();
    if (type === 'password' || ac.startsWith('cc-') || ac.includes('password') || ac === 'one-time-code') return JSON.stringify({{ ok: false, error: 'gevoelig' }});
    if ((el.getAttribute('name') || '').slice(0, 60) !== {name} || type !== {kind}) return JSON.stringify({{ ok: false, error: 'veranderd' }});
    const value = {value};
    const proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : el.tagName === 'SELECT' ? HTMLSelectElement.prototype : HTMLInputElement.prototype;
    el.focus();
    Object.getOwnPropertyDescriptor(proto, 'value').set.call(el, value);
    el.dispatchEvent(new Event('input', {{ bubbles: true }}));
    el.dispatchEvent(new Event('change', {{ bubbles: true }}));
    return JSON.stringify({{ ok: el.value === value }});
  }} catch (e) {{ return JSON.stringify({{ ok: false, error: String(e) }}); }}
}})()"#
    ))
}

/// Script dat een formulier verstuurt (alleen na bevestiging). Nooit een formulier met een wachtwoordveld.
pub fn submit_script(form: i64) -> Result<String, String> {
    if form < 0 {
        return Err("Dit veld staat niet in een formulier; druk zelf op Enter of de knop op de pagina".into());
    }
    Ok(format!(
        r#"(() => {{
  try {{
    const f = document.forms[{form}];
    if (!f) return JSON.stringify({{ ok: false, error: 'weg' }});
    if (f.querySelector('input[type=password], [autocomplete^="cc-"]')) return JSON.stringify({{ ok: false, error: 'gevoelig' }});
    if (typeof f.requestSubmit === 'function') f.requestSubmit(); else f.submit();
    return JSON.stringify({{ ok: true }});
  }} catch (e) {{ return JSON.stringify({{ ok: false, error: String(e) }}); }}
}})()"#
    ))
}

#[derive(Deserialize)]
struct Outcome {
    ok: bool,
    #[serde(default)]
    error: String,
}

fn outcome(raw: &str) -> Outcome {
    serde_json::from_str(&unwrap_eval(raw)).unwrap_or(Outcome { ok: false, error: "geen antwoord".into() })
}

fn names(fields: &[FormField]) -> Vec<String> {
    fields.iter().filter(|f| !f.sensitive).map(|f| if f.label.is_empty() { f.kind.clone() } else { f.label.clone() }).collect()
}

/// Velden zoeken, het juiste kiezen, invullen en controleren. `eval` voert een script uit in het tabblad.
pub fn fill_with(eval: &dyn Fn(&str) -> Result<String, String>, wanted: &str, value: &str) -> Result<FormResult, String> {
    let value = clean_value(value)?;
    let fields = parse_fields(&eval(LIST_SCRIPT)?)?;
    let r = |status: &str, field: &str, form: i64, message: String, fields: &[FormField]| Ok(FormResult { status: status.into(), field: field.into(), form, message, fields: names(fields) });
    if fields.iter().all(|f| f.sensitive) {
        return r("geen_velden", "", -1, "Ik zie op deze pagina geen velden die ARIA mag invullen.".into(), &fields);
    }
    let Some(field) = choose(&fields, wanted) else {
        return r("niet_gevonden", "", -1, format!("Ik weet niet zeker welk veld je bedoelt. Ik zie: {}.", names(&fields).join(", ")), &fields);
    };
    let label = if field.label.is_empty() { field.kind.clone() } else { field.label.clone() };
    if field.sensitive {
        return r("geweigerd", &label, field.form, format!("\"{label}\" is een gevoelig veld (wachtwoord, betaalgegevens of iets dergelijks). Dat vult ARIA nooit in; doe dat zelf."), &fields);
    }
    let o = outcome(&eval(&fill_script(field, &value)?)?);
    if o.ok {
        let more = if field.form >= 0 { " Er is niets verstuurd; klik op Versturen als je dat wilt." } else { " Er is niets verstuurd." };
        return r("ingevuld", &label, field.form, format!("\"{label}\" is ingevuld (gecontroleerd).{more}"), &fields);
    }
    let why = match o.error.as_str() {
        "veranderd" | "weg" => "de pagina veranderde terwijl ik bezig was; probeer het nog eens",
        "gevoelig" => "het bleek een gevoelig veld; dat vult ARIA niet in",
        "" => "na het invullen stond er iets anders in het veld (de site past de tekst misschien aan)",
        _ => "de pagina gaf een fout",
    };
    r(if o.error.is_empty() { "niet_gecontroleerd" } else { "mislukt" }, &label, field.form, format!("\"{label}\" invullen lukte niet zeker: {why}."), &fields)
}

/// Versturen: zonder `confirmed` gebeurt er niets. Of de site het accepteert ziet ARNET niet: eerlijk "doorgegeven".
pub fn submit_with(eval: &dyn Fn(&str) -> Result<String, String>, form: i64, confirmed: bool) -> Result<FormResult, String> {
    let script = submit_script(form)?;
    if !confirmed {
        return Ok(FormResult { status: "bevestigen".into(), field: String::new(), form, message: "Wil je dit formulier echt versturen? Klik op Bevestigen.".into(), fields: vec![] });
    }
    let o = outcome(&eval(&script)?);
    let (status, message) = if o.ok {
        ("verstuurd", "Het formulier is verstuurd. Of de website het goed ontving, zie je op de pagina zelf; ARIA kan dat niet controleren.".to_string())
    } else if o.error == "gevoelig" {
        ("geweigerd", "Dit formulier vraagt om een wachtwoord of betaalgegevens. Dat verstuurt ARIA niet; doe dat zelf.".to_string())
    } else {
        ("mislukt", "Versturen lukte niet: het formulier is er niet meer of de pagina gaf een fout.".to_string())
    };
    Ok(FormResult { status: status.into(), field: String::new(), form, message, fields: vec![] })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn f(key: &str, label: &str, kind: &str, name: &str, ac: &str, form: i64) -> FormField {
        FormField { key: key.into(), label: label.into(), kind: kind.into(), name: name.into(), autocomplete: ac.into(), form, sensitive: is_sensitive(kind, label, name, ac) }
    }

    #[test]
    fn gevoelige_velden_herkennen() {
        assert!(is_sensitive("password", "Code", "x", ""));
        assert!(is_sensitive("text", "Kaartnummer", "", ""));
        assert!(is_sensitive("text", "", "card", "cc-number"));
        assert!(is_sensitive("text", "IBAN", "", ""));
        assert!(is_sensitive("text", "BSN", "", ""));
        assert!(is_sensitive("text", "Verificatiecode", "", "one-time-code"));
        assert!(!is_sensitive("search", "Zoeken", "q", ""));
        assert!(!is_sensitive("email", "E-mailadres", "email", "email"));
    }

    #[test]
    fn juiste_veld_kiezen_en_niet_gokken() {
        let fields = vec![f("0", "Zoeken", "search", "q", "", 0), f("1", "Naam", "text", "name", "", 1), f("2", "E-mailadres", "email", "email", "email", 1), f("3", "Wachtwoord", "password", "pw", "", 2)];
        assert_eq!(choose(&fields, "zoekveld").unwrap().key, "0");
        assert_eq!(choose(&fields, "het zoekveld").unwrap().key, "0");
        assert_eq!(choose(&fields, "search box").unwrap().key, "0");
        assert_eq!(choose(&fields, "naam").unwrap().key, "1");
        assert_eq!(choose(&fields, "e-mail").unwrap().key, "2");
        assert_eq!(choose(&fields, "wachtwoord").unwrap().key, "3", "gekozen, maar fill weigert");
        assert!(choose(&fields, "postcode").is_none());
        let twee = vec![f("0", "Naam", "text", "voornaam", "", 0), f("1", "Naam", "text", "achternaam", "", 0)];
        assert!(choose(&twee, "naam").is_none(), "twee even goed: vragen");
        assert_eq!(choose(&[f("5", "", "search", "", "", -1)], "dit").unwrap().key, "5");
    }

    #[test]
    fn invullen_met_controle_en_weigeren() {
        let list = r#"[{"key":"0","label":"Zoeken","kind":"search","name":"q","autocomplete":"","form":0},{"key":"1","label":"Wachtwoord","kind":"password","name":"pw","autocomplete":"","form":1}]"#;
        let seen = RefCell::new(Vec::<String>::new());
        let eval = |js: &str| -> Result<String, String> {
            seen.borrow_mut().push(js.to_string());
            if js.contains("querySelectorAll('input,textarea,select'))[") { Ok(r#""{\"ok\":true}""#.into()) } else { Ok(serde_json::to_string(list).unwrap()) }
        };
        let r = fill_with(&eval, "zoekveld", "blauwe \"schoenen\" </script>").unwrap();
        assert_eq!(r.status, "ingevuld", "{r:?}");
        assert!(r.message.contains("Er is niets verstuurd"));
        let fill = seen.borrow()[1].clone();
        assert!(fill.contains(r#"const value = "blauwe \"schoenen\" </script>";"#), "waarde als JSON-tekst: {fill}");
        assert!(!fill.contains("submit"), "invullen verstuurt nooit");
        assert_eq!(r.fields, vec!["Zoeken"], "gevoelige velden worden niet eens genoemd");

        let r = fill_with(&eval, "wachtwoord", "geheim").unwrap();
        assert_eq!(r.status, "geweigerd");
        assert_eq!(seen.borrow().len(), 3, "voor een gevoelig veld wordt geen invul-script uitgevoerd");
        assert!(fill_script(&f("1", "Wachtwoord", "password", "pw", "", 1), "x").is_err());

        let r = fill_with(&eval, "postcode", "1234 AB").unwrap();
        assert_eq!(r.status, "niet_gevonden");
        assert!(r.message.contains("Zoeken"));
        assert!(fill_with(&eval, "zoekveld", "").is_err());
        assert!(fill_with(&eval, "zoekveld", &"x".repeat(501)).is_err());
    }

    #[test]
    fn site_past_waarde_aan_of_veld_verandert() {
        let list = r#"[{"key":"0","label":"Zoeken","kind":"search","name":"q","autocomplete":"","form":-1}]"#;
        let eval = |js: &str| -> Result<String, String> { if js.contains(")[0]") { Ok(r#"{"ok":false}"#.into()) } else { Ok(list.into()) } };
        assert_eq!(fill_with(&eval, "zoeken", "x").unwrap().status, "niet_gecontroleerd");
        let eval2 = |js: &str| -> Result<String, String> { if js.contains(")[0]") { Ok(r#"{"ok":false,"error":"veranderd"}"#.into()) } else { Ok(list.into()) } };
        let r = fill_with(&eval2, "zoeken", "x").unwrap();
        assert_eq!(r.status, "mislukt");
        assert!(r.message.contains("veranderde"));
    }

    #[test]
    fn versturen_alleen_na_bevestiging() {
        let calls = RefCell::new(0);
        let eval = |_: &str| -> Result<String, String> {
            *calls.borrow_mut() += 1;
            Ok(r#"{"ok":true}"#.into())
        };
        assert_eq!(submit_with(&eval, 0, false).unwrap().status, "bevestigen");
        assert_eq!(*calls.borrow(), 0, "zonder bevestiging wordt niets uitgevoerd");
        let r = submit_with(&eval, 0, true).unwrap();
        assert_eq!(r.status, "verstuurd");
        assert!(r.message.contains("kan dat niet controleren"));
        assert!(submit_with(&eval, -1, true).is_err(), "geen formulier");
        let gevoelig = |_: &str| -> Result<String, String> { Ok(r#"{"ok":false,"error":"gevoelig"}"#.into()) };
        assert_eq!(submit_with(&gevoelig, 0, true).unwrap().status, "geweigerd");
    }

    /// Schrijft de scripts naar een map, voor de echte browserproef (`tools/aria-formulier-proef.mjs`).
    #[test]
    #[ignore]
    fn scripts_wegschrijven() {
        let dir = std::env::var("ARIA_FORM_DUMP").expect("ARIA_FORM_DUMP=<map>");
        std::fs::write(format!("{dir}/list.js"), LIST_SCRIPT).unwrap();
        let field = f("1", "Naam", "text", "naam", "", 0);
        std::fs::write(format!("{dir}/fill.js"), fill_script(&field, "Jan \"de\" Vries </script>").unwrap()).unwrap();
        std::fs::write(format!("{dir}/submit.js"), submit_script(0).unwrap()).unwrap();
    }
}
