use std::collections::BTreeMap;

use engine::core::errors::Result;
use engine::sources::import_records::{
    Batch, ChangeKind, ImportSummary, RecordChange, import_records,
};
use rules::ids::Id;
use rules::sources::records::{
    AssignmentPayload, HandInState, PagePayload, Payload, RecordInput, RecordKind, Submission,
};
use serde_json::{Value, json};
use support::make_test_app::{RunningApp, TestApp, make_test_app};
use support::sources::{PlantedCourse, make_record, plant_course};

/// Like `make_record`, with all that Canvas says.
fn make_full_record(external_id: &str, title: &str) -> RecordInput {
    RecordInput {
        web_url: Some("https://school.example/courses/101/assignments/1".into()),
        payload: Payload::Assignment(AssignmentPayload {
            description_html: Some("<p>Made up: ü \"quotes\"</p>".into()),
            points_possible: Some("8.33".into()),
            hand_in_types: vec!["online_upload".into()],
            submission: Some(Submission {
                state: HandInState::NotHandedIn,
                submitted_at: None,
                score: None,
                is_late: Some(false),
                is_missing: None,
            }),
            ..AssignmentPayload::default()
        }),
        ..make_record(external_id, title)
    }
}

type MakeRecord = fn(&str, &str) -> RecordInput;
const SOURCES: [(&str, MakeRecord); 2] = [
    ("canvas_api", make_full_record),
    ("calendar_link", make_record),
];

async fn try_import(
    app: &RunningApp,
    owner: &str,
    course: &PlantedCourse,
    records: &[RecordInput],
    is_complete: bool,
) -> Result<ImportSummary> {
    let batch = Batch {
        source_id: course.source_id.clone(),
        course_id: Some(course.course_id.clone()),
        kind: RecordKind::Assignment,
        records: records.to_vec(),
        is_complete,
        run_id: None,
    };
    let now = app.engine.now();
    app.try_db(owner, move |db| import_records(db, batch, now))
        .await
}

async fn import(
    app: &RunningApp,
    course: &PlantedCourse,
    records: &[RecordInput],
    is_complete: bool,
) -> ImportSummary {
    let summary = try_import(app, "ana", course, records, is_complete).await;
    summary.expect("the import works")
}

type Row = BTreeMap<String, Value>;

async fn read(app: &RunningApp, owner: &str, sql: &'static str) -> Vec<Row> {
    app.db(owner, move |db| db.all(sql, json!({}))).await
}

const RECORDS: &str = "SELECT external_id, title, due_at, first_seen_at, last_seen_at, removed_at
    FROM source_record WHERE owner_id = :owner_id ORDER BY external_id";
const HISTORY: &str = "SELECT change, field, old_value, new_value, seen_at
    FROM record_change WHERE owner_id = :owner_id ORDER BY seen_at, change, field";

fn count(summary: &ImportSummary) -> [usize; 5] {
    [
        summary.added,
        summary.changed,
        summary.removed,
        summary.returned,
        summary.changes.len(),
    ]
}

#[tokio::test]
async fn an_item_is_added_moved_removed_and_returns_with_its_whole_history() {
    for (kind, make) in SOURCES {
        let app = make_test_app(TestApp::default()).await;
        let course = plant_course(&app, "ana", kind).await;
        let essay = make("1", "Essay");
        assert_eq!(
            count(&import(&app, &course, std::slice::from_ref(&essay), true).await),
            [1, 0, 0, 0, 1]
        );

        app.move_clock("2026-10-06T13:00:00Z");
        let mut moved = essay;
        moved.due_at = Some("2026-10-16T03:59:00Z".parse().unwrap());
        let summary = import(&app, &course, std::slice::from_ref(&moved), true).await;
        assert_eq!(count(&summary), [0, 1, 0, 0, 1]);
        let ids = read(
            &app,
            "ana",
            "SELECT id FROM source_record WHERE owner_id = :owner_id",
        )
        .await;
        let id: Id = serde_json::from_value(ids[0]["id"].clone()).unwrap();
        let change = RecordChange {
            record_id: id,
            change: ChangeKind::Changed,
            field: Some("due_at".into()),
            old_value: Some(json!("2026-10-09T03:59:00Z")),
            new_value: Some(json!("2026-10-16T03:59:00Z")),
        };
        assert_eq!(summary.changes, [change]);

        app.move_clock("2026-10-06T14:00:00Z");
        assert_eq!(
            count(&import(&app, &course, &[], true).await),
            [0, 0, 1, 0, 1]
        );
        app.move_clock("2026-10-06T15:00:00Z");
        // Still gone: nothing new to tell.
        assert_eq!(count(&import(&app, &course, &[], true).await), [0; 5]);
        assert_eq!(
            json!(read(&app, "ana", RECORDS).await),
            json!([{
                "external_id": "1", "title": "Essay", "due_at": "2026-10-16T03:59:00Z",
                "first_seen_at": "2026-10-06T12:00:00Z", "last_seen_at": "2026-10-06T13:00:00Z",
                "removed_at": "2026-10-06T14:00:00Z",
            }]),
            "{kind}"
        );

        app.move_clock("2026-10-06T16:00:00Z");
        assert_eq!(
            count(&import(&app, &course, &[moved], true).await),
            [0, 0, 0, 1, 1]
        );
        let records = read(&app, "ana", RECORDS).await;
        assert_eq!(records[0]["removed_at"], Value::Null);
        assert_eq!(records[0]["first_seen_at"], "2026-10-06T12:00:00Z");
        let history = read(&app, "ana", HISTORY).await;
        let told: Vec<_> = history.iter().map(|row| &row["change"]).collect();
        assert_eq!(told, ["added", "changed", "removed", "returned"]);
        assert_eq!(history[1]["old_value"], "\"2026-10-09T03:59:00Z\"");
    }
}

#[tokio::test]
async fn a_second_run_without_news_changes_nothing_but_the_day_it_was_seen() {
    for (kind, make) in SOURCES {
        let app = make_test_app(TestApp::default()).await;
        let course = plant_course(&app, "ana", kind).await;
        let records = [make("1", "Quiz"), make("2", "Quiz")];
        assert_eq!(
            count(&import(&app, &course, &records, true).await),
            [2, 0, 0, 0, 2]
        );
        let hashes =
            "SELECT content_hash FROM source_record WHERE owner_id = :owner_id ORDER BY id";
        let before = read(&app, "ana", hashes).await;

        app.move_clock("2026-10-06T13:00:00Z");
        assert_eq!(
            count(&import(&app, &course, &records, true).await),
            [0; 5],
            "{kind}"
        );
        assert_eq!(read(&app, "ana", hashes).await, before);
        assert_eq!(read(&app, "ana", HISTORY).await.len(), 2);
        let seen = read(&app, "ana", RECORDS).await;
        assert!(
            seen.iter()
                .all(|row| row["last_seen_at"] == "2026-10-06T13:00:00Z")
        );
    }
}

#[tokio::test]
async fn a_list_that_is_not_complete_removes_nothing() {
    let app = make_test_app(TestApp::default()).await;
    let course = plant_course(&app, "ana", "canvas_api").await;
    import(
        &app,
        &course,
        &[make_record("1", "A"), make_record("2", "B")],
        true,
    )
    .await;
    let summary = import(&app, &course, &[make_record("3", "C")], false).await;
    assert_eq!(count(&summary), [1, 0, 0, 0, 1]);
    let records = read(&app, "ana", RECORDS).await;
    assert_eq!(records.len(), 3);
    assert!(records.iter().all(|row| row["removed_at"].is_null()));
}

#[tokio::test]
async fn an_item_that_a_list_names_twice_is_one_item_and_the_later_one_counts() {
    let app = make_test_app(TestApp::default()).await;
    let course = plant_course(&app, "ana", "canvas_api").await;
    let twice = [make_record("1", "Old name"), make_record("1", "New name")];
    assert_eq!(
        count(&import(&app, &course, &twice, true).await),
        [1, 0, 0, 0, 1]
    );
    assert_eq!(read(&app, "ana", RECORDS).await[0]["title"], "New name");
}

#[tokio::test]
async fn a_text_that_the_source_holds_back_stays_as_it_is_known() {
    let app = make_test_app(TestApp::default()).await;
    let course = plant_course(&app, "ana", "canvas_api").await;
    let mut record = make_full_record("1", "Essay");
    import(&app, &course, &[record.clone()], true).await;
    let Payload::Assignment(assignment) = &mut record.payload else {
        unreachable!();
    };
    let text = assignment.description_html.take();
    let bare = record.clone();
    let summary = import(&app, &course, std::slice::from_ref(&bare), true).await;
    assert_eq!(summary, ImportSummary::default());
    let sql = "SELECT payload FROM source_record WHERE owner_id = :owner_id";
    let stored = &read(&app, "ana", sql).await[0]["payload"];
    let stored: Value = serde_json::from_str(stored.as_str().unwrap()).unwrap();
    assert_eq!(stored["description_html"], json!(text));

    // An emptied text is news, and so is a date that is gone.
    let Payload::Assignment(assignment) = &mut record.payload else {
        unreachable!();
    };
    assignment.description_html = Some(String::new());
    let summary = import(&app, &course, &[record], true).await;
    assert_eq!(summary.changes[0].new_value, Some(json!("")));
    let undated = RecordInput {
        due_at: None,
        ..bare
    };
    let summary = import(&app, &course, &[undated], true).await;
    assert_eq!(summary.changes[0].field.as_deref(), Some("due_at"));
    assert_eq!(summary.changes.len(), 1);
}

#[tokio::test]
async fn another_course_and_another_source_keep_their_items() {
    let app = make_test_app(TestApp::default()).await;
    let first = plant_course(&app, "ana", "canvas_api").await;
    let second = plant_course(&app, "ana", "calendar_link").await;
    import(&app, &first, &[make_record("1", "Essay")], true).await;
    let summary = import(&app, &second, &[make_record("1", "Essay")], true).await;
    assert_eq!(count(&summary), [1, 0, 0, 0, 1]);
    assert_eq!(
        count(&import(&app, &second, &[], true).await),
        [0, 0, 1, 0, 1]
    );
    let left =
        "SELECT source_id FROM source_record WHERE owner_id = :owner_id AND removed_at IS NULL";
    let left = read(&app, "ana", left).await;
    assert_eq!(json!(left), json!([{ "source_id": first.source_id }]));
}

#[tokio::test]
async fn two_owners_with_the_same_item_never_meet() {
    let app = make_test_app(TestApp {
        owners: &["ana", "ben"],
        ..TestApp::default()
    })
    .await;
    let of_ana = plant_course(&app, "ana", "canvas_api").await;
    let of_ben = plant_course(&app, "ben", "canvas_api").await;
    let essay = [make_record("1", "Essay")];
    for (owner, course) in [("ana", &of_ana), ("ben", &of_ben)] {
        let summary = try_import(&app, owner, course, &essay, true).await.unwrap();
        assert_eq!(summary.added, 1);
    }
    let summary = try_import(&app, "ben", &of_ben, &[], true).await.unwrap();
    assert_eq!(summary.removed, 1);
    assert_eq!(
        read(&app, "ana", RECORDS).await[0]["removed_at"],
        Value::Null
    );
    assert_eq!(read(&app, "ana", HISTORY).await.len(), 1);

    // The course of someone else is refused by the database itself, and nothing of the import stays.
    let wrong = try_import(&app, "ben", &of_ana, &essay, true).await;
    assert!(wrong.is_err());
    assert_eq!(read(&app, "ben", HISTORY).await.len(), 2);
}

#[tokio::test]
async fn a_record_of_another_kind_stops_the_whole_import() {
    let app = make_test_app(TestApp::default()).await;
    let course = plant_course(&app, "ana", "canvas_api").await;
    let page = RecordInput {
        payload: Payload::Page(PagePayload::default()),
        ..make_record("2", "Welcome")
    };
    let mixed = [make_record("1", "Essay"), page];
    assert!(
        try_import(&app, "ana", &course, &mixed, true)
            .await
            .is_err()
    );
    assert!(read(&app, "ana", RECORDS).await.is_empty());
}
