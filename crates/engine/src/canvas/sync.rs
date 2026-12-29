//! Reads Canvas each hour, and whenever the student asks. A sync may end at any moment: every step is stored whole, and
//! the next sync goes on from there.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use rules::canvas::sync_timing::{Trouble, is_run_due};
use rules::ids::Id;
use tokio::sync::watch;

use super::canvas_source::{CanvasSource, CourseState, ReadResult};
use super::connect::{find_connection, read_connection};
use super::map_records::CourseInput;
use super::status::record_reminder;
use super::sync_store::{
    Part, Run, find_trouble, finish_run, has_missing_course, list_parts, save_lists, save_part,
    start_run,
};
use crate::app::Engine;
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::jobs::{Job, JobMoment};
use crate::core::owner_db::OwnerDb;
use crate::core::settings::{SYNC_MINUTES, read_setting};

const NAME: &str = "canvas_sync";
const TITLE: &str = "The Canvas sync";

pub struct SyncJob;

#[async_trait]
impl Job for SyncJob {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> &'static str {
        TITLE
    }

    fn is_due(&self, db: &OwnerDb, at: JobMoment) -> Result<bool> {
        if read_connection(db)?.is_none() {
            return Ok(false);
        }
        let is_fresh_start = at.has_woken_up || at.has_just_started;
        let sync_minutes = read_setting(db, &SYNC_MINUTES)?;
        let (last_run_at, trouble) = find_trouble(db, at.now)?;
        let parts = list_parts(db, at.now, is_fresh_start, sync_minutes)?;
        Ok(is_run_due(
            at.last_started_at.max(last_run_at),
            trouble,
            is_fresh_start,
            parts.iter().any(|part| part.is_due),
            sync_minutes,
            at.now,
        ))
    }

    async fn run(&self, engine: &Engine, owner: &Id, at: JobMoment) -> Result<()> {
        match Turn::begin(engine, owner, false) {
            Some(turn) => turn.sync(at.has_woken_up || at.has_just_started).await,
            None => Ok(()),
        }
    }
}

/// Which owners' syncs are under way.
#[derive(Default)]
pub struct Syncs {
    /// `true`: since the sync last looked, somebody has asked it to read everything.
    under_way: Mutex<BTreeMap<Id, bool>>,
    /// Told whenever one begins or ends.
    pub(super) news: watch::Sender<()>,
}

impl Syncs {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<Id, bool>> {
        self.under_way
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn is_under_way(&self, owner: &Id) -> bool {
        self.lock().contains_key(owner)
    }
}

impl Engine {
    /// Reads everything, in the background. If a sync is under way, that one does it.
    pub(super) fn start_sync(&self, owner: &Id) {
        // The tests of other things have no sync that would ask Canvas in between.
        if !self.jobs.has(NAME) {
            return;
        }
        let Some(turn) = Turn::begin(self, owner, true) else {
            return;
        };
        let (engine, owner) = (self.clone(), owner.clone());
        tokio::spawn(async move {
            let (inner, id) = (engine.clone(), owner.clone());
            let run = async move {
                inner
                    .run_now(NAME, &id, inner.now(), turn.sync(false))
                    .await
            };
            engine.watch(NAME, TITLE, &owner, run).await;
        });
    }
}

/// The courses as Canvas has just listed them, by their id in Canvas.
type Courses = BTreeMap<String, CourseInput>;

/// How a sync went that no error has stopped.
enum Ending {
    /// What could not be read, like "Bio: files".
    Finished(Vec<String>),
    /// Another login has taken the place of the one that was asking.
    Replaced,
}

/// The right to sync. There is one for each owner at most, so Canvas never gets two questions at once.
struct Turn {
    engine: Engine,
    owner: Id,
    reads_all: bool,
    is_over: bool,
}

impl Drop for Turn {
    fn drop(&mut self) {
        // After a panic, too.
        if !self.is_over {
            self.engine.syncs.lock().remove(&self.owner);
        }
        self.engine.syncs.news.send_replace(());
    }
}

impl Turn {
    /// `None`: one is under way, and it has got the wish.
    fn begin(engine: &Engine, owner: &Id, reads_all: bool) -> Option<Self> {
        let mut under_way = engine.syncs.lock();
        if let Some(is_asked) = under_way.get_mut(owner) {
            *is_asked |= reads_all;
            return None;
        }
        under_way.insert(owner.clone(), false);
        engine.syncs.news.send_replace(());
        Some(Self {
            engine: engine.clone(),
            owner: owner.clone(),
            reads_all,
            is_over: false,
        })
    }

    /// [Sync now] can be pressed at any moment.
    fn reads_all(&mut self) -> bool {
        if let Some(is_asked) = self.engine.syncs.lock().get_mut(&self.owner) {
            self.reads_all |= std::mem::take(is_asked);
        }
        self.reads_all
    }

    /// `false`: somebody has asked for everything after the last look.
    fn end(&mut self) -> bool {
        let mut under_way = self.engine.syncs.lock();
        if under_way.get(&self.owner) == Some(&true) {
            self.reads_all = false;
            return false;
        }
        under_way.remove(&self.owner);
        self.is_over = true;
        true
    }

    async fn sync(mut self, is_fresh_start: bool) -> Result<()> {
        loop {
            let result = self.sync_once(is_fresh_start).await;
            if matches!(result, Ok(Ending::Replaced)) || !self.end() {
                continue;
            }
            return match result {
                // The state of the connection says it, see `status.rs`.
                Err(error) if error.code != ErrorCode::Internal => Ok(()),
                Err(error) if error.has_own_words() => Err(AppError {
                    message: format!("{TITLE} didn't work. {}", error.message),
                    ..error
                }),
                result => result.map(drop),
            };
        }
    }

    async fn sync_once(&mut self, is_fresh_start: bool) -> Result<Ending> {
        let (engine, owner) = (self.engine.clone(), self.owner.clone());
        let now = engine.now();
        let network = engine.network().clone();
        let start = move |db: &OwnerDb| {
            if let Err(error) = record_reminder(db, &network, now) {
                tracing::warn!(cause = error.describe_cause(), "no reminder was recorded");
            }
            // What a run after waking up couldn't read is still to be read.
            let follows_failure = find_trouble(db, now)?.1 != Trouble::None;
            let run = start_run(db, find_connection(db)?, now)?;
            Ok((run, is_fresh_start || follows_failure))
        };
        let (run, is_fresh_start) = engine.with_db(&owner, start).await?;
        let result = self.read_canvas(&run, is_fresh_start).await;
        let (outcome, problem) = match &result {
            Ok(Ending::Finished(failed)) if failed.is_empty() => ("ok", None),
            Ok(Ending::Finished(failed)) => ("partial", Some(failed.join(", "))),
            Ok(Ending::Replaced) => ("failed", Some("The login was replaced.".to_owned())),
            Err(error) => ("failed", Some(error.message.clone())),
        };
        let now = engine.now();
        let finish = move |db: &OwnerDb| finish_run(db, &run.id, outcome, problem.as_deref(), now);
        engine.with_db(&owner, finish).await?;
        if let Err(error) = &result {
            tracing::warn!(code = ?error.code, cause = error.describe_cause(), "a sync was stopped");
        }
        result
    }

    async fn read_canvas(&mut self, run: &Run, is_fresh_start: bool) -> Result<Ending> {
        let source = self.engine.open_canvas(&self.owner).await?;
        match self.read_lists(&source, run, is_fresh_start).await? {
            Some((courses, parts)) => self.read_parts(&source, run, &courses, parts).await,
            None => Ok(Ending::Replaced),
        }
    }

    /// Who asks, and the courses. `None`: the login was replaced.
    async fn read_lists(
        &self,
        source: &Arc<CanvasSource>,
        run: &Run,
        is_fresh_start: bool,
    ) -> Result<Option<(Courses, Vec<Part>)>> {
        let (engine, owner) = (&self.engine, &self.owner);
        let person = source.who_am_i().await.and_then(|person| {
            if person.external_id == run.canvas_user_id {
                return Ok(());
            }
            let words = "The token belongs to another person in Canvas.";
            Err(AppError::new(ErrorCode::DifferentCanvasUser, words))
        });
        if engine.keep_answer(owner, source, person).await?.is_none() {
            return Ok(None);
        }
        let active = source.list_courses(CourseState::Active).await;
        let Some(active) = engine.keep_answer(owner, source, active).await? else {
            return Ok(None);
        };
        let listed = active.items.clone();
        let is_missing = move |db: &OwnerDb| has_missing_course(db, &listed);
        let completed = if engine.with_db(owner, is_missing).await? {
            // Without this list nothing counts as removed. If Canvas is gone, the next question finds out.
            source.list_courses(CourseState::Completed).await.ok()
        } else {
            None
        };
        let courses = completed.iter().flat_map(|list| &list.items);
        let courses: Courses = courses
            .chain(&active.items)
            .map(|course| (course.external_id.clone(), course.clone()))
            .collect();
        let now = engine.now();
        let save = move |db: &OwnerDb| {
            db.transaction(|| save_lists(db, active, completed, now))?;
            list_parts(db, now, is_fresh_start, read_setting(db, &SYNC_MINUTES)?)
        };
        let parts = engine.with_db_of(owner, source, save).await?;
        Ok(parts.map(|parts| (courses, parts)))
    }

    async fn read_parts(
        &mut self,
        source: &Arc<CanvasSource>,
        run: &Run,
        courses: &Courses,
        mut parts: Vec<Part>,
    ) -> Result<Ending> {
        let (engine, owner) = (self.engine.clone(), self.owner.clone());
        let mut failed = Vec::new();
        loop {
            let reads_all = self.reads_all();
            let Some(next) = parts.iter().position(|part| part.is_due || reads_all) else {
                return Ok(Ending::Finished(failed));
            };
            let part = parts.remove(next);
            let result = match courses.get(&part.external_id) {
                Some(course) => source.read(course, part.first_seen_at, part.kind).await,
                None => {
                    let words = "Canvas didn't list this course.";
                    ReadResult::Failed(AppError::new(ErrorCode::NotFound, words))
                }
            };
            let mut busy = None;
            match &result {
                ReadResult::Failed(error) if error.code == ErrorCode::CanvasBusy => {
                    busy = Some(AppError::new(error.code, &error.message));
                }
                ReadResult::Failed(error) => {
                    let canvas = check_canvas(source, error).await;
                    if engine.keep_answer(&owner, source, canvas).await?.is_none() {
                        return Ok(Ending::Replaced);
                    }
                }
                _ => {}
            }
            let Part {
                course_id,
                short_name,
                kind,
                ..
            } = part.clone();
            let (run_id, source_id) = (run.id.clone(), run.source_id.clone());
            let now = engine.now();
            let save = move |db: &OwnerDb| save_part(db, &run_id, &source_id, &part, result, now);
            let saved = engine.with_db_of(&owner, source, save).await?;
            // Only now, so that a page that is always too much for Canvas isn't the first one of the next run again.
            if let Some(error) = busy {
                engine
                    .keep_answer(&owner, source, Err::<(), _>(error))
                    .await?;
            }
            match saved {
                None => return Ok(Ending::Replaced),
                Some(None) => parts.retain(|part| part.course_id != course_id),
                Some(Some(true)) => {}
                Some(Some(false)) => failed.push(format!("{short_name}: {}", kind.name().1)),
            }
        }
    }
}

/// Is it only this page, or all of Canvas? If Canvas still says who asks, only this page.
async fn check_canvas(source: &CanvasSource, error: &AppError) -> Result<()> {
    match error.code {
        ErrorCode::Offline => source.who_am_i().await.map(drop),
        ErrorCode::LoginRefused | ErrorCode::BlockedBySchool => {
            Err(AppError::new(error.code, &error.message))
        }
        _ => Ok(()),
    }
}

impl Engine {
    /// `None`: this source isn't the one of the connection any more, so nothing of it may be stored.
    pub(super) async fn with_db_of<T: Send + 'static>(
        &self,
        owner: &Id,
        source: &Arc<CanvasSource>,
        work: impl FnOnce(&OwnerDb) -> Result<T> + Send + 'static,
    ) -> Result<Option<T>> {
        let (engine, id, source) = (self.clone(), owner.clone(), Arc::clone(source));
        // A new login takes the place of the old one while it holds the database. So it can't change in between.
        self.with_db(owner, move |db| {
            if !engine.canvas.is_current(&id, &source) {
                return Ok(None);
            }
            work(db).map(Some)
        })
        .await
    }

    pub(super) async fn keep_answer<T>(
        &self,
        owner: &Id,
        source: &Arc<CanvasSource>,
        answer: Result<T>,
    ) -> Result<Option<T>> {
        let problem = answer.as_ref().err().map(|error| error.code);
        let is_current = self.save_canvas_answer(owner, source, problem).await?;
        if is_current {
            answer.map(Some)
        } else {
            Ok(None)
        }
    }
}
