use std::arch::asm;

pub fn asm_get_pid() -> i64 {
    let asmid: i64;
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
