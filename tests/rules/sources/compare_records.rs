use rules::ids::Id;
use rules::sources::compare_records::{Comparison, KnownRecord, compare_records};
use rules::sources::records::{
    AssignmentPayload, HandInState, Payload, RecordInput, RecordKind, Submission,
};
use serde_json::{Value, json};

const DUE: &str = "2026-10-06T03:59:00Z";

/// A calendar link says no more than this.
fn make_record(external_id: &str, title: &str) -> RecordInput {
    RecordInput {
        external_id: external_id.into(),
        title: title.into(),
        web_url: None,
        due_at: Some(DUE.parse().unwrap()),
        payload: Payload::Assignment(AssignmentPayload::default()),
    }
}

/// Canvas fills everything.
fn make_full_record(external_id: &str, title: &str) -> RecordInput {
    RecordInput {
        web_url: Some("https://school.example/1".into()),
        payload: Payload::Assignment(AssignmentPayload {
            description_html: Some("<p>Made up</p>".into()),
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

fn know(record: &RecordInput, is_removed: bool) -> KnownRecord {
    KnownRecord {
        id: Id::new(format!("id-{}", record.external_id)),
        is_removed,
        record: record.clone(),
    }
}

fn list_changed(comparison: &Comparison) -> Vec<(String, Option<Value>, Option<Value>)> {
    let changed = comparison.changed.iter();
    changed
        .map(|field| (field.field.clone(), field.old.clone(), field.new.clone()))
        .collect()
}

/// Every result, for a source that says little and for one that says much.
#[test]
fn each_thing_that_can_happen_to_an_item_has_its_own_result() {
    for make in [make_record, make_full_record] {
        let essay = make("1", "Essay");
        let moved = RecordInput {
            due_at: Some("2026-10-13T03:59:00Z".parse().unwrap()),
            ..essay.clone()
        };
        let nothing = Comparison::default();
        let (known, removed) = ([know(&essay, false)], [know(&essay, true)]);
        let (same, later) = ([essay.clone()], [moved]);

        let compare = |previous, incoming, is_complete| {
            compare_records(previous, incoming, is_complete).unwrap()
        };
        assert_eq!(compare(&[], &same, true).added, [&essay]);
        assert_eq!(compare(&known, &same, true), nothing);
        assert_eq!(compare(&known, &[], true).removed, [&known[0]]);
        assert_eq!(compare(&known, &[], false), nothing);
        assert_eq!(compare(&removed, &[], true), nothing);

        let due = |day: &str| Some(json!(format!("2026-10-{day}T03:59:00Z")));
        let moved_due = [("due_at".to_owned(), due("06"), due("13"))];
        assert_eq!(list_changed(&compare(&known, &later, true)), moved_due);

        let back = compare(&removed, &later, true);
        assert_eq!(back.returned, [&removed[0]]);
        assert_eq!(list_changed(&back), moved_due);
        assert!(back.added.is_empty() && back.removed.is_empty());
    }
}

#[test]
fn two_items_with_the_same_name_stay_two() {
    let two = [make_record("1", "Quiz"), make_record("2", "Quiz")];
    let result = compare_records(&[], &two, true).unwrap();
    assert_eq!(result.added.len(), 2);

    let known = [know(&two[0], false), know(&two[1], false)];
    let result = compare_records(&known, &two[..1], true).unwrap();
    assert_eq!(result.removed, [&known[1]]);
}

#[test]
fn a_field_inside_another_one_has_both_names_and_one_that_is_gone_has_no_new_value() {
    let known = [know(&make_full_record("1", "Essay"), false)];
    let mut graded = make_full_record("1", "Essay");
    graded.web_url = None;
    let Payload::Assignment(assignment) = &mut graded.payload else {
        unreachable!()
    };
    let submission = assignment.submission.as_mut().unwrap();
    submission.state = HandInState::Graded;
    submission.score = Some("7.5".into());
    let incoming = [graded];
    let changed = list_changed(&compare_records(&known, &incoming, true).unwrap());
    let url = Some(json!("https://school.example/1"));
    assert_eq!(
        changed,
        [
            ("submission.score".into(), None, Some(json!("7.5"))),
            (
                "submission.state".into(),
                Some(json!("not_handed_in")),
                Some(json!("graded"))
            ),
            ("web_url".into(), url, None),
        ]
    );
}

#[test]
fn a_payload_of_an_older_version_can_be_read_and_knows_its_kind() {
    for (kind, expected) in [
        ("assignment", RecordKind::Assignment),
        ("module", RecordKind::Module),
        ("page", RecordKind::Page),
        ("file", RecordKind::File),
        ("announcement", RecordKind::Announcement),
        ("syllabus", RecordKind::Syllabus),
        ("calendar_event", RecordKind::CalendarEvent),
    ] {
        let payload: Payload = serde_json::from_value(json!({ "kind": kind })).unwrap();
        assert_eq!(payload.kind(), expected);
        assert_eq!(serde_json::to_value(expected).unwrap(), kind);
    }
}
