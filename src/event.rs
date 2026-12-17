//! Blocking input and timed event polling.

use crate::constants::*;
use crate::error::MError;
use crate::keyboard::{KeyEvent, Keys, key_match, seq_match};
use crate::mouse::{MouseEvt, mouse_match};
use crate::raw::{PollFd, Winsize, poll, read};
use crate::terminal::get_winsize;
use std::io;
use std::time::Instant;

// Preserve the original timeout across interruptions and resize checks.
fn remaining(start: Instant, timeout: i32) -> i32 {
    if timeout < 0 {
        return -1;
    }
    (timeout as u128).saturating_sub(start.elapsed().as_millis()) as i32
}

/// One input event. Only EventReader reports resizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Key(KeyEvent),
    Mouse(MouseEvt),
    Resize(Winsize),
}

/// Tracks stdin dimensions between input polls.
pub struct EventReader {
    prev_size: Winsize,
}

impl EventReader {
    /// Records initial dimensions or reports a size query failure.
    pub fn new() -> Result<Self, MError> {
        let prev_size = get_winsize()?;
        Ok(Self { prev_size })
    }

    /// Checks for size changes and input. Timeout is in milliseconds, zero checks once and
    /// negative waits indefinitely. Returns None on timeout or propagates size and input
    /// errors. Escape decoding can extend the wait.
    pub fn poll(&mut self, timeout: i32) -> Result<Option<Event>, MError> {
        let start = Instant::now();
        let mut first = true;
        loop {
            let curr = get_winsize()?;
            if curr != self.prev_size {
                self.prev_size = curr;
                return Ok(Some(Event::Resize(curr)));
            }
            let left = remaining(start, timeout);
            if !first && left == 0 {
                return Ok(None);
            }
            first = false;
            let interval = if left < 0 {
                RESIZE_INTERVAL_MS
            } else {
                left.min(RESIZE_INTERVAL_MS)
            };
            if let Some(event) = poll_event(interval)? {
                return Ok(Some(event));
            }
            if timeout == 0 {
                return Ok(None);
            }
        }
    }
}

/// Blocks for one stdin byte. Returns an error on EOF or read failure.
pub fn read_key() -> Result<u8, MError> {
    let mut key = 0u8;
    loop {
        // SAFETY: key is writable for exactly one byte.
        let result = unsafe { read(0, (&mut key as *mut u8).cast(), 1) };
        if result == 1 {
            return Ok(key);
        }
        if result == 0 {
            return Err(MError::Hangup);
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return Err(MError::Something);
        }
    }
}

/// Waits for readable stdin in milliseconds. Zero checks immediately, negative waits
/// indefinitely. Returns false on timeout or an error on descriptor or poll failure.
pub fn poll_input(timeout: i32) -> Result<bool, MError> {
    let mut pollfd = PollFd {
        fd: 0,
        events: POLLIN,
        revents: 0,
    };
    let start = Instant::now();
    let mut wait = timeout;
    let result = loop {
        // SAFETY: pollfd is one initialized, writable pollfd.
        let result = unsafe { poll(&mut pollfd, 1, wait) };
        if result >= 0 {
            break result;
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return Err(MError::PollError);
        }
        wait = remaining(start, timeout);
        if wait == 0 {
            return Ok(false);
        }
    };
    if result == 0 {
        return Ok(false);
    };
    if (pollfd.revents & POLLNVAL) != 0 {
        return Err(MError::InvalidFd);
    }
    if (pollfd.revents & POLLERR) != 0 {
        return Err(MError::PollError);
    }
    if (pollfd.revents & POLLIN) != 0 {
        return Ok(true);
    }
    if (pollfd.revents & POLLHUP) != 0 {
        return Err(MError::Hangup);
    }
    Ok(false)
}

/// Blocks for a key or SGR mouse event. Returns errors for failed reads, timeouts within
/// sequences or unsupported input.
pub fn read_event() -> Result<Event, MError> {
    let key = read_key()?;
    if key != 27 {
        return key_match(key).map(Event::Key);
    }
    if !poll_input(ESC_WAIT_MS)? {
        return Ok(Event::Key(KeyEvent::new(Keys::Escape)));
    }
    let second = read_key()?;
    if second != 91 && second != 79 {
        return key_match(second).map(KeyEvent::alt).map(Event::Key);
    }
    if !poll_input(ESC_WAIT_MS)? {
        return key_match(second).map(KeyEvent::alt).map(Event::Key);
    }
    let mut seq = vec![key, second];
    loop {
        if seq.len() >= MAX_SEQUENCE || (seq.len() > 2 && !poll_input(ESC_WAIT_MS)?) {
            return Err(MError::IncompleteSeq);
        }
        let byte = read_key()?;
        seq.push(byte);
        if (64..=126).contains(&byte) {
            break;
        }
    }
    if seq.starts_with(&[27, 91, 60]) {
        return mouse_match(&seq).map(Event::Mouse);
    }
    seq_match(&seq).map(Event::Key)
}

/// Waits for keyboard or mouse input in milliseconds. Zero checks immediately, negative waits
/// indefinitely. Returns None on timeout or propagates input errors. Escape decoding may wait
/// another 20 ms per byte.
pub fn poll_event(timeout: i32) -> Result<Option<Event>, MError> {
    if !poll_input(timeout)? {
        return Ok(None);
    }
    let event = read_event()?;
    Ok(Some(event))
}
