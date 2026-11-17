//! Contextvenster centraal bewaken (AUIC fase 2, B152).
//!
//! Een lokaal model (Ollama) heeft een beperkt venster: standaard 2048 (oudere versies) of 4096 tokens.
//! Past de opdracht er niet in, dan knipt Ollama stilletjes het **begin** weg — en daarmee de regels en de
//! feiten die ARNET meegeeft. Daarom schat ARNET vooraf hoeveel er nodig is, vraagt een passend venster
//! (in vaste stappen, zodat het model niet steeds opnieuw geladen wordt) en kort een te lange opdracht zelf
//! in het **midden** in (meestal oude gespreksregels), met een zichtbare markering. Het begin (regels,
//! feiten) en het einde (de nieuwe vraag) blijven altijd staan.

/// Vensters die ARNET aan Ollama vraagt. Groter kost meer werkgeheugen; 16k is het maximum.
pub const STAPPEN: [u64; 3] = [4096, 8192, 16384];
pub const MAX: u64 = 16384;

/// Ruwe, voorzichtige schatting: ±3 tekens per token (Nederlands en Engels zitten daar meestal boven).
pub fn schat(text: &str) -> u64 {
    (text.chars().count() as u64).div_ceil(3)
}

/// Het venster om te vragen voor `nodig` tokens; `None` = het kleinste standaardvenster (2048) is genoeg.
pub fn venster_voor(nodig: u64) -> Option<u64> {
    if nodig <= 2048 {
        return None;
    }
    Some(STAPPEN.iter().copied().find(|s| *s >= nodig).unwrap_or(MAX))
}

/// Kort `prompt` in tot ongeveer `max_tokens`: begin (30%) en einde (70%) blijven, het midden gaat eruit.
/// Geeft de tekst en of er iets is weggelaten.
pub fn inkorten(prompt: &str, max_tokens: u64) -> (String, bool) {
    if schat(prompt) <= max_tokens {
        return (prompt.to_string(), false);
    }
    let chars: Vec<char> = prompt.chars().collect();
    let budget = (max_tokens as usize * 3).saturating_sub(120);
    let kop = budget * 3 / 10;
    let staart = budget - kop;
    let weg = chars.len().saturating_sub(kop + staart);
    let mut out: String = chars[..kop].iter().collect();
    out.push_str(&format!("\n[… {weg} tekens uit het midden weggelaten: te lang voor het model …]\n"));
    out.extend(&chars[chars.len() - staart..]);
    (out, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn venster_in_vaste_stappen() {
        assert_eq!(venster_voor(1500), None);
        assert_eq!(venster_voor(3000), Some(4096));
        assert_eq!(venster_voor(5000), Some(8192));
        assert_eq!(venster_voor(12000), Some(16384));
        assert_eq!(venster_voor(90000), Some(MAX), "nooit groter dan het maximum");
    }

    #[test]
    fn inkorten_houdt_begin_en_einde() {
        let kort = "Regels. Vraag?";
        assert_eq!(inkorten(kort, 100), (kort.to_string(), false));
        let lang = format!("REGELS EN FEITEN {}NIEUWE VRAAG: wat is de omzet?", "oud gesprek ".repeat(5000));
        let (uit, ingekort) = inkorten(&lang, 2000);
        assert!(ingekort);
        assert!(uit.starts_with("REGELS EN FEITEN"), "begin blijft");
        assert!(uit.ends_with("NIEUWE VRAAG: wat is de omzet?"), "einde blijft");
        assert!(uit.contains("tekens uit het midden weggelaten"));
        assert!(schat(&uit) <= 2000, "past binnen het budget: {}", schat(&uit));
        // Geen kapotte tekens bij meerbytetekens.
        let (ar, _) = inkorten(&"مرحبا ".repeat(5000), 500);
        assert!(ar.chars().count() > 0);
    }
}
