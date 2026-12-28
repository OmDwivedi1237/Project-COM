//! A backup comes from outside, and its database becomes the one of the app. So it may hold nothing that the app didn't
//! make: a trigger would run with the next change, and a table can have a name that leads out of a folder.
use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use crate::core::database::{Database, MIGRATIONS};
use crate::core::errors::Result;

/// Kind, name, table and SQL of everything in a database, in a fixed order.
type Schema = Vec<[String; 4]>;

/// SQLite makes these for itself. Compared whole, because in a forged database anything can have such a name.
const STATISTICS: [[&str; 4]; 2] = [
    [
        "table",
        "sqlite_stat1",
        "sqlite_stat1",
        "CREATE TABLE sqlite_stat1(tbl,idx,stat)",
    ],
    [
        "table",
        "sqlite_stat4",
        "sqlite_stat4",
        "CREATE TABLE sqlite_stat4(tbl,idx,neq,nlt,ndlt,sample)",
    ],
];

/// Whether the tables, indexes, triggers and views are those that the first `version` migrations make. SQLite also reads
/// a log beside the database, so this is only for one that is alone in its folder.
pub fn has_our_schema(database: &Path, version: usize) -> Result<bool> {
    let ours = MIGRATIONS.get(..version).unwrap_or(&MIGRATIONS);
    let ours = Database::open(Path::new(":memory:"), ours, |_| Ok(()))?;
    let theirs = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    Ok(read_schema(&theirs)? == read_schema(&ours.lock())?)
}

fn read_schema(connection: &Connection) -> Result<Schema> {
    let sql =
        "SELECT type, name, tbl_name, coalesce(sql, '') FROM sqlite_master ORDER BY type, name";
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map([], |row| {
        let sql: String = row.get(3)?;
        // Git can give a migration other line ends on another PC.
        let sql = sql.split_whitespace().collect::<Vec<_>>().join(" ");
        Ok([row.get(0)?, row.get(1)?, row.get(2)?, sql])
    })?;
    let mut schema = rows.collect::<rusqlite::Result<Schema>>()?;
    schema.retain(|part| !STATISTICS.iter().any(|statistics| part == statistics));
    Ok(schema)
}
