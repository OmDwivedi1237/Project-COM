use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Error, Value};

use super::records::RecordInput;
use crate::ids::Id;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Added,
    Changed,
    Removed,
    Returned,
}

/// One that is stored already.
#[derive(Debug, Clone, PartialEq)]
pub struct KnownRecord {
    pub id: Id,
    pub is_removed: bool,
    pub record: RecordInput,
}

#[derive(Debug, Default, PartialEq)]
pub struct Comparison<'a> {
    pub added: Vec<&'a RecordInput>,
    pub changed: Vec<ChangedField<'a>>,
    /// Not in a complete list any more. Always empty if the list is not complete.
    pub removed: Vec<&'a KnownRecord>,
    /// Was removed, and is there again.
    pub returned: Vec<&'a KnownRecord>,
}

#[derive(PartialEq)]
pub struct ChangedField<'a> {
    pub known: &'a KnownRecord,
    /// `due_at`, `points_possible`, `submission.score`.
    pub field: String,
    /// `None`: the source didn't say.
    pub old: Option<Value>,
    pub new: Option<Value>,
}

/// Without the two values, which can be a text or a score.
impl fmt::Debug for ChangedField<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} of {:?}", self.field, self.known.id)
    }
}

/// Everything of one kind from one source. `incoming` names each `external_id` once.
pub fn compare_records<'a>(
    previous: &'a [KnownRecord],
    incoming: &'a [RecordInput],
    is_complete: bool,
) -> Result<Comparison<'a>, Error> {
    let mut missing: BTreeMap<&str, &KnownRecord> = previous
        .iter()
        .map(|known| (known.record.external_id.as_str(), known))
        .collect();
    let mut result = Comparison::default();
    for record in incoming {
        let Some(known) = missing.remove(record.external_id.as_str()) else {
            result.added.push(record);
            continue;
        };
        if known.is_removed {
            result.returned.push(known);
        }
        if known.record != *record {
            result.changed.extend(compare_fields(known, record)?);
        }
    }
    if is_complete {
        let missing = missing.into_values();
        result.removed = missing.filter(|known| !known.is_removed).collect();
    }
    Ok(result)
}

fn compare_fields<'a>(
    known: &'a KnownRecord,
    record: &RecordInput,
) -> Result<Vec<ChangedField<'a>>, Error> {
    let mut old = list_fields(&known.record)?;
    let mut changed = Vec::new();
    let mut add = |field, old: Option<Value>, new: Option<Value>| {
        if old != new {
            let field = ChangedField {
                known,
                field,
                old,
                new,
            };
            changed.push(field);
        }
    };
    for (field, new) in list_fields(record)? {
        let old = old.remove(&field);
        add(field, old, Some(new));
    }
    for (field, old) in old {
        add(field, Some(old), None);
    }
    Ok(changed)
}

/// Every field that the source fills, by its name. A field that an older version didn't know is simply not in it.
pub fn list_fields(record: &RecordInput) -> Result<BTreeMap<String, Value>, Error> {
    let mut fields = BTreeMap::new();
    let mut open = vec![(String::new(), serde_json::to_value(record)?)];
    while let Some((name, value)) = open.pop() {
        match value {
            Value::Null => {}
            Value::Object(inside) => open.extend(inside.into_iter().map(|(key, value)| {
                // The payload is a part of the record, so its fields have no name in front.
                let is_top = name.is_empty() || name == "payload";
                let key = if is_top { key } else { format!("{name}.{key}") };
                (key, value)
            })),
            value => {
                fields.insert(name, value);
            }
        }
    }
    Ok(fields)
}
