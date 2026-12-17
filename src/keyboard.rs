//! ASCII and terminal key sequence decoding.

use crate::error::MError;

/// Supported ASCII, navigation and function keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keys {
    // Printable
    Char(char),

    // Special
    Escape,
    Enter,
    Backspace,
    Space,
    Tab,
    Delete,
    Insert,

    // Navigation
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    End,

    /// Function key number, from 1 through 12.
    Func(u8),
}

/// Modifier flags reported by the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// A decoded key and its modifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    /// Decoded key without modifier flags.
    pub key: Keys,
    /// Modifiers present on this event.
    pub modifiers: Modifiers,
}

impl KeyEvent {
    /// Creates an unmodified key event.
    pub fn new(key: Keys) -> Self {
        Self {
            key,
            modifiers: Default::default(),
        }
    }

    /// Adds Control to this event.
    pub fn ctrl(mut self) -> Self {
        self.modifiers.ctrl = true;
        self
    }

    /// Adds Alt to this event.
    pub fn alt(mut self) -> Self {
        self.modifiers.alt = true;
        self
    }

    /// Adds Shift to this event.
    pub fn shift(mut self) -> Self {
        self.modifiers.shift = true;
        self
    }
}

/// Decodes one ASCII or control byte. Unsupported bytes return Something.
pub fn key_match(byte: u8) -> Result<KeyEvent, MError> {
    match byte {
        27 => Ok(KeyEvent::new(Keys::Escape)),
        10 | 13 => Ok(KeyEvent::new(Keys::Enter)),
        8 | 127 => Ok(KeyEvent::new(Keys::Backspace)),
        32 => Ok(KeyEvent::new(Keys::Space)),
        9 => Ok(KeyEvent::new(Keys::Tab)),
        33..=126 => Ok(KeyEvent::new(Keys::Char(byte as char))),
        1..=26 => Ok(KeyEvent::new(Keys::Char((byte + 96) as char)).ctrl()),
        _ => Err(MError::Something),
    }
}

/// Decodes a complete CSI or SS3 key sequence. Invalid or partial sequences return UnknownSeq.
pub fn seq_match(seq: &[u8]) -> Result<KeyEvent, MError> {
    match seq {
        [27, 91, 65] => Ok(KeyEvent::new(Keys::Up)),
        [27, 91, 66] => Ok(KeyEvent::new(Keys::Down)),
        [27, 91, 67] => Ok(KeyEvent::new(Keys::Right)),
        [27, 91, 68] => Ok(KeyEvent::new(Keys::Left)),
        [27, 91, 72] => Ok(KeyEvent::new(Keys::Home)),
        [27, 91, 70] => Ok(KeyEvent::new(Keys::End)),
        [27, 91, 50, 126] => Ok(KeyEvent::new(Keys::Insert)),
        [27, 91, 51, 126] => Ok(KeyEvent::new(Keys::Delete)),
        [27, 91, 53, 126] => Ok(KeyEvent::new(Keys::PageUp)),
        [27, 91, 54, 126] => Ok(KeyEvent::new(Keys::PageDown)),
        [27, 79, 80] => Ok(KeyEvent::new(Keys::Func(1))),
        [27, 79, 81] => Ok(KeyEvent::new(Keys::Func(2))),
        [27, 79, 82] => Ok(KeyEvent::new(Keys::Func(3))),
        [27, 79, 83] => Ok(KeyEvent::new(Keys::Func(4))),
        [27, 91, 49, 53, 126] => Ok(KeyEvent::new(Keys::Func(5))),
        [27, 91, 49, 55, 126] => Ok(KeyEvent::new(Keys::Func(6))),
        [27, 91, 49, 56, 126] => Ok(KeyEvent::new(Keys::Func(7))),
        [27, 91, 49, 57, 126] => Ok(KeyEvent::new(Keys::Func(8))),
        [27, 91, 50, 48, 126] => Ok(KeyEvent::new(Keys::Func(9))),
        [27, 91, 50, 49, 126] => Ok(KeyEvent::new(Keys::Func(10))),
        [27, 91, 50, 51, 126] => Ok(KeyEvent::new(Keys::Func(11))),
        [27, 91, 50, 52, 126] => Ok(KeyEvent::new(Keys::Func(12))),
        [27, 91, 49, 59, modifier, key] => {
            let modifiers = mod_match(*modifier)?;
            let decoded = match *key {
                65 => Keys::Up,
                66 => Keys::Down,
                67 => Keys::Right,
                68 => Keys::Left,
                72 => Keys::Home,
                70 => Keys::End,
                _ => return Err(MError::UnknownSeq),
            };
            Ok(KeyEvent {
                key: decoded,
                modifiers,
            })
        }
        _ => Err(MError::UnknownSeq),
    }
}

/// Decodes an ASCII modifier digit from 1 through 8 or returns UnknownSeq.
pub fn mod_match(byte: u8) -> Result<Modifiers, MError> {
    if !(49..=56).contains(&byte) {
        return Err(MError::UnknownSeq);
    }
    let mask = byte - 49;
    let shift = (mask & 0b001) != 0;
    let alt = (mask & 0b010) != 0;
    let ctrl = (mask & 0b100) != 0;

    Ok(Modifiers { ctrl, alt, shift })
}
