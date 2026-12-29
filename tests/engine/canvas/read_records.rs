use engine::canvas::canvas_source::ReadResult;
use engine::canvas::login::LoginKind;
use engine::core::errors::ErrorCode;
use engine::sources::import_records::{Batch, ImportSummary, import_records};
use rules::sources::records::RecordKind::{
    self, Announcement, Assignment, CalendarEvent, File, Module, Page, Syllabus,
};
use rules::sources::records::{HandInState, Payload, RecordInput};
use serde_json::{Value, json};
use support::describe_for_each_login;
use support::fake_canvas::server::FakeAnswer;
use support::fake_canvas::state::{ALWAYS, FakeCanvas};
use support::fast_time::run_fast;
use support::make_test_app::{RunningApp, TestApp, make_test_app};
use support::sources::{PlantedCourse, plant_course};

use super::fake_canvas::{read, start_canvas, unwrap};

pub const KINDS: [RecordKind; 7] = [
    Assignment,
    Module,
    Page,
    File,
    Announcement,
    Syllabus,
    CalendarEvent,
];

/// Every kind with a list of its own: what stands in its address, and its name in the fake.
const LISTS: [(RecordKind, &str, &str); 6] = [
    (Assignment, "/101/assignments", "assignments"),
    (Module, "/101/modules", "modules"),
    (Page, "/101/", "pages"),
    (File, "/101/files", "files"),
    (Announcement, "/announcements", "announcements"),
    (CalendarEvent, "/calendar_events", "calendar_events"),
];

async fn import(
    app: &RunningApp,
    course: &PlantedCourse,
    kind: RecordKind,
    result: ReadResult,
) -> ImportSummary {
    let (records, is_complete) = unwrap(result);
    let batch = Batch {
        source_id: course.source_id.clone(),
        course_id: Some(course.course_id.clone()),
        kind,
        records,
        is_complete,
        run_id: None,
    };
    let now = app.engine.now();
    app.db("ana", move |db| import_records(db, batch, now))
        .await
}

pub fn list_ids(records: &[RecordInput]) -> Vec<&str> {
    records.iter().map(|it| it.external_id.as_str()).collect()
}

/// What has to arrive from the course 101.
pub fn expect_records(kind: RecordKind, origin: &str) -> Value {
    let url = |path: &str| format!("{origin}/courses/101/{path}");
    match kind {
        Assignment => json!([
            {
                "external_id": "1",
                "title": "Essay",
                "web_url": url("assignments/1"),
                "due_at": "2026-10-09T03:59:00Z",
                "payload": {
                    "kind": "assignment",
                    "description_html": format!("<p>Use <img src=\"{}\"></p>", url("files/56/preview?")),
                    "points_possible": "8.33",
                    "opens_at": "2026-10-01T06:00:00Z",
                    "closes_at": "2026-10-12T05:59:00Z",
                    "hand_in_types": ["online_upload", "online_text_entry"],
                    "submission": {
                        "state": "graded",
                        "submitted_at": "2026-10-08T20:00:00Z",
                        "score": "7.5",
                        "is_late": false,
                        "is_missing": false,
                    },
                },
            },
            {
                "external_id": "2",
                "title": "Quiz",
                "web_url": null,
                "due_at": null,
                "payload": {
                    "kind": "assignment",
                    "description_html": null,
                    "points_possible": null,
                    "opens_at": null,
                    "closes_at": null,
                    "hand_in_types": [],
                    "submission": null,
                },
            },
            {
                "external_id": "3",
                "title": "Quiz",
                "web_url": null,
                "due_at": null,
                "payload": {
                    "kind": "assignment",
                    "description_html": null,
                    "points_possible": null,
                    "opens_at": null,
                    "closes_at": null,
                    "hand_in_types": [],
                    "submission": {
                        "state": "not_handed_in",
                        "submitted_at": null,
                        "score": null,
                        "is_late": null,
                        "is_missing": null,
                    },
                },
            },
        ]),
        Module => {
            let part = |id: u64| {
                json!({
                    "external_id": id.to_string(),
                    "title": format!("Part {id}"),
                    "item_type": "SubHeader",
                    "content_id": null,
                    "web_url": null,
                })
            };
            json!([
                {
                    "external_id": "10",
                    "title": "Week 1",
                    "web_url": null,
                    "due_at": null,
                    "payload": {
                        "kind": "module",
                        "position": 1,
                        "items": [
                            {
                                "external_id": "100",
                                "title": "Slides",
                                "item_type": "File",
                                "content_id": "57",
                                "web_url": url("modules/items/100"),
                            },
                            {
                                "external_id": "101",
                                "title": null,
                                "item_type": null,
                                "content_id": null,
                                "web_url": null,
                            },
                        ],
                    },
                },
                {
                    "external_id": "11",
                    "title": "Untitled",
                    "web_url": null,
                    "due_at": null,
                    "payload": {
                        "kind": "module",
                        "position": null,
                        "items": [part(110), part(111), part(112), part(113)],
                    },
                },
            ])
        }
        Page => json!([
            {
                "external_id": "20",
                "title": "Home",
                "web_url": url("pages/home"),
                "due_at": null,
                "payload": {
                    "kind": "page",
                    "body_html": "<a href=\"/courses/101/files/55/download?\">Reading</a>\
                                  <a href=\"https://other.example/courses/101/files/99\">Elsewhere</a>",
                    "updated_at": "2026-09-02T10:00:00Z",
                },
            },
            {
                "external_id": "21",
                "title": "Rules",
                "web_url": null,
                "due_at": null,
                "payload": { "kind": "page", "body_html": null, "updated_at": null },
            },
        ]),
        File => {
            let bare = |id: u64, title: &str| {
                json!({
                    "external_id": id.to_string(),
                    "title": title,
                    "web_url": url(&format!("files/{id}")),
                    "due_at": null,
                    "payload": { "kind": "file", "size_bytes": null, "media_type": null, "updated_at": null },
                })
            };
            let mut full = bare(55, "Reading.pdf");
            full["payload"] = json!({
                "kind": "file",
                "size_bytes": 2048,
                "media_type": "application/pdf",
                "updated_at": "2026-09-01T10:00:00Z",
            });
            json!([
                full,
                bare(56, "Picture.png"),
                bare(57, "Untitled"),
                bare(58, "Linked nowhere.txt"),
                bare(99, "Linked on another site only.txt"),
            ])
        }
        Announcement => json!([
            {
                "external_id": "30",
                "title": "No class on Friday",
                "web_url": url("discussion_topics/30"),
                "due_at": null,
                "payload": {
                    "kind": "announcement",
                    "body_html": "<p>Enjoy it.</p>",
                    "posted_at": "2026-10-05T15:00:00Z",
                },
            },
            {
                "external_id": "31",
                "title": "Untitled",
                "web_url": null,
                "due_at": null,
                "payload": {
                    "kind": "announcement",
                    "body_html": null,
                    "posted_at": "2026-08-10T15:00:00Z",
                },
            },
        ]),
        Syllabus => json!([{
            "external_id": "101",
            "title": "Syllabus",
            "web_url": url("assignments/syllabus"),
            "due_at": null,
            "payload": {
                "kind": "syllabus",
                "body_html": format!("<p>Read <a href=\"{}\">this</a></p>", url("files/55?wrap=1")),
            },
        }]),
        CalendarEvent => {
            let make = |id: &str, title: &str, web_url: Value, fields: [Value; 5]| {
                let [starts_at, ends_at, starts_on, place, html] = fields;
                json!({
                    "external_id": id,
                    "title": title,
                    "web_url": web_url,
                    "due_at": null,
                    "payload": {
                        "kind": "calendar_event",
                        "starts_at": starts_at,
                        "ends_at": ends_at,
                        "starts_on": starts_on,
                        "place": place,
                        "description_html": html,
                    },
                })
            };
            let null = || Value::Null;
            let web_url = format!("{origin}/calendar?event_id=40&include_contexts=course_101");
            let lab = [
                json!("2026-10-07T16:00:00Z"),
                json!("2026-10-07T18:00:00Z"),
                null(),
                json!("Room 12"),
                json!("<p>Bring a coat.</p>"),
            ];
            let day = [null(), null(), json!("2026-10-20"), null(), null()];
            json!([
                make("40", "Lab", json!(web_url), lab),
                make("41", "Reading day", null(), day),
                make(
                    "42",
                    "Untitled",
                    null(),
                    [null(), null(), null(), null(), null()]
                ),
            ])
        }
    }
}

describe_for_each_login! {
    async fn every_kind_arrives_whole_and_a_missing_field_is_null(login: LoginKind) {
        let (canvas, _) = start_canvas().await;
        let source = canvas.connect(login);
        for kind in KINDS {
            let result = read(&source, kind).await;
            assert!(matches!(&result, ReadResult::Ok(found) if !found.is_list_closed));
            let (records, is_complete) = unwrap(result);
            assert!(is_complete, "{kind:?}");
            let expected = expect_records(kind, &canvas.server.origin);
            assert_eq!(serde_json::to_value(records).unwrap(), expected, "{kind:?}");
        }
        assert_eq!(canvas.server.most_at_once(), 1);
        // Nothing is asked for that is not used.
        let asked = canvas.server.asked_addresses().join(" ");
        for unused in ["type=assignment", "total_scores", "concluded"] {
            assert!(!asked.contains(unused), "{unused}");
        }
    }

    async fn a_second_import_with_newly_signed_addresses_changes_nothing(login: LoginKind) {
        let app = make_test_app(TestApp::default()).await;
        let course = plant_course(&app, "ana", "canvas_api").await;
        let canvas = FakeCanvas::start(&app.clock).await;
        let source = canvas.connect(login);
        for kind in KINDS {
            let first = import(&app, &course, kind, read(&source, kind).await).await;
            assert!(first.added > 0, "{kind:?}");
            // Announcements have dates in their address, which must not move with the clock.
            app.move_clock("2027-03-01T12:00:00Z");
            let second = import(&app, &course, kind, read(&source, kind).await).await;
            assert_eq!(second, ImportSummary::default(), "{kind:?}");
            app.move_clock(TestApp::default().now);
        }
    }

    async fn a_closed_page_is_told_as_closed_and_never_as_empty(login: LoginKind) {
        for status in [401, 403, 404] {
            for (kind, part, _) in LISTS {
                let (canvas, _) = start_canvas().await;
                canvas.interfere(part, ALWAYS, FakeAnswer::status(status, "{}"));
                let result = read(&canvas.connect(login), kind).await;
                assert!(matches!(result, ReadResult::Blocked), "{status} {kind:?}: {result:?}");
            }
        }
    }

    async fn a_list_that_breaks_in_the_middle_gives_nothing(login: LoginKind) {
        for (kind, _, _) in LISTS {
            for answer in [
                FakeAnswer::status(500, ""),
                FakeAnswer::json("<html>Sign in to the wifi</html>"),
            ] {
                let (canvas, _) = start_canvas().await;
                canvas.change(|state| {
                    state.page_size = 1;
                    state.courses.truncate(1);
                });
                let source = canvas.connect(login);
                canvas.interfere("&page=2", ALWAYS, answer);
                let (result, _) = run_fast(read(&source, kind)).await;
                let ReadResult::Failed(error) = result else {
                    panic!("{kind:?}: {result:?}");
                };
                assert_eq!(error.code, ErrorCode::Offline);
            }
        }
    }
}

#[tokio::test]
async fn an_item_that_cannot_be_read_makes_nothing_look_removed() {
    let app = make_test_app(TestApp::default()).await;
    let course = plant_course(&app, "ana", "canvas_api").await;
    let canvas = FakeCanvas::start(&app.clock).await;
    let source = canvas.connect(LoginKind::Token);
    for (kind, _, name) in LISTS {
        import(&app, &course, kind, read(&source, kind).await).await;
        let old = canvas.change(|state| {
            let first = &mut state.course(101).list(name)[0];
            let old = first.clone();
            (first["id"], first["page_id"]) = (json!(-1), json!(-1));
            old
        });
        let result = read(&source, kind).await;
        let summary = import(&app, &course, kind, result).await;
        assert_eq!(summary, ImportSummary::default(), "{kind:?}");

        // The same item, gone from a list that is whole.
        canvas.change(|state| state.course(101).list(name).remove(0));
        let summary = import(&app, &course, kind, read(&source, kind).await).await;
        assert_eq!(summary.removed, 1, "{kind:?}");
        canvas.change(|state| state.course(101).list(name).insert(0, old));
    }
}

#[tokio::test]
async fn a_module_whose_items_are_closed_is_left_as_it_was() {
    let (canvas, _) = start_canvas().await;
    canvas.interfere("/modules/11/items", ALWAYS, FakeAnswer::status(403, "{}"));
    let source = canvas.connect(LoginKind::Token);
    let (records, is_complete) = unwrap(read(&source, Module).await);
    assert_eq!(list_ids(&records), ["10"]);
    assert!(!is_complete);
}

#[tokio::test]
async fn the_state_of_a_hand_in_comes_from_the_words_of_canvas() {
    let (canvas, _) = start_canvas().await;
    let source = canvas.connect(LoginKind::Token);
    for (submission, expected) in [
        (
            json!({ "workflow_state": "submitted" }),
            HandInState::HandedIn,
        ),
        (
            json!({ "workflow_state": "pending_review" }),
            HandInState::HandedIn,
        ),
        (
            json!({ "workflow_state": "unsubmitted" }),
            HandInState::NotHandedIn,
        ),
        (json!({ "workflow_state": "graded" }), HandInState::Graded),
        (
            json!({ "workflow_state": "graded", "excused": true }),
            HandInState::Excused,
        ),
        (
            json!({ "workflow_state": "something new" }),
            HandInState::Unknown,
        ),
        (json!({}), HandInState::Unknown),
    ] {
        canvas.change(|state| {
            state.course(101).list("assignments")[0]["submission"] = submission.clone();
        });
        let (records, _) = unwrap(read(&source, Assignment).await);
        let Payload::Assignment(assignment) = &records[0].payload else {
            panic!("{records:?}");
        };
        let state = assignment.submission.as_ref().map(|it| it.state);
        assert_eq!(state, Some(expected), "{submission}");
    }
}
