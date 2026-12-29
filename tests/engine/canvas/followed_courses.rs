//! What the page "Courses" shows of each followed course.
use engine::canvas::login::LoginKind;
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use support::fake_canvas::server::FakeAnswer;
use support::fake_canvas::state::{ALWAYS, TOKEN_OF_SAM};

use super::fake_canvas::NOW;
use super::files::find_id;
use super::sync::{Synced, start_followed};

async fn list(synced: &Synced, owner: &str) -> Vec<Value> {
    let answer = synced
        .app
        .request(owner, "GET", "/api/courses/followed", None)
        .await;
    answer.json().as_array().unwrap().clone()
}

/// BIO 101. ART 102 comes before it.
async fn read_bio(synced: &Synced) -> Value {
    list(synced, "ana").await.remove(1)
}

/// `Essay: due Fri ...`
fn list_changes(course: &Value) -> Vec<String> {
    let changes = course["changes"].as_array().unwrap().iter();
    let changes = changes.map(|it| match it["title"].as_str() {
        Some(title) => format!("{title}: {}", it["words"].as_str().unwrap()),
        None => it["words"].as_str().unwrap().to_owned(),
    });
    changes.collect()
}

#[tokio::test]
async fn a_course_says_when_it_was_read_what_is_in_it_and_what_changed_with_the_old_value() {
    let synced = start_followed(LoginKind::Token).await;
    let before = list(&synced, "ana").await;
    assert_eq!(before.len(), 2);
    assert!(
        before
            .iter()
            .all(|it| it["read_at"].is_null() && it["content"] == "")
    );

    synced.press_sync_now().await;
    let bio = read_bio(&synced).await;
    assert_eq!(
        (&bio["short_name"], &bio["gaps"]),
        (&json!("BIO 101"), &json!([]))
    );
    assert_eq!(bio["read_at"], "2026-10-06T12:00:00Z");
    let content = bio["content"].as_str().unwrap();
    assert!(
        content.starts_with("3 assignments, 2 modules, 2 pages, 5 files"),
        "{content}"
    );
    // The first sync is one line, the same as in the activity.
    assert_eq!(list_changes(&bio), ["18 items added"]);

    synced.canvas.change(|state| {
        let list = state.course(101).list("assignments");
        list[0]["due_at"] = json!("2026-10-10T03:59:00Z");
        list[0]["submission"]["score"] = json!(3.25);
        list.remove(1);
    });
    synced.tick("2026-10-06T13:01:00Z").await;
    synced.canvas.change(|state| {
        let list = state.course(101).list("assignments");
        list[0]["name"] = json!("Long essay");
    });
    synced.tick("2026-10-06T14:02:00Z").await;
    let bio = read_bio(&synced).await;
    let mut changes = list_changes(&bio);
    assert_eq!(changes.remove(0), "Long essay: name Long essay, was Essay");
    assert_eq!(changes.pop().unwrap(), "18 items added");
    changes.sort();
    assert_eq!(
        changes,
        [
            "Long essay: due Fri Oct 9, 9:59 pm, was Thu Oct 8, 9:59 pm",
            "Long essay: score changed",
            "Quiz: assignment removed in Canvas",
        ]
    );
    assert_eq!(bio["changes"][0]["at"], "2026-10-06T14:02:00Z");
    // Grades stand on the course page only.
    assert!(!bio.to_string().contains("3.25"));
    assert_eq!(list(&synced, "ben").await, [Value::Null; 0]);
}

#[tokio::test]
async fn files_say_what_can_be_done_with_them_and_a_removed_one_stays_if_it_is_stored() {
    let synced = start_followed(LoginKind::Token).await;
    synced.canvas.change(|state| {
        let files = state.course(101).list("files");
        files[1]["content-type"] = json!("video/mp4");
        files[2]["size"] = json!(104_857_601);
    });
    synced.press_sync_now().await;
    let id = find_id(&synced, "55");
    let save = format!("/api/files/{id}/save");
    let saved = synced.app.request("ana", "POST", &save, None).await;
    assert!(saved.status.is_success());
    // The first one was stored. Of the last one nothing is left that could be opened.
    synced.canvas.change(|state| {
        let files = state.course(101).list("files");
        files.pop();
        files.remove(0);
    });
    synced.press_sync_now().await;
    let bio = read_bio(&synced).await;
    let files = bio["files"].as_array().unwrap().iter();
    let files = files.map(|it| {
        let note = it["note"].as_str().unwrap_or_default();
        (
            it["name"].as_str().unwrap(),
            it["can_be_saved"].as_bool().unwrap(),
            it["web_url"].is_string(),
            it["is_removed"].as_bool().unwrap(),
            note,
        )
    });
    assert_eq!(
        files.collect::<Vec<_>>(),
        [
            ("Linked nowhere.txt", true, true, false, ""),
            (
                "Picture.png",
                false,
                true,
                false,
                "The app doesn't store video or audio. Open it in Canvas instead."
            ),
            ("Reading.pdf", true, false, true, "removed in Canvas"),
            (
                "Untitled",
                false,
                true,
                false,
                "The app doesn't store files over 100 MB. Open it in Canvas instead."
            ),
        ]
    );
}

#[tokio::test]
async fn a_first_sync_that_was_cut_off_names_what_it_never_asked() {
    let synced = start_followed(LoginKind::Token).await;
    // After the questions who asks, for both lists of courses, and for the assignments.
    synced.canvas.change(|state| {
        state.question_takes = SignedDuration::from_mins(1);
        let end = NOW.parse::<Timestamp>().unwrap() + SignedDuration::from_mins(4);
        state.logins.get_mut(TOKEN_OF_SAM).unwrap().ends_at = Some(end);
    });
    synced.press_sync_now().await;
    assert_eq!(synced.state().await, "expired");
    let courses = list(&synced, "ana").await;
    let gap = "Not read yet: modules, pages, files, announcements, syllabus, calendar events.";
    assert_eq!(courses[1]["gaps"], json!([gap]));
    // Nothing of this one was read, and the page says that already.
    assert!(courses[0]["read_at"].is_null());
    assert_eq!(courses[0]["gaps"], json!([]));
}

#[tokio::test]
async fn what_can_not_be_read_is_named_with_its_reason() {
    let synced = start_followed(LoginKind::Token).await;
    let closed = FakeAnswer::status(403, "{}");
    synced
        .canvas
        .interfere("/101/files?", ALWAYS, closed.clone());
    synced.canvas.interfere("/101/modules", ALWAYS, closed);
    synced
        .canvas
        .interfere("/calendar_events", ALWAYS, FakeAnswer::status(400, "{}"));
    synced.press_sync_now().await;
    let bio = read_bio(&synced).await;
    assert_eq!(
        bio["gaps"],
        json!([
            "Closed in Canvas for students: modules.",
            "Its list of files is closed, so only files that the course links to are here.",
            "Not read last time: calendar events. The app tries again by itself.",
        ])
    );
    assert!(bio["read_at"].is_string());

    // Without a login it doesn't try.
    let refused = FakeAnswer::status(401, "{}");
    synced.canvas.end_troubles();
    synced.canvas.interfere("/", ALWAYS, refused);
    synced.press_sync_now().await;
    let gap = "Not read last time: calendar events.";
    assert_eq!(read_bio(&synced).await["gaps"][2], gap);

    let raw = synced.app.open_raw();
    raw.execute_batch("UPDATE course SET is_closed = 1 WHERE external_id = '101'")
        .unwrap();
    let words = "Your school has closed this course. What was read stays.";
    assert_eq!(read_bio(&synced).await["gaps"], json!([words]));
    raw.execute_batch("UPDATE course SET removed_at = '2026-10-06T12:00:00Z'")
        .unwrap();
    let words = "This course is no longer in Canvas. What was read stays.";
    assert_eq!(read_bio(&synced).await["gaps"], json!([words]));
}
