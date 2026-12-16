use mephi::ffi::{read_event, TerminalGuard};
fn main() {
        let _guard = TerminalGuard::new().unwrap();
        let event = read_event();
        println!("Key: {:?}", event);
}