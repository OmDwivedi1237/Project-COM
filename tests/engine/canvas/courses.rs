use std::collections::BTreeSet;

use axum::http::StatusCode;
use engine::core::activity::undo_activity;
use engine::core::errors::ErrorCode;
use engine::core::owner_db::make_id;
use rules::ids::Id;
use serde_json::{Value, json};
use support::fake_canvas::sample_courses::{make_closed_course, make_course};
use support::fake_canvas::server::FakeAnswer;
use support::fake_canvas::state::{FakeCanvas, FakeCourse, TOKEN_OF_KIM, TOKEN_OF_SAM};
use support::make_test_app::{Answer, RunningApp};

use super::connect::{connect, list_summaries, post, read_connection, start};

async fn start_connected() -> (RunningApp, FakeCanvas) {
    let (app, canvas, _) = start().await;
    connect(&app, &canvas, "ana", TOKEN_OF_SAM).await;
    canvas.change(|state| state.page_size = 100);
    (app, canvas)
}

async fn read(app: &RunningApp, owner: &str, older: bool) -> Answer {
    post(app, owner, "/api/courses/read", json!({ "older": older })).await
}

async fn list(app: &RunningApp, owner: &str) -> Vec<Value> {
    let courses = app.request(owner, "GET", "/api/courses", None).await;
    courses.json().as_array().unwrap().clone()
}

async fn find(app: &RunningApp, name: &str) -> Value {
    let courses = list(app, "ana").await.into_iter();
    let mut courses = courses.filter(|course| course["name"].as_str().unwrap().starts_with(name));
    courses.next().expect(name)
}

fn choose(course: &Value, is_followed: bool, short_name: &str) -> Value {
    json!({ "id": course["id"], "is_followed": is_followed, "short_name": short_name })
}

async fn save(app: &RunningApp, owner: &str, choices: Value) -> Answer {
    post(app, owner, "/api/courses", choices).await
}

fn show(course: &Value) -> String {
    let tick = if course["is_ticked"] == true {
        "x"
    } else {
        " "
    };
    let older = if course["is_older"] == true {
        " (older)"
    } else {
        ""
    };
    let (name, reason) = (&course["short_name"], &course["reason"]);
    format!("[{tick}] {name}: {reason}{older}").replace('"', "")
}

/// Changes what Canvas says about a course.
fn with(mut course: FakeCourse, field: &str, value: Value) -> FakeCourse {
    course.info[field] = value;
    course
}

#[tokio::test]
async fn the_classes_of_now_are_ticked_and_every_row_says_why() {
    let (app, canvas) = start_connected().await;
    canvas.change(|state| {
        let ta = json!([{ "type": "ta" }]);
        state.courses.extend([
            with(
                make_course(104, "ADV", "active"),
                "term",
                json!({ "name": "Default" }),
            ),
            with(make_course(105, "TA 1", "active"), "enrollments", ta),
            // An old Canvas, or a school that hides it.
            with(make_course(106, "UNK", "active"), "enrollments", json!([])),
        ]);
    });
    assert_eq!(
        read(&app, "ana", false).await.json(),
        json!({ "unreadable": 1 })
    );
    let rows: Vec<_> = list(&app, "ana").await.iter().map(show).collect();
    assert_eq!(
        rows,
        [
            "[x] ART 102: runs until Dec 17",
            "[x] BIO 101: runs until Dec 17",
            "[ ] TA 1: you are not a student here",
            "[ ] UNK: Canvas doesn't say whether you are a student here",
            "[ ] ADV: no term dates, probably not a class",
        ]
    );
    read(&app, "ana", true).await;
    let older = find(&app, "MAT 90").await;
    assert_eq!(
        show(&older),
        "[ ] MAT 90: Canvas lists it as finished (older)"
    );
    assert_eq!(read_connection(&app, "ana").await["state"], "working");
}

#[tokio::test]
async fn the_choice_of_the_student_stays_whatever_canvas_says() {
    let (app, canvas) = start_connected().await;
    read(&app, "ana", false).await;
    let (bio, art) = (find(&app, "BIO").await, find(&app, "ART").await);
    assert_eq!(bio["is_chosen"], false);
    let choices = json!([
        choose(&bio, false, "Biology"),
        choose(&art, true, "ART 102")
    ]);
    assert_eq!(save(&app, "ana", choices).await.status, StatusCode::OK);

    canvas.change(|state| {
        state.course(101).info["course_code"] = json!("BIO 101 B");
        state.course(101).info["name"] = json!("BIO with a new name");
        state.course(102).info["term"]["end_at"] = json!("2026-05-16T06:00:00Z");
    });
    read(&app, "ana", false).await;
    let bio = find(&app, "BIO with").await;
    assert_eq!(show(&bio), "[ ] Biology: runs until Dec 17");
    assert_eq!(bio["is_chosen"], true);
    // A followed course never hides among the older ones.
    assert_eq!(show(&find(&app, "ART").await), "[x] ART 102: ended in May");
}

#[tokio::test]
async fn a_course_that_the_school_closes_keeps_what_was_known_of_it() {
    let (app, canvas) = start_connected().await;
    read(&app, "ana", false).await;
    canvas.change(|state| *state.course(101) = make_closed_course(101));
    // The one of the start, which never had a name.
    assert_eq!(
        read(&app, "ana", false).await.json(),
        json!({ "unreadable": 1 })
    );
    let bio = find(&app, "BIO").await;
    assert_eq!(show(&bio), "[ ] BIO 101: your school has closed it for now");
    assert_eq!(bio["term_name"], "Fall 2026");
}

#[tokio::test]
async fn long_equal_and_missing_names_and_200_old_courses_are_kept() {
    let (app, canvas) = start_connected().await;
    let long = "A very long name of a made-up course ".repeat(8);
    canvas.change(|state| {
        state.courses = (1..=200)
            .map(|id| make_course(id, "OLD", "completed"))
            .collect();
        state.courses.extend([
            with(make_course(301, "SEM", "active"), "name", json!(long)),
            with(
                make_course(302, "SEM", "active"),
                "course_code",
                json!(long),
            ),
            with(
                make_course(303, "SEM", "active"),
                "course_code",
                Value::Null,
            ),
        ]);
    });
    read(&app, "ana", false).await;
    assert_eq!(list(&app, "ana").await.len(), 3);
    read(&app, "ana", true).await;
    read(&app, "ana", true).await;
    let courses = list(&app, "ana").await;
    assert_eq!(courses.len(), 203);
    // What the app proposes as a short name can always be saved.
    let choices = courses.iter().map(|course| {
        let short_name = course["short_name"].as_str().unwrap();
        choose(course, true, short_name)
    });
    let answer = save(&app, "ana", choices.collect()).await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn no_courses_at_all_is_a_normal_answer() {
    let (app, canvas) = start_connected().await;
    canvas.change(|state| state.courses.clear());
    assert_eq!(
        read(&app, "ana", false).await.json(),
        json!({ "unreadable": 0 })
    );
    assert!(list(&app, "ana").await.is_empty());
}

#[tokio::test]
async fn up_to_eight_classes_have_different_colors() {
    let (app, canvas) = start_connected().await;
    canvas.change(|state| {
        let clubs = (1..=9).map(|id| with(make_course(id, "CLUB", "active"), "term", json!({})));
        let classes = (11..=18).map(|id| make_course(id, "CLASS", "active"));
        state.courses = clubs.chain(classes).collect();
    });
    read(&app, "ana", false).await;
    let courses = list(&app, "ana").await.into_iter();
    let classes = courses.filter(|course| course["is_ticked"] == true);
    let colors: BTreeSet<_> = classes.map(|it| it["color"].as_u64().unwrap()).collect();
    assert_eq!(colors, (1..=8).collect());
}

#[tokio::test]
async fn a_failed_read_changes_no_course_and_is_remembered() {
    let (app, canvas) = start_connected().await;
    read(&app, "ana", false).await;
    let before = list(&app, "ana").await;
    canvas.change(|state| state.logins.clear());
    let answer = read(&app, "ana", false).await;
    assert_eq!(answer.json()["error"]["code"], "login_refused");
    assert_eq!(list(&app, "ana").await, before);
    assert_eq!(read_connection(&app, "ana").await["state"], "expired");
}

async fn list_undos(app: &RunningApp) -> Vec<Id> {
    let sql =
        "SELECT id FROM activity WHERE owner_id = :owner_id AND undo IS NOT NULL ORDER BY rowid";
    app.db("ana", |db| db.all(sql, json!({}))).await
}

async fn undo(app: &RunningApp, owner: &str, id: &Id) -> Result<(), ErrorCode> {
    let (id, now) = (id.clone(), app.engine.now());
    let undone = app
        .try_db(owner, move |db| undo_activity(db, &id, now))
        .await;
    undone.map_err(|error| error.code)
}

#[tokio::test]
async fn following_leaving_and_renaming_can_be_undone() {
    let (app, _canvas) = start_connected().await;
    read(&app, "ana", false).await;
    let (bio, art) = (find(&app, "BIO").await, find(&app, "ART").await);
    // Leaving out what was never followed is no change to tell of.
    let choices = json!([choose(&bio, true, "Bio"), choose(&art, false, "ART 102")]);
    save(&app, "ana", choices).await;
    save(&app, "ana", json!([choose(&bio, false, " Bio ")])).await;
    assert_eq!(
        list_summaries(&app)[1..],
        [
            "Renamed BIO 101 to Bio",
            "Started following Bio",
            "Stopped following Bio. What was read stays",
        ]
    );
    let undos = list_undos(&app).await;
    assert_eq!(undo(&app, "ben", &undos[2]).await, Err(ErrorCode::NotFound));
    // It isn't followed any more, so there is nothing to take back.
    assert_eq!(undo(&app, "ana", &undos[1]).await, Err(ErrorCode::Conflict));
    undo(&app, "ana", &undos[2]).await.unwrap();
    assert_eq!(find(&app, "BIO").await["is_chosen"], true);
    // Before the first choice there was none.
    undo(&app, "ana", &undos[1]).await.unwrap();
    assert_eq!(find(&app, "BIO").await["is_chosen"], false);
    undo(&app, "ana", &undos[0]).await.unwrap();
    assert_eq!(find(&app, "BIO").await["short_name"], "BIO 101");
}

#[tokio::test]
async fn one_wrong_row_saves_none_of_them() {
    let (app, _canvas) = start_connected().await;
    read(&app, "ana", false).await;
    let (bio, art) = (find(&app, "BIO").await, find(&app, "ART").await);
    let before = list(&app, "ana").await;
    let unknown = json!({ "id": make_id(), "is_followed": true, "short_name": "X" });
    let table = [
        (choose(&art, true, "  "), StatusCode::BAD_REQUEST),
        (choose(&art, true, &"x".repeat(41)), StatusCode::BAD_REQUEST),
        (unknown, StatusCode::NOT_FOUND),
    ];
    for (wrong, status) in table {
        let answer = save(&app, "ana", json!([choose(&bio, true, "Bio"), wrong])).await;
        assert_eq!(answer.status, status);
        if status == StatusCode::BAD_REQUEST {
            let words = "The short name of ART 102 Made-up course needs 1 to 40 letters.";
            assert_eq!(answer.problem(), words);
        }
        assert_eq!(list(&app, "ana").await, before);
    }
}

#[tokio::test]
async fn another_owner_neither_sees_nor_changes_the_courses() {
    let (app, canvas) = start_connected().await;
    read(&app, "ana", false).await;
    let before = list(&app, "ana").await;
    assert!(list(&app, "ben").await.is_empty());
    assert_eq!(read(&app, "ben", false).await.status, StatusCode::NOT_FOUND);
    let answer = save(&app, "ben", json!([choose(&before[0], true, "Mine")])).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);

    // The same courses at the same school, and each has their own rows.
    connect(&app, &canvas, "ben", TOKEN_OF_KIM).await;
    read(&app, "ben", false).await;
    let of_ben = list(&app, "ben").await;
    assert_eq!(of_ben.len(), before.len());
    save(&app, "ben", json!([choose(&of_ben[0], false, "Mine")])).await;
    assert_eq!(list(&app, "ana").await, before);
}

#[tokio::test]
async fn a_course_in_both_lists_stays_one_of_now_when_the_student_looks_at_the_older_ones() {
    let (app, canvas) = start_connected().await;
    read(&app, "ana", false).await;
    let before = find(&app, "BIO 101").await;
    let bio = canvas.change(|state| state.course(101).info.clone());
    let both = FakeAnswer::json(json!([bio]));
    canvas.interfere("completed", 1, both);
    assert_eq!(read(&app, "ana", true).await.status, StatusCode::OK);
    assert_eq!(find(&app, "BIO 101").await, before);
}
