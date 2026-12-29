use std::path::Path;

use super::errors::Result;

type Ask<In, Out> = Box<dyn Fn(&In) -> Out + Send + Sync>;

/// The few things that only `src-tauri` can do, as functions that it hands in at start.
/// Not a layer for other operating systems: it lets the engine compile and be tested without Tauri.
pub struct Platform {
    /// A file of the web side by its path, like `assets/index.js`.
    pub read_asset: Ask<str, Option<Vec<u8>>>,
    /// In the student's own browser.
    pub open_url: Ask<str, Result<()>>,
    pub open_folder: Ask<Path, Result<()>>,
    /// So that Windows and Office are careful with this file, as with a download.
    pub mark_from_internet: Ask<Path, Result<()>>,
    /// Asks for it and comes back at once. The program ends a moment later.
    pub restart: Box<dyn Fn() + Send + Sync>,
    pub set_autostart: Box<dyn Fn(bool) -> Result<()> + Send + Sync>,
    pub is_autostart_on: Box<dyn Fn() -> bool + Send + Sync>,
}
