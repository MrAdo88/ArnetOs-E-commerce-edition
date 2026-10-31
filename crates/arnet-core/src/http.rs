//! Eén plek voor alle internetverbindingen van de kern (B52).
//!
//! - **Proxy** (bedrijfsnetwerk): de instelling "Proxy" in Instellingen, anders de gangbare
//!   omgevingsvariabelen (`HTTPS_PROXY`, `ALL_PROXY`, `HTTP_PROXY`), anders de proxy-instelling
//!   van Windows of macOS zelf (`systeemproxy.rs`, met de uitzonderingen van het systeem). Lokale
//!   adressen (`localhost`, `127.x`, `::1`, bijv. Ollama) en `NO_PROXY` gaan altijd rechtstreeks.
//! - **Certificaten**: de meegeleverde lijst (webpki-roots) **plus** de certificaten die het
//!   besturingssysteem vertrouwt, zodat een bedrijfsproxy met een eigen certificaat werkt.
//!
//! Gebruik `agent(timeout)` zoals een `ureq::Agent`: `agent(30s).get(url)`. Per adres wordt
//! gekozen tussen rechtstreeks en via de proxy.

use crate::systeemproxy::{self, SystemProxy};
use serde::Serialize;
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

/// Proxy uit de instellingen (heeft voorrang op de omgevingsvariabelen).
static PROXY: RwLock<Option<String>> = RwLock::new(None);

/// Zet de proxy uit Instellingen (leeg = geen, dan gelden de omgevingsvariabelen).
pub fn set_proxy(url: &str) {
    let url = url.trim();
    *PROXY.write().unwrap_or_else(|e| e.into_inner()) = (!url.is_empty()).then(|| url.to_string());
}

/// Controle voor Instellingen: leeg, of `http(s)://host:poort` (eventueel met gebruiker:wachtwoord@).
pub fn validate_proxy(url: &str) -> Result<(), String> {
    let url = url.trim();
    if url.is_empty() {
        return Ok(());
    }
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("De proxy begint met http:// (bijv. http://proxy.bedrijf.nl:8080)".into());
    }
    ureq::Proxy::new(url).map(|_| ()).map_err(|_| "Dit lijkt geen geldig proxy-adres (bijv. http://proxy.bedrijf.nl:8080)".into())
}

fn env(names: &[&str]) -> Option<String> {
    names.iter().find_map(|n| std::env::var(n).ok()).map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Hostnaam uit een adres: `https://user@api.x.nl:443/pad` → `api.x.nl`.
pub(crate) fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let host = if let Some(v6) = host_port.strip_prefix('[') {
        v6.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    host.to_ascii_lowercase()
}

pub(crate) fn is_local(host: &str) -> bool {
    host == "localhost" || host.ends_with(".localhost") || host == "::1" || host.starts_with("127.") || host == "0.0.0.0"
}

/// Valt de host onder `NO_PROXY` (komma-lijst; `*` = alles, `.x.nl` of `x.nl` = domein en subdomeinen)?
fn excluded(host: &str, no_proxy: &str) -> bool {
    no_proxy.split(',').map(|e| e.trim().trim_start_matches('.').to_ascii_lowercase()).filter(|e| !e.is_empty()).any(|e| {
        e == "*" || host == e || host.ends_with(&format!(".{e}"))
    })
}

/// Welke proxy (als die er is) geldt voor dit adres: Instellingen, dan de omgeving, dan het systeem.
fn choose(url: &str, setting: Option<&str>, env_proxy: Option<&str>, no_proxy: Option<&str>, system: &SystemProxy) -> Option<String> {
    let host = host_of(url);
    if host.is_empty() || is_local(&host) || no_proxy.is_some_and(|n| excluded(&host, n)) {
        return None;
    }
    if let Some(p) = setting.or(env_proxy) {
        return Some(p.to_string());
    }
    if system.bypassed(&host) {
        return None;
    }
    system.for_scheme(url.trim_start().to_ascii_lowercase().starts_with("https://"))
}

fn setting() -> Option<String> {
    PROXY.read().unwrap_or_else(|e| e.into_inner()).clone()
}

fn env_proxy() -> Option<String> {
    env(&["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy", "HTTP_PROXY", "http_proxy"])
}

fn proxy_for(url: &str) -> Option<String> {
    let no_proxy = env(&["NO_PROXY", "no_proxy"]);
    choose(url, setting().as_deref(), env_proxy().as_deref(), no_proxy.as_deref(), &systeemproxy::current())
}

/// Welke proxy ARNET nu gebruikt, voor Instellingen. Een wachtwoord in het adres wordt nooit getoond.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ProxyStatus {
    /// "instelling", "omgeving", "systeem" of "geen".
    pub source: String,
    pub proxy: Option<String>,
    /// PAC-bestand van het systeem (automatische configuratie); dat voert ARNET niet uit.
    pub pac: Option<String>,
}

pub fn status() -> ProxyStatus {
    status_from(setting().as_deref(), env_proxy().as_deref(), &systeemproxy::current())
}

fn status_from(setting: Option<&str>, env_proxy: Option<&str>, system: &SystemProxy) -> ProxyStatus {
    let (source, proxy) = match (setting, env_proxy, system.for_scheme(true)) {
        (Some(p), _, _) => ("instelling", Some(p.to_string())),
        (None, Some(p), _) => ("omgeving", Some(p.to_string())),
        (None, None, Some(p)) => ("systeem", Some(p)),
        _ => ("geen", None),
    };
    ProxyStatus { source: source.into(), proxy: proxy.map(|p| mask(&p)), pac: system.pac.clone() }
}

/// `http://gebruiker:geheim@proxy:8080` → `http://***@proxy:8080`.
fn mask(proxy: &str) -> String {
    match proxy.rsplit_once('@') {
        Some((before, host)) => format!("{}***@{host}", before.split_once("://").map(|(s, _)| format!("{s}://")).unwrap_or_default()),
        None => proxy.to_string(),
    }
}

/// Meegeleverde certificaten plus die van het besturingssysteem (één keer opgebouwd).
fn tls() -> Option<Arc<rustls::ClientConfig>> {
    static TLS: OnceLock<Option<Arc<rustls::ClientConfig>>> = OnceLock::new();
    TLS.get_or_init(|| {
        let mut roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
        for cert in rustls_native_certs::load_native_certs().certs {
            // Een systeemcertificaat dat rustls niet begrijpt, slaan we over.
            let _ = roots.add(cert);
        }
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .ok()?
            .with_root_certificates(roots)
            .with_no_client_auth();
        Some(Arc::new(config))
    })
    .clone()
}

/// Kiest per adres de rechtstreekse verbinding of die via de proxy.
pub struct Http {
    build: Box<dyn Fn(ureq::AgentBuilder) -> ureq::AgentBuilder + Send + Sync>,
}

/// Verbinding met één time-out voor de hele aanvraag.
pub fn agent(timeout: Duration) -> Http {
    Http { build: Box::new(move |b| b.timeout(timeout)) }
}

/// Verbinding met eigen instellingen (bijv. aparte time-outs voor verbinden en lezen).
pub fn agent_with(f: impl Fn(ureq::AgentBuilder) -> ureq::AgentBuilder + Send + Sync + 'static) -> Http {
    Http { build: Box::new(f) }
}

impl Http {
    fn for_url(&self, url: &str) -> ureq::Agent {
        let mut b = (self.build)(ureq::AgentBuilder::new());
        if let Some(cfg) = tls() {
            b = b.tls_config(cfg);
        }
        if let Some(proxy) = proxy_for(url).and_then(|p| ureq::Proxy::new(p).ok()) {
            b = b.proxy(proxy);
        }
        b.build()
    }

    pub fn get(&self, url: &str) -> ureq::Request {
        self.for_url(url).get(url)
    }

    pub fn post(&self, url: &str) -> ureq::Request {
        self.for_url(url).post(url)
    }

    pub fn put(&self, url: &str) -> ureq::Request {
        self.for_url(url).put(url)
    }

    pub fn delete(&self, url: &str) -> ureq::Request {
        self.for_url(url).delete(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_uit_adres() {
        assert_eq!(host_of("https://api.Shopify.com/admin?x=1"), "api.shopify.com");
        assert_eq!(host_of("http://user:pw@proxy.nl:8080/"), "proxy.nl");
        assert_eq!(host_of("http://[::1]:11434/api"), "::1");
        assert_eq!(host_of("http://127.0.0.1:9"), "127.0.0.1");
    }

    fn geen() -> SystemProxy {
        SystemProxy::default()
    }

    #[test]
    fn systeemproxy_als_niets_anders_is_ingesteld() {
        let sys = SystemProxy { http: Some("web:80".into()), https: Some("veilig:443".into()), bypass: vec!["*.intern.nl".into(), "<local>".into()], pac: None };
        assert_eq!(choose("https://api.shopify.com/x", None, None, None, &sys).as_deref(), Some("http://veilig:443"));
        assert_eq!(choose("http://voorbeeld.nl/x", None, None, None, &sys).as_deref(), Some("http://web:80"));
        assert_eq!(choose("https://wiki.intern.nl", None, None, None, &sys), None, "uitzondering van het systeem");
        assert_eq!(choose("http://printer/status", None, None, None, &sys), None, "<local>");
        assert_eq!(choose("http://localhost:11434/api", None, None, None, &sys), None, "Ollama nooit via de proxy");
        // Instellingen en de omgeving gaan voor het systeem.
        assert_eq!(choose("https://a.nl", Some("http://instelling:1"), None, None, &sys).as_deref(), Some("http://instelling:1"));
        assert_eq!(choose("https://a.nl", None, Some("http://omgeving:2"), None, &sys).as_deref(), Some("http://omgeving:2"));
    }

    #[test]
    fn status_voor_instellingen_zonder_wachtwoord() {
        let sys = SystemProxy { https: Some("proxy.bedrijf.nl:8080".into()), pac: Some("http://wpad/p.pac".into()), ..Default::default() };
        let s = status_from(None, None, &sys);
        assert_eq!((s.source.as_str(), s.proxy.as_deref(), s.pac.as_deref()), ("systeem", Some("http://proxy.bedrijf.nl:8080"), Some("http://wpad/p.pac")));
        let s = status_from(Some("http://jan:geheim@proxy:3128"), None, &sys);
        assert_eq!((s.source.as_str(), s.proxy.as_deref()), ("instelling", Some("http://***@proxy:3128")));
        assert_eq!(status_from(None, None, &geen()).source, "geen");
    }

    #[test]
    fn lokaal_en_no_proxy_gaan_rechtstreeks() {
        let p = Some("http://proxy.bedrijf.nl:8080");
        assert_eq!(choose("https://x.supabase.co/auth", p, None, None, &geen()).as_deref(), p);
        // Ollama en de testservers zijn lokaal: nooit via de proxy.
        for local in ["http://localhost:11434/api/tags", "http://127.0.0.1:5000", "http://[::1]:1"] {
            assert_eq!(choose(local, p, p, None, &geen()), None, "{local}");
        }
        assert_eq!(choose("https://api.intern.bedrijf.nl/x", p, None, Some("intern.bedrijf.nl, .lokaal"), &geen()), None);
        assert_eq!(choose("https://intern.bedrijf.nl/x", p, None, Some(".intern.bedrijf.nl"), &geen()), None);
        assert_eq!(choose("https://ander.nl/x", p, None, Some("intern.bedrijf.nl"), &geen()).as_deref(), p);
        assert_eq!(choose("https://ander.nl/x", p, None, Some("*"), &geen()), None);
    }

    #[test]
    fn instelling_gaat_voor_omgeving() {
        let env_p = Some("http://omgeving:3128");
        assert_eq!(choose("https://a.nl", Some("http://instelling:8080"), env_p, None, &geen()).as_deref(), Some("http://instelling:8080"));
        assert_eq!(choose("https://a.nl", None, env_p, None, &geen()).as_deref(), env_p);
        assert_eq!(choose("https://a.nl", None, None, None, &geen()), None);
    }

    #[test]
    fn proxy_adres_wordt_gecontroleerd() {
        assert!(validate_proxy("").is_ok());
        assert!(validate_proxy("http://proxy.bedrijf.nl:8080").is_ok());
        assert!(validate_proxy("http://gebruiker:geheim@proxy.bedrijf.nl:8080").is_ok());
        assert!(validate_proxy("proxy.bedrijf.nl:8080").unwrap_err().contains("http://"));
    }

    #[test]
    fn certificaten_van_het_systeem_worden_geladen() {
        // Meegeleverde lijst plus systeem: er komt altijd een bruikbare configuratie uit.
        assert!(tls().is_some());
    }
}
