use std::ffi::c_void;
unsafe extern "C" {
    pub(crate) fn getpid() -> i32;
    pub(crate) fn tcgetattr(fd: i32, termios_p: *mut Termios) -> i32;
    pub(crate) fn tcsetattr(fd: i32, optional_actions: i32, termios_p: *const Termios) -> i32;
    pub(crate) fn poll(fds: *mut PollFd, nfds: usize, timeout: i32) -> i32;
    pub(crate) fn read(fd: i32, buf: *mut c_void, count: usize) -> isize;
    pub(crate) fn ioctl(fd: i32, op: usize, ...) -> i32;
}

/// Opaque x86-64 Linux glibc terminal settings.
#[derive(Debug, Copy, Clone)]
#[repr(C)]
pub struct Termios {
    pub(crate) c_iflag: u32,
    pub(crate) c_oflag: u32,
    pub(crate) c_cflag: u32,
    pub(crate) c_lflag: u32,
    pub(crate) c_line: u8,
    pub(crate) c_cc: [u8; 32],
    pub(crate) c_ispeed: u32,
    pub(crate) c_ospeed: u32,
}

#[repr(C)]
pub(crate) struct PollFd {
    pub(crate) fd: i32,
    pub(crate) events: i16,
    pub(crate) revents: i16,
}

/// Linux window dimensions returned by TIOCGWINSZ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Winsize {
    /// Height in cells.
    pub ws_row: u16,
    /// Width in cells.
    pub ws_col: u16,
    /// Width in pixels, possibly zero.
    pub ws_xpixel: u16,
    /// Height in pixels, possibly zero.
    pub ws_ypixel: u16,
}

/// Returns the process ID through glibc.
pub fn get_pid() -> i32 {
    // SAFETY: getpid takes no arguments.
    unsafe { getpid() }
}

/// Prints the Termios size and field offsets for ABI diagnostics.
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
