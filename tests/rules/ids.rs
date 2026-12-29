use jiff::Timestamp;
use jiff::civil::Date;
use rules::ids::Id;
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::{Config, TS};

/// Only here: one of each kind that travels as text.
#[derive(Debug, PartialEq, Serialize, Deserialize, TS)]
struct Example {
    id: Id,
    due_at: Timestamp,
    starts_on: Date,
}

#[test]
fn an_id_a_moment_and_a_day_are_three_texts_in_typescript() {
    let config = Config::default();
    assert_eq!(
        Example::decl(&config),
        "type Example = { id: Id, due_at: string, starts_on: string, };"
    );
    assert_eq!(Id::decl(&config), "type Id = string;");
}

#[test]
fn an_id_a_moment_and_a_day_are_three_texts_in_json() {
    let text =
        json!({ "id": "made-up", "due_at": "2026-10-06T03:59:00Z", "starts_on": "2026-10-06" });
    let example = Example {
        id: Id::new("made-up"),
        due_at: "2026-10-06T03:59:00Z".parse().unwrap(),
        starts_on: "2026-10-06".parse().unwrap(),
    };
    assert_eq!(serde_json::to_value(&example).unwrap(), text);
    assert_eq!(serde_json::from_value::<Example>(text).unwrap(), example);
}
