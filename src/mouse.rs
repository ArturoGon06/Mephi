//! SGR mouse reporting and decoding.

use crate::constants::*;
use crate::error::MError;
use crate::keyboard::Modifiers;
use std::io::{self, Write};

/// Supported physical buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseBtn {
    Left,
    Right,
    Middle,
}

/// Button, motion or vertical wheel action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseAct {
    Press(MouseBtn),
    Release(MouseBtn),
    Drag(MouseBtn),
    Move,
    ScrollUp,
    ScrollDown,
}

/// An SGR mouse report in zero-based cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MouseEvt {
    /// Button, movement or wheel action.
    pub action: MouseAct,
    /// Zero-based column from the left.
    pub col: u16,
    /// Zero-based row from the top.
    pub row: u16,
    /// Modifiers present on this event.
    pub modifiers: Modifiers,
}

/// Decodes one complete SGR report. Invalid fields and unsupported actions return UnknownSeq.
pub fn mouse_match(seq: &[u8]) -> Result<MouseEvt, MError> {
    if !seq.starts_with(&[27, 91, 60]) {
        return Err(MError::UnknownSeq);
    }
    match seq.last() {
        Some(&77) | Some(&109) => {}
        _ => return Err(MError::UnknownSeq),
    }
    let body = &seq[3..seq.len() - 1];
    let parts: Vec<&[u8]> = body.split(|char| *char == 59).collect();
    if parts.len() != 3 {
        return Err(MError::UnknownSeq);
    }
    let code = parse_mouse_num(parts[0])?;
    let cols = parse_mouse_num(parts[1])?;
    let rows = parse_mouse_num(parts[2])?;

    if code >= 128 {
        return Err(MError::UnknownSeq);
    }
    let shift = (code & 0b00000100) != 0;
    let alt = (code & 0b00001000) != 0;
    let ctrl = (code & 0b00010000) != 0;
    let btn_code = code & 0b11;
    let motion = code & 0b00100000 != 0;
    let scroll = code & 0b01000000 != 0;
    if (motion && scroll) || ((motion || scroll) && seq.ends_with(b"m")) {
        return Err(MError::UnknownSeq);
    }
    let button: Option<MouseBtn> = match btn_code {
        0 => Some(MouseBtn::Left),
        1 => Some(MouseBtn::Middle),
        2 => Some(MouseBtn::Right),
        _ => None,
    };
    let action = if scroll {
        match btn_code {
            0 => MouseAct::ScrollUp,
            1 => MouseAct::ScrollDown,
            _ => return Err(MError::UnknownSeq),
        }
    } else if motion {
        match button {
            Some(btn) => MouseAct::Drag(btn),
            None => MouseAct::Move,
        }
    } else {
        match (button, seq.last()) {
            (Some(btn), Some(&77)) => MouseAct::Press(btn),
            (Some(btn), Some(&109)) => MouseAct::Release(btn),
            _ => return Err(MError::UnknownSeq),
        }
    };
    if cols == 0 || rows == 0 {
        return Err(MError::UnknownSeq);
    }
    let col = cols - 1;
    let row = rows - 1;
    Ok(MouseEvt {
        action,
        col,
        row,
        modifiers: Modifiers { ctrl, alt, shift },
    })
}

fn parse_mouse_num(byte: &[u8]) -> Result<u16, MError> {
    if !byte.iter().all(u8::is_ascii_digit) {
        return Err(MError::UnknownSeq);
    }
    let byte = std::str::from_utf8(byte)
        .map_err(|_| MError::UnknownSeq)?
        .parse()
        .map_err(|_| MError::UnknownSeq)?;
    Ok(byte)
}

fn report(sequence: &[u8]) {
    let mut stdout = io::stdout().lock();
    let _ = stdout.write_all(sequence);
    let _ = stdout.flush();
}

/// Enables all-motion SGR reporting on stdout and flushes it (best effort).
pub fn mouse_enable() {
    report(MOUSE_ON);
}

/// Disables mouse reporting and flushes stdout (best effort).
pub fn mouse_disable() {
    report(MOUSE_OFF);
}
