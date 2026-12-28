//! What Section 1 promises as a whole: two logins with the same result, two students who never meet, and an expired login
//! that costs nothing.
use std::collections::BTreeSet;

use axum::http::StatusCode;
use engine::canvas::login::LoginKind;
use rusqlite::types::Value as Cell;
use serde_json::{Value, json};
use support::fake_canvas::state::{TOKEN_OF_KIM, TOKEN_OF_SAM};
use support::files::{read_tables, read_tree};
use support::make_test_app::Answer;

use super::connect::{EXPIRES_ON, connect, post, read_connection};
use super::sync::{Synced, start_followed};
use crate::core::http::ROUTES;

/// Everything that a sync stores, by names and numbers of Canvas in place of our own ids. Without the hash of a record,
/// which has the port of the made-up Canvas in it.
const STORED: [&str; 5] = [
    "SELECT json_array(external_id, name, short_name, color, term_name, term_starts_at, term_ends_at, time_zone,
        is_followed, is_student, is_closed, is_past, first_seen_at, removed_at)
     FROM course ORDER BY external_id",
    "SELECT json_array(course.external_id, it.kind, it.external_id, title, web_url, due_at, payload,
        it.first_seen_at, last_seen_at, it.removed_at)
     FROM source_record AS it LEFT JOIN course ON course.id = course_id ORDER BY it.kind, it.external_id",
    "SELECT json_array(kind, external_id, change, field, old_value, new_value, seen_at)
     FROM record_change JOIN source_record AS it ON it.id = record_id
     ORDER BY seen_at, kind, external_id, change, field",
    "SELECT json_array(external_id, kind, it.outcome, it.problem, is_list_closed, it.finished_at)
     FROM sync_part AS it JOIN course ON course.id = course_id ORDER BY it.finished_at, external_id, kind",
    "SELECT json_array(at, area, kind, summary) FROM activity ORDER BY rowid",
];

/// The whole story: connect, choose, sync, a change of every kind in Canvas, sync.
async fn tell_story(login: LoginKind) -> Vec<Vec<String>> {
    let synced = start_followed(login).await;
    synced.press_sync_now().await;
    synced.canvas.change(|state| {
        let bio = state.course(101);
        bio.shift_dates(1);
        bio.list("assignments").remove(1);
        bio.list("assignments")[0]["submission"]["score"] = json!(8);
        let new = json!({ "id": 32, "title": "Hello", "posted_at": "2026-10-06T12:30:00Z" });
        bio.list("announcements").push(new);
        bio.lists.remove("calendar_events");
    });
    synced.move_clock("2026-10-06T13:01:00Z");
    synced.press_sync_now().await;
    let last = synced.canvas.server.asked().pop().unwrap();
    let is_token = last.authorization.unwrap().ends_with(TOKEN_OF_SAM);
    assert_eq!(is_token, login == LoginKind::Token);
    let read = |sql: &&str| {
        let rows = synced.list(sql).into_iter();
        // Each made-up Canvas has a port of its own.
        rows.map(|row| row.replace(&synced.canvas.server.origin, "ORIGIN"))
            .collect()
    };
    STORED.iter().map(read).collect()
}

#[tokio::test]
async fn both_logins_leave_the_same_records_and_history() {
    let with_token = tell_story(LoginKind::Token).await;
    let changes = with_token[2].join("\n");
    for change in ["added", "changed", "removed"] {
        assert!(changes.contains(change), "the story has no {change}");
    }
    let with_official_login = tell_story(LoginKind::OfficialLogin).await;
    for (rows, others) in with_token.iter().zip(&with_official_login) {
        assert_eq!(rows.len(), others.len());
        for (row, other) in rows.iter().zip(others) {
            assert_eq!(row, other);
        }
    }
}

/// One valid question for each route, with the ids of this student. A new route fails here until it has one.
pub fn make_question(
    synced: &Synced,
    ids_of: &str,
    token: &str,
    (method, path): (&str, &str),
) -> (String, Option<Value>) {
    let id = synced.app.owner(ids_of).as_str();
    let find = |sql: &str| synced.list(&format!("{sql} AND owner_id = '{id}'"));
    let address = &synced.canvas.server.origin;
    let body = match (method, path) {
        ("GET", path) if !path.contains('{') => return (path.to_owned(), None),
        ("POST", "/api/files/{record_id}/save") => {
            let file = "SELECT id FROM source_record WHERE kind = 'file' AND external_id = '55'";
            return (path.replace("{record_id}", &find(file)[0]), None);
        }
        ("POST", "/api/courses") => {
            let courses = find("SELECT id FROM course WHERE external_id = '101'").into_iter();
            let choose = |id| json!({ "id": id, "is_followed": true, "short_name": "Mine" });
            courses.map(choose).collect()
        }
        ("POST", "/api/courses/read") => json!({ "older": true }),
        ("POST", "/api/canvas/sync" | "/api/backups/now" | "/api/export") => json!({}),
        ("POST", "/api/canvas/check-address") => json!({ "address": address }),
        ("POST", "/api/canvas/connect") => {
            json!({ "address": address, "token": token, "expires_on": EXPIRES_ON })
        }
        ("POST", "/api/canvas/token") => json!({ "token": token, "expires_on": EXPIRES_ON }),
        ("POST", "/api/open") => json!({ "url": "https://example.com/" }),
        ("POST", "/api/settings/phone" | "/api/settings/autostart") => json!({ "is_on": false }),
        ("POST", "/api/settings/phone/allow" | "/api/settings/phone/refuse") => {
            json!({ "login": "sam@example.com", "host": "made-up-pc.tail0000.ts.net" })
        }
        ("POST", "/api/backups/second-folder") => json!({ "path": null }),
        // These two are for the whole PC, so here they are refused.
        ("POST", "/api/backups/restore") => json!({ "path": synced.app.home() }),
        ("POST", "/api/delete-everything") => json!({ "word": "no", "with_backups": false }),
        ("POST", "/api/test/change") => json!({ "sync_minutes": 60 }),
        ("POST", "/api/test/upload") => json!("made up"),
        _ => panic!("{method} {path} has no question here"),
    };
    (path.to_owned(), Some(body))
}

/// Every row that belongs to this student, in every table.
fn read_rows(synced: &Synced, name: &str) -> Vec<Vec<Cell>> {
    let owner = Cell::Text(synced.app.owner(name).as_str().to_owned());
    let tables = read_tables(&synced.app.home().join("data/app.db")).into_values();
    tables
        .flatten()
        .filter(|row| row.contains(&owner))
        .collect()
}

/// Their ids, and the words that only their Canvas has, in its data and in its files.
fn list_marks(synced: &Synced, name: &str, words: [&str; 2]) -> BTreeSet<String> {
    let cells = read_rows(synced, name).into_iter().flatten();
    let mut marks: BTreeSet<_> = cells
        .filter_map(|cell| match cell {
            Cell::Text(text) if uuid::Uuid::parse_str(&text).is_ok() => Some(text),
            _ => None,
        })
        .collect();
    assert!(marks.len() > 40, "{name} has only {} ids", marks.len());
    marks.extend(words.map(str::to_owned));
    marks
}

fn expect_none_of(marks: &BTreeSet<String>, bytes: &[u8], place: &str) {
    let text = String::from_utf8_lossy(bytes);
    let found = marks.iter().find(|mark| text.contains(*mark));
    assert_eq!(found, None, "{place}");
}

#[tokio::test]
async fn no_route_shows_or_changes_what_belongs_to_the_other_student() {
    let synced = start_followed(LoginKind::Token).await;
    synced.press_sync_now().await;
    let answer = connect(&synced.app, &synced.canvas, "ben", TOKEN_OF_KIM).await;
    assert_eq!(answer.status, StatusCode::OK);
    synced.wait_for("ben").await;
    synced.follow("ben", &["BIO 101", "CHE 102"]).await;
    post(&synced.app, "ben", "/api/canvas/sync", json!({})).await;
    synced.wait_for("ben").await;

    for (me, token) in [("ana", TOKEN_OF_SAM), ("ben", TOKEN_OF_KIM)] {
        let save = ("POST", "/api/files/{record_id}/save");
        let (address, body) = make_question(&synced, me, token, save);
        let answer = synced.app.request(me, "POST", &address, body).await;
        assert_eq!(answer.status, StatusCode::OK);
    }

    let of_sam = ["Made-up course", "of file 55 for Sam"];
    let of_kim = ["Evening", "of file 55 for Kim"];
    for (me, token, mine, other, words) in [
        ("ana", TOKEN_OF_SAM, of_sam, "ben", of_kim),
        ("ben", TOKEN_OF_KIM, of_kim, "ana", of_sam),
    ] {
        // Exports and backups have the minute as their name.
        synced.move_clock(&format!("2026-10-06T12:0{}:00Z", mine[0].len() % 9));
        let marks = list_marks(&synced, other, words);
        let before = read_rows(&synced, other);
        let mut shown = String::new();
        for (method, path, _) in ROUTES {
            let (address, body) = make_question(&synced, other, token, (method, path));
            let answer = synced.app.request(me, method, &address, body).await;
            synced.wait_for(me).await;
            let place = format!("{me}: {method} {path}");
            expect_none_of(&marks, &answer.body, &place);
            if ["/api/courses", "/api/files/{record_id}/save"].contains(&path) && method == "POST" {
                assert_eq!(answer.status, StatusCode::NOT_FOUND, "{place}");
            }
            if path == "/api/export" {
                let export = answer.json();
                assert_eq!(export["missing_files"], 0, "{place}");
                let files = read_tree(export["folder"].as_str().unwrap().as_ref());
                let file = files.iter().find(|(name, _)| name.starts_with("files/"));
                let content = String::from_utf8_lossy(file.unwrap().1);
                assert!(content.contains(mine[1]), "{place}: {content}");
                for (name, bytes) in files {
                    expect_none_of(&marks, &bytes, &format!("{place}, {name}"));
                }
            }
            assert!(
                read_rows(&synced, other) == before,
                "{place} changed {other}"
            );
            shown += &String::from_utf8_lossy(&answer.body);
        }
        assert!(shown.contains(mine[0]), "{me} sees their own courses");
    }
}

async fn read_courses(synced: &Synced) -> Answer {
    synced.app.get("/api/courses/followed").await
}

#[tokio::test]
async fn an_expired_login_is_told_hides_nothing_and_a_new_token_goes_on_without_duplicates() {
    const NEW_TOKEN: &str = "made-up-token-of-sam-2";
    let synced = start_followed(LoginKind::Token).await;
    synced.press_sync_now().await;
    let before = read_courses(&synced).await.json();
    let records = synced.count("source_record");
    let changes = synced.count("record_change");

    let sam = synced
        .canvas
        .change(|state| state.logins.remove(TOKEN_OF_SAM).unwrap());
    synced.move_clock("2026-10-06T13:01:00Z");
    synced.press_sync_now().await;
    let connection = read_connection(&synced.app, "ana").await;
    assert_eq!(connection["state"], "expired");
    assert_eq!(connection["needs_token"], true);
    let words = connection["words"].as_str().unwrap();
    assert!(words.starts_with("Canvas login expired."), "{words}");
    assert_eq!(read_courses(&synced).await.json(), before);
    let file = synced.list("SELECT id FROM source_record WHERE external_id = '55'");
    let save = format!("/api/files/{}/save", file[0]);
    let refused = synced.app.request("ana", "POST", &save, None).await;
    assert_eq!(refused.json()["error"]["code"], "login_refused");
    let words = refused.problem();
    assert!(words.contains("Make a new one in Canvas"), "{words}");

    // In the meantime a date moves.
    synced.canvas.change(|state| {
        state.logins.insert(NEW_TOKEN.to_owned(), sam);
        state.course(101).list("assignments")[0]["due_at"] = json!("2026-10-10T03:59:00Z");
    });
    let body = json!({ "token": NEW_TOKEN, "expires_on": EXPIRES_ON });
    let answer = post(&synced.app, "ana", "/api/canvas/token", body).await;
    assert_eq!(answer.status, StatusCode::OK);
    synced.wait().await;
    assert_eq!(synced.state().await, "working");
    assert_eq!(synced.count("source_record"), records);
    assert_eq!(synced.count("connection"), 1);
    assert_eq!(synced.count("record_change"), changes + 1);
    let after = read_courses(&synced).await.json();
    let mut courses = after.as_array().unwrap().iter();
    let bio = courses.find(|it| it["short_name"] == "BIO 101").unwrap();
    let words = "due Fri Oct 9, 9:59 pm, was Thu Oct 8, 9:59 pm";
    assert_eq!(bio["changes"][0]["words"], words);
}
