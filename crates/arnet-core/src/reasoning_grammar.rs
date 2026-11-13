//! Compile only the closed objects, bounded arrays, and strings used by the
//! two business-analysis schemas. llama-cli b12038 treats --grammar-file as
//! a user grammar, so the chat template's assistant prefix is not fed to it.
use serde_json::Value;

pub(crate) fn compile(schema: &Value) -> Result<String, String> {
    let root = expression(schema)?;
    Ok(format!("root ::= {root}\n{}", r#"ws ::= [ ]?
first ::= [^"\\\x00-\x20\x7F]
char ::= [^"\\\x00-\x1F\x7F]
"#))
}

// Serialize as JSON once for the desired quoted JSON token, then quote that
// token as a GBNF literal. Quotes or backslashes in evidence remain data.
fn literal(value: &str) -> Result<String, String> {
    serde_json::to_string(&Value::String(value.to_owned()).to_string()).map_err(|e| e.to_string())
}

fn expression(node: &Value) -> Result<String, String> {
    match node["type"].as_str() {
        Some("object") => {
            let keys = node["required"].as_array().ok_or("Vereiste schemavelden ontbreken")?;
            let mut fields = Vec::new();
            for key in keys {
                let name = key.as_str().ok_or("Ongeldige schemaveldnaam")?;
                let value = expression(&node["properties"][name])?;
                fields.push(format!("{} ws \":\" ws {value}", literal(name)?));
            }
            Ok(format!("\"{{\" ws {} ws \"}}\"", fields.join(" ws \",\" ws ")))
        }
        Some("array") => {
            if node["maxItems"].as_u64() != Some(1) { return Err("Onverwachte onderzoekslijst".into()); }
            let item = expression(&node["items"])?;
            let body = if node["minItems"].as_u64().unwrap_or(0) == 0 {
                format!("({item})?")
            } else { item };
            Ok(format!("\"[\" ws {body} ws \"]\""))
        }
        Some("string") => {
            if let Some(choices) = node["enum"].as_array() {
                let values: Result<Vec<_>, _> = choices.iter().map(|v|
                    literal(v.as_str().ok_or("Ongeldige bronwaarde")?)
                ).collect();
                let values = values?;
                if values.is_empty() { return Err("Geen toegestane modelwaarden".into()); }
                return Ok(format!("({})", values.join(" | ")));
            }
            let min = node["minLength"].as_u64().ok_or("Minimumlengte ontbreekt")?;
            let max = node["maxLength"].as_u64().ok_or("Maximumlengte ontbreekt")?;
            if min != 1 || max < min { return Err("Ongeldige tekstlimiet".into()); }
            Ok(format!("\"\\\"\" first char{{0,{}}} \"\\\"\"", max-1))
        }
        _ => Err("Niet ondersteund schema voor lokale bedrijfsanalyse".into()),
    }
}
