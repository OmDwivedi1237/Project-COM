//! The content of a file: fetched when it is needed, kept only when it is whole, and copied for the student.
use std::path::PathBuf;
use std::sync::atomic::Ordering;

use axum::http::StatusCode;
use engine::app::answer;
use engine::canvas::login::LoginKind;
use engine::core::caller::Caller;
use engine::core::errors::ErrorCode;
use rules::ids::Id;
use serde_json::json;
use support::fake_canvas::server::{FakeAnswer, FakeServer, start_raw_server};
use support::fake_canvas::state::ALWAYS;
use support::files::{list_names, read_tree};
use support::make_test_app::Answer;
use support::phone::{approve_phone, from_phone};

use super::sync::{Synced, start_followed, start_followed_beside};

const DOWNLOAD: &str = "/files/55/download";
const OF_SAM: &str = "Made-up content of file 55 for Sam Example";
const HUNDRED_MB: usize = 100 * 1024 * 1024;

async fn start() -> Synced {
    let synced = start_followed(LoginKind::Token).await;
    synced.press_sync_now().await;
    synced
}

pub fn find_id(synced: &Synced, external_id: &str) -> String {
    let sql = format!(
        "SELECT id FROM source_record WHERE kind = 'file' AND external_id = '{external_id}'"
    );
    synced.list(&sql).remove(0)
}

async fn save(synced: &Synced, external_id: &str) -> Answer {
    let path = format!("/api/files/{}/save", find_id(synced, external_id));
    synced.app.request("ana", "POST", &path, None).await
}

/// The content that the app has for file 55 now.
async fn ensure(synced: &Synced) -> Result<String, ErrorCode> {
    let id = Id::new(find_id(synced, "55"));
    let engine = &synced.app.engine;
    let file = engine.ensure_file(synced.app.owner("ana"), &id).await;
    let place = file.map_err(|error| error.code)?.stored.path().unwrap();
    let content = std::fs::read_to_string(stored(synced).join(place)).unwrap();
    Ok(content.trim_end().to_owned())
}

fn stored(synced: &Synced) -> PathBuf {
    synced.app.home().join("data/files")
}

fn copies(synced: &Synced) -> PathBuf {
    synced.app.home().join("exports").join("files")
}

fn count_downloads(synced: &Synced) -> usize {
    let asked = synced.canvas.server.asked_addresses();
    asked.iter().filter(|it| it.contains("/download")).count()
}

/// Nothing of a download is there, also no row.
fn expect_nothing_kept(synced: &Synced) {
    assert!(read_tree(&stored(synced)).is_empty());
    assert_eq!(synced.count("stored_file"), 0);
    assert_eq!(
        synced.count("source_record WHERE stored_sha256 IS NOT NULL"),
        0
    );
    assert!(list_names(&copies(synced)).is_empty());
}

fn change_file(synced: &Synced, field: &str, value: serde_json::Value) {
    synced
        .canvas
        .change(|state| state.course(101).list("files")[0][field] = value);
}

#[tokio::test]
async fn a_sync_brings_no_content_and_two_requests_at_once_are_one_download() {
    let synced = start().await;
    assert_eq!(count_downloads(&synced), 0);
    let (first, second) = tokio::join!(save(&synced, "55"), save(&synced, "55"));
    assert_eq!(
        (first.status, second.status),
        (StatusCode::OK, StatusCode::OK)
    );
    assert_eq!(count_downloads(&synced), 1);
    let names = ["Reading (2).pdf", "Reading.pdf"];
    assert_eq!(list_names(&copies(&synced)), names);
    let mut told = [first.json()["name"].clone(), second.json()["name"].clone()];
    told.sort_by_key(ToString::to_string);
    assert_eq!(told, names);
    // Nothing but the content is left in the store.
    assert_eq!(read_tree(&stored(&synced)).len(), 1);
    // The folder opens, and never the file.
    let folder = format!("open_folder {}", copies(&synced).display());
    let once = ["mark 2048 bytes", &folder];
    let mut asked = synced.app.asked.list();
    asked.sort();
    assert_eq!(asked, [once[0], once[0], once[1], once[1]]);
}

#[tokio::test]
async fn a_file_comes_again_only_if_its_size_or_date_changed_and_then_takes_the_place_of_the_old_one()
 {
    let synced = start().await;
    assert_eq!(ensure(&synced).await.unwrap(), OF_SAM);
    change_file(&synced, "display_name", json!("Renamed.pdf"));
    synced.press_sync_now().await;
    ensure(&synced).await.unwrap();
    assert_eq!(count_downloads(&synced), 1);

    let with = |text: &str| FakeAnswer::status(200, text);
    for (field, value, text) in [
        ("updated_at", json!("2026-10-01T10:00:00Z"), None),
        ("size", json!(11), Some("the new one")),
    ] {
        change_file(&synced, field, value);
        synced.press_sync_now().await;
        // While the new one can't be had, the old one stays.
        synced
            .canvas
            .interfere(DOWNLOAD, ALWAYS, FakeAnswer::status(500, ""));
        assert!(ensure(&synced).await.is_err());
        synced.canvas.end_troubles();
        assert_eq!(read_tree(&stored(&synced)).len(), 1);
        if let Some(text) = text {
            synced.canvas.interfere(DOWNLOAD, 1, with(text));
        }
        let expected = text.unwrap_or(OF_SAM);
        assert_eq!(ensure(&synced).await.unwrap(), expected);
        assert_eq!(read_tree(&stored(&synced)).len(), 1);
        assert_eq!(synced.count("stored_file"), 1);
    }
}

#[tokio::test]
async fn a_download_that_is_not_the_whole_file_leaves_nothing() {
    // One says that more is coming, one ends a file of unknown length early, and one hides the rest.
    let cut = start_raw_server(b"HTTP/1.1 200 OK\r\nContent-Length: 2048\r\n\r\nhalf").await;
    let early = start_raw_server(b"HTTP/1.1 200 OK\r\n\r\nhalf").await;
    let hidden =
        start_raw_server(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nhalf and more").await;
    let servers = [&cut, &early, &hidden];
    let synced = start_followed_beside(LoginKind::Token, &servers).await;
    synced.press_sync_now().await;
    for server in servers {
        lead_to(&synced, server);
        let refused = save(&synced, "55").await;
        assert_eq!(refused.status, StatusCode::SERVICE_UNAVAILABLE);
        expect_nothing_kept(&synced);
    }
    // What a crash left behind is overwritten.
    let left = stored(&synced).join("download.partial");
    support::files::write(&left, &[b'x'; 9999]);
    assert_eq!(ensure(&synced).await.unwrap(), OF_SAM);
    assert!(!left.exists());
}

fn lead_to(synced: &Synced, server: &FakeServer) {
    let answer = FakeAnswer::redirect(format!("{}/file", server.origin));
    synced.canvas.interfere(DOWNLOAD, 1, answer);
}

#[tokio::test]
async fn more_than_100_mb_is_refused_whatever_canvas_says_about_the_size() {
    let says_it = "HTTP/1.1 200 OK\r\nContent-Length: 104857601\r\n\r\n";
    let says_it = start_raw_server(says_it.as_bytes()).await;
    let mut endless = b"HTTP/1.1 200 OK\r\n\r\n".to_vec();
    endless.resize(endless.len() + HUNDRED_MB + 1, b'x');
    let says_nothing = start_raw_server(endless.leak()).await;
    let servers = [&says_it, &says_nothing];
    let synced = start_followed_beside(LoginKind::Token, &servers).await;
    synced.press_sync_now().await;
    for server in servers {
        lead_to(&synced, server);
        expect_link_only(&synced, &save(&synced, "55").await);
    }
    for (field, value) in [
        ("size", json!(HUNDRED_MB + 1)),
        ("content-type", json!("video/mp4")),
        ("content-type", json!("Audio/MPEG")),
    ] {
        change_file(&synced, "size", json!(2048));
        change_file(&synced, field, value);
        synced.press_sync_now().await;
        expect_link_only(&synced, &save(&synced, "55").await);
    }
    assert_eq!(count_downloads(&synced), 2);
}

fn expect_link_only(synced: &Synced, refused: &Answer) {
    assert_eq!(refused.json()["error"]["code"], "too_large_link_only");
    assert!(
        refused.problem().contains("Open it in Canvas"),
        "{}",
        refused.problem()
    );
    expect_nothing_kept(synced);
}

#[tokio::test]
async fn a_login_page_is_not_taken_for_the_file() {
    let synced = start().await;
    for kind in [
        "text/html",
        "Text/HTML; charset=utf-8",
        "application/xhtml+xml",
    ] {
        let page = format!("{:2048}", "<form>Log in</form>");
        let page = FakeAnswer::status(200, page).with("content-type", kind);
        synced.canvas.interfere(DOWNLOAD, 1, page);
        let refused = save(&synced, "55").await;
        assert_eq!(refused.json()["error"]["code"], "blocked", "{kind}");
        expect_nothing_kept(&synced);
    }
    change_file(&synced, "content-type", json!("text/html"));
    synced.press_sync_now().await;
    assert_eq!(save(&synced, "55").await.status, StatusCode::OK);
}

#[tokio::test]
async fn a_name_from_canvas_never_leaves_the_folder_and_never_replaces_a_file() {
    let synced = start().await;
    let folder = copies(&synced);
    support::files::write(&folder.join("Notes.pdf"), b"of the student");
    // As after a stop that left the same file with both names.
    let left = stored(&synced).join("copy");
    std::fs::create_dir_all(stored(&synced)).unwrap();
    std::fs::hard_link(folder.join("Notes.pdf"), &left).unwrap();
    for (name, safe) in [
        ("..\\..\\x", "_.._x"),
        ("notes.PDF", "notes (2).PDF"),
        ("nul", "_nul"),
        ("a.txt:hidden", "a.txt_hidden"),
        // Explorer itself reads these when the folder opens.
        ("desktop.ini", "desktop.ini_"),
        ("Slides.LNK", "Slides.LNK_"),
        ("a.library-ms", "a.library-ms_"),
    ] {
        change_file(&synced, "display_name", json!(name));
        synced.press_sync_now().await;
        let saved = save(&synced, "55").await;
        assert_eq!(saved.json()["name"], safe);
        assert!(folder.join(safe).is_file(), "{name}");
    }
    assert_eq!(
        std::fs::read(folder.join("Notes.pdf")).unwrap(),
        b"of the student"
    );
    assert_eq!(list_names(&folder).len(), 8);
    assert!(!left.exists());
    assert_eq!(list_names(synced.app.home()), ["data", "exports"]);
}

#[tokio::test]
async fn a_copy_that_can_not_be_marked_is_not_handed_over() {
    let synced = start().await;
    synced
        .app
        .asked
        .refuses_marks
        .store(true, Ordering::Relaxed);
    let refused = save(&synced, "55").await;
    assert!(
        refused.problem().contains("from the internet"),
        "{}",
        refused.problem()
    );
    assert!(list_names(&copies(&synced)).is_empty());
    // Only the content itself, and nothing half done.
    assert_eq!(read_tree(&stored(&synced)).len(), 1);
    assert!(synced.app.asked.list().is_empty());
}

#[tokio::test]
async fn a_file_that_is_gone_or_of_a_course_that_is_no_longer_followed_stays() {
    let synced = start().await;
    ensure(&synced).await.unwrap();
    // Changed first, and nobody needed the new one.
    change_file(&synced, "updated_at", json!("2026-10-01T10:00:00Z"));
    synced.press_sync_now().await;
    synced
        .canvas
        .change(|state| state.course(101).list("files").remove(0));
    synced.press_sync_now().await;
    assert_eq!(
        synced.count("source_record WHERE kind = 'file' AND removed_at IS NOT NULL"),
        1
    );
    ensure(&synced).await.unwrap();
    synced.follow("ana", &["ART 102"]).await;
    synced
        .canvas
        .interfere("/", ALWAYS, FakeAnswer::status(500, ""));
    assert_eq!(save(&synced, "55").await.status, StatusCode::OK);
    assert_eq!(count_downloads(&synced), 1);

    // Damaged on the disk: then it is gone for good, and nobody gets the damaged one.
    let tree = read_tree(&stored(&synced));
    std::fs::write(stored(&synced).join(tree.keys().next().unwrap()), "damaged").unwrap();
    assert!(ensure(&synced).await.is_err());
}

#[tokio::test]
async fn a_disk_that_does_not_take_the_file_is_told_in_plain_words() {
    let synced = start().await;
    std::fs::create_dir_all(stored(&synced).join("download.partial")).unwrap();
    let refused = save(&synced, "55").await;
    assert!(
        refused.problem().contains("can't read or write in"),
        "{}",
        refused.problem()
    );
}

#[tokio::test]
async fn only_the_window_and_only_the_owner_get_a_copy() {
    let synced = start().await;
    let path = format!("/api/files/{}/save", find_id(&synced, "55"));
    approve_phone(&synced.app.engine).await.unwrap();
    let request = from_phone("POST", &path).body("".into()).unwrap();
    let phone = answer(synced.app.engine.router(Caller::Phone), request).await;
    assert_eq!(phone.status(), StatusCode::FORBIDDEN);
    for (owner, path) in [
        ("ben", path.as_str()),
        ("ana", "/api/files/none/save"),
        ("ana", "/api/files/..%2F..%2Fx/save"),
    ] {
        let refused = synced.app.request(owner, "POST", path, None).await;
        assert_eq!(refused.status, StatusCode::NOT_FOUND, "{path}");
        assert!(refused.problem().contains("doesn't know"), "{path}");
    }
    // The id of an item that is no file.
    let essay = synced
        .list("SELECT id FROM source_record WHERE kind = 'assignment'")
        .remove(0);
    let path = format!("/api/files/{essay}/save");
    let refused = synced.app.request("ana", "POST", &path, None).await;
    assert!(refused.problem().contains("doesn't know"));
    expect_nothing_kept(&synced);
}
