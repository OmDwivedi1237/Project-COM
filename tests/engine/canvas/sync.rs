//! What a sync leaves behind, for both logins.
use std::sync::Arc;
use std::time::Duration;

use engine::canvas::login::LoginKind;
use jiff::SignedDuration;
use serde_json::json;
use support::describe_for_each_login;
use support::fake_canvas::sample_courses::make_course;
use support::fake_canvas::server::{FakeAnswer, FakeServer, allow_only};
use support::fake_canvas::state::{ALWAYS, FakeCanvas, TOKEN_OF_KIM, TOKEN_OF_SAM};
use support::fakes::TestClock;
use support::fast_time::run_fast;
use support::make_test_app::{RunningApp, TestApp, make_test_app_with};
use support::sources::plant_course;

use super::connect::{connect, list_summaries, post, read_connection};
use super::fake_canvas::{NOW, start_canvas};

/// The app with its sync, and Canvas.
pub struct Synced {
    pub app: RunningApp,
    pub canvas: FakeCanvas,
    clock: TestClock,
}

impl Synced {
    pub fn move_clock(&self, now: &str) {
        self.app.move_clock(now);
        self.clock.move_to(now.parse().unwrap());
    }

    /// One tick of the ticker a moment later.
    pub async fn tick(&self, now: &str) {
        self.move_clock(now);
        self.app.run_due_jobs().await;
    }

    /// The PC stays on: one tick each minute until then.
    pub async fn stay_on(&self, until: &str) {
        let until = until.parse().unwrap();
        while self.app.clock.now() < until {
            let next = self.app.clock.now() + SignedDuration::from_mins(1);
            self.tick(&next.to_string()).await;
        }
    }

    /// The program ends, and starts again on the same data.
    pub fn restart(self) -> Self {
        let app = self.app.close().open();
        Self { app, ..self }
    }

    pub async fn press_sync_now(&self) {
        let answer = self.app.request("ana", "POST", "/api/canvas/sync", None);
        assert!(answer.await.status.is_success());
        self.wait().await;
    }

    pub async fn wait(&self) {
        self.wait_for("ana").await;
    }

    pub async fn wait_for(&self, owner: &str) {
        while read_connection(&self.app, owner).await["is_syncing"] == true {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// The new lines of the activity since the last call.
    pub fn take_news(&self, seen: &mut usize) -> Vec<String> {
        let all = list_summaries(&self.app);
        let news = all[*seen..].to_vec();
        *seen = all.len();
        news
    }

    pub fn list(&self, sql: &str) -> Vec<String> {
        let raw = self.app.open_raw();
        let mut rows = raw.prepare(sql).unwrap();
        let rows = rows.query_map([], |row| row.get(0)).unwrap();
        rows.map(Result::unwrap).collect()
    }

    pub fn count(&self, table: &str) -> i64 {
        let sql = format!("SELECT count(*) FROM {table}");
        self.app
            .open_raw()
            .query_row(&sql, [], |row| row.get(0))
            .unwrap()
    }

    pub async fn state(&self) -> String {
        let state = &read_connection(&self.app, "ana").await["state"];
        state.as_str().unwrap().to_owned()
    }

    pub async fn follow(&self, owner: &str, names: &[&str]) {
        let courses = self.app.request(owner, "GET", "/api/courses", None).await;
        let courses = courses.json();
        let choices = courses.as_array().unwrap().iter().map(|course| {
            let name = course["short_name"].as_str().unwrap();
            json!({ "id": course["id"], "short_name": name, "is_followed": names.contains(&name) })
        });
        let answer = post(&self.app, owner, "/api/courses", choices.collect()).await;
        assert!(answer.status.is_success());
    }
}

/// Connected, with BIO 101 and ART 102 followed, and nothing read yet.
pub async fn start_followed(login: LoginKind) -> Synced {
    start_followed_beside(login, &[]).await
}

/// With other servers on the internet, where Canvas may lead to.
pub async fn start_followed_beside(login: LoginKind, others: &[&FakeServer]) -> Synced {
    let (canvas, clock) = start_canvas().await;
    let network = allow_only(&[&[&canvas.server], others].concat());
    let wanted = TestApp {
        now: NOW,
        owners: &["ana", "ben"],
    };
    let app = make_test_app_with(wanted, |parts| parts.network = network).await;
    canvas.change(|state| state.page_size = 100);
    let synced = Synced { app, canvas, clock };
    connect(&synced.app, &synced.canvas, "ana", TOKEN_OF_SAM).await;
    synced.wait().await;
    if login == LoginKind::OfficialLogin {
        let source = Arc::new(synced.canvas.connect(login));
        let ana = synced.app.owner("ana");
        synced.app.engine.use_canvas_source(ana, source);
        let sql = "UPDATE connection SET kind = 'official_login'";
        synced.app.open_raw().execute_batch(sql).unwrap();
    }
    synced.follow("ana", &["BIO 101", "ART 102"]).await;
    synced
}

const RUNS: &str = "SELECT outcome || coalesce(': ' || problem, '') FROM sync_run ORDER BY rowid";

describe_for_each_login! {
    async fn a_moved_date_a_removed_item_and_a_bulk_shift_arrive_with_their_history(login: LoginKind) {
        let synced = start_followed(login).await;
        let mut seen = list_summaries(&synced.app).len();
        synced.tick("2026-10-06T12:01:00Z").await;
        let items = synced.count("source_record");
        assert!(items > 10);
        assert_eq!(synced.take_news(&mut seen), [format!("BIO 101: {items} items added")]);

        // Nothing new, and no entry.
        synced.tick("2026-10-06T13:01:00Z").await;
        assert_eq!(synced.take_news(&mut seen), [""; 0]);
        assert_eq!(synced.list(RUNS), ["ok"; 3]);

        synced.canvas.change(|state| {
            let list = state.course(101).list("assignments");
            list[0]["due_at"] = json!("2026-10-10T03:59:00Z");
            list.remove(1);
        });
        synced.tick("2026-10-06T14:01:00Z").await;
        assert_eq!(
            synced.take_news(&mut seen),
            ["BIO 101: \"Quiz\": assignment removed in Canvas; \
              \"Essay\": due Fri Oct 9, 9:59 pm, was Thu Oct 8, 9:59 pm"]
        );
        let history = "SELECT old_value || new_value FROM record_change WHERE field = 'due_at'";
        assert_eq!(synced.list(history), ["\"2026-10-09T03:59:00Z\"\"2026-10-10T03:59:00Z\""]);
        assert_eq!(synced.count("source_record WHERE removed_at IS NOT NULL"), 1);
        assert_eq!(synced.count("source_record"), items);

        // The professor moves the whole plan.
        let dates = |state: &mut support::fake_canvas::state::CanvasState| {
            let list = state.course(101).list("assignments");
            for id in 11..=16 {
                list.push(json!({ "id": id, "name": format!("Task {id}"), "due_at": "2026-10-12T05:59:00Z" }));
            }
        };
        synced.canvas.change(dates);
        synced.tick("2026-10-06T15:01:00Z").await;
        synced.take_news(&mut seen);
        synced.canvas.change(|state| state.course(101).shift_dates(7));
        synced.tick("2026-10-06T16:01:00Z").await;
        let news = synced.take_news(&mut seen);
        assert_eq!(news.len(), 1, "{news:?}");
        assert!(news[0].contains("7 due dates moved, all 7 days later"), "{news:?}");

        assert_eq!(synced.canvas.server.most_at_once(), 1);
        assert_eq!(synced.state().await, "working");
    }

    async fn a_half_failed_run_keeps_the_good_parts_and_names_the_bad_one(login: LoginKind) {
        let synced = start_followed(login).await;
        synced.canvas.interfere("/courses/101/pages", ALWAYS, FakeAnswer::status(500, "{}"));
        run_fast(synced.tick("2026-10-06T12:01:00Z")).await;
        assert_eq!(synced.list(RUNS)[1], "partial: BIO 101: pages");
        assert!(synced.count("source_record WHERE kind = 'assignment'") > 0);
        assert_eq!(synced.count("source_record WHERE kind = 'page'"), 0);
        let connection = read_connection(&synced.app, "ana").await;
        let words = connection["words"].as_str().unwrap();
        let start = "Canvas didn't give everything. Not read: BIO 101: pages. Synced ";
        assert!(words.starts_with(start), "{words}");
        assert_eq!(connection["is_problem"], true);

        // A part that failed waits like the others, here half an hour because of the near deadline.
        let asked = synced.canvas.server.asked().len();
        synced.stay_on("2026-10-06T12:30:00Z").await;
        assert_eq!(synced.canvas.server.asked().len(), asked);
        synced.canvas.end_troubles();
        synced.stay_on("2026-10-06T12:31:00Z").await;
        assert!(synced.count("source_record WHERE kind = 'page'") > 0);
        // ART 102 has no near deadline, so its data is still that of the first run.
        assert_eq!(read_connection(&synced.app, "ana").await["words"], "Synced 30 min ago");
    }

    async fn five_days_off_give_one_run(login: LoginKind) {
        let synced = start_followed(login).await;
        synced.tick("2026-10-06T12:01:00Z").await;
        let runs = synced.count("sync_run");
        synced.canvas.change(|state| state.course(101).shift_dates(1));
        synced.tick("2026-10-11T12:00:00Z").await;
        synced.tick("2026-10-11T12:01:00Z").await;
        synced.tick("2026-10-11T12:02:00Z").await;
        assert_eq!(synced.count("sync_run"), runs + 1);
        assert_eq!(synced.canvas.server.most_at_once(), 1);
    }
}

#[tokio::test]
async fn a_course_with_a_near_deadline_is_read_twice_an_hour_and_the_others_are_not() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    let asked = synced.canvas.server.asked().len();
    synced.stay_on("2026-10-06T12:30:00Z").await;
    assert_eq!(synced.canvas.server.asked().len(), asked);
    // The essay is due on October 9 at 03:59.
    synced.tick("2026-10-06T12:31:00Z").await;
    let asked = synced.canvas.server.asked_addresses().split_off(asked);
    assert!(
        asked
            .iter()
            .any(|it| it.contains("/courses/101/assignments"))
    );
    assert!(!asked.iter().any(|it| it.contains("102")), "{asked:?}");
    // The other course is older, and nobody says that it is new.
    let connection = read_connection(&synced.app, "ana").await;
    assert_eq!(connection["words"], "Synced 30 min ago");
}

#[tokio::test]
async fn a_course_in_both_lists_is_one_of_now() {
    let synced = start_followed(LoginKind::Token).await;
    // Another one is missing, so the list of the completed ones is read too.
    let bio = synced.canvas.change(|state| {
        state.courses.retain(|course| course.info["id"] != 102);
        state.course(101).info.clone()
    });
    let both = FakeAnswer::json(json!([bio]));
    synced.canvas.interfere("completed", 1, both);
    synced.press_sync_now().await;
    assert_eq!(synced.list(COURSES), ["ART 102 101", "BIO 101 100"]);
}

#[tokio::test]
async fn a_closed_list_is_asked_for_once_a_day_and_by_sync_now() {
    let synced = start_followed(LoginKind::Token).await;
    let closed = FakeAnswer::status(403, "{}");
    // The files are then found one by one. The announcements are closed altogether.
    let trouble = ["/courses/101/files?", "/announcements?"];
    for part in trouble {
        synced.canvas.interfere(part, ALWAYS, closed.clone());
    }
    synced.tick("2026-10-06T12:01:00Z").await;
    assert!(synced.count("source_record WHERE kind = 'file'") > 0);
    let count = || {
        let asked = synced.canvas.server.asked_addresses();
        trouble.map(|part| asked.iter().filter(|it| it.contains(part)).count())
    };
    let before = count();
    synced.tick("2026-10-06T13:01:00Z").await;
    synced.tick("2026-10-07T11:00:00Z").await;
    assert_eq!(count(), before);
    synced.tick("2026-10-07T12:01:00Z").await;
    let next_day = count();
    assert!(next_day[0] > before[0] && next_day[1] > before[1]);
    synced.press_sync_now().await;
    assert!(count()[0] > next_day[0] && count()[1] > next_day[1]);
    // What the school has closed is no fault.
    assert_eq!(synced.state().await, "working");
    let connection = read_connection(&synced.app, "ana").await;
    assert_eq!(connection["is_problem"], false);
}

const COURSES: &str = "SELECT short_name || ' ' || coalesce(is_followed, '-') || is_past || \
    (removed_at IS NOT NULL) FROM course ORDER BY short_name";

#[tokio::test]
async fn courses_come_go_and_come_back_and_the_students_choice_stays() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    let mut seen = list_summaries(&synced.app).len();
    let items = synced.count("source_record");
    // A new one is only offered. The old one that Canvas calls completed is not there at all.
    let gone = synced.canvas.change(|state| {
        state.courses.push(make_course(104, "NEW 104", "active"));
        state.courses.remove(0)
    });
    synced
        .canvas
        .interfere("completed", 1, FakeAnswer::json("[{}]"));
    synced.press_sync_now().await;
    // An item that can't be read could be the missing course.
    assert_eq!(
        synced.list(COURSES),
        ["ART 102 100", "BIO 101 100", "NEW 104 -00"]
    );
    assert_eq!(
        synced.list(RUNS).last().unwrap().matches("BIO 101").count(),
        7
    );

    synced.press_sync_now().await;
    assert_eq!(
        synced.list(COURSES),
        ["ART 102 100", "BIO 101 101", "NEW 104 -00"]
    );
    assert_eq!(
        synced.take_news(&mut seen),
        ["BIO 101 is no longer in Canvas. What was read stays"]
    );
    let reasons = "SELECT DISTINCT reason FROM activity WHERE kind = 'canvas_synced'";
    assert_eq!(synced.list(reasons), ["Canvas changed"]);
    assert_eq!(
        synced.count("source_record WHERE removed_at IS NULL"),
        items
    );

    // Completed isn't gone. It is read on, because the student follows it.
    let mut back = gone;
    back.info["enrollments"][0]["enrollment_state"] = json!("completed");
    back.list("assignments")
        .push(json!({ "id": 9, "name": "Makeup" }));
    synced.canvas.change(|state| state.courses.push(back));
    synced.press_sync_now().await;
    // It is known, so the list of the completed ones brings it back when another one is missing.
    synced
        .canvas
        .change(|state| state.courses.retain(|course| course.info["id"] != 104));
    synced.press_sync_now().await;
    assert_eq!(
        synced.list(COURSES),
        ["ART 102 100", "BIO 101 110", "NEW 104 -01"]
    );
    assert_eq!(
        synced.take_news(&mut seen),
        [
            "BIO 101 is back in Canvas",
            "BIO 101: \"Makeup\": assignment added"
        ]
    );
}

#[tokio::test]
async fn a_course_that_the_school_closes_keeps_its_data_and_is_read_again_when_it_opens() {
    let synced = start_followed(LoginKind::Token).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    let items = synced.count("source_record WHERE removed_at IS NULL");
    let open = synced.canvas.change(|state| state.course(101).info.clone());
    let closed = json!({ "id": 101, "access_restricted_by_date": true });
    synced
        .canvas
        .change(|state| state.course(101).info = closed);
    synced.press_sync_now().await;
    assert_eq!(
        synced.count("source_record WHERE removed_at IS NULL"),
        items
    );
    assert_eq!(synced.list(RUNS).last().unwrap(), "ok");
    synced.canvas.change(|state| {
        state.course(101).info = open;
        state
            .course(101)
            .list("assignments")
            .push(json!({ "id": 9, "name": "Makeup" }));
    });
    // Not a day later, as for a closed page.
    synced.tick("2026-10-06T13:01:00Z").await;
    assert_eq!(synced.count("source_record WHERE title = 'Makeup'"), 1);
}

#[tokio::test]
async fn the_sync_of_one_student_never_touches_what_belongs_to_another() {
    let synced = start_followed(LoginKind::Token).await;
    let answer = connect(&synced.app, &synced.canvas, "ben", TOKEN_OF_KIM).await;
    assert!(answer.status.is_success());
    synced.wait_for("ben").await;
    synced.follow("ben", &["BIO 101"]).await;
    synced.tick("2026-10-06T12:01:00Z").await;
    let ben = synced.app.owner("ben").as_str().to_owned();
    let show = |table: &str| {
        let column = if table == "course" {
            "coalesce(removed_at, '-')"
        } else {
            "id"
        };
        synced.list(&format!(
            "SELECT {column} FROM {table} WHERE owner_id = '{ben}' ORDER BY 1"
        ))
    };
    let tables = ["sync_run", "record_change", "activity", "course"];
    let before = tables.map(show);
    assert!(before.iter().all(|rows| !rows.is_empty()));

    // Ana presses, and in her answer a course is gone and all dates have moved. Kim's was cut off just then.
    let sql = format!(
        "UPDATE sync_run SET outcome = 'running' WHERE owner_id = '{ben}';
         UPDATE connection SET last_problem = 'offline' WHERE owner_id = '{ben}';"
    );
    synced.app.open_raw().execute_batch(&sql).unwrap();
    synced.canvas.change(|state| {
        state.course(101).shift_dates(7);
        state.courses.retain(|course| course.info["id"] != 102);
    });
    synced.press_sync_now().await;
    assert_eq!(tables.map(show), before);
    assert_eq!(synced.count("sync_run WHERE outcome = 'running'"), 2);
    assert_eq!(synced.count("sync_part WHERE outcome = 'failed'"), 0);
    let connection = read_connection(&synced.app, "ben").await;
    assert_eq!(connection["state"], "offline");
    assert_eq!(synced.state().await, "working");
}

#[tokio::test]
async fn a_followed_course_of_another_source_is_neither_asked_for_nor_told_as_not_read() {
    let synced = start_followed(LoginKind::Token).await;
    let other = plant_course(&synced.app, "ana", "calendar_link").await;
    let other = other.course_id.as_str();
    let sql =
        format!("UPDATE course SET is_followed = 1, external_id = 'made-up' WHERE id = '{other}'");
    synced.app.open_raw().execute_batch(&sql).unwrap();
    synced.press_sync_now().await;
    let parts = format!("sync_part WHERE course_id = '{other}'");
    assert_eq!(synced.count(&parts), 0);
    let connection = read_connection(&synced.app, "ana").await;
    assert_eq!(connection["words"], "Synced just now");
}
