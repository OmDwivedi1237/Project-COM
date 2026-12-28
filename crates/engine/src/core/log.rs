//! The only place that sets up logs. JSON lines, one file a day, through one writer that scrubs.
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use jiff::civil::Date;
use jiff::{Timestamp, ToSpan, tz::TimeZone};
use tracing::Subscriber;
use tracing_subscriber::fmt::MakeWriter;

use super::errors::{AppError, Result};
use super::secret::scrub;

const DAYS_KEPT: i32 = 14;

/// From here on everything that is logged goes to `logs\`, and so does a panic.
pub fn start_log(home: &Path) -> Result<()> {
    let folder = home.join("logs");
    std::fs::create_dir_all(&folder)?;
    let file = DailyFile::new(&folder);
    // Tried now, because later there is nobody to tell.
    file.write(find_today(), b"")?;
    tracing::subscriber::set_global_default(make_log(file)).map_err(AppError::internal)?;
    log_panics();
    Ok(())
}

pub fn make_log(file: DailyFile) -> impl Subscriber + Send + Sync {
    tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_current_span(false)
        .with_span_list(false)
        .with_max_level(tracing::Level::INFO)
        .with_writer(file)
        .finish()
}

/// Instead of Rust's own hook, which would print the text as it is, with its secrets.
pub fn log_panics() {
    std::panic::set_hook(Box::new(|panic| {
        let cause = panic.payload_as_str().unwrap_or("no words");
        let place = panic.location().map(ToString::to_string);
        tracing::error!(cause, place, "panic");
    }));
}

/// For an error while the log itself may not be there. Gives back where it is written.
pub fn save_start_error(home: &Path, error: &AppError) -> io::Result<PathBuf> {
    let folder = home.join("logs");
    std::fs::create_dir_all(&folder)?;
    let file = folder.join("startup-error.log");
    let text = format!("{} {error}\n{}\n", Timestamp::now(), error.describe_cause());
    std::fs::write(&file, scrub(&text))?;
    Ok(file)
}

fn find_today() -> Date {
    Timestamp::now().to_zoned(TimeZone::UTC).date()
}

/// `<date>.log`, by the days of UTC, like the times in the lines.
pub struct DailyFile {
    folder: PathBuf,
    open: Mutex<Option<(Date, File)>>,
}

impl DailyFile {
    pub fn new(folder: &Path) -> Self {
        Self {
            folder: folder.to_owned(),
            open: Mutex::new(None),
        }
    }

    pub fn write(&self, today: Date, line: &[u8]) -> io::Result<()> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((day, file)) = open.as_mut()
            && *day == today
        {
            return file.write_all(line);
        }
        let path = self.folder.join(format!("{today}.log"));
        let mut file = OpenOptions::new().create(true).append(true).open(path)?;
        file.write_all(line)?;
        *open = Some((today, file));
        self.delete_old_files(today)
    }

    fn delete_old_files(&self, today: Date) -> io::Result<()> {
        let oldest_kept = today.saturating_sub((DAYS_KEPT - 1).days());
        for entry in std::fs::read_dir(&self.folder)? {
            let path = entry?.path();
            let day = path
                .file_name()
                .and_then(|name| name.to_str()?.strip_suffix(".log")?.parse::<Date>().ok());
            if day.is_some_and(|day| day < oldest_kept) {
                // If it is open in another program, the next day tries again.
                let _ = std::fs::remove_file(path);
            }
        }
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for DailyFile {
    type Writer = ScrubbingWriter<'a>;

    fn make_writer(&'a self) -> Self::Writer {
        ScrubbingWriter(self)
    }
}

/// Gets each line in one piece, so a secret is never cut in two.
pub struct ScrubbingWriter<'a>(&'a DailyFile);

impl Write for ScrubbingWriter<'_> {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        let text = scrub(&String::from_utf8_lossy(line));
        self.0.write(find_today(), text.as_bytes())?;
        Ok(line.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
