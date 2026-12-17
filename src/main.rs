use mephi::{Event, EventReader, Keys, MError, TerminalGuard, mouse_enable};
fn main() -> Result<(), MError> {
    let _guard = TerminalGuard::new()?;
    mouse_enable();
    let mut reader = EventReader::new()?;
    loop {
        match reader.poll(100) {
            Ok(Some(Event::Key(key))) if key.modifiers.ctrl && key.key == Keys::Char('q') => break,
            Ok(Some(event)) => println!("{event:?}"),
            Ok(None) => {}
            Err(MError::UnknownSeq | MError::IncompleteSeq) => continue,
            Err(err) => return Err(err),
        }
    }
    Ok(())
}
