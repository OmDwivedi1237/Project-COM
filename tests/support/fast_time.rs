use std::future::Future;
use std::pin::pin;
use std::time::Duration;

use tokio::time::{Instant, advance, pause, resume};

const REAL_STEP: Duration = Duration::from_millis(10);
const FAST_STEP: Duration = Duration::from_millis(500);

/// Waits of minutes pass in a moment, and the answers of a server on this PC still come first. With `pause` alone, tokio
/// would jump to the next timeout as soon as everybody waits for the network. Only in a test with one thread.
pub async fn run_fast<T>(work: impl Future<Output = T>) -> (T, Duration) {
    pause();
    let start = Instant::now();
    let mut work = pin!(work);
    loop {
        // Tokio leaves the clock alone while a blocking task runs.
        let step = tokio::task::spawn_blocking(|| std::thread::sleep(REAL_STEP));
        tokio::select! {
            biased;
            result = &mut work => {
                let passed = start.elapsed();
                resume();
                return (result, passed);
            }
            done = step => done.expect("a sleep never fails"),
        }
        advance(FAST_STEP).await;
    }
}
