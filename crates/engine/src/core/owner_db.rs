//! The one way to the database, and the rule that every statement names its owner.
use std::cell::Cell;

use rules::ids::Id;
use rusqlite::types::Value as SqlValue;
use rusqlite::{CachedStatement, Connection};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use super::database::run_blocking;
use super::errors::{AppError, Result};
use super::platform::Platform;
use super::registry::Registry;
use crate::app::Engine;

/// `json!({ "id": id })` gives the value for `:id`.
pub type Params = Value;

/// What the areas reach besides the data. There is no other global state.
pub struct Services {
    pub registry: Registry,
    pub platform: Platform,
}

pub fn make_id() -> Id {
    Id::new(uuid::Uuid::new_v4().to_string())
}

impl Engine {
    /// Holds the lock of the database until `work` returns. So nothing in it waits for a network or a person.
    pub async fn with_db<T: Send + 'static>(
        &self,
        owner: &Id,
        work: impl FnOnce(&OwnerDb) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let (engine, owner) = (self.clone(), owner.clone());
        run_blocking(move || engine.with_db_here(&owner, work)).await
    }

    /// The same for code that is on a blocking thread already.
    pub(crate) fn with_db_here<T>(
        &self,
        owner: &Id,
        work: impl FnOnce(&OwnerDb) -> Result<T>,
    ) -> Result<T> {
        work(&OwnerDb {
            connection: &self.database.lock(),
            owner,
            services: &self.services,
            transaction: Cell::new(TransactionState::None),
        })
    }
}

/// The held connection of one call. It never locks again, and it can't be kept across an `await`.
pub struct OwnerDb<'a> {
    connection: &'a Connection,
    owner: &'a Id,
    services: &'a Services,
    transaction: Cell<TransactionState>,
}

#[derive(Clone, Copy, PartialEq)]
enum TransactionState {
    None,
    Open,
    /// An inner one failed, so the outermost one may not commit.
    Failed,
}

/// `:owner_id` is always bound. SQL that forgets it fails, and so does a parameter without a value.
impl OwnerDb<'_> {
    /// A row becomes a struct by the names of its columns, or one value if there is only one column.
    pub fn all<T: DeserializeOwned>(&self, sql: &str, params: Params) -> Result<Vec<T>> {
        let mut statement = self.prepare(sql, params)?;
        let rows = serde_rusqlite::from_rows(statement.raw_query());
        rows.map(|row| row.map_err(hide_content)).collect()
    }

    /// The first row.
    pub fn get<T: DeserializeOwned>(&self, sql: &str, params: Params) -> Result<Option<T>> {
        let mut statement = self.prepare(sql, params)?;
        let mut rows = serde_rusqlite::from_rows(statement.raw_query());
        rows.next().transpose().map_err(hide_content)
    }

    /// Gives back how many rows were changed.
    pub fn run(&self, sql: &str, params: Params) -> Result<usize> {
        Ok(self.prepare(sql, params)?.raw_execute()?)
    }

    /// Everything in `work`, or nothing. An inner transaction joins the outer one, and if it fails, both are undone.
    pub fn transaction<T>(&self, work: impl FnOnce() -> Result<T>) -> Result<T> {
        if self.is_in_transaction() {
            return work().inspect_err(|_| self.transaction.set(TransactionState::Failed));
        }
        // Rolled back when it is dropped without a commit: by an error, and by a panic.
        let transaction = self.connection.unchecked_transaction()?;
        self.transaction.set(TransactionState::Open);
        let result = work();
        let state = self.transaction.replace(TransactionState::None);
        let value = result?;
        if state == TransactionState::Failed {
            return Err(AppError::internal(
                "an inner transaction failed, so the outer one was rolled back",
            ));
        }
        transaction.commit()?;
        Ok(value)
    }

    pub(crate) fn is_in_transaction(&self) -> bool {
        self.transaction.get() != TransactionState::None
    }

    /// For what is kept outside the database, like secrets and files.
    pub(crate) fn owner(&self) -> &Id {
        self.owner
    }

    pub fn services(&self) -> &Services {
        self.services
    }

    fn prepare(&self, sql: &str, params: Params) -> Result<CachedStatement<'_>> {
        let Value::Object(mut params) = params else {
            return Err(AppError::internal("the values for the SQL have no names"));
        };
        // SQLite ends a transaction by itself when the disk is full. What came after would be kept one by one.
        if self.is_in_transaction() && self.connection.is_autocommit() {
            return Err(AppError::internal(
                "the transaction was already ended by an error",
            ));
        }
        let owner = Value::from(self.owner.as_str());
        if params.insert("owner_id".to_owned(), owner).is_some() {
            return Err(AppError::internal("only OwnerDb may say who the owner is"));
        }
        let mut statement = self.connection.prepare_cached(sql)?;
        let given = params.len();
        for (name, value) in params {
            statement.raw_bind_parameter(format!(":{name}").as_str(), to_sql_value(value)?)?;
        }
        // SQLite itself would take NULL for a parameter without a value.
        if statement.parameter_count() != given {
            return Err(AppError::internal("a parameter in the SQL has no value"));
        }
        Ok(statement)
    }
}

fn to_sql_value(value: Value) -> Result<SqlValue> {
    match value {
        Value::Null => Ok(SqlValue::Null),
        Value::Bool(is_true) => Ok(SqlValue::Integer(is_true.into())),
        Value::String(text) => Ok(SqlValue::Text(text)),
        Value::Number(number) => match (number.as_i64(), number.as_f64()) {
            (Some(whole), _) => Ok(SqlValue::Integer(whole)),
            (None, Some(real)) if number.is_f64() => Ok(SqlValue::Real(real)),
            _ => Err(AppError::internal("a number is too large for the database")),
        },
        Value::Array(_) | Value::Object(_) => {
            Err(AppError::internal("a list or an object needs Json<T>"))
        }
    }
}

/// The words of a reading error can quote what stands in the row, and that never goes to the log.
fn hide_content(error: serde_rusqlite::Error) -> AppError {
    match error {
        serde_rusqlite::Error::Rusqlite(error) => error.into(),
        serde_rusqlite::Error::Deserialization { column, .. } => AppError::internal(format!(
            "a row doesn't fit its type, column: {}",
            column.as_deref().unwrap_or("unknown")
        )),
        error => AppError::internal(error),
    }
}

/// A column with JSON text. Also a value for one.
#[derive(Debug, Clone, PartialEq)]
pub struct Json<T>(pub T);

impl<T: Serialize> Serialize for Json<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let text = serde_json::to_string(&self.0).map_err(serde::ser::Error::custom)?;
        serializer.serialize_str(&text)
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for Json<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let value = serde_json::from_str(&text).map_err(serde::de::Error::custom)?;
        Ok(Self(value))
    }
}
