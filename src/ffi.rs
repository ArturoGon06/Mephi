use crate::error::MError;
use std::ffi::c_void;
use std::mem::MaybeUninit;

const TCSANOW: i32 = 0;
const ICANON: u32 = 0x0002;
const ECHO: u32 = 0x0008;
const POLLIN: i16 = 0x0001;
const VMIN: usize = 6;
const VTIME: usize = 5;
const POLLERR: i16 = 0x008;
const POLLHUP: i16 = 0x010;
const POLLNVAL: i16 = 0x020;
const TIOCGWINSZ: usize = 0x5413;
const IXON: u32 = 0o2000;

unsafe extern "C" {
    fn getpid() -> i32;
    fn tcgetattr(fd: i32, termios_p: *mut Termios) -> i32;
    fn tcsetattr(fd: i32, optional_actions: i32, termios_p: *const Termios) -> i32;
    fn poll(fds: *mut PollFd, nfds: usize, timeout: i32) -> i32;
    fn read(fd: i32, buf: *mut c_void, count: usize) -> isize;
    fn ioctl(fd: i32, op: usize, ...) -> i32;
}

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

    // Function 1-12
    Func(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseBtn {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseAct {
    Press(MouseBtn),
    Release(MouseBtn),
    Drag(MouseBtn),
    Move,
    ScrollUp,
    ScrollDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MouseEvt {
    pub action: MouseAct,
    pub col: u16,
    pub row: u16,
    pub modifiers: Modifiers,
}

pub struct TerminalGuard {
    original: Termios,
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        mouse_disable();
        if let Err(err) = set_termios(&self.original) {
            eprintln!("Failed to restore terminal: {err}");
        }
    }
}

impl TerminalGuard {
    pub fn new() -> Result<Self, MError> {
        let original = get_termios()?;
        let modified = noncanonical_mode(original);
        let guard = Self { original };
        set_termios(&modified)?;
        Ok(guard)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Key(KeyEvent),
    Mouse(MouseEvt),
    Resize(Winsize),
}

#[derive(Debug, Copy, Clone)]
#[repr(C)]
pub struct Termios {
    c_iflag: u32,
    c_oflag: u32,
    c_cflag: u32,
    c_lflag: u32,
    c_line: u8,
    c_cc: [u8; 32],
    c_ispeed: u32,
    c_ospeed: u32,
}

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Keys,
    pub modifiers: Modifiers,
}

impl KeyEvent {
    pub fn new(key: Keys) -> Self {
        Self {
            key,
            modifiers: Default::default(),
        }
    }
    pub fn ctrl(mut self) -> Self {
        self.modifiers.ctrl = true;
        self
    }

    pub fn alt(mut self) -> Self {
        self.modifiers.alt = true;
        self
    }
    pub fn shift(mut self) -> Self {
        self.modifiers.shift = true;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Winsize {
    ws_row: u16,
    ws_col: u16,
    ws_xpixel: u16,
    ws_ypixel: u16,
}

pub struct EventReader {
    prev_size: Winsize,
}

impl EventReader {
    pub fn new() -> Result<Self, MError> {
        let prev_size = get_winsize()?;
        Ok(Self { prev_size })
    }
    pub fn poll(&mut self, timeout: i32) -> Result<Option<Event>, MError> {
        let curr = get_winsize()?;
        if curr != self.prev_size {
            self.prev_size = curr;
            return Ok(Some(Event::Resize(curr)));
        }
        poll_event(timeout)
    }
}

pub fn get_pid() -> i32 {
    unsafe { getpid() }
}

pub fn check_size() {
    let size = size_of::<Termios>();
    println!("{:?}", size);
    let c_iflag = std::mem::offset_of!(Termios, c_iflag);
    println!("{:?}", c_iflag);
    let c_oflag = std::mem::offset_of!(Termios, c_oflag);
    println!("{:?}", c_oflag);
    let c_cflag = std::mem::offset_of!(Termios, c_cflag);
    println!("{:?}", c_cflag);
    let c_lflag = std::mem::offset_of!(Termios, c_lflag);
    println!("{:?}", c_lflag);
    let c_line = std::mem::offset_of!(Termios, c_line);
    println!("{:?}", c_line);
    let c_cc = std::mem::offset_of!(Termios, c_cc);
    println!("{:?}", c_cc);
    let c_ispeed = std::mem::offset_of!(Termios, c_ispeed);
    println!("{:?}", c_ispeed);
    let c_ospeed = std::mem::offset_of!(Termios, c_ospeed);
    println!("{:?}", c_ospeed);
}

pub fn get_termios() -> Result<Termios, MError> {
    let mut settings = MaybeUninit::<Termios>::uninit();
    let result = unsafe { tcgetattr(0, settings.as_mut_ptr()) };
    if result == -1 {
        return Err(MError::Something);
    }
    unsafe { Ok(settings.assume_init()) }
}

pub fn set_termios(termios: &Termios) -> Result<(), MError> {
    let result = unsafe { tcsetattr(0, TCSANOW, termios) };
    if result == -1 {
        return Err(MError::Something);
    }
    Ok(())
}

pub fn noncanonical_mode(mut settings: Termios) -> Termios {
    settings.c_lflag &= !(ICANON | ECHO);
    settings.c_iflag &= !IXON;
    settings.c_cc[VMIN] = 1;
    settings.c_cc[VTIME] = 0;
    settings
}

pub fn read_key() -> Result<u8, MError> {
    let mut key = [0_u8; 1];
    let result = unsafe { read(0, key.as_mut_ptr().cast::<c_void>(), 1) };
    if result == -1 {
        return Err(MError::Something);
    }
    if result == 0 {
        return Err(MError::Something);
    }
    Ok(key[0])
}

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

pub fn poll_input(timeout: i32) -> Result<bool, MError> {
    let mut pollfd = PollFd {
        fd: 0,
        events: POLLIN,
        revents: 0,
    };
    let result = unsafe { poll(&mut pollfd, 1, timeout) };
    if result == -1 {
        return Err(MError::Something);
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

pub fn read_event() -> Result<Event, MError> {
    let key = read_key()?;
    if key != 27 {
        return key_match(key).map(Event::Key);
    }
    if !poll_input(20)? {
        return Ok(KeyEvent::new(Keys::Escape)).map(Event::Key);
    }
    let second = read_key()?;
    if second != 91 && second != 79 {
        return key_match(second).map(KeyEvent::alt).map(Event::Key);
    }
    if !poll_input(20)? {
        return key_match(second).map(KeyEvent::alt).map(Event::Key);
    }
    let mut seq = vec![key, second];
    loop {
        if !poll_input(20)? {
            return Err(MError::IncompleteSeq);
        }
        let byte = read_key()?;
        seq.push(byte);
        if seq.len() >= 3 && (64..=126).contains(&byte) {
            break;
        }
    }
    if seq.starts_with(&[27, 91, 60]) {
        return mouse_match(&seq).map(Event::Mouse);
    }
    seq_match(&seq).map(Event::Key)
}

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

    let shift = (code & 0b00000100) != 0;
    let alt = (code & 0b00001000) != 0;
    let ctrl = (code & 0b00010000) != 0;
    let btn_code = code & 0b11;
    let motion = code & 0b00100000 != 0;
    let scroll = code & 0b01000000 != 0;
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
    let byte = std::str::from_utf8(byte)
        .map_err(|_| MError::UnknownSeq)?
        .parse()
        .map_err(|_| MError::UnknownSeq)?;
    Ok(byte)
}

pub fn poll_event(timeout: i32) -> Result<Option<Event>, MError> {
    let var = poll_input(timeout)?;
    if var == false {
        return Ok(None);
    }
    let event = read_event()?;
    Ok(Some(event))
}

pub fn get_winsize() -> Result<Winsize, MError> {
    let mut size = MaybeUninit::<Winsize>::uninit();
    let result = unsafe { ioctl(0, TIOCGWINSZ, size.as_mut_ptr()) };
    if result == -1 {
        return Err(MError::Something);
    }
    unsafe { Ok(size.assume_init()) }
}

pub fn mouse_enable() {
    print!("\x1b[?1003h");
    print!("\x1b[?1006h");
}

pub fn mouse_disable() {
    print!("\x1b[?1003l");
    print!("\x1b[?1006l");
}
