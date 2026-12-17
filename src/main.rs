use mephi::ffi::{poll_event, mouse_enable, TerminalGuard, Event, Keys, EventReader};
use std::io::Write;
fn main() {
    let _guard = TerminalGuard::new().unwrap();
    mouse_enable();
    let _guard = TerminalGuard::new().unwrap();
    mouse_enable();
    std::io::stdout().flush().unwrap();
    let mut reader = EventReader::new().unwrap();
    loop {
        match reader.poll(100) {
            Ok(Some(Event::Key(event))) => {
                if event.modifiers.ctrl == true && event.key == Keys::Char('q') {
                    break;
                }
                println!("{:?}", event);
            }
            Ok(Some(Event::Mouse(event))) => {
                println!("{:?}", event);
            }
            Ok(Some(Event::Resize(size))) => {
                println!("{:?}", size);
            }
            Ok(None) => {},
            Err(err) => eprintln!("{:?}", err),
        }
    }
}