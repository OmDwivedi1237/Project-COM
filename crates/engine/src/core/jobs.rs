//! One ticker checks every job for every owner each minute, with or without a window.
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use jiff::{SignedDuration, Timestamp};
use rules::ids::Id;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::RwLock;
use tokio::task::JoinHandle;
use tokio::time::MissedTickBehavior;
use ts_rs::TS;

use super::errors::{AppError, Result};
use super::owner_db::OwnerDb;
use crate::app::Engine;

const CHECK_EVERY: Duration = Duration::from_secs(60);
/// A longer gap between two checks means that the PC slept.
const LONGEST_GAP: SignedDuration = SignedDuration::from_mins(3);
const LONGEST_WAIT_AT_QUIT: Duration = Duration::from_secs(5);

/// It may be cut off at any moment, when the PC or the program goes off. The next run has to cope with that.
#[async_trait]
pub trait Job: Send + Sync {
    fn name(&self) -> &'static str;

    /// What the student calls it, as a sentence begins: "The backup".
    fn title(&self) -> &'static str;

    /// Asked each minute, but not while the job still runs. An error is stored like a run that failed.
    fn is_due(&self, db: &OwnerDb, at: JobMoment) -> Result<bool>;

    /// The message of an error is shown as it is: whole sentences that say what broke and one way to fix it.
    /// Uses `with_db` for each step, and never keeps it across a wait.
    async fn run(&self, engine: &Engine, owner: &Id, at: JobMoment) -> Result<()>;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JobMoment {
    pub now: Timestamp,
    /// The last try, whether it worked or not.
    pub last_started_at: Option<Timestamp>,
    /// The end of the last run that worked. A run that failed doesn't move it, so the job stays due. A job that
    /// could do harm by trying each minute looks at `last_started_at` and waits.
    pub last_finished_at: Option<Timestamp>,
    pub has_woken_up: bool,
    pub has_just_started: bool,
}

pub struct Jobs {
    list: Vec<Arc<dyn Job>>,
    memory: Mutex<Memory>,
    /// Each run holds it for reading. [Quit] asks to write: that waits for them, and lets no new one in.
    running: RwLock<()>,
}

#[derive(Default)]
struct Memory {
    last_checked_at: Option<Timestamp>,
    running: BTreeSet<(Id, &'static str)>,
}

impl Jobs {
    pub fn new(list: Vec<Arc<dyn Job>>) -> Self {
        Self {
            list,
            memory: Mutex::default(),
            running: RwLock::new(()),
        }
    }

    /// Only that there is one, and where to read more.
    pub fn explain_for_phone(&self, problem: &JobProblem) -> String {
        let job = self.list.iter().find(|job| job.name() == problem.name);
        let title = job.map_or("A task of the app", |job| job.title());
        format!("{title} has a problem. Look at Settings on your PC.")
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        self.list.iter().any(|job| job.name() == name)
    }

    fn memory(&self) -> MutexGuard<'_, Memory> {
        self.memory.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Engine {
    /// Runs until the program ends.
    pub async fn run_jobs(self) {
        let mut ticker = tokio::time::interval(CHECK_EVERY);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            if let Err(error) = self.check_jobs().await {
                tracing::error!(code = ?error.code, cause = error.describe_cause(), "jobs were not checked");
            }
        }
    }

    /// Looks at every job once. Each one goes on in a task of its own, which tests wait for.
    pub async fn check_jobs(&self) -> Result<Vec<JoinHandle<()>>> {
        let owners = self.database.list_owners().await?;
        let now = self.now();
        let last_check = self.jobs.memory().last_checked_at.replace(now);
        let has_woken_up = last_check.is_some_and(|last| now.duration_since(last) > LONGEST_GAP);
        if has_woken_up {
            tracing::info!("woke up");
        }
        let moment = JobMoment {
            now,
            last_started_at: None,
            last_finished_at: None,
            has_woken_up,
            has_just_started: last_check.is_none(),
        };
        let mut tasks = Vec::new();
        for owner in owners {
            for job in &self.jobs.list {
                let key = (owner.clone(), job.name());
                if self.jobs.memory().running.insert(key) {
                    let work = self
                        .clone()
                        .watch_job(Arc::clone(job), owner.clone(), moment);
                    tasks.push(tokio::spawn(work));
                }
            }
        }
        Ok(tasks)
    }

    async fn watch_job(self, job: Arc<dyn Job>, owner: Id, moment: JobMoment) {
        let (name, title) = (job.name(), job.title());
        let run = self.clone().run_if_due(job, owner.clone(), moment);
        self.watch(name, title, &owner, run).await;
        self.jobs.memory().running.remove(&(owner, name));
    }

    /// Whatever the job does, it ends here: a failure and a panic are stored, and nothing else stops.
    pub(crate) async fn watch(
        &self,
        name: &'static str,
        title: &str,
        owner: &Id,
        run: impl Future<Output = Result<()>> + Send + 'static,
    ) {
        let _running = self.jobs.running.read().await;
        // A task of its own, because that is what catches a panic.
        let result = match tokio::spawn(run).await {
            Ok(result) => result,
            Err(_) => Err(AppError::internal("the job panicked")),
        };
        if let Err(error) = result {
            log_failure(name, &error);
            // The general words would not say which job it was.
            let words = if error.has_own_words() {
                error.message
            } else if error.is_disk_full() {
                format!("{title} didn't work. The disk is full. Free some space.")
            } else {
                format!(
                    "{title} didn't work. Something went wrong in the app. If this stays here, quit the app and open it again."
                )
            };
            let stored = self.with_db(owner, move |db| save_problem(db, name, &words));
            if let Err(error) = stored.await {
                log_failure(name, &error);
            }
        }
    }

    async fn run_if_due(self, job: Arc<dyn Job>, owner: Id, moment: JobMoment) -> Result<()> {
        let name = job.name();
        let asked = Arc::clone(&job);
        let at = self
            .with_db(&owner, move |db| {
                let sql = "SELECT last_started_at, last_finished_at FROM job_run
                    WHERE owner_id = :owner_id AND name = :name";
                let (last_started_at, last_finished_at) =
                    db.get(sql, json!({ "name": name }))?.unwrap_or_default();
                let at = JobMoment {
                    last_started_at,
                    last_finished_at,
                    ..moment
                };
                Ok(asked.is_due(db, at)?.then_some(at))
            })
            .await?;
        let Some(at) = at else {
            return Ok(());
        };
        let work = job.run(&self, &owner, at);
        self.run_now(name, &owner, at.now, work).await
    }

    pub(crate) async fn run_now(
        &self,
        name: &'static str,
        owner: &Id,
        now: Timestamp,
        work: impl Future<Output = Result<()>> + Send,
    ) -> Result<()> {
        self.with_db(owner, move |db| save_start(db, name, now))
            .await?;
        work.await?;
        let now = self.now();
        self.with_db(owner, move |db| save_success(db, name, now))
            .await
    }

    /// For [Quit]: waits for the jobs that run now, but not longer than 5 seconds.
    pub async fn finish_jobs(&self) {
        let all_ended = self.jobs.running.write();
        if tokio::time::timeout(LONGEST_WAIT_AT_QUIT, all_ended)
            .await
            .is_err()
        {
            tracing::warn!("a job was cut off by quitting");
        }
    }
}

fn log_failure(job: &str, error: &AppError) {
    tracing::error!(job, code = ?error.code, cause = error.describe_cause(), "job failed");
}

pub(crate) fn save_start(db: &OwnerDb, name: &str, now: Timestamp) -> Result<()> {
    db.run(
        "INSERT INTO job_run (owner_id, name, last_started_at) VALUES (:owner_id, :name, :now)
         ON CONFLICT (owner_id, name) DO UPDATE SET last_started_at = excluded.last_started_at",
        json!({ "name": name, "now": now }),
    )
    .map(drop)
}

pub(crate) fn save_success(db: &OwnerDb, name: &str, now: Timestamp) -> Result<()> {
    db.run(
        "UPDATE job_run SET last_finished_at = :now, last_error = NULL
         WHERE owner_id = :owner_id AND name = :name",
        json!({ "name": name, "now": now }),
    )
    .map(drop)
}

/// Makes the row if the job failed before it ever began. Then there is no start to write down.
pub(crate) fn save_problem(db: &OwnerDb, name: &str, words: &str) -> Result<()> {
    db.run(
        "INSERT INTO job_run (owner_id, name, last_error)
         VALUES (:owner_id, :name, :words)
         ON CONFLICT (owner_id, name) DO UPDATE SET last_error = excluded.last_error",
        json!({ "name": name, "words": words }),
    )
    .map(drop)
}

/// The newest end of any job that worked.
pub fn read_last_run(db: &OwnerDb) -> Result<Option<Timestamp>> {
    let sql = "SELECT max(last_finished_at) FROM job_run WHERE owner_id = :owner_id";
    Ok(db.get(sql, json!({}))?.flatten())
}

/// A job whose last try failed.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JobProblem {
    name: String,
    /// The words for the student.
    pub message: String,
}

pub fn list_job_problems(db: &OwnerDb) -> Result<Vec<JobProblem>> {
    let sql = "SELECT name, last_error AS message FROM job_run
        WHERE owner_id = :owner_id AND last_error IS NOT NULL ORDER BY name";
    db.all(sql, json!({}))
}
