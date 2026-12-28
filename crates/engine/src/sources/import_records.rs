//! The one way for data from outside into the database, from any source. It writes `source_record` and
//! `record_change` only.
use std::collections::BTreeMap;
use std::fmt;

use jiff::Timestamp;
use rules::ids::Id;
use rules::sources::compare_records::{KnownRecord, compare_records, list_fields};
use rules::sources::records::{Payload, RecordInput, RecordKind};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::core::errors::{AppError, Result};
use crate::core::owner_db::{Json, OwnerDb, make_id};

pub struct Batch {
    pub source_id: Id,
    pub course_id: Option<Id>,
    pub kind: RecordKind,
    pub records: Vec<RecordInput>,
    /// Only then a missing item may be marked as removed.
    pub is_complete: bool,
    pub run_id: Option<Id>,
}

#[derive(Debug, Default, PartialEq)]
pub struct ImportSummary {
    pub added: usize,
    /// Items, not fields.
    pub changed: usize,
    pub removed: usize,
    pub returned: usize,
    pub changes: Vec<RecordChange>,
}

#[derive(Clone, PartialEq)]
pub struct RecordChange {
    pub record_id: Id,
    pub change: ChangeKind,
    /// Only for `Changed`, like the two values.
    pub field: Option<String>,
    pub old_value: Option<Value>,
    pub new_value: Option<Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Added,
    Changed,
    Removed,
    Returned,
}

/// Without the two values, which can be a text or a score.
impl fmt::Debug for RecordChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (change, field) = (self.change, &self.field);
        write!(f, "{change:?} {field:?} of {:?}", self.record_id)
    }
}

impl RecordChange {
    fn new(record_id: &Id, change: ChangeKind) -> Self {
        Self {
            record_id: record_id.clone(),
            change,
            field: None,
            old_value: None,
            new_value: None,
        }
    }
}

#[derive(Deserialize)]
struct Row {
    id: Id,
    external_id: String,
    title: String,
    web_url: Option<String>,
    due_at: Option<Timestamp>,
    payload: Json<Payload>,
    is_removed: bool,
}

pub fn import_records(db: &OwnerDb, mut batch: Batch, now: Timestamp) -> Result<ImportSummary> {
    if batch
        .records
        .iter()
        .any(|record| record.payload.kind() != batch.kind)
    {
        return Err(AppError::internal("a record of another kind in the batch"));
    }
    // A list that moves while its pages are read can name an item twice. The later one is newer.
    let mut records = std::mem::take(&mut batch.records)
        .into_iter()
        .map(|record| (record.external_id.clone(), record))
        .collect::<BTreeMap<_, _>>();
    db.transaction(|| {
        let known = list_known(db, &batch, records.keys().collect())?;
        for known in &known {
            if let Some(record) = records.get_mut(&known.record.external_id) {
                record.payload.keep_text(&known.record.payload);
            }
        }
        let records: Vec<_> = records.into_values().collect();
        let found =
            compare_records(&known, &records, batch.is_complete).map_err(AppError::internal)?;

        let mut ids: BTreeMap<&str, Id> = known
            .iter()
            .map(|known| (known.record.external_id.as_str(), known.id.clone()))
            .collect();
        for record in &records {
            let id = ids.entry(&record.external_id).or_insert_with(make_id);
            save_record(db, &batch, id, record, now)?;
        }

        let mut summary = ImportSummary {
            added: found.added.len(),
            removed: found.removed.len(),
            returned: found.returned.len(),
            ..ImportSummary::default()
        };
        for record in found.added {
            let id = &ids[record.external_id.as_str()];
            summary
                .changes
                .push(RecordChange::new(id, ChangeKind::Added));
        }
        for known in found.returned {
            let change = RecordChange::new(&known.id, ChangeKind::Returned);
            summary.changes.push(change);
        }
        let mut last_changed = None;
        for field in found.changed {
            // The fields of one item come one after the other.
            summary.changed += usize::from(last_changed.replace(&field.known.id) != Some(&field.known.id));
            summary.changes.push(RecordChange {
                field: Some(field.field),
                old_value: field.old,
                new_value: field.new,
                ..RecordChange::new(&field.known.id, ChangeKind::Changed)
            });
        }
        for known in found.removed {
            let sql = "UPDATE source_record SET removed_at = :now WHERE owner_id = :owner_id AND id = :id";
            db.run(sql, json!({ "id": known.id, "now": now }))?;
            let change = RecordChange::new(&known.id, ChangeKind::Removed);
            summary.changes.push(change);
        }
        for change in &summary.changes {
            save_change(db, change, batch.run_id.as_ref(), now)?;
        }
        Ok(summary)
    })
}

/// What this course has, and what comes in now but was in another course until today.
fn list_known(db: &OwnerDb, batch: &Batch, incoming: Vec<&String>) -> Result<Vec<KnownRecord>> {
    let rows: Vec<Row> = db.all(
        "SELECT id, external_id, title, web_url, due_at, payload, removed_at IS NOT NULL AS is_removed
         FROM source_record
         WHERE owner_id = :owner_id AND source_id = :source_id AND kind = :kind
           AND (course_id IS :course_id OR external_id IN (SELECT value FROM json_each(:incoming)))",
        json!({
            "source_id": batch.source_id,
            "kind": batch.kind,
            "course_id": batch.course_id,
            "incoming": Json(incoming),
        }),
    )?;
    let known = rows.into_iter().map(|row| KnownRecord {
        id: row.id,
        is_removed: row.is_removed,
        record: RecordInput {
            external_id: row.external_id,
            title: row.title,
            web_url: row.web_url,
            due_at: row.due_at,
            payload: row.payload.0,
        },
    });
    Ok(known.collect())
}

fn save_record(
    db: &OwnerDb,
    batch: &Batch,
    id: &Id,
    record: &RecordInput,
    now: Timestamp,
) -> Result<()> {
    db.run(
        "INSERT INTO source_record (owner_id, id, source_id, course_id, kind, external_id, title, web_url, due_at,
           payload, content_hash, first_seen_at, last_seen_at)
         VALUES (:owner_id, :id, :source_id, :course_id, :kind, :external_id, :title, :web_url, :due_at,
           :payload, :content_hash, :now, :now)
         ON CONFLICT (owner_id, source_id, kind, external_id) DO UPDATE SET
           course_id = excluded.course_id, title = excluded.title, web_url = excluded.web_url,
           due_at = excluded.due_at, payload = excluded.payload, content_hash = excluded.content_hash,
           last_seen_at = excluded.last_seen_at, removed_at = NULL",
        json!({
            "id": id,
            "source_id": batch.source_id,
            "course_id": batch.course_id,
            "kind": batch.kind,
            "external_id": record.external_id,
            "title": record.title,
            "web_url": record.web_url,
            "due_at": record.due_at,
            "payload": Json(&record.payload),
            "content_hash": hash_content(record)?,
            "now": now,
        }),
    )
    .map(drop)
}

/// Of the fields that are filled, so that a new, empty field in a later version changes no hash.
fn hash_content(record: &RecordInput) -> Result<String> {
    let fields = list_fields(record).map_err(AppError::internal)?;
    let text = serde_json::to_vec(&fields).map_err(AppError::internal)?;
    let hash = Sha256::digest(&text);
    Ok(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn save_change(
    db: &OwnerDb,
    change: &RecordChange,
    run_id: Option<&Id>,
    now: Timestamp,
) -> Result<()> {
    db.run(
        "INSERT INTO record_change (owner_id, id, record_id, run_id, change, field, old_value, new_value, seen_at)
         VALUES (:owner_id, :id, :record_id, :run_id, :change, :field, :old_value, :new_value, :now)",
        json!({
            "id": make_id(),
            "record_id": change.record_id,
            "run_id": run_id,
            "change": change.change,
            "field": change.field,
            "old_value": change.old_value.as_ref().map(Json),
            "new_value": change.new_value.as_ref().map(Json),
            "now": now,
        }),
    )
    .map(drop)
}
