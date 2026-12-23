//! Productafbeeldingen voor de Webshop-pagina (Shopify, WooCommerce, bol.com en eigen lokale foto's).
//!
//! - Houdt de strenge Tauri-CSP (`img-src 'self' data:`) volledig intact: afbeeldingen worden
//!   gecontroleerd op echte afbeeldings-bytes (PNG, JPEG, WebP, GIF — nooit SVG/HTML), lokaal
//!   gecached in `<data_dir>/product-images/` en als `data:image/...;base64,...` geleverd.
//! - Externe productfoto's (bijv. Shopify CDN of WooCommerce) worden eerst met SSRF-controle
//!   (`browser::check_url`, alleen `https://`) opgehaald en met een harde limiet van 5 MB gelezen.
//! - Eigen gekozen productfoto's krijgen voorrang op de gesynchroniseerde winkelfoto en blijven
//!   lokaal bewaard tot de gebruiker ze wijzigt of verwijdert.

use crate::store::{append_log, now, Paths};
use base64::Engine;
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

const MAX_LOCAL_BYTES: u64 = 10 * 1024 * 1024;
const MAX_REMOTE_BYTES: usize = 5 * 1024 * 1024;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub fn images_dir(paths: &Paths) -> PathBuf {
    paths.data_dir.join("product-images")
}

fn sha256_hex(input: &str) -> String {
    let mut h = Sha256::new();
    h.update(input.as_bytes());
    format!("{:x}", h.finalize())
}

/// Herkent echte afbeeldingsbytes op magic bytes (nooit SVG of HTML). Geeft `(mime, extensie)`.
pub fn detect_image_type(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.len() >= 8 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        return Some(("image/png", "png"));
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Some(("image/jpeg", "jpg"));
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(("image/webp", "webp"));
    }
    if bytes.len() >= 6 && (&bytes[0..6] == b"GIF87a" || &bytes[0..6] == b"GIF89a") {
        return Some(("image/gif", "gif"));
    }
    None
}

fn to_data_url(mime: &str, bytes: &[u8]) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{mime};base64,{b64}")
}

fn validate_key(product_key: &str) -> Result<&str, String> {
    let k = product_key.trim();
    if k.is_empty() || k.len() > 200 || k.chars().any(|c| c.is_control()) {
        return Err("Ongeldige productsleutel voor afbeelding".into());
    }
    Ok(k)
}

fn validate_remote_url(raw: &str) -> Result<String, String> {
    let u = raw.trim();
    if u.is_empty() || u.len() > 2048 || u.contains(char::is_whitespace) || u.chars().any(|c| c.is_control()) {
        return Err("Ongeldig afbeeldingsadres".into());
    }
    #[cfg(test)]
    if u.starts_with("http://127.0.0.1:") {
        return Ok(u.to_string());
    }
    if !u.starts_with("https://") {
        return Err("Productafbeeldingen worden alleen via https:// opgehaald".into());
    }
    crate::browser::check_url(u)
}

/// Slaat een eigen gekozen lokale productfoto op (PNG, JPEG, WebP of GIF, max. 10 MB)
/// en geeft direct de `data:image/...`-URL terug voor weergave in de app.
pub fn save_local_image(conn: &Connection, paths: &Paths, product_key: &str, src: &Path) -> Result<String, String> {
    let key = validate_key(product_key)?;
    let meta = std::fs::metadata(src).map_err(|_| "De gekozen afbeelding kan niet worden gelezen".to_string())?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_LOCAL_BYTES {
        return Err("Kies een afbeelding van maximaal 10 MB (PNG, JPG, WebP of GIF)".into());
    }
    let bytes = std::fs::read(src).map_err(|e| format!("Afbeelding lezen mislukt: {e}"))?;
    let (mime, ext) = detect_image_type(&bytes)
        .ok_or("Dit bestand is geen geldige afbeelding (alleen PNG, JPG, WebP of GIF zijn toegestaan)")?;
    let dir = images_dir(paths);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Afbeeldingsmap maken mislukt: {e}"))?;
    let hash = sha256_hex(key);
    let filename = format!("local-{hash}.{ext}");
    if let Ok(Some(old_name)) = conn
        .query_row("SELECT filename FROM product_local_images WHERE product_key = ?1", [key], |r| r.get::<_, String>(0))
        .optional()
    {
        if old_name != filename && !old_name.contains(['/', '\\']) {
            let _ = std::fs::remove_file(dir.join(old_name));
        }
    }
    std::fs::write(dir.join(&filename), &bytes).map_err(|e| format!("Afbeelding opslaan mislukt: {e}"))?;
    conn.execute(
        "INSERT INTO product_local_images (product_key, filename, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(product_key) DO UPDATE SET filename = excluded.filename, updated_at = excluded.updated_at",
        params![key, filename, now()],
    )
    .map_err(err)?;
    append_log(paths, "gebruiker", "Productafbeelding ingesteld", key)?;
    Ok(to_data_url(mime, &bytes))
}

/// Verwijdert een eigen lokale productfoto (valt daarna automatisch terug op de winkelfoto als die bestaat).
pub fn remove_local_image(conn: &Connection, paths: &Paths, product_key: &str) -> Result<(), String> {
    let key = validate_key(product_key)?;
    if let Some(filename) = conn
        .query_row("SELECT filename FROM product_local_images WHERE product_key = ?1", [key], |r| r.get::<_, String>(0))
        .optional()
        .map_err(err)?
    {
        if !filename.contains(['/', '\\']) {
            let _ = std::fs::remove_file(images_dir(paths).join(filename));
        }
    }
    conn.execute("DELETE FROM product_local_images WHERE product_key = ?1", [key]).map_err(err)?;
    append_log(paths, "gebruiker", "Eigen productafbeelding verwijderd", key)?;
    Ok(())
}

fn read_local_override(conn: &Connection, paths: &Paths, key: &str) -> Result<Option<String>, String> {
    let Some(filename) = conn
        .query_row("SELECT filename FROM product_local_images WHERE product_key = ?1", [key], |r| r.get::<_, String>(0))
        .optional()
        .map_err(err)?
    else {
        return Ok(None);
    };
    if filename.contains(['/', '\\']) || filename.contains("..") {
        return Ok(None);
    }
    let path = images_dir(paths).join(filename);
    let Ok(bytes) = std::fs::read(&path) else {
        return Ok(None);
    };
    let Some((mime, _)) = detect_image_type(&bytes) else {
        return Ok(None);
    };
    Ok(Some(to_data_url(mime, &bytes)))
}

fn find_cached_remote(dir: &Path, hash: &str) -> Option<String> {
    for ext in ["png", "jpg", "webp", "gif"] {
        let p = dir.join(format!("cache-{hash}.{ext}"));
        if let Ok(bytes) = std::fs::read(&p) {
            if let Some((mime, _)) = detect_image_type(&bytes) {
                return Some(to_data_url(mime, &bytes));
            }
        }
    }
    None
}

/// Haalt de afbeeldings-data-URL (`data:image/...;base64,...`) op voor een product:
/// 1. Eigen lokaal gekozen productfoto (`product_local_images`) heeft altijd voorrang.
/// 2. Anders de gesynchroniseerde winkelfoto (`remote_url`), lokaal gecached in `<data_dir>/product-images/`.
pub fn resolve_data_url(conn: &Connection, paths: &Paths, product_key: &str, remote_url: Option<&str>) -> Result<Option<String>, String> {
    let key = validate_key(product_key)?;
    if let Some(local) = read_local_override(conn, paths, key)? {
        return Ok(Some(local));
    }
    let Some(raw_url) = remote_url.map(str::trim).filter(|u| !u.is_empty()) else {
        return Ok(None);
    };
    let safe_url = match validate_remote_url(raw_url) {
        Ok(u) => u,
        Err(_) => return Ok(None),
    };
    let dir = images_dir(paths);
    let hash = sha256_hex(&safe_url);
    if let Some(cached) = find_cached_remote(&dir, &hash) {
        return Ok(Some(cached));
    }
    let resp = match crate::http::agent(Duration::from_secs(15))
        .get(&safe_url)
        .set("Accept", "image/webp,image/png,image/jpeg,image/gif,*/*;q=0.5")
        .call()
    {
        Ok(r) => r,
        Err(_) => return Ok(None),
    };
    let mut bytes = Vec::new();
    if resp
        .into_reader()
        .take((MAX_REMOTE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .is_err()
        || bytes.len() > MAX_REMOTE_BYTES
    {
        return Ok(None);
    }
    let Some((mime, ext)) = detect_image_type(&bytes) else {
        return Ok(None);
    };
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join(format!("cache-{hash}.{ext}")), &bytes);
    Ok(Some(to_data_url(mime, &bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;
    use std::thread;

    const TINY_PNG: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D', b'R',
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
        0x89, 0x00, 0x00, 0x00, 0x0A, b'I', b'D', b'A', b'T', 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
        0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, b'I', b'E', b'N', b'D', 0xAE,
        0x42, 0x60, 0x82,
    ];

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths {
            config_dir: d.path().join("cfg"),
            data_dir: d.path().join("data"),
        };
        std::fs::create_dir_all(&p.config_dir).unwrap();
        std::fs::create_dir_all(&p.data_dir).unwrap();
        let conn = crate::db::open(&p).unwrap();
        (d, p, conn)
    }

    #[test]
    fn local_image_save_override_and_remove_validates_magic_bytes() {
        let (d, p, conn) = setup();
        let svg = d.path().join("xss.svg");
        std::fs::write(&svg, b"<svg onload=alert(1)></svg>").unwrap();
        assert!(save_local_image(&conn, &p, "shopify:1", &svg).unwrap_err().contains("geen geldige afbeelding"));

        let png = d.path().join("product.png");
        std::fs::write(&png, TINY_PNG).unwrap();
        let url = save_local_image(&conn, &p, "shopify:1", &png).unwrap();
        assert!(url.starts_with("data:image/png;base64,"));

        let resolved = resolve_data_url(&conn, &p, "shopify:1", None).unwrap().unwrap();
        assert_eq!(resolved, url);

        remove_local_image(&conn, &p, "shopify:1").unwrap();
        assert_eq!(resolve_data_url(&conn, &p, "shopify:1", None).unwrap(), None);
    }

    #[test]
    fn remote_image_is_fetched_cached_and_overridden_by_local() {
        let (d, p, conn) = setup();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let hdr = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                TINY_PNG.len()
            );
            stream.write_all(hdr.as_bytes()).unwrap();
            stream.write_all(TINY_PNG).unwrap();
            stream.flush().unwrap();
            let _ = stream.shutdown(std::net::Shutdown::Write);
        });
        let remote = format!("http://127.0.0.1:{port}/hoes.png");
        let first = resolve_data_url(&conn, &p, "shopify:p1", Some(&remote)).unwrap().unwrap();
        server.join().unwrap();
        assert!(first.starts_with("data:image/png;base64,"));
        // Tweede aanroep komt direct uit de lokale cache (server is al gestopt!).
        let cached = resolve_data_url(&conn, &p, "shopify:p1", Some(&remote)).unwrap().unwrap();
        assert_eq!(cached, first);
        // Eigen lokale afbeelding overschrijft de remote foto.
        let jpeg_path = d.path().join("eigen.jpg");
        std::fs::write(&jpeg_path, [0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10]).unwrap();
        save_local_image(&conn, &p, "shopify:p1", &jpeg_path).unwrap();
        let overridden = resolve_data_url(&conn, &p, "shopify:p1", Some(&remote)).unwrap().unwrap();
        assert!(overridden.starts_with("data:image/jpeg;base64,"));
    }
}
