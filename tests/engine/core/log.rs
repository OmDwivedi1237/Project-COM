use std::error::Error;
use std::fmt;
use std::panic::{catch_unwind, set_hook, take_hook};
use std::path::Path;
use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::response::IntoResponse;
use engine::core::errors::{AppError, ErrorCode};
use engine::core::log::{DailyFile, log_panics, make_log, save_start_error};
use engine::core::secret::Secret;
use serde_json::Value;
use support::make_test_app::TestFolder;
use tracing::subscriber::{DefaultGuard, set_default};

/// Everything that this thread logs until it is read.
pub struct ThreadLog {
    folder: TestFolder,
    active: DefaultGuard,
}

impl ThreadLog {
    pub fn start() -> Self {
        // `tracing` remembers for each place in the code whether anybody listens, and asks only the thread that
        // comes by first. So every thread needs a listener, or a test without a log switches a place off for all.
        static EVERY_THREAD: Once = Once::new();
        EVERY_THREAD.call_once(|| tracing_subscriber::fmt().with_writer(std::io::sink).init());

        let folder = TestFolder::new();
        let active = set_default(make_log(DailyFile::new(folder.path())));
        Self { folder, active }
    }

    pub fn read(self) -> String {
        drop(self.active);
        read_folder(self.folder.path())
    }
}

/// Runs `work` with a log of its own, and gives back every line of it.
pub fn read_log_of(work: impl FnOnce()) -> String {
    let log = ThreadLog::start();
    work();
    log.read()
}

fn read_folder(folder: &Path) -> String {
    let files = std::fs::read_dir(folder).unwrap();
    files
        .map(|file| std::fs::read_to_string(file.unwrap().path()).unwrap())
        .collect()
}

#[derive(Debug)]
struct Failure(String, Option<Box<Failure>>);

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for Failure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.1.as_deref().map(|cause| cause as _)
    }
}

#[test]
fn a_line_is_json_with_the_names_and_values_that_were_given() {
    let log = read_log_of(|| {
        tracing::info!(area = "backup", files = 12, "backup finished");
        tracing::debug!("too much detail");
    });
    let line: Value = serde_json::from_str(log.trim()).unwrap();
    assert_eq!(line["level"], "INFO");
    assert_eq!(line["message"], "backup finished");
    assert_eq!(line["area"], "backup");
    assert_eq!(line["files"], 12);
}

#[test]
fn a_secret_is_in_no_line_however_it_got_there() {
    // The base64 forms were made with another program.
    let value = "made~up/token+\"7\"?";
    let base64 = "bWFkZX51cC90b2tlbisiNyI/";
    let base64_for_addresses = "bWFkZX51cC90b2tlbisiNyI_";
    let secret = Secret::new(value);

    let log = read_log_of(|| {
        tracing::info!("the message has {value}");
        tracing::info!(field = value, debug = ?value, "a field");
        tracing::info!(
            address = "https://example.com/?t=made~up%2Ftoken%2B%227%22%3F",
            "encoded"
        );
        tracing::info!(
            address = "https://example.com/?t=made%7Eup%2Ftoken%2B%227%22%3F",
            "fully"
        );
        tracing::info!(
            address = "https://example.com/?t=made~up%2ftoken%2b%227%22%3f",
            "lower"
        );
        tracing::info!(base64, base64_for_addresses, "base64");
        tracing::info!(?secret, "the type itself");
        let cause = Failure(format!("refused {value}"), None);
        let mut error = AppError::internal(Failure("outer cause".into(), Some(Box::new(cause))));
        error.context.push(("step", format!("send {value}")));
        let _ = error.into_response();
    });

    assert_eq!(log.lines().count(), 8, "{log}");
    assert!(log.contains("outer cause: refused [secret]"), "{log}");
    assert!(log.contains("step=send [secret]"), "{log}");
    for part in [
        "made~up",
        "made%7Eup",
        "token",
        base64,
        base64_for_addresses,
    ] {
        assert!(
            !log.replace("https://example.com", "").contains(part),
            "{part} in {log}"
        );
    }
    for line in log.lines() {
        assert!(line.contains("[secret]"), "{line}");
        serde_json::from_str::<Value>(line).expect("the line is still JSON");
    }
}

#[test]
fn a_secret_with_both_kinds_of_quotes_is_hidden_in_its_debug_form() {
    let value = "it's-\"quoted\"\\secret";
    let _secret = Secret::new(value);
    let log = read_log_of(|| {
        tracing::info!(debug = ?value, "a field");
        tracing::info!("{value:?}");
    });
    assert_eq!(log.matches("[secret]").count(), 2, "{log}");
    assert!(!log.contains("quoted"), "{log}");
}

#[test]
fn an_empty_secret_changes_nothing() {
    let _empty = Secret::new("");
    let log = read_log_of(|| tracing::info!("untouched"));
    assert!(log.contains("untouched"), "{log}");
}

#[test]
fn a_panic_is_written_only_to_the_log_and_without_its_secrets() {
    static WAS_PRINTED: AtomicBool = AtomicBool::new(false);
    let _secret = Secret::new("panicking-secret");
    // Stands in for the hook that prints every panic as it is. Other tests may panic at the same time.
    let first = take_hook();
    set_hook(Box::new(|panic| {
        if panic.payload_as_str() == Some("on purpose with panicking-secret") {
            WAS_PRINTED.store(true, Ordering::SeqCst);
        }
    }));
    let log = read_log_of(|| {
        log_panics();
        let _ = catch_unwind(|| panic!("on purpose with panicking-secret"));
    });
    set_hook(first); // or a test that fails after this one would say nothing

    let line: Value = serde_json::from_str(log.trim()).unwrap();
    assert_eq!(line["level"], "ERROR");
    assert_eq!(line["cause"], "on purpose with [secret]");
    assert!(line["place"].as_str().unwrap().contains("log.rs:"), "{log}");
    assert!(!WAS_PRINTED.load(Ordering::SeqCst));
}

#[test]
fn a_refused_request_is_logged_if_the_error_has_something_for_the_log() {
    let answer = |context: &[(&'static str, &str)]| {
        let mut error = AppError::new(ErrorCode::Conflict, "Made up. Look again.");
        let context = context.iter().map(|(name, id)| (*name, id.to_string()));
        error.context.extend(context);
        read_log_of(|| drop(error.into_response()))
    };
    let line: Value = serde_json::from_str(answer(&[("activity_id", "a-1")]).trim()).unwrap();
    assert_eq!(line["cause"], "activity_id=a-1");
    assert_eq!(line["code"], "Conflict");
    assert_eq!(answer(&[]), "");
}

#[test]
fn each_day_has_its_own_file_and_two_weeks_are_kept() {
    let folder = TestFolder::new();
    for name in [
        "2026-10-05.log",
        "2026-10-06.log",
        "startup-error.log",
        "2026-01-01.txt",
    ] {
        std::fs::write(folder.path().join(name), "old").unwrap();
    }
    let file = DailyFile::new(folder.path());
    file.write("2026-10-18".parse().unwrap(), b"first\n")
        .unwrap();
    file.write("2026-10-18".parse().unwrap(), b"second\n")
        .unwrap();
    assert!(folder.path().join("2026-10-05.log").exists());
    file.write("2026-10-19".parse().unwrap(), b"third\n")
        .unwrap();

    let read = |name: &str| std::fs::read_to_string(folder.path().join(name)).ok();
    assert_eq!(read("2026-10-18.log").unwrap(), "first\nsecond\n");
    assert_eq!(read("2026-10-19.log").unwrap(), "third\n");
    assert_eq!(read("2026-10-05.log"), None);
    assert_eq!(read("2026-10-06.log").unwrap(), "old");
    assert_eq!(read("startup-error.log").unwrap(), "old");
    assert_eq!(read("2026-01-01.txt").unwrap(), "old");
}

#[test]
fn an_error_before_the_log_exists_has_a_file_of_its_own() {
    let _secret = Secret::new("early-secret");
    let home = TestFolder::new();
    let error = AppError::internal("no way in with early-secret");

    let file = save_start_error(home.path(), &error).unwrap();

    assert_eq!(file, home.path().join("logs").join("startup-error.log"));
    let text = std::fs::read_to_string(file).unwrap();
    assert!(text.contains("no way in with [secret]"), "{text}");
}
