//! Everything of one owner in a form that other programs read: a JSON file for each table, and the stored files.
use std::fmt::Write;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use rules::ids::Id;
use rusqlite::Connection;
use rusqlite::types::ValueRef;
use serde::Serialize;
use serde_json::{Map, Value, json};
use ts_rs::TS;

use super::backup::{FILES, explain};
use super::files::{LONGEST_WAIT, MANIFEST, build_folder, copy_checked, remove, write_whole};
use super::stops::pass_step;
use crate::app::Engine;
use crate::core::errors::{AppError, Result};
use crate::core::file_store::StoredFile;

/// In the data folder.
pub const EXPORTS: &str = "exports";
const FORMAT_VERSION: u32 = 1;
/// Explorer reads these by itself when their folder opens, and can follow them to another computer.
const READ_BY_EXPLORER: [&str; 12] = [
    "ini",
    "lnk",
    "url",
    "website",
    "pif",
    "scf",
    "library-ms",
    "searchconnector-ms",
    "search-ms",
    "theme",
    "themepack",
    "deskthemepack",
];
/// Of a file name, in characters. Windows allows 255.
const LONGEST_NAME: usize = 120;
/// Longer than any real ending, with its dot.
const LONGEST_ENDING: usize = 12;

/// In the data folder too. Beside the exports, and no export: the student may work in these copies.
pub(crate) fn copies_folder() -> PathBuf {
    [EXPORTS, FILES].iter().collect()
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Export {
    folder: String,
    /// Stored files that are not in it: they are gone, were changed, or can't be marked.
    missing_files: u32,
}

/// One line of the manifest.
#[derive(Serialize)]
struct ExportedFile {
    name: String,
    original_name: String,
    sha256: String,
}

impl Engine {
    pub async fn export(&self, owner: &Id) -> Result<Export> {
        let owner = owner.clone();
        self.work_alone(false, move |engine| {
            let root = engine.home.join(EXPORTS);
            engine
                .write_export(&owner, engine.now())
                .map_err(|error| explain(error, "The export didn't work.", &root))
        })
        .await
    }

    fn write_export(&self, owner: &Id, now: Timestamp) -> Result<Export> {
        let home = &*self.home;
        let (folder, missing_files) = build_folder(home, EXPORTS, now, |partial| {
            pass_step(home, "partial folder");
            // One lock for all tables, so that they fit together. Copying the files doesn't need it.
            let stored = write_tables(&self.database.lock(), owner, partial)?;
            pass_step(home, "tables");
            let (files, missing) = self.copy_files(partial, owner, stored)?;
            pass_step(home, "files");
            let manifest = json!({
                "format_version": FORMAT_VERSION,
                "app_version": env!("CARGO_PKG_VERSION"),
                "made_at": now,
                "files": files,
            });
            write_json(&partial.join(MANIFEST), &manifest)?;
            pass_step(home, "manifest");
            Ok(missing)
        })?;
        pass_step(home, "rename");
        Ok(Export {
            folder: folder.display().to_string(),
            missing_files,
        })
    }

    /// Each with the mark of a file from the internet, so that Windows and Office are careful with it.
    fn copy_files(
        &self,
        folder: &Path,
        owner: &Id,
        stored: Vec<(String, String)>,
    ) -> Result<(Vec<ExportedFile>, u32)> {
        let source = self.home.join("data").join(FILES);
        let mut files = Vec::new();
        let mut missing = 0;
        let mut wait = LONGEST_WAIT;
        for (index, (sha256, original_name)) in stored.into_iter().enumerate() {
            // The number keeps two files with the same name apart.
            let name = format!("{:04} {}", index + 1, make_safe_name(&original_name));
            let file = StoredFile {
                owner_id: owner.as_str().to_owned(),
                sha256,
            };
            let target: PathBuf = [FILES, &name].iter().collect();
            let from = (&*source, &*file.path()?);
            if !copy_checked(from, (folder, &target), &file.sha256, &mut wait)? {
                missing += 1;
                continue;
            }
            let target = folder.join(target);
            if let Err(error) = (self.services.platform.mark_from_internet)(&target) {
                let cause = error.describe_cause();
                tracing::warn!(cause, "a file was left out of an export, without its mark");
                remove(&target)?;
                missing += 1;
                continue;
            }
            files.push(ExportedFile {
                name,
                original_name,
                sha256: file.sha256,
            });
        }
        Ok((files, missing))
    }
}

fn write_json(file: &Path, value: &Value) -> Result<()> {
    write_whole(
        file,
        &serde_json::to_vec_pretty(value).map_err(AppError::internal)?,
    )
}

/// `<table>.json`. Gives back the hash and the name of each stored file.
fn write_tables(
    connection: &Connection,
    owner: &Id,
    folder: &Path,
) -> Result<Vec<(String, String)>> {
    // Not the tables of SQLite itself, and not those that only hold an index for a search.
    let sql = "SELECT name FROM pragma_table_list
        WHERE schema = 'main' AND type = 'table' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' ORDER BY name";
    let mut names = connection.prepare(sql)?;
    let names = names.query_map([], |row| row.get::<_, String>(0))?;
    for name in names {
        let name = name?;
        // It becomes the name of a file. `check_backup` lets no other one in, so this only stops a changed database.
        let is_plain = |sign: u8| matches!(sign, b'a'..=b'z' | b'0'..=b'9' | b'_');
        if !name.bytes().all(is_plain) {
            return Err(AppError::internal("a table has an impossible name"));
        }
        let rows = read_rows(connection, &name, owner)?;
        write_json(&folder.join(format!("{name}.json")), &Value::Array(rows))?;
    }
    let sql = "SELECT sha256, original_name FROM stored_file WHERE owner_id = ?1 ORDER BY created_at, sha256";
    let mut stored = connection.prepare(sql)?;
    let stored = stored.query_map([owner.as_str()], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(stored.collect::<rusqlite::Result<_>>()?)
}

/// `table` has only small letters, digits and `_`.
fn read_rows(connection: &Connection, table: &str, owner: &Id) -> Result<Vec<Value>> {
    let owner_column = if table == "owner" { "id" } else { "owner_id" };
    let sql = format!("SELECT * FROM \"{table}\" WHERE {owner_column} = ?1 ORDER BY rowid");
    let mut statement = connection.prepare(&sql).or_else(|_| {
        // A table WITHOUT ROWID has its own order.
        connection.prepare(&sql.replace(" ORDER BY rowid", ""))
    })?;
    let columns: Vec<String> = statement.column_names().map(str::to_owned).collect();
    let rows = statement.query_map([owner.as_str()], |row| {
        let mut object = Map::new();
        for (index, column) in columns.iter().enumerate() {
            object.insert(column.clone(), to_json(row.get_ref(index)?));
        }
        Ok(Value::Object(object))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn to_json(value: ValueRef) -> Value {
    match value {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(number) => number.into(),
        ValueRef::Real(number) => number.into(),
        ValueRef::Text(text) => String::from_utf8_lossy(text).into(),
        ValueRef::Blob(bytes) => bytes
            .iter()
            .fold(String::new(), |mut text, byte| {
                // Writing to a text can't fail.
                let _ = write!(text, "{byte:02x}");
                text
            })
            .into(),
    }
}

/// The name comes from outside, for example from a course. What is left can't leave the folder, shows as it is, and
/// neither Windows nor Explorer does anything with it by itself.
pub(crate) fn make_safe_name(name: &str) -> String {
    let name = clean_name(name);
    let ending = name.rsplit('.').next().unwrap_or_default();
    let is_read = READ_BY_EXPLORER.contains(&ending.to_ascii_lowercase().as_str());
    format!("{name}{}", if is_read { "_" } else { "" })
}

/// Windows takes these for a device, with any ending.
fn is_device(name: &str) -> bool {
    let name = name.split('.').next().unwrap_or_default();
    let name = name.trim_end().to_uppercase();
    let is_port = |kind: &str| {
        let number = name.strip_prefix(kind).unwrap_or_default();
        number.chars().count() == 1 && "0123456789\u{b9}\u{b2}\u{b3}".contains(number)
    };
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&&*name)
        || is_port("COM")
        || is_port("LPT")
}

fn clean_name(name: &str) -> String {
    let is_bad = |sign: char| {
        let turns_text_around = matches!(sign,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
        sign.is_control() || turns_text_around || "<>:\"/\\|?*".contains(sign)
    };
    let name = name.replace(is_bad, "_");
    let name = name.trim_matches(|sign| sign == '.' || sign == ' ');
    if name.is_empty() {
        return "file".to_owned();
    }
    let name = format!("{}{name}", if is_device(name) { "_" } else { "" });
    let count = name.chars().count();
    if count <= LONGEST_NAME {
        return name;
    }
    let ending = name
        .rfind('.')
        .map(|dot| &name[dot..])
        .filter(|ending| ending.chars().count() <= LONGEST_ENDING)
        .unwrap_or_default();
    let kept = LONGEST_NAME - ending.chars().count();
    let start: String = name.chars().take(kept).collect();
    format!("{}{ending}", start.trim_end_matches(['.', ' ']))
}
