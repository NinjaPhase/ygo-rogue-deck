//! Files and clocks, wherever the game runs. On a computer these are just
//! `std::fs` and `std::time`; in a browser (wasm), where std has neither,
//! they are [`web`]'s: files served beside the page or kept in the
//! browser's storage, and the page's clock.

use std::path::Path;

#[cfg(target_family = "wasm")]
pub mod web;

#[cfg(not(target_family = "wasm"))]
pub use std::fs;
#[cfg(target_family = "wasm")]
pub use web::fs;

#[cfg(not(target_family = "wasm"))]
pub use std::time;
#[cfg(target_family = "wasm")]
pub mod time {
    pub use std::time::Duration;
    pub use web_time::{Instant, SystemTime, UNIX_EPOCH};
}

/// The file at `path`, made if it isn't there, to write on at its end.
#[cfg(not(target_family = "wasm"))]
pub fn append(path: &Path) -> std::io::Result<fs::File> {
    fs::OpenOptions::new().create(true).append(true).open(path)
}
#[cfg(target_family = "wasm")]
pub fn append(path: &Path) -> std::io::Result<fs::File> {
    Ok(fs::File::at_end(path))
}

/// `Path::exists`, `is_file` and `is_dir`, which ask std and so find
/// nothing in a browser.
pub trait Files {
    fn on_disk(&self) -> bool;
    fn file_on_disk(&self) -> bool;
    fn dir_on_disk(&self) -> bool;
}

#[cfg(not(target_family = "wasm"))]
impl Files for Path {
    fn on_disk(&self) -> bool {
        self.exists()
    }
    fn file_on_disk(&self) -> bool {
        self.is_file()
    }
    fn dir_on_disk(&self) -> bool {
        self.is_dir()
    }
}

#[cfg(target_family = "wasm")]
impl Files for Path {
    fn on_disk(&self) -> bool {
        fs::metadata(self).is_ok()
    }
    fn file_on_disk(&self) -> bool {
        fs::metadata(self).is_ok_and(|m| m.is_file())
    }
    fn dir_on_disk(&self) -> bool {
        fs::metadata(self).is_ok_and(|m| m.is_dir())
    }
}
