use rules::sources::records::Payload;
use serde_json::{Value, json};

#[test]
fn a_text_that_is_held_back_stays_as_known_and_nothing_else_does() {
    for (kind, text, other) in [
        ("assignment", "description_html", "opens_at"),
        ("page", "body_html", "updated_at"),
        ("announcement", "body_html", "posted_at"),
        ("syllabus", "body_html", ""),
        ("calendar_event", "description_html", "starts_at"),
    ] {
        let make = |html: Value| -> Payload {
            serde_json::from_value(json!({ "kind": kind, text: html })).unwrap()
        };
        let mut known = json!({ "kind": kind, text: "<p>Known</p>" });
        if !other.is_empty() {
            known[other] = json!("2026-10-06T12:00:00Z");
        }
        let known: Payload = serde_json::from_value(known).unwrap();
        for (new, kept) in [
            (Value::Null, "<p>Known</p>"),
            (json!(""), ""),
            (json!("New"), "New"),
        ] {
            let mut payload = make(new);
            payload.keep_text(&known);
            assert!(payload == make(json!(kept)), "{kind}");
        }
    }
}
