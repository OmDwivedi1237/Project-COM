//! The entry that starts the app after signing in. Not the plugin of Tauri: that one also undoes, at each start of
//! the app, what the student turned off in the Task Manager, and writes a path with spaces without quotes.
use std::path::Path;

use engine::core::errors::{AppError, Result};
use windows_registry::CURRENT_USER;

use crate::HIDDEN;

const STARTS: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const TASK_MANAGER: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

/// `name` is that of the product: the uninstaller removes the entry by it.
pub fn set_autostart(name: &str, is_on: bool) -> Result<()> {
    let entries = CURRENT_USER.create(STARTS).map_err(AppError::internal)?;
    if is_on {
        let command = make_command(&std::env::current_exe()?);
        entries.set_string(name, command)
    } else if entries.get_value(name).is_ok() {
        entries.remove_value(name)
    } else {
        Ok(())
    }
    .map_err(AppError::internal)
}

pub fn is_autostart_on(name: &str) -> bool {
    let read = |key| CURRENT_USER.open(key).and_then(|key| key.get_value(name));
    // The first byte is odd when the student turned it off there.
    let is_turned_off =
        read(TASK_MANAGER).is_ok_and(|mark| mark.first().is_some_and(|b| b % 2 == 1));
    read(STARTS).is_ok() && !is_turned_off
}

fn make_command(program: &Path) -> String {
    format!("\"{}\" {HIDDEN}", program.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nothing here writes: the entry would start a program on this PC.
    #[test]
    fn the_command_names_the_program_in_quotes_and_opens_no_window() {
        let program = Path::new(r"C:\Made up\Project COM\study-app.exe");
        let command = r#""C:\Made up\Project COM\study-app.exe" --hidden"#;
        assert_eq!(make_command(program), command);
    }

    #[test]
    fn a_name_without_an_entry_is_off() {
        assert!(!is_autostart_on("Project COM (made up, never written)"));
    }
}
