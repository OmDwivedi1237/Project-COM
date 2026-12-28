use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use jiff::Timestamp;
use rusqlite::Connection;

use super::errors::{AppError, Result};

const MIGRATIONS: [&str; 1] = [include_str!("../../migrations/0001-core.sql")];

/// One connection behind one lock.
// shortcut: no owner rule, WAL or refusal of a newer database yet, 01a Task 4 replaces this with `with_db`
#[derive(Clone)]
pub struct Database(Arc<Mutex<Connection>>);

impl Database {
    pub fn open(file: &Path) -> Result<Self> {
        let mut connection = Connection::open(file)?;
        run_migrations(&mut connection)?;
        connection.execute(
            "INSERT INTO owner (id, label, created_at)
             SELECT ?1, 'Me', ?2 WHERE NOT EXISTS (SELECT 1 FROM owner)",
            (
                uuid::Uuid::new_v4().to_string(),
                format_moment(Timestamp::now()),
            ),
        )?;
        Ok(Self(Arc::new(Mutex::new(connection))))
    }

    /// Runs on a blocking thread, so that a long query doesn't stop anything else.
    pub async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let connection = Arc::clone(&self.0);
        let task = tokio::task::spawn_blocking(move || {
            // A panic poisons the lock, but its transaction was rolled back on the way out.
            work(&mut connection.lock().unwrap_or_else(PoisonError::into_inner))
        });
        match task.await {
            Ok(result) => result,
            Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
            Err(error) => Err(AppError::internal(error)),
        }
    }
}

fn run_migrations(connection: &mut Connection) -> Result<()> {
    let done: u32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    for (number, sql) in (1..)
        .zip(MIGRATIONS)
        .skip_while(|(number, _)| *number <= done)
    {
        let transaction = connection.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", number)?;
        transaction.commit()?;
    }
    Ok(())
}

/// UTC text in whole seconds: `2026-10-06T03:59:00Z`.
pub fn format_moment(moment: Timestamp) -> String {
    moment.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}
