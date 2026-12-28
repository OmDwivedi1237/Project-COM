//! Schools often hide the list of files or pages, and single ones still open.
use engine::canvas::canvas_source::{CanvasSource, ReadResult};
use engine::canvas::login::LoginKind;
use engine::core::errors::ErrorCode;
use rules::sources::records::RecordKind::{File, Page};
use serde_json::json;
use support::describe_for_each_login;
use support::fake_canvas::server::FakeAnswer;
use support::fake_canvas::state::{ALWAYS, FakeCanvas};
use support::fast_time::run_fast;

use super::fake_canvas::{read, start_canvas, unwrap};
use super::read_records::{expect_records, list_ids};

async fn read_files(canvas: &FakeCanvas, source: &CanvasSource) -> ReadResult {
    canvas.end_troubles();
    canvas.interfere("/101/files?", ALWAYS, FakeAnswer::status(403, "{}"));
    read(source, File).await
}

describe_for_each_login! {
    async fn a_hidden_list_of_files_is_replaced_by_the_files_that_the_course_links_to(login: LoginKind) {
        let (canvas, _) = start_canvas().await;
        let source = canvas.connect(login);
        // What the sync needs to know, so that it does this once a day only.
        let hidden = read_files(&canvas, &source).await;
        assert!(matches!(&hidden, ReadResult::Ok(found) if found.is_list_closed));
        let (records, is_complete) = unwrap(hidden);
        // 57 from a module, 56 from an assignment, 55 from the syllabus and a page. 99 is on another site.
        assert_eq!(list_ids(&records), ["57", "56", "55"]);
        assert!(!is_complete);
        let all = expect_records(File, &canvas.server.origin);
        assert_eq!(serde_json::to_value(&records[2]).unwrap(), all[0]);

        let message = "<a href='/files/58'>New</a> <a href='/courses/101/files/404'>Gone</a>";
        canvas.change(|state| {
            state.course(101).list("announcements")[0]["message"] = json!(message);
        });
        let (records, _) = unwrap(read_files(&canvas, &source).await);
        assert_eq!(list_ids(&records), ["58", "57", "56", "55"]);
    }
}

#[tokio::test]
async fn a_linked_file_that_never_opens_is_left_out_but_a_dead_login_ends_the_reading() {
    let down = || FakeAnswer::status(500, "");
    let refused = || FakeAnswer::status(401, "{}");
    for (troubles, expected) in [
        (vec![("/101/files/56", down())], Ok(vec!["57", "55"])),
        (
            vec![("/101/files/56", down()), ("/users/self", down())],
            Err(ErrorCode::Offline),
        ),
        (
            vec![("/101/files/56", refused()), ("/users/self", refused())],
            Err(ErrorCode::LoginRefused),
        ),
        (vec![("/101/pages", down())], Err(ErrorCode::Offline)),
        // Not one opened, and that is no closed page.
        (vec![("/101/files/", down())], Err(ErrorCode::Offline)),
    ] {
        let (canvas, _) = start_canvas().await;
        let source = canvas.connect(LoginKind::Token);
        // Not a 403: then the client itself would ask who this is, before any file.
        canvas.interfere("/101/files?", ALWAYS, FakeAnswer::status(404, "{}"));
        for (part, answer) in troubles {
            canvas.interfere(part, ALWAYS, answer);
        }
        let found = match run_fast(read(&source, File)).await.0 {
            ReadResult::Failed(error) => Err(error.code),
            found => Ok(unwrap(found).0),
        };
        let found = found.as_deref().map(list_ids).map_err(|code| *code);
        assert_eq!(found, expected);
    }
}

#[tokio::test]
async fn a_course_with_very_many_linked_files_does_not_flood_canvas() {
    let (canvas, _) = start_canvas().await;
    let links = (1000..=1300).map(|id| format!("<a href=\"/files/{id}\">"));
    let html: String = links.collect();
    canvas.change(|state| state.course(101).info["syllabus_body"] = json!(html));
    read_files(&canvas, &canvas.connect(LoginKind::Token)).await;
    let mut asked = canvas.server.asked_addresses();
    asked.retain(|address| address.contains("/101/files/"));
    assert_eq!(asked.len(), 300);
    assert!(asked[299].ends_with("/1001"), "{}", asked[299]);
}

#[tokio::test]
async fn a_hidden_list_of_pages_still_gives_the_first_page() {
    let (canvas, _) = start_canvas().await;
    canvas.interfere("/101/pages", ALWAYS, FakeAnswer::status(404, "{}"));
    let source = canvas.connect(LoginKind::Token);
    let (records, is_complete) = unwrap(read(&source, Page).await);
    assert_eq!(list_ids(&records), ["20"]);
    assert!(!is_complete);
}
