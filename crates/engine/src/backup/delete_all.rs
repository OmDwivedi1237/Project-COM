//! "Delete everything": the secrets at once, the rest at the next start, when nothing is open.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use rules::ids::Id;

use super::backup::{
    BACKUPS, DATABASE, SECOND_BACKUPS, delete_files_except, explain, read_manifest, remove_if_empty,
};
use super::export::EXPORTS;
use super::files::{
    is_link, list_folders, list_with_manifest, refuse_links, remove, remove_finished,
    remove_partials,
};
use super::pending::{
    DataFolders, Pending, StartNews, delete_pending, list_old_data, read_pending, write_pending,
};
use super::second_folder::{check_second_folder, is_on_drive};
use super::stops::pass_step;
use crate::app::Engine;
use crate::core::errors::{AppError, ErrorCode, Result};
use crate::core::secret_store::delete_all_secrets;
use crate::core::settings::{SECOND_BACKUP, read_setting};

const WORD: &str = "DELETE";

impl Engine {
    /// Ends with a restart.
    pub async fn delete_everything(
        &self,
        owner: &Id,
        word: &str,
        with_backups: bool,
    ) -> Result<()> {
        if word != WORD {
            return Err(AppError::new(
                ErrorCode::BadRequest,
                "Nothing was deleted. Type the word DELETE in capital letters.",
            ));
        }
        let owner = owner.clone();
        self.work_alone(true, move |engine| {
            let home = &*engine.home;
            let second = engine
                .with_db_here(&owner, |db| read_setting(db, &SECOND_BACKUP))
                .map_err(|error| explain(error, "Nothing was deleted.", home))?;
            let second_folder = second.filter(|_| with_backups).map(|second| second.folder);
            if let Some(folder) = &second_folder {
                check_second_folder(home, folder)
                    .map_err(|error| explain(error, "Nothing was deleted.", folder))?;
            }
            let behind_links = list_behind_links(home, with_backups);
            delete_all_secrets().map_err(|error| {
                let start =
                    "Your courses and files are still there. Some passwords and tokens may be gone.";
                explain(error, start, home)
            })?;
            pass_step(home, "secrets");
            let pending = Pending::Delete {
                with_backups,
                second_folder,
                behind_links,
            };
            write_pending(home, &pending).map_err(|error| {
                let start =
                    "Your courses and files are still there, but the passwords and tokens are gone.";
                explain(error, start, home)
            })
        })
        .await
    }
}

/// Asked before anything is deleted, because the deletion takes some of the links away. The second folder isn't asked:
/// `check_second_folder` refuses a link there, and one that comes later is told by `delete_second_backups`.
fn list_behind_links(home: &Path, with_backups: bool) -> Vec<PathBuf> {
    let backups = with_backups.then_some(BACKUPS);
    ["data", EXPORTS, "logs"]
        .into_iter()
        .chain(backups)
        .map(|name| home.join(name))
        .filter(|root| is_link(root))
        .map(|root| std::fs::read_link(&root).unwrap_or(root))
        .collect()
}

/// Before the log and the data are opened. Does nothing if nobody asked for it.
pub fn finish_deletion(home: &Path) -> Result<StartNews> {
    let Some(Pending::Delete {
        with_backups,
        second_folder,
        behind_links,
    }) = read_pending(home)?
    else {
        return Ok(StartNews::default());
    };
    delete_data(home)?;
    pass_step(home, "data");
    let exports = home.join(EXPORTS);
    delete_finished(&exports)?;
    remove_if_empty(&exports);
    pass_step(home, "exports");
    remove(&home.join("logs"))?;
    pass_step(home, "logs");

    let mut problems = Vec::new();
    if !behind_links.is_empty() {
        let places: Vec<_> = behind_links
            .iter()
            .map(|place| place.display().to_string())
            .collect();
        problems.push(format!(
            "The app deletes nothing behind a link. Look into {}, and delete there what you don't need any more.",
            places.join(" and ")
        ));
    }
    if with_backups {
        delete_backups(&home.join(BACKUPS))?;
        pass_step(home, "backups");
        if let Some(folder) = second_folder {
            problems.extend(
                delete_second_backups(&folder)
                    .err()
                    .map(|error| error.message),
            );
            pass_step(home, "second folder");
        }
    }
    delete_pending(home)?;
    Ok(StartNews {
        is_after_restart: true,
        problem: (!problems.is_empty()).then(|| problems.join(" ")),
    })
}

fn delete_data(home: &Path) -> Result<()> {
    let folders = DataFolders::new(home);
    for folder in [
        &folders.data,
        &folders.new,
        &folders.old,
        &folders.gone,
        &folders.bad,
    ] {
        remove(folder)?;
    }
    for folder in list_old_data(home)? {
        remove(&folder)?;
    }
    Ok(())
}

/// Folders that the app made, and nothing that lies beside them.
fn delete_finished(root: &Path) -> Result<()> {
    remove_partials(root)?;
    for folder in list_with_manifest(root)? {
        remove_finished(&folder)?;
    }
    Ok(())
}

fn delete_backups(root: &Path) -> Result<()> {
    delete_finished(root)?;
    for (_, folder) in list_folders(root)? {
        // One that the student renamed. The manifest goes last, because it is what says that the folder is a backup.
        if read_manifest(&folder).is_ok() {
            remove(&folder.join(DATABASE))?;
            remove(&folder)?;
        }
    }
    delete_files_except(root, &BTreeSet::new())?;
    remove_if_empty(root);
    Ok(())
}

/// The drive can be gone since the student asked. That is told, and the app starts all the same.
fn delete_second_backups(folder: &Path) -> Result<()> {
    let ours = Path::new(SECOND_BACKUPS);
    let result = if is_on_drive(folder) && folder.is_dir() {
        refuse_links(folder, ours).and_then(|()| delete_backups(&folder.join(ours)))
    } else {
        Err(AppError::internal("the second folder isn't there"))
    };
    result.map_err(|error| AppError {
        message: format!(
            "Everything was deleted, except the backups in {}. Delete the folder {SECOND_BACKUPS} there yourself.",
            folder.display()
        ),
        ..error
    })
}
