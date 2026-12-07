//! V65: offline practice on ARNET's immutable public starter catalogue.
//! No model calls, network, user history, account memory or SQLite writes.
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, sync::OnceLock};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PracticeQuestion {
    pub id: String,
    pub topic: String,
    pub category: String,
    pub question: String,
    pub options: [String; 3],
    pub correct_index: usize,
    pub explanation: String,
    pub origin: String,
}

#[derive(Debug, Deserialize)]
struct PracticeSeed {
    id: String,
    topic: String,
    question_nl: String,
    question_en: String,
    options_nl: [String; 3],
    options_en: [String; 3],
    correct_index: usize,
}

static COMPILED_PRACTICE: OnceLock<Result<Vec<PracticeSeed>, String>> = OnceLock::new();

fn seeds() -> Result<&'static [PracticeSeed], String> {
    let result = COMPILED_PRACTICE.get_or_init(|| {
        let rows: Vec<PracticeSeed> = serde_json::from_str(
            include_str!("../data/brain-public-practice-v65.json"),
        ).map_err(|e| format!("Ongeldige offline oefencatalogus: {e}"))?;
        if rows.is_empty() || rows.len() > 100 {
            return Err("Oefencatalogus heeft een ongeldig aantal vragen".into());
        }
        let mut ids = HashSet::new();
        for row in &rows {
            if !row.id.starts_with("practice:")
                || !ids.insert(row.id.as_str())
                || row.correct_index >= 3
                || row.id.len() > 120
                || row.question_nl.is_empty()
                || row.question_en.is_empty()
                || row.question_nl.len() > 300
                || row.question_en.len() > 300
            {
                return Err("Oefencatalogus bevat ongeldige vragen".into());
            }
            let localized = [
                (&row.question_nl, &row.options_nl),
                (&row.question_en, &row.options_en),
            ];
            for (question, options) in localized {
                if question.chars().any(char::is_control)
                    || options.iter().any(|option| {
                        option.is_empty() || option.len() > 160
                            || option.chars().any(char::is_control)
                    })
                    || options[0] == options[1]
                    || options[0] == options[2]
                    || options[1] == options[2]
                {
                    return Err("Oefencatalogus bevat onveilige of dubbele antwoorden".into());
                }
            }
            if crate::brain_shared::bundled_practice_topic(&row.topic, "nl")?.is_none() {
                return Err(format!("Oefenvraag wijst naar onbekende basiskennis: {}", row.topic));
            }
        }
        Ok(rows)
    });
    result.as_ref().map(|v| v.as_slice()).map_err(Clone::clone)
}

/// Pure offline/public quiz. This API never reads signed caches or user data.
/// The optional category is a UI filter; scores exist only in React memory.
pub fn public_practice_questions(
    language: &str, category: Option<&str>,
) -> Result<Vec<PracticeQuestion>, String> {
    if language != "nl" && language != "en" {
        return Err("Ondersteunde kennistalen zijn Nederlands en Engels".into());
    }
    let category = category.unwrap_or("alle");
    if !matches!(category, "alle" | "rekenen" | "natuur" | "biologie" | "technologie" | "ecommerce" | "administratie" | "marketing") {
        return Err("Onbekende kennisrubriek".into());
    }
    let mut result = Vec::new();
    for row in seeds()? {
        let Some((topic_category, explanation)) =
            crate::brain_shared::bundled_practice_topic(&row.topic, language)?
        else {
            return Err(format!("Oefeninhoud is niet gekoppeld aan basiskennis: {}", row.topic));
        };
        if category != "alle" && category != topic_category {
            continue;
        }
        result.push(PracticeQuestion {
            id: row.id.clone(),
            topic: row.topic.clone(),
            category: topic_category,
            question: if language == "nl" { &row.question_nl } else { &row.question_en }.clone(),
            options: if language == "nl" { &row.options_nl } else { &row.options_en }.clone(),
            correct_index: row.correct_index,
            explanation,
            origin: "bundled-starter".to_string(),
        });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_quiz_cards_are_bilingual_and_use_immutable_explanations() {
        let nl = public_practice_questions("nl", None).unwrap();
        assert_eq!(nl.len(), 21);
        assert!(nl.iter().all(|q| q.correct_index < q.options.len()));
        assert!(nl.iter().all(|q| q.origin == "bundled-starter"));
        assert_eq!(nl[0].topic, "binary");
        assert_eq!(nl[0].question, "Welke cijfers gebruikt het binaire stelsel?");
        assert_eq!(nl[0].options[nl[0].correct_index], "0 en 1");
        let en = public_practice_questions("en", Some("alle")).unwrap();
        assert_eq!(en.len(), 21);
        assert_eq!(en[0].options[en[0].correct_index], "0 and 1");
        assert_eq!(en[0].topic, nl[0].topic);
        let photosynthesis = nl.iter().find(|q| q.topic == "photosynthesis").unwrap();
        assert!(photosynthesis.explanation.starts_with("Planten gebruiken lichtenergie"));
        let roas = nl.iter().find(|q| q.topic == "break-even-roas").unwrap();
        assert_eq!(roas.category, "ecommerce");
        assert_eq!(roas.options[roas.correct_index], "2,5");
        let wc = nl.iter().find(|q| q.topic == "working-capital").unwrap();
        assert_eq!(wc.category, "administratie");
        assert!(wc.options[wc.correct_index].contains("Vlottende activa"));
        let utm = en.iter().find(|q| q.topic == "utm-tracking").unwrap();
        assert_eq!(utm.category, "marketing");
        assert!(utm.options[utm.correct_index].contains("fragmented"));
    }

    #[test]
    fn categories_filter_to_three_questions_and_unknown_values_fail_closed() {
        for category in ["rekenen", "natuur", "biologie", "technologie", "ecommerce", "administratie", "marketing"] {
            let questions = public_practice_questions("nl", Some(category)).unwrap();
            assert_eq!(questions.len(), 3, "expected three questions in {category}");
            assert!(questions.iter().all(|q| q.category == category));
        }
        assert!(public_practice_questions("fr", None).is_err());
        assert!(public_practice_questions("nl", Some("privé")).is_err());
        assert!(public_practice_questions("en", Some("")).is_err());
    }

    #[test]
    fn public_practice_is_deterministic_without_mutating_user_state() {
        let first = public_practice_questions("nl", None).unwrap();
        let again = public_practice_questions("nl", None).unwrap();
        assert_eq!(first, again);
        assert_eq!(first.iter().filter(|q| q.topic == "encryption").count(), 1);
        // Neither user accounts nor mutable SQLite cache are consulted here.
        assert!(first.iter().all(|q| !q.explanation.is_empty()));
    }
}
