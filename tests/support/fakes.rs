//! What stands in for Windows, the clock and the web side.
use std::path::{Component, Path};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Once, PoisonError};

use engine::core::errors::AppError;
use engine::core::platform::Platform;
use jiff::Timestamp;

/// Stands still until it is moved.
#[derive(Clone)]
pub struct TestClock(Arc<Mutex<Timestamp>>);

impl TestClock {
    pub fn new(now: Timestamp) -> Self {
        Self(Arc::new(Mutex::new(now)))
    }

    pub fn now(&self) -> Timestamp {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn move_to(&self, now: Timestamp) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = now;
    }

    pub fn reader(&self) -> impl Fn() -> Timestamp + Send + Sync + 'static {
        let clock = self.clone();
        move || clock.now()
    }
}

/// Secrets stay in memory, never in the store of this PC. One store for all tests of a program:
/// each test has owners of its own, so they don't meet.
pub fn use_mock_secrets() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let store = keyring_core::mock::Store::new().expect("the mock store is only memory");
        keyring_core::set_default_store(store);
    });
}

/// What the engine asked of the platform, in order: `open_url https://example.com/`.
#[derive(Clone, Default)]
pub struct Asked {
    list: Arc<Mutex<Vec<String>>>,
    /// Windows can't mark files as coming from the internet, as on a USB stick.
    pub refuses_marks: Arc<AtomicBool>,
}

impl Asked {
    pub fn list(&self) -> Vec<String> {
        self.list
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn note(&self, what: String) {
        self.list
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(what);
    }
}

/// Opens, restarts and switches nothing. It only writes down what was asked. The web files are the real ones.
pub fn make_fake_platform() -> (Platform, Asked) {
    let asked = Asked::default();
    let note = || asked.clone();
    let (url, folder, mark, restart, set) = (note(), note(), note(), note(), note());
    let entry = Arc::new(AtomicBool::new(false));
    let is_there = Arc::clone(&entry);
    let platform = Platform {
        read_asset: Box::new(read_web_file),
        open_url: Box::new(move |address| {
            url.note(format!("open_url {address}"));
            Ok(())
        }),
        open_folder: Box::new(move |path| {
            folder.note(format!("open_folder {}", path.display()));
            Ok(())
        }),
        mark_from_internet: Box::new(move |file| {
            if mark.refuses_marks.load(Ordering::Relaxed) {
                return Err(AppError::internal("no marks on this disk"));
            }
            let content = std::fs::read(file)?;
            mark.note(format!("mark {} bytes", content.len()));
            Ok(())
        }),
        restart: Box::new(move || restart.note("restart".to_owned())),
        set_autostart: Box::new(move |is_on| {
            set.note(format!("set_autostart {is_on}"));
            entry.store(is_on, Ordering::Relaxed);
            Ok(())
        }),
        is_autostart_on: Box::new(move || is_there.load(Ordering::Relaxed)),
    };
    (platform, asked)
}

/// Nothing outside the folder, whatever the path says.
pub fn read_web_file(path: &str) -> Option<Vec<u8>> {
    let path = Path::new(path);
    let is_part_of_name = |part| matches!(part, Component::Normal(_));
    if !path.components().all(is_part_of_name) {
        return None;
    }
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dist");
    std::fs::read(dist.join(path)).ok()
}
