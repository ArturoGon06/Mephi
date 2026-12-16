use std::mem::MaybeUninit;
use crate::error::MError;
use std::ffi::c_void;

const TCSANOW: i32 = 0;
const ICANON: u32 = 0x0002;
const ECHO: u32 = 0x0008;
const POLLIN: i16 = 0x0001;
const VMIN: usize = 6;
const VTIME: usize = 5;
const POLLERR: i16 = 0x008;
const POLLHUP: i16 = 0x010;
const POLLNVAL: i16 = 0x020;


unsafe extern "C" {
    fn getpid() -> i32;
    fn tcgetattr(fd: i32, termios_p: *mut Termios) -> i32;
    fn tcsetattr(fd: i32, optional_actions: i32, termios_p: *const Termios) -> i32;
    fn poll(fds: *mut PollFd, nfds: usize, timeout: i32) -> i32;
    fn read(fd: i32, buf: *mut c_void, count: usize) -> isize;}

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

pub struct TerminalGuard {
    original: Termios,
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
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

pub fn get_pid() -> i32 {
    unsafe { getpid() }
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
    let result = unsafe {
        tcgetattr(0, settings.as_mut_ptr())
    };
    if result == -1 {
        return Err(MError::Something);
    }
    unsafe {
        Ok(settings.assume_init())
    }
}

pub fn set_termios(termios: &Termios) -> Result<(), MError> {
    let result = unsafe {
        tcsetattr(0, TCSANOW, termios)
    };
    if result == -1 {
        return Err(MError::Something);
    }
    Ok(())
}

pub fn noncanonical_mode(mut settings: Termios) -> Termios {
    settings.c_lflag &= !(ICANON | ECHO);
    settings.c_cc[VMIN] = 1;
    settings.c_cc[VTIME] = 0;
    settings
}

pub fn read_key() -> Result<u8, MError> {
    let mut key = [0_u8; 1];
    let result = unsafe {
        read(0, key.as_mut_ptr().cast::<c_void>(), 1)
    };
    if result == -1 {
        return Err(MError::Something);
    }
    if result == 0 {
        return Err(MError::Something);
    }
    Ok(key[0])
}

pub fn key_match(byte: u8) -> Result<Keys, MError> {
    match byte {
        27 => Ok(Keys::Escape),
        10 | 13 => Ok(Keys::Enter),
        8 | 127 => Ok(Keys::Backspace),
        32 => Ok(Keys::Space),
        9 => Ok(Keys::Tab),
        33..=126 => Ok(Keys::Char(byte as char)),
        _ => Err(MError::Something),
    }
}

pub fn poll_input(timeout: i32) -> Result<bool, MError> {
    let mut pollfd = PollFd {
        fd: 0,
        events: POLLIN,
        revents: 0,
    };
    let result = unsafe {
        poll(&mut pollfd, 1, timeout)
    };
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

pub fn read_event() -> Result<Keys, MError> {
    let key = read_key()?;
    if key != 27 {
        return key_match(key);
    }
    if !poll_input(20)? {
        return Ok(Keys::Escape);
    }
    let second = read_key()?;
    if second == 91 {
        if !poll_input(20)? {
            return Err(MError::IncompleteSeq);
        }
        let third = read_key()?;
        return match third {
            65 => Ok(Keys::Up),
            66 => Ok(Keys::Down),
            67 => Ok(Keys::Right),
            68 => Ok(Keys::Left),
            72 => Ok(Keys::Home),
            70 => Ok(Keys::End),
            50 | 51 | 53 | 54 => {
                if !poll_input(20)? {
                    return Err(MError::IncompleteSeq);
                }
                let fourth = read_key()?;
                if fourth != 126 {
                    return Err(MError::UnknownSeq);
                }
                match third {
                    50 => Ok(Keys::Insert),
                    51 => Ok(Keys::Delete),
                    53 => Ok(Keys::PageUp),
                    54 => Ok(Keys::PageDown),
                    _ => Err(MError::UnknownSeq),
                }
            }
            _ => Err(MError::UnknownSeq),
        };
    }
    Err(MError::UnknownSeq)
}   