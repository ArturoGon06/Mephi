use std::io::{self, Read};
use std::mem::MaybeUninit;
use crate::error::MError;

const TCSANOW: i32 = 0;
const ICANON: u32 = 0x0002;
const ECHO: u32 = 0x0008;
const VMIN: usize = 6;
const VTIME: usize = 5;


unsafe extern "C" {
    fn getpid() -> i32;
    fn tcgetattr(fd: i32, termios_p: *mut Termios) -> i32;
    fn tcsetattr(fd: i32, optional_actions: i32, termios_p: *const Termios) -> i32;
}

pub enum Keys {
    Char(char),
    Special(char),
    Nav(char),
    Func(char),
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

pub fn check_size() {
    let size = std::mem::size_of::<Termios>();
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
    io::stdin().read_exact(&mut key)
        .map_err(|_| MError::Something)?;
    Ok(key[0])
}