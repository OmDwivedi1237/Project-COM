//! Stored files, backups and everything else that tests put on the disk or look for there.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use rusqlite::Connection;
use rusqlite::types::Value;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::make_test_app::RunningApp;

pub fn hash(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// As a later section stores a download. Gives back where it is below a `files` folder.
pub async fn plant_file(app: &RunningApp, owner: &str, name: &str, bytes: &[u8]) -> String {
    let sha256 = hash(bytes);
    let row =
        json!({ "sha256": sha256, "size": bytes.len(), "name": name, "now": app.engine.now() });
    let sql = "INSERT INTO stored_file (owner_id, sha256, size_bytes, media_type, original_name, created_at)
        VALUES (:owner_id, :sha256, :size, 'text/plain', :name, :now)";
    app.db(owner, move |db| db.run(sql, row)).await;
    let place = format!("{}/{}/{sha256}", app.owner(owner).as_str(), &sha256[..2]);
    write(&app.home().join("data/files").join(&place), bytes);
    place
}

pub fn write(file: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(file.parent().expect("a folder")).expect("the folder can be made");
    std::fs::write(file, bytes).expect("the file can be written");
}

/// Every file below a folder, by its path with `/`. Links are named and not followed.
pub fn read_tree(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(folder) else {
        return found;
    };
    for entry in entries {
        let entry = entry.expect("an entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        let kind = entry.file_type().expect("a kind");
        if kind.is_symlink() {
            found.insert(format!("{name} (link)"), Vec::new());
        } else if kind.is_dir() {
            let inside = read_tree(&entry.path());
            found.extend(
                inside
                    .into_iter()
                    .map(|(path, bytes)| (format!("{name}/{path}"), bytes)),
            );
        } else {
            found.insert(name, std::fs::read(entry.path()).expect("a readable file"));
        }
    }
    found
}

/// The names of what is directly in a folder.
pub fn list_names(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder).into_iter().flatten();
    let mut names: Vec<_> = entries
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// The rows of every table of a database, by the name of the table.
pub fn read_tables(database: &Path) -> BTreeMap<String, Vec<Vec<Value>>> {
    let raw = Connection::open(database).expect("a database");
    let mut names = raw
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .expect("a list of tables");
    let names = names
        .query_map([], |row| row.get::<_, String>(0))
        .expect("names");
    let read = |name: &String| {
        let mut rows = raw
            .prepare(&format!("SELECT * FROM \"{name}\""))
            .expect("a table");
        let columns = rows.column_count();
        let rows = rows.query_map([], |row| (0..columns).map(|index| row.get(index)).collect());
        let mut rows: Vec<Vec<Value>> =
            rows.expect("rows").map(|row| row.expect("a row")).collect();
        rows.sort_by_key(|row| format!("{row:?}"));
        rows
    };
    names
        .map(|name| name.expect("a name"))
        .map(|name| (name.clone(), read(&name)))
        .collect()
}

/// A junction, which every program on this PC may make without asking.
pub fn link_folder(link: &Path, target: &Path) {
    // cmd takes a `/` for an option.
    let link: PathBuf = link.components().collect();
    let mut command = Command::new("cmd");
    command.args(["/C", "mklink", "/J"]).arg(&link).arg(target);
    let made = command.output().expect("cmd");
    assert!(made.status.success(), "no junction at {}", link.display());
}
