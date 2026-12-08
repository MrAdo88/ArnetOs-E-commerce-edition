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
    // HTTP(S) URL parsers treat '\' as a path separator. Match their authority
    // boundary so public.example\@localhost cannot spoof a loopback destination.
    let authority = rest.split(['/', '\\', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let host = if let Some(v6) = host_port.strip_prefix('[') {
        v6.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    host.to_ascii_lowercase()
}

pub(crate) fn is_local(host: &str) -> bool {
    // DNS permits a trailing root dot; it must not send localhost traffic to a proxy.
    let host = host.trim_end_matches('.');
    if host == "localhost" || host.ends_with(".localhost") || host == "::1" || host == "0.0.0.0" {
        return true;
    }
    // Only real numeric IPv4 loopback addresses may bypass a configured proxy.
    // A DNS name such as 127.example.com is not a loopback IP address.
    if host.parse::<std::net::Ipv4Addr>().is_ok_and(|ip| ip.is_loopback()) {
        return true;
    }
    // The same loopback endpoint can be written as a full IPv6 address or
    // an IPv4-mapped IPv6 address (e.g. [::ffff:127.0.0.1]).
    host.parse::<std::net::Ipv6Addr>().is_ok_and(|ip| {
        ip.is_loopback() || ip.to_ipv4_mapped().is_some_and(|mapped| mapped.is_loopback())
    })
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
    let host = host_of(url);
    // Lokaal (bijv. Ollama) of uitgezonderd gaat altijd rechtstreeks: dan de systeeminstelling niet
    // eens lezen. Op een drukke Windows-pc kostte dat lezen tot 5 seconden, elke minuut opnieuw.
    if host.is_empty() || is_local(&host) || no_proxy.as_deref().is_some_and(|n| excluded(&host, n)) {
        return None;
    }
    let (setting, env_proxy) = (setting(), env_proxy());
    let system = if setting.is_some() || env_proxy.is_some() { SystemProxy::default() } else { systeemproxy::current() };
    choose(url, setting.as_deref(), env_proxy.as_deref(), no_proxy.as_deref(), &system)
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
    ProxyStatus {
        source: source.into(),
        proxy: proxy.map(|p| mask(&p)),
        // PAC locations may contain passwords, API tokens or local user paths too.
        pac: system.pac.as_deref().map(|p| {
            let safe = mask(p);
            if safe == "[proxy-adres afgeschermd]" {
                "[PAC-adres afgeschermd]".to_string()
            } else {
                safe
            }
        }),
    }
}

/// `http://gebruiker:geheim@proxy:8080` → `http://***@proxy:8080`.
fn mask(proxy: &str) -> String {
    // Status is visible in the UI. Never expose userinfo, paths, query tokens or fragments.
    let Some((scheme, rest)) = proxy.split_once("://") else {
        return "[proxy-adres afgeschermd]".into();
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    // Environment/system proxy strings may bypass Settings validation. Reject malformed
    // authorities rather than echoing a credential-looking host or an unknown scheme.
    let valid_port = |port: &str| port.parse::<u16>().is_ok_and(|n| n != 0);
    let valid_host = if let Some(bracketed) = host.strip_prefix('[') {
        bracketed.split_once(']').is_some_and(|(ip, suffix)| {
            ip.parse::<std::net::Ipv6Addr>().is_ok()
                && (suffix.is_empty() || suffix.strip_prefix(':').is_some_and(valid_port))
        })
    } else {
        let (name, port) = host.rsplit_once(':').map_or((host, None), |(name, port)| (name, Some(port)));
        !name.is_empty()
            && name.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
            && port.is_none_or(valid_port)
    };
    // An '@' after the authority means a password with an unencoded '/', '?' or '#'
    // cut the authority short: what looks like host:port is then really user:password.
    if !matches!(scheme, "http" | "https" | "socks4" | "socks5" | "socks5h")
        || rest[authority.len()..].contains('@')
        || authority.matches('@').count() > 1
        || !valid_host
    {
        return "[proxy-adres afgeschermd]".into();
    }
    if authority.contains('@') {
        format!("{scheme}://***@{host}")
    } else {
        format!("{scheme}://{host}")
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

/// `localhost` (geen IP-adres): de naam die de systeemresolver eerst naar `::1` laat wijzen.
fn is_localhost_name(host: &str) -> bool {
    let host = host.trim_end_matches('.');
    host == "localhost" || host.ends_with(".localhost")
}

/// `localhost` eerst via IPv4 (`127.0.0.1`). Windows geeft `::1` als eerste adres, maar Ollama en de
/// meeste lokale diensten luisteren standaard alleen op `127.0.0.1`; een geweigerde verbinding met
/// `::1` duurt op Windows ruim 2 seconden voordat het volgende adres wordt geprobeerd. Dat at de
/// time-out van een korte controle op, zodat Ollama "niet bereikbaar" leek terwijl het gewoon draaide.
fn ipv4_first(netloc: &str) -> std::io::Result<Vec<std::net::SocketAddr>> {
    use std::net::ToSocketAddrs;
    let mut addrs: Vec<std::net::SocketAddr> = netloc.to_socket_addrs()?.collect();
    addrs.sort_by_key(|a| a.is_ipv6());
    Ok(addrs)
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
        let mut b = (self.build)(ureq::AgentBuilder::new()).try_proxy_from_env(false);
        if let Some(cfg) = tls() {
            b = b.tls_config(cfg);
        }
        if let Some(proxy) = proxy_for(url) {
            match ureq::Proxy::new(proxy) {
                Ok(proxy) => b = b.proxy(proxy),
                // Een ongeldige verplichte proxy mag nooit een directe verbinding opleveren.
                Err(_) => b = b.resolver(|_: &str| Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "Ongeldige proxyconfiguratie"))),
            }
        } else if is_localhost_name(&host_of(url)) {
            b = b.resolver(ipv4_first);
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

    /// Andere methode, bijv. PATCH (bol.com Offer API v11).
    pub fn request(&self, method: &str, url: &str) -> ureq::Request {
        self.for_url(url).request(method, url)
    }
}

/// Publieke agent-webreads mogen niet via een proxy lopen: die zou DNS zelf
/// resolven en zo een private bestemming buiten onze controle bereiken.
/// Resolveer binnen de ureq-connector en controleer ALLE IP-antwoorden voordat
/// de verbinding met exact die numerieke adressen wordt gemaakt.
pub(crate) fn public_web_reader_agent(url: &str) -> Result<ureq::Agent, String> {
    build_public_web_reader_agent(url, proxy_for(url), |netloc| {
        use std::net::ToSocketAddrs;
        netloc.to_socket_addrs().map(|a| a.collect())
    })
}

fn build_public_web_reader_agent(
    url: &str,
    proxy: Option<String>,
    resolve: impl Fn(&str) -> std::io::Result<Vec<std::net::SocketAddr>> + Send + Sync + 'static,
) -> Result<ureq::Agent, String> {
    if proxy.is_some() {
        return Err("Publieke webpagina's kunnen niet veilig via een proxy worden gecontroleerd".into());
    }
    let u = url.trim();
    if !u.starts_with("https://") && !u.starts_with("http://") {
        return Err("Alleen http- en https-adressen".into());
    }
    let authority = u.split_once("://").ok_or("Ongeldig webadres")?.1
        .split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err("Webadressen met aanmeldgegevens worden niet gelezen".into());
    }
    let host = host_of(u);
    if crate::werk::private_host(&host) {
        return Err("Adressen in het eigen netwerk worden niet gelezen".into());
    }
    let port_text = if authority.starts_with('[') {
        let (_, suffix) = authority.split_once(']').ok_or("Ongeldig IPv6-adres")?;
        if suffix.is_empty() { None } else { Some(suffix.strip_prefix(':').ok_or("Ongeldige poort")?) }
    } else {
        authority.split_once(':').map(|(_, port)| port)
    };
    let port = port_text.map(|p| p.parse::<u16>()).transpose()
        .map_err(|_| "Ongeldige poort")?
        .unwrap_or(if u.starts_with("https://") { 443 } else { 80 });
    let expected = if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") };
    let mut builder = ureq::AgentBuilder::new().timeout(Duration::from_secs(20))
        .redirects(0).try_proxy_from_env(false)
        .resolver(move |netloc: &str| {
            if !netloc.eq_ignore_ascii_case(&expected) {
                return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "Webbestemming gewijzigd"));
            }
            checked_webhook_addresses(resolve(netloc)?, false)
        });
    if let Some(cfg) = tls() { builder = builder.tls_config(cfg); }
    Ok(builder.build())
}

/// Webhooks zijn onbetrouwbare bestemmingen. Een forward proxy resolveert zelf en kan
/// onze adrescontrole omzeilen; die route weigeren we expliciet, zonder direct terug te vallen.
pub(crate) fn webhook_agent(url: &str) -> Result<ureq::Agent, String> {
    build_webhook_agent(url, proxy_for(url), |netloc| {
        use std::net::ToSocketAddrs;
        netloc.to_socket_addrs().map(|a| a.collect())
    })
}

fn build_webhook_agent(
    url: &str,
    proxy: Option<String>,
    resolve: impl Fn(&str) -> std::io::Result<Vec<std::net::SocketAddr>> + Send + Sync + 'static,
) -> Result<ureq::Agent, String> {
    let host = crate::apps::check_webhook_url(url)?.to_ascii_lowercase();
    if proxy.is_some() {
        return Err("Webhooks via een proxy zijn niet veilig te controleren. Gebruik een directe verbinding met gecontroleerde DNS-adressen.".into());
    }
    let authority = url.trim().split_once("://").ok_or("Ongeldig webhook-adres")?.1.split(['/', '?', '#']).next().unwrap_or("");
    let port = authority.split_once(':').map(|(_, p)| p.parse::<u16>()).transpose().map_err(|_| "Ongeldige poort")?
        .unwrap_or(if url.trim().starts_with("https://") { 443 } else { 80 });
    let local = url.trim().starts_with("http://") && matches!(host.as_str(), "localhost" | "127.0.0.1");
    let mut b = ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).redirects(0).try_proxy_from_env(false)
        .resolver(move |netloc: &str| {
            if netloc != format!("{host}:{port}") {
                return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "Webhook-bestemming gewijzigd"));
            }
            let addresses = if local {
                vec![std::net::SocketAddr::from(([127, 0, 0, 1], port))]
            } else {
                resolve(netloc)?
            };
            checked_webhook_addresses(addresses, local)
        });
    if let Some(cfg) = tls() { b = b.tls_config(cfg); }
    Ok(b.build())
}

fn checked_webhook_addresses(addresses: Vec<std::net::SocketAddr>, local: bool) -> std::io::Result<Vec<std::net::SocketAddr>> {
    // Controleer ALLE antwoorden. De connector gebruikt exact deze numerieke adressen;
    // er is geen tweede DNS-resolutie tussen controle en verbinden.
    if addresses.is_empty() || addresses.iter().any(|a| if local { !a.ip().is_loopback() } else { !public_webhook_ip(a.ip()) }) {
        return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "Webhook verwijst naar een niet-publiek netwerkadres"));
    }
    Ok(addresses)
}

fn public_webhook_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            !(ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_broadcast() || ip.is_documentation()
                || a == 0 || a >= 224 || (a == 100 && (64..=127).contains(&b))
                || (a == 169 && b == 254) || (a == 192 && b == 0 && c == 0)
                || (a == 192 && b == 88 && c == 99) || (a == 198 && (b == 18 || b == 19)))
        }
        std::net::IpAddr::V6(ip) => {
            // Alleen global unicast. Weiger mapped IPv4, NAT64, 6to4, Teredo,
            // documentatie en speciale 2001::/23-toewijzingen conservatief.
            let s = ip.segments();
            (s[0] & 0xe000) == 0x2000 && s[0] != 0x2002
                && !(s[0] == 0x2001 && (s[1] < 0x0200 || s[1] == 0x0db8))
                && !(s[0] == 0x3fff && s[1] < 0x1000)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localhost_gaat_eerst_via_ipv4() {
        assert!(is_localhost_name("localhost") && is_localhost_name("localhost.") && is_localhost_name("app.localhost"));
        assert!(!is_localhost_name("127.0.0.1") && !is_localhost_name("localhost.example.com"));
        let addrs = ipv4_first("localhost:11434").unwrap();
        assert!(!addrs.is_empty());
        assert!(addrs[0].is_ipv4(), "eerst 127.0.0.1, dan pas ::1: {addrs:?}");
        assert!(addrs.windows(2).all(|w| w[0].is_ipv4() || w[1].is_ipv6()));
    }

    #[test]
    fn localhost_verbinding_wacht_niet_op_ipv6() {
        // Alleen op IPv4 luisteren, zoals Ollama standaard doet: via "localhost" lukt het direct.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let t = std::thread::spawn(move || {
            use std::io::{Read, Write};
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok").unwrap();
        });
        // Het eerste verzoek in een proces laadt eenmalig certificaten en proxy-instellingen; niet meten.
        let _ = agent(Duration::from_millis(50)).get("http://127.0.0.1:9/").call();
        let start = std::time::Instant::now();
        let r = agent(Duration::from_secs(5)).get(&format!("http://localhost:{port}/")).call();
        t.join().unwrap();
        assert_eq!(r.unwrap().into_string().unwrap(), "ok");
        assert!(start.elapsed() < Duration::from_millis(1500), "duurde {:?}", start.elapsed());
    }

    #[test]
    fn public_web_reader_rejects_private_dns_and_proxy_before_connecting() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let url = format!("http://public.example:{}/page", address.port());
        let a = build_public_web_reader_agent(&url, None, move |netloc| {
            assert_eq!(netloc, format!("public.example:{}", address.port()));
            Ok(vec![address])
        }).unwrap();
        assert!(a.get(&url).call().is_err(), "DNS-rebinding naar loopback moet worden geweigerd");
        assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
        assert!(build_public_web_reader_agent(&url, Some("http://proxy.example:8080".into()),
            |_| panic!("een proxy mag geen DNS-resolutie starten")).is_err());
        assert!(build_public_web_reader_agent("http://127.0.0.1/secret", None,
            |_| panic!("een privé-host mag niet worden geresolved")).is_err());
        assert!(build_public_web_reader_agent("http://user:password@public.example/", None,
            |_| panic!("URL-gebruikersgegevens mogen niet worden doorgestuurd")).is_err());
    }

    #[test]
    fn public_web_reader_rejects_mixed_dns_answers_before_socket_connect() {
        // A public answer must not hide a private address in the same DNS result.
        // No external network access: the loopback listener detects unsafe fallback.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let loopback = listener.local_addr().unwrap();
        let public = std::net::SocketAddr::new("93.184.216.34".parse().unwrap(), loopback.port());
        let url = format!("http://public.example:{}/page", loopback.port());
        let agent = build_public_web_reader_agent(&url, None, move |netloc| {
            assert_eq!(netloc, format!("public.example:{}", loopback.port()));
            Ok(vec![public, loopback])
        }).unwrap();
        assert!(agent.get(&url).call().is_err(), "gemengde publieke/private DNS-antwoorden moeten worden geweigerd");
        assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
    }

    #[test]
    fn webhook_dns_rejects_private_mixed_and_rebound_answers() {
        fn address(ip: &str) -> std::net::SocketAddr { std::net::SocketAddr::new(ip.parse().unwrap(), 443) }
        let public = address("93.184.216.34");
        assert_eq!(checked_webhook_addresses(vec![public], false).unwrap(), vec![public]);
        for blocked in ["127.0.0.1", "10.0.0.1", "172.16.1.2", "192.168.1.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "224.0.0.1", "198.18.0.1", "192.0.0.1", "::1", "::ffff:127.0.0.1", "fc00::1", "fe80::1", "64:ff9b::7f00:1", "2002:7f00:1::", "2001::1", "2001:db8::1", "3fff::1"] {
            let private = address(blocked);
            assert!(checked_webhook_addresses(vec![private], false).is_err(), "{blocked}");
            assert!(checked_webhook_addresses(vec![public, private], false).is_err(), "mixed {blocked}");
            // Dezelfde naam mag na een eerder publiek antwoord niet naar intern rebounden.
            assert!(checked_webhook_addresses(vec![private], false).is_err(), "rebound {blocked}");
        }
        assert!(checked_webhook_addresses(Vec::new(), false).is_err());
        assert!(public_webhook_ip("2606:4700:4700::1111".parse().unwrap()));
        assert!(checked_webhook_addresses(vec![address("127.0.0.1")], true).is_ok());
        assert!(checked_webhook_addresses(vec![public], true).is_err());
    }

    #[test]
    fn webhook_transport_never_connects_to_private_dns_or_a_proxy() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let url = format!("https://rebind.example:{}", address.port());
        let a = build_webhook_agent(&url, None, move |_| Ok(vec![address])).unwrap();
        assert!(a.post(&url).send_string("secret payload").is_err());
        assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
        // Geen resolve of request via een forward proxy, en geen directe fallback.
        assert!(build_webhook_agent(&url, Some("http://proxy.example:8080".into()), |_| panic!("proxyroute mag niet resolven")).is_err());
        assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
        // NO_PROXY kan de DNS-controle van een directe verbinding niet uitschakelen.
        let route = choose(&url, Some("http://proxy.example:8080"), None, Some("*"), &SystemProxy::default());
        let a = build_webhook_agent(&url, route, move |_| Ok(vec![address])).unwrap();
        assert!(a.get(&url).call().is_err());
        assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
    }

    #[test]
    fn explicit_local_webhook_is_pinned_and_redirects_are_not_followed() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://localhost:{}/hook", listener.local_addr().unwrap().port());
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            let received = socket.read(&mut request).unwrap();
            assert!(received > 0, "de testserver moet een echte HTTP-aanvraag ontvangen");
            socket.write_all(b"HTTP/1.1 302 Found\r\nLocation: http://169.254.169.254/secret\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
        });
        let a = build_webhook_agent(&url, None, |_| panic!("localhost mag nooit DNS gebruiken")).unwrap();
        assert_eq!(a.get(&url).call().unwrap().status(), 302);
        server.join().unwrap();
    }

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
        assert_eq!((s.source.as_str(), s.proxy.as_deref(), s.pac.as_deref()), ("systeem", Some("http://proxy.bedrijf.nl:8080"), Some("http://wpad")));
        let s = status_from(Some("http://jan:geheim@proxy:3128"), None, &sys);
        assert_eq!((s.source.as_str(), s.proxy.as_deref()), ("instelling", Some("http://***@proxy:3128")));
        assert_eq!(status_from(None, None, &geen()).source, "geen");
    }

    #[test]
    fn pac_status_never_exposes_tokens_credentials_or_local_paths() {
        for (pac, expected) in [
            ("https://user:secret@wpad.example/config.pac?api_key=private#fragment", "https://***@wpad.example"),
            ("https://wpad.example/config.pac?token=private", "https://wpad.example"),
            ("file:///Users/alice/private.pac", "[PAC-adres afgeschermd]"),
            ("invalid?token=private", "[PAC-adres afgeschermd]"),
        ] {
            let sys = SystemProxy { pac: Some(pac.into()), ..Default::default() };
            let visible = status_from(None, None, &sys).pac.unwrap();
            assert_eq!(visible, expected, "{pac}");
            for secret in ["secret", "private", "api_key", "fragment", "alice", "token"] {
                assert!(!visible.contains(secret), "PAC status exposed {secret}");
            }
        }
    }

    #[test]
    fn proxy_status_masks_sensitive_url_suffixes() {
        let sys = SystemProxy::default();
        for (input, expected) in [
            ("http://user:password@proxy.example:8080/private?token=secret#fragment", "http://***@proxy.example:8080"),
            ("https://proxy.example:443/private?api_key=secret#fragment", "https://proxy.example:443"),
            ("http://proxy.example:8080?token=secret", "http://proxy.example:8080"),
            ("http://proxy.example:8080#secret", "http://proxy.example:8080"),
            ("invalid?token=secret", "[proxy-adres afgeschermd]"),
            ("http://token=secret", "[proxy-adres afgeschermd]"),
            ("http://proxy.example:secret", "[proxy-adres afgeschermd]"),
            ("http://user:password@proxy@secret", "[proxy-adres afgeschermd]"),
            ("secret://proxy.example", "[proxy-adres afgeschermd]"),
            ("http://[::1]:8080/private?token=secret", "http://[::1]:8080"),
            ("socks5://proxy.example:1080/private?token=secret", "socks5://proxy.example:1080"),
        ] {
            let status = status_from(Some(input), None, &sys);
            assert_eq!(status.proxy.as_deref(), Some(expected), "{input}");
            let visible = status.proxy.unwrap();
            for secret in ["password", "private", "token", "api_key", "secret", "fragment"] {
                assert!(!visible.contains(secret), "proxy status exposed {secret}");
            }
        }
    }

    #[test]
    fn proxy_status_hides_unencoded_userinfo_delimiters() {
        // Unencoded '#', '/' or '?' in a password ends the authority early; the text before it
        // looks like host:port, but is really user:password. Fail closed instead of showing it.
        let sys = SystemProxy::default();
        for input in [
            "http://alice:1234#9@proxy.example:8080",
            "http://alice:1234/9@proxy.example:8080",
            "http://alice:1234?9@proxy.example:8080",
            "socks5://alice:4321#x@[::1]:1080",
        ] {
            let visible = status_from(Some(input), None, &sys).proxy.unwrap();
            assert_eq!(visible, "[proxy-adres afgeschermd]", "{input}");
            for secret in ["alice", "1234", "4321"] {
                assert!(!visible.contains(secret), "proxy status exposed {secret}");
            }
        }
        let pac = SystemProxy { pac: Some("https://bob:9876#z@wpad.example/p.pac".into()), ..Default::default() };
        assert_eq!(status_from(None, None, &pac).pac.as_deref(), Some("[PAC-adres afgeschermd]"));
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
    fn loopback_aliases_never_leave_via_a_proxy() {
        let proxy = Some("http://proxy.bedrijf.nl:8080");
        for local in [
            "http://localhost.:11434/api/tags",
            "http://api.localhost.:11434/api/tags",
            "http://[0:0:0:0:0:0:0:1]:11434/api/tags",
            "http://[::ffff:127.0.0.1]:11434/api/tags",
            "http://[::ffff:127.9.8.7]:11434/api/tags",
        ] {
            assert_eq!(choose(local, proxy, proxy, None, &geen()), None, "{local}");
        }
        // Do not bypass the proxy for non-loopback IPv4-mapped IPv6 addresses.
        let remote = "http://[::ffff:8.8.8.8]:11434/api/tags";
        assert_eq!(choose(remote, proxy, proxy, None, &geen()).as_deref(), proxy);
    }

    #[test]
    fn backslash_in_authority_cannot_spoof_localhost_to_bypass_proxy() {
        let proxy = Some("http://proxy.bedrijf.nl:8080");
        // HTTP URL parsers treat a backslash like a slash. The apparent
        // @localhost is part of the path, not the destination authority.
        for remote in [
            r"http://public.example\@localhost:11434/api/tags",
            r"https://127.example.com\@127.0.0.1/private",
            r"http://external.example\@api.localhost.:11434/api",
        ] {
            assert_eq!(choose(remote, proxy, proxy, None, &geen()).as_deref(), proxy, "{remote}");
        }
        assert_eq!(host_of(r"http://public.example\@localhost:11434/api"), "public.example");
        assert_eq!(host_of(r"http://localhost\@external.example/path"), "localhost");
    }

    #[test]
    fn numeric_ipv4_loopback_only_bypasses_proxy() {
        let proxy = Some("http://proxy.bedrijf.nl:8080");
        for local in [
            "http://127.0.0.1:11434/api/tags",
            "http://127.42.0.9:11434/api/tags",
            "http://127.0.0.1.:11434/api/tags",
        ] {
            assert_eq!(choose(local, proxy, proxy, None, &geen()), None, "{local}");
        }
        // These hostnames start with "127." but can resolve to a public server.
        // They must not silently bypass a corporate proxy.
        for remote in [
            "https://127.example.com/path",
            "https://127.0.0.1.example.com/path",
            "https://127.0.0.999/path",
        ] {
            assert_eq!(choose(remote, proxy, proxy, None, &geen()).as_deref(), proxy, "{remote}");
        }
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

