//! A terminal's emulator as the threads that use it share it: the one that reads the program's
//! output, and the runtime, which shows the screen. It outlives the program, so the text of a
//! program that has ended still follows its box.

use super::*;
use std::fmt;
use std::sync::{Mutex, MutexGuard};

#[derive(Clone)]
pub struct SharedEmulator(Arc<Mutex<Emulator>>);

impl SharedEmulator {
    pub fn with_screen_size(width: usize, height: usize) -> Self {
        SharedEmulator(Arc::new(Mutex::new(Emulator::with_screen_size(
            width, height,
        ))))
    }

    /// The emulator, for this thread alone while it holds it. If a thread panicked while it
    /// held it, the emulator may be half-updated, and the log says so.
    pub fn lock(&self) -> MutexGuard<'_, Emulator> {
        self.0.lock().unwrap_or_else(|poisoned| {
            log::error!("a terminal's screen was left half-updated by a panic in its reader");
            poisoned.into_inner()
        })
    }
}

/// Two are equal when they are the same terminal's.
impl PartialEq for SharedEmulator {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for SharedEmulator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SharedEmulator")
    }
}
