use mephi::ffi::{get_termios, noncanonical_mode, read_key, set_termios, TerminalGuard};
fn main() {
    let original = get_termios().unwrap();
    let modified = noncanonical_mode(original);
    set_termios(&modified).unwrap();
    let result = read_key();
    println!("key: {:?}", result);
    set_termios(&original).unwrap();
        let _guard = TerminalGuard::new().unwrap();
        let key = read_key();
        println!("Key: {:?}", key);
}