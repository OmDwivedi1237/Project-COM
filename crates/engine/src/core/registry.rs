//! What the areas add at start. No area is named here.
use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::errors::{AppError, Result};
use super::owner_db::OwnerDb;

type Undo = Box<dyn Fn(&OwnerDb, Value, Timestamp) -> Result<()> + Send + Sync>;

/// One list by name for each kind of entry. The same name again replaces the entry.
#[derive(Default)]
pub struct Registry {
    undos: BTreeMap<&'static str, Undo>,
}

impl Registry {
    pub fn register_undo<T: DeserializeOwned>(
        &mut self,
        kind: &'static str,
        undo: impl Fn(&OwnerDb, T, Timestamp) -> Result<()> + Send + Sync + 'static,
    ) {
        let undo = move |db: &OwnerDb, data: Value, now: Timestamp| {
            // The words of this error can quote the data, so they are not passed on.
            let data = serde_json::from_value(data).map_err(|_| {
                AppError::internal(format!("the data for undoing {kind} doesn't fit"))
            })?;
            undo(db, data, now)
        };
        self.undos.insert(kind, Box::new(undo));
    }

    pub(super) fn run_undo(
        &self,
        kind: &str,
        db: &OwnerDb,
        data: Value,
        now: Timestamp,
    ) -> Result<()> {
        let undo = self.undos.get(kind).ok_or_else(|| {
            AppError::internal(format!("no area has registered how to undo {kind}"))
        })?;
        undo(db, data, now)
    }
}
