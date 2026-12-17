//! Terminal configuration and restoration.

use crate::constants::*;
use crate::error::MError;
use crate::mouse::mouse_disable;
use crate::raw::{Termios, Winsize, ioctl, tcgetattr, tcsetattr};
use std::io::{self, Write};
use std::mem::MaybeUninit;

/// Keeps stdin noncanonical until dropped. Drop disables mouse reporting and attempts
/// restoration on return or unwind, but may not run on signals.
pub struct TerminalGuard {
    original: Termios,
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        mouse_disable();
        if let Err(err) = set_termios(&self.original) {
            let _ = writeln!(io::stderr(), "Failed to restore terminal: {err}");
        }
    }
}

impl TerminalGuard {
    /// Saves and configures stdin. Fails if settings cannot be read or applied.
    pub fn new() -> Result<Self, MError> {
        let original = get_termios()?;
        let modified = noncanonical_mode(original);
        let guard = Self { original };
        set_termios(&modified)?;
        Ok(guard)
    }
}

/// Reads stdin settings or returns an error if tcgetattr fails.
pub fn get_termios() -> Result<Termios, MError> {
    let mut settings = MaybeUninit::<Termios>::zeroed();
    loop {
        // SAFETY: the pointer references a live, correctly sized ABI structure for this call.
        let result = unsafe { tcgetattr(0, settings.as_mut_ptr()) };
        if result != -1 {
            break;
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return Err(MError::Something);
        }
    }
    // SAFETY: the successful call filled the output structure.
    unsafe { Ok(settings.assume_init()) }
}

/// Applies settings to stdin immediately or reports tcsetattr failure.
pub fn set_termios(termios: &Termios) -> Result<(), MError> {
    loop {
        // SAFETY: the pointer references a live, correctly sized ABI structure for this call.
        let result = unsafe { tcsetattr(0, TCSANOW, termios) };
        if result != -1 {
            break;
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return Err(MError::Something);
        }
    }
    Ok(())
}

/// Returns settings for single-byte reads without echo or Ctrl+S/Q flow control. Does not apply
/// them.
pub fn noncanonical_mode(mut settings: Termios) -> Termios {
    settings.c_lflag &= !(ICANON | ECHO);
    settings.c_iflag &= !IXON;
    settings.c_cc[VMIN] = 1;
    settings.c_cc[VTIME] = 0;
    settings
}

/// Reads stdin dimensions or returns an error if ioctl fails.
pub fn get_winsize() -> Result<Winsize, MError> {
    let mut size = MaybeUninit::<Winsize>::zeroed();
    loop {
        // SAFETY: the pointer references a live, correctly sized ABI structure for this call.
        let result = unsafe { ioctl(0, TIOCGWINSZ, size.as_mut_ptr()) };
        if result != -1 {
            break;
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return Err(MError::Something);
        }
    }
    // SAFETY: the successful call filled the output structure.
    unsafe { Ok(size.assume_init()) }
}
