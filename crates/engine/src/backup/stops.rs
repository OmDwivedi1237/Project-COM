//! For the proof that the PC may go off at any moment. The steps that change files call `pass_step` one after the
//! other, and a test lets the program stop at any of them.
use std::path::Path;

/// Does nothing in the app itself.
#[cfg(not(feature = "test-routes"))]
pub(crate) fn pass_step(_home: &Path, _name: &'static str) {}

#[cfg(feature = "test-routes")]
pub use for_tests::{do_at, list_steps, pass_step, stop_after};

#[cfg(feature = "test-routes")]
mod for_tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::{Mutex, MutexGuard, PoisonError};

    use super::Path;

    #[derive(Default)]
    struct Steps {
        passed: Vec<&'static str>,
        stops_at: Option<usize>,
        work: Option<(&'static str, Work)>,
    }

    type Work = Box<dyn FnOnce() + Send>;

    /// By data folder, because tests run side by side.
    static STEPS: Mutex<BTreeMap<PathBuf, Steps>> = Mutex::new(BTreeMap::new());

    fn lock() -> MutexGuard<'static, BTreeMap<PathBuf, Steps>> {
        STEPS.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// From now on the program in this data folder stops once, when it has passed so many steps.
    pub fn stop_after(home: &Path, count: usize) {
        let steps = Steps {
            stops_at: Some(count),
            ..Steps::default()
        };
        lock().insert(home.to_owned(), steps);
    }

    /// When the program passes this step, `work` happens first, like another program that comes in between.
    pub fn do_at(home: &Path, name: &'static str, work: impl FnOnce() + Send + 'static) {
        let steps = Steps {
            work: Some((name, Box::new(work))),
            ..Steps::default()
        };
        lock().insert(home.to_owned(), steps);
    }

    /// Those that were passed since `stop_after`.
    pub fn list_steps(home: &Path) -> Vec<&'static str> {
        let steps = lock();
        steps
            .get(home)
            .map(|steps| steps.passed.clone())
            .unwrap_or_default()
    }

    /// A panic, because it passes by everything that would clean up after an error. The hook of the log isn't asked.
    pub fn pass_step(home: &Path, name: &'static str) {
        let mut all = lock();
        let Some(steps) = all.get_mut(home) else {
            return;
        };
        steps.passed.push(name);
        if let Some((_, work)) = steps.work.take_if(|(at, _)| *at == name) {
            work();
        }
        if steps.stops_at == Some(steps.passed.len()) {
            drop(all);
            std::panic::resume_unwind(Box::new("stopped on purpose"));
        }
    }
}
