use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use jiff::Timestamp;
use rules::ids::Id;
use rusqlite::Connection;

use super::errors::{AppError, ErrorCode, Result};
use super::owner_db::make_id;

/// The number of a file is its place in this list. A file that has been merged is never edited.
pub const MIGRATIONS: [&str; 2] = [
    include_str!("../../migrations/0001-core.sql"),
    include_str!("../../migrations/0002-canvas.sql"),
];

/// One connection behind one lock.
#[derive(Clone)]
pub struct Database(Arc<Mutex<Connection>>);

impl Database {
    /// `copy` is called before a migration changes data that is already there. If it fails, nothing is changed.
    pub fn open(
        file: &Path,
        migrations: &[&str],
        copy: impl FnOnce(&Connection) -> Result<()>,
    ) -> Result<Self> {
        let mut connection = Connection::open(file)?;
        let version = read_version(&connection, migrations.len())?;
        connection.execute_batch(
            "PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;",
        )?;
        if version > 0 && version < migrations.len() {
            copy(&connection)?;
        }
        run_migrations(&mut connection, version, migrations)?;
        Ok(Self(Arc::new(Mutex::new(connection))))
    }

    /// Runs on a blocking thread, so that a long query doesn't stop anything else.
    pub(super) async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Connection) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let database = self.clone();
        run_blocking(move || work(&database.lock())).await
    }

    /// Only on a blocking thread.
    pub(crate) fn lock(&self) -> MutexGuard<'_, Connection> {
        // A panic poisons the lock, but its transaction was rolled back on the way out.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// For the ticker, the only one that looks at all owners.
    pub(super) async fn list_owners(&self) -> Result<Vec<Id>> {
        self.run(|connection| {
            let mut statement = connection.prepare("SELECT id FROM owner ORDER BY rowid")?;
            let ids = statement.query_map([], |row| row.get::<_, String>(0))?;
            ids.map(|id| Ok(Id::new(id?))).collect()
        })
        .await
    }

    /// The first owner. Made at the first start.
    pub fn find_or_make_owner(&self, now: Timestamp) -> Result<Id> {
        let connection = self.lock();
        connection.execute(
            "INSERT INTO owner (id, label, created_at)
             SELECT ?1, 'Me', ?2 WHERE NOT EXISTS (SELECT 1 FROM owner)",
            (make_id().as_str(), now.to_string()),
        )?;
        let id: String =
            connection.query_row("SELECT id FROM owner ORDER BY rowid LIMIT 1", [], |row| {
                row.get(0)
            })?;
        Ok(Id::new(id))
    }
}

/// On a thread for things that take a moment, with the log of the caller. A panic in it goes on in the caller.
pub(crate) async fn run_blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    let log = tracing::dispatcher::get_default(Clone::clone);
    let work = move || tracing::dispatcher::with_default(&log, work);
    match tokio::task::spawn_blocking(work).await {
        Ok(result) => result,
        Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
        Err(error) => Err(AppError::internal(error)),
    }
}

/// How many migrations the file already has. Asked before anything in it is changed.
fn read_version(connection: &Connection, known: usize) -> Result<usize> {
    let version: u32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let version = version as usize;
    if version > known {
        let mut error = AppError::new(
            ErrorCode::Internal,
            "Your data was saved by a newer version of this app. Install the newest version, then start it again.",
        );
        error.context.push(("data_version", version.to_string()));
        error.context.push(("known_version", known.to_string()));
        return Err(error);
    }
    Ok(version)
}

/// Each file in a transaction of its own, together with its number.
fn run_migrations(connection: &mut Connection, done: usize, migrations: &[&str]) -> Result<()> {
    for (sql, number) in migrations.iter().zip(1_u32..).skip(done) {
        let transaction = connection.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", number)?;
        transaction.commit()?;
    }
    Ok(())
}
