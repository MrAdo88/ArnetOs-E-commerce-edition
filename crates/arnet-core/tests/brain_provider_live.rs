//! Run against the acceptance runner's loopback-only Qwen server.
use arnet_core::{ai::Endpoints, assistent, db, store::{Paths, Settings}};

#[test]
#[ignore = "Requires Qwen2.5 0.5B on the local acceptance runner"]
fn real_general_question_uses_selected_provider() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
    let conn = db::open_in_memory().unwrap();
    let model = "qwen2.5:0.5b";
    for provider in ["ollama", "compatibel"] {
        let settings = Settings {
            ai_provider: provider.into(), ai_model: model.into(), demo_mode: false,
            ollama_url: "http://127.0.0.1:11434".into(),
            ai_compat_url: "http://127.0.0.1:11434/v1".into(), ..Settings::default()
        };
        let question = "What is the capital of France? Answer in one word.";
        let message = if provider == "compatibel" {
            format!("/brain @compatibel {question}")
        } else {
            format!("/brain {question}")
        };
        let view = assistent::ask(&conn, &paths, &settings, &Endpoints::default(), None, &message).unwrap();
        let answer = view.messages.last().unwrap();
        assert_eq!(answer.role, "assistent");
        assert!(answer.content.to_lowercase().contains("paris"), "{provider}: {}", answer.content);
        assert!(view.team.is_empty());
        let calls: i64 = conn.query_row(
            "SELECT COUNT(*) FROM ai_usage WHERE agent_id='ceo' AND kind='taak' AND provider=?1 AND model=?2 AND output_tokens>0",
            [provider, model], |row| row.get(0)
        ).unwrap();
        assert_eq!(calls, 1, "{provider} must record one measured completion");
        eprintln!("PASS {provider} {model}: {}", answer.content);
    }
}
