use std::io::{self, ErrorKind};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use engine::app::Engine;
use engine::core::errors::{AppError, ErrorCode, Result};
use engine::core::jobs::{Job, JobMoment};
use engine::core::owner_db::OwnerDb;
use jiff::{Timestamp, ToSpan};
use rules::ids::Id;
use serde::Deserialize;
use serde_json::json;
use support::make_test_app::{RunningApp, TestApp, make_test_app_with};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep};

use super::log::ThreadLog;

const START: &str = "2026-10-06T12:00:00Z";

#[derive(Clone, Copy, PartialEq)]
enum Behavior {
    Works,
    Fails,
    FailsOnFullDisk,
    /// And waits an hour before the next try.
    FailsAndPauses,
    FailsWhenAsked,
    Panics,
    PanicsWhenAsked,
    Takes(Duration),
}

/// Due once a day. Remembers what it was asked and for whom it ran.
struct TestJob {
    name: &'static str,
    behavior: Mutex<Behavior>,
    asked: Mutex<Vec<JobMoment>>,
    started: Mutex<Vec<Id>>,
    ended: Mutex<u32>,
}

impl TestJob {
    fn new(name: &'static str, behavior: Behavior) -> Arc<Self> {
        Arc::new(Self {
            name,
            behavior: Mutex::new(behavior),
            asked: Mutex::default(),
            started: Mutex::default(),
            ended: Mutex::default(),
        })
    }

    fn count_starts(&self) -> usize {
        self.started.lock().unwrap().len()
    }

    fn count_ends(&self) -> u32 {
        *self.ended.lock().unwrap()
    }
}

#[async_trait]
impl Job for TestJob {
    fn name(&self) -> &'static str {
        self.name
    }

    fn title(&self) -> &'static str {
        "The made-up job"
    }

    fn is_due(&self, db: &OwnerDb, at: JobMoment) -> Result<bool> {
        let behavior = *self.behavior.lock().unwrap();
        assert!(behavior != Behavior::PanicsWhenAsked, "on purpose");
        self.asked.lock().unwrap().push(at);
        if behavior == Behavior::FailsWhenAsked {
            db.get::<u32>("SELECT 1 FROM nowhere WHERE id = :owner_id", json!({}))?;
        }
        let is_pausing = behavior == Behavior::FailsAndPauses
            && at
                .last_started_at
                .is_some_and(|last| at.now < last + 1.hour());
        let is_old = |last| at.now >= last + 24.hours();
        Ok(!is_pausing && at.last_finished_at.is_none_or(is_old))
    }

    async fn run(&self, _engine: &Engine, owner: &Id, _at: JobMoment) -> Result<()> {
        self.started.lock().unwrap().push(owner.clone());
        let behavior = *self.behavior.lock().unwrap();
        match behavior {
            Behavior::Fails | Behavior::FailsAndPauses => {
                let mut error = AppError::new(
                    ErrorCode::Offline,
                    "The made-up copy didn't work. Try again.",
                );
                error.context.push(("step", "copy".into()));
                return Err(error);
            }
            Behavior::FailsOnFullDisk => return Err(io::Error::from(ErrorKind::StorageFull).into()),
            Behavior::Panics => panic!("on purpose"),
            Behavior::Takes(time) => sleep(time).await,
            _ => {}
        }
        *self.ended.lock().unwrap() += 1;
        Ok(())
    }
}

async fn make_app(jobs: &[&Arc<TestJob>]) -> RunningApp {
    let wanted = TestApp {
        now: START,
        owners: &["ana"],
    };
    make_test_app_with(wanted, |parts| {
        parts.jobs = jobs.iter().map(|job| Arc::clone(job) as _).collect();
    })
    .await
}

/// A job that goes on holds the database open, and then the folder of the test can't be removed.
async fn end_all(jobs: Vec<JoinHandle<()>>) {
    for job in jobs {
        job.await.unwrap();
    }
}

#[derive(Debug, PartialEq, Deserialize)]
struct Run {
    name: String,
    last_started_at: Option<String>,
    last_finished_at: Option<String>,
    last_error: Option<String>,
}

async fn list_runs(app: &RunningApp) -> Vec<Run> {
    let sql = "SELECT * FROM job_run WHERE owner_id = :owner_id ORDER BY name";
    app.db("ana", move |db| db.all(sql, json!({}))).await
}

fn make_run(name: &str, finished: Option<&str>, error: Option<&str>) -> Run {
    Run {
        name: name.into(),
        last_started_at: Some(START.into()),
        last_finished_at: finished.map(Into::into),
        last_error: error.map(Into::into),
    }
}

/// It failed when it was asked if it is due, so it never ran.
fn make_run_without_start(name: &str, error: &str) -> Run {
    Run {
        last_started_at: None,
        ..make_run(name, None, Some(error))
    }
}

#[tokio::test]
async fn a_job_runs_once_after_a_gap_of_five_days() {
    let job = TestJob::new("daily", Behavior::Works);
    let app = make_app(&[&job]).await;
    app.run_due_jobs().await;
    app.run_due_jobs().await;
    assert_eq!(job.count_starts(), 1);

    app.move_clock("2026-10-11T12:00:00Z");
    app.run_due_jobs().await;
    app.move_clock("2026-10-11T12:01:00Z");
    app.run_due_jobs().await;
    assert_eq!(job.count_starts(), 2);
    let runs = list_runs(&app).await;
    assert_eq!(
        runs[0].last_started_at.as_deref(),
        Some("2026-10-11T12:00:00Z")
    );
    assert_eq!(
        runs[0].last_finished_at.as_deref(),
        Some("2026-10-11T12:00:00Z")
    );
}

#[tokio::test]
async fn a_job_that_fails_or_panics_is_stored_and_the_others_still_run() {
    let fails = TestJob::new("a_fails", Behavior::Fails);
    let panics = TestJob::new("b_panics", Behavior::Panics);
    let panics_early = TestJob::new("c_panics_when_asked", Behavior::PanicsWhenAsked);
    let fails_early = TestJob::new("d_fails_when_asked", Behavior::FailsWhenAsked);
    let works = TestJob::new("e_works", Behavior::Works);
    let full = TestJob::new("f_full_disk", Behavior::FailsOnFullDisk);
    let app = make_app(&[&fails, &panics, &panics_early, &fails_early, &works, &full]).await;
    app.run_due_jobs().await;

    // An error without words of its own still says which job it was.
    let general = "The made-up job didn't work. Something went wrong in the app. If this stays here, quit the app and open it again.";
    assert_eq!(
        list_runs(&app).await,
        [
            make_run(
                "a_fails",
                None,
                Some("The made-up copy didn't work. Try again.")
            ),
            make_run("b_panics", None, Some(general)),
            make_run_without_start("c_panics_when_asked", general),
            make_run_without_start("d_fails_when_asked", general),
            make_run("e_works", Some(START), None),
            make_run(
                "f_full_disk",
                None,
                Some("The made-up job didn't work. The disk is full. Free some space.")
            ),
        ]
    );

    // They are tried again, and a run that works takes the problem away.
    for job in [&fails, &panics, &panics_early, &fails_early, &full] {
        *job.behavior.lock().unwrap() = Behavior::Works;
    }
    app.run_due_jobs().await;
    let runs = list_runs(&app).await;
    assert!(runs.iter().all(|run| run.last_error.is_none()), "{runs:?}");
    assert!(runs.iter().all(|run| run.last_finished_at.is_some()));
    assert_eq!(works.count_starts(), 1);
}

#[tokio::test]
async fn a_job_that_failed_can_wait_before_it_tries_again() {
    let job = TestJob::new("pauses", Behavior::FailsAndPauses);
    let app = make_app(&[&job]).await;
    for (now, starts) in [
        (START, 1),
        ("2026-10-06T12:01:00Z", 1),
        ("2026-10-06T12:59:00Z", 1),
        ("2026-10-06T13:00:00Z", 2),
        ("2026-10-06T13:59:00Z", 2),
    ] {
        app.move_clock(now);
        app.run_due_jobs().await;
        assert_eq!(job.count_starts(), starts, "{now}");
    }
}

#[tokio::test]
async fn a_problem_keeps_the_moment_of_the_last_good_run() {
    let job = TestJob::new("daily", Behavior::Works);
    let app = make_app(&[&job]).await;
    app.run_due_jobs().await;
    *job.behavior.lock().unwrap() = Behavior::Fails;
    app.move_clock("2026-10-07T12:00:00Z");
    app.run_due_jobs().await;

    let run = list_runs(&app).await.remove(0);
    assert_eq!(run.last_started_at.as_deref(), Some("2026-10-07T12:00:00Z"));
    assert_eq!(run.last_finished_at.as_deref(), Some(START));
    assert_eq!(
        run.last_error.as_deref(),
        Some("The made-up copy didn't work. Try again.")
    );
}

#[tokio::test]
async fn a_failed_job_is_in_the_log_with_its_name_code_and_cause() {
    let app = make_app(&[&TestJob::new("a_fails", Behavior::Fails)]).await;
    // This test has one thread, so the job writes to the same log.
    let log = ThreadLog::start();
    app.run_due_jobs().await;
    let line: serde_json::Value = serde_json::from_str(log.read().trim()).unwrap();
    assert_eq!(line["message"], "job failed");
    assert_eq!(line["job"], "a_fails");
    assert_eq!(line["code"], "Offline");
    assert_eq!(line["cause"], "step=copy");
}

#[tokio::test(start_paused = true)]
async fn a_job_that_still_runs_is_not_started_again() {
    let slow = TestJob::new("slow", Behavior::Takes(Duration::from_secs(150)));
    let quick = TestJob::new("quick", Behavior::Works);
    let app = make_app(&[&slow, &quick]).await;
    let first = app.engine.check_jobs().await.unwrap();
    sleep(Duration::from_secs(1)).await;
    app.move_clock("2026-10-08T12:00:00Z");
    app.run_due_jobs().await;
    assert_eq!(slow.count_starts(), 1);
    assert_eq!(quick.count_starts(), 2);
    assert_eq!(list_runs(&app).await[1].last_finished_at, None);

    for job in first {
        job.await.unwrap();
    }
    app.move_clock("2026-10-10T12:00:00Z");
    app.run_due_jobs().await;
    assert_eq!(slow.count_starts(), 2);
}

#[tokio::test]
async fn a_job_knows_if_the_app_has_just_started_or_the_pc_has_woken_up() {
    let job = TestJob::new("daily", Behavior::Works);
    let app = make_app(&[&job]).await;
    let first = START.parse::<Timestamp>().unwrap();
    // 3 minutes are not yet a sleep. A clock that was set back isn't one either.
    let minutes = [0, 1, 4, 8, 9, 2];
    for minute in minutes {
        app.clock.move_to(first + minute.minutes());
        app.run_due_jobs().await;
    }
    let asked = job.asked.lock().unwrap().clone();
    let expected = minutes.map(|minute| JobMoment {
        now: first + minute.minutes(),
        last_started_at: (minute > 0).then_some(first),
        last_finished_at: (minute > 0).then_some(first),
        has_woken_up: minute == 8,
        has_just_started: minute == 0,
    });
    assert_eq!(asked, expected);
}

#[tokio::test]
async fn every_owner_has_a_run_of_its_own() {
    let job = TestJob::new("daily", Behavior::Works);
    let wanted = TestApp {
        now: START,
        owners: &["ana", "ben"],
    };
    let app = make_test_app_with(wanted, |parts| parts.jobs = vec![Arc::clone(&job) as _]).await;
    app.run_due_jobs().await;
    let mut started = job.started.lock().unwrap().clone();
    started.sort();
    let mut owners = [app.owner("ana").clone(), app.owner("ben").clone()];
    owners.sort();
    assert_eq!(started, owners);
}

#[tokio::test(start_paused = true)]
async fn the_ticker_checks_each_minute_and_survives_a_panic() {
    let job = TestJob::new("panics", Behavior::Panics);
    let app = make_app(&[&job]).await;
    let ticker = tokio::spawn(app.engine.clone().run_jobs());
    sleep(Duration::from_secs(5 * 60 + 30)).await;
    assert!(!ticker.is_finished());
    assert_eq!(job.count_starts(), 6);
    ticker.abort();
    let _ = ticker.await; // so that it lets go of the database
}

#[tokio::test(start_paused = true)]
async fn quitting_waits_for_a_running_job_but_never_longer_than_five_seconds() {
    for (takes_seconds, waits_seconds, ended) in [(3, 3, 1), (60, 5, 0)] {
        let time = Duration::from_secs(takes_seconds);
        let job = TestJob::new("slow", Behavior::Takes(time));
        let app = make_app(&[&job]).await;
        let running = app.engine.check_jobs().await.unwrap();
        while job.count_starts() == 0 {
            tokio::task::yield_now().await;
        }
        let asked_at = Instant::now();
        app.engine.finish_jobs().await;
        assert_eq!(asked_at.elapsed().as_secs(), waits_seconds);
        assert_eq!(job.count_ends(), ended);
        end_all(running).await;
    }
}

#[tokio::test(start_paused = true)]
async fn no_job_starts_while_the_app_is_quitting() {
    let slow = TestJob::new("slow", Behavior::Takes(Duration::from_secs(4)));
    let late = TestJob::new("late", Behavior::Fails);
    let app = make_app(&[&slow, &late]).await;
    let first = app.engine.check_jobs().await.unwrap();
    while late.count_starts() == 0 || slow.count_starts() == 0 {
        tokio::task::yield_now().await;
    }
    let engine = app.engine.clone();
    let quitting = tokio::spawn(async move { engine.finish_jobs().await });
    sleep(Duration::from_secs(1)).await;
    let second = app.engine.check_jobs().await.unwrap();
    sleep(Duration::from_secs(1)).await;
    assert_eq!(late.count_starts(), 1);
    quitting.await.unwrap();
    assert_eq!(slow.count_ends(), 1);
    end_all(first).await;
    end_all(second).await;
}
