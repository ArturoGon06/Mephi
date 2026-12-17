//! Experimental Linux x86-64 assembly helpers.

use std::arch::asm;

/// Returns the process ID using the Linux x86-64 syscall ABI.
pub fn asm_get_pid() -> i64 {
    let asmid: i64;
    // SAFETY: getpid takes no pointers and syscall clobbers rcx and r11.
    unsafe {
        asm! {
        "syscall",
        inout("rax")
        39i64 => asmid,
        out("rcx")
        _,
        out("r11") _
        }
        asmid
    }
}
