# Mephi

Mephi is a lightweight terminal input library for Rust TUIs. It uses the standard
library and direct system C calls to keep the Cargo dependency tree empty.
The termios layout, constants and experimental assembly target **x86-64 Linux
with glibc**. Other platforms are unverified.

## Installation

Use a Rust toolchain with edition 2024 support. For a sibling checkout add
this to your application's Cargo.toml, adjusting the path as needed.

```toml
[dependencies]
mephi = { path = "../mephi" }
```

## Blocking keyboard input

Keep one guard alive while reading from terminal stdin. It disables canonical
input, echo and software flow control so Ctrl+S and Ctrl+Q reach the application.
Use a single stdin reader. The original imports under `mephi::ffi` also work.

```no_run
use mephi::{Event, MError, TerminalGuard, read_event};

fn main() -> Result<(), MError> {
    let _guard = TerminalGuard::new()?;
    if let Event::Key(key) = read_event()? {
        println!("{key:?}");
    }
    Ok(())
}
```

## Keyboard, mouse and resize events

Use a terminal supporting SGR and all-motion reporting on stdout. Mouse columns
and rows start at zero in the top left. Reports cover presses, releases, drags,
movement, vertical scrolling and Shift, Alt and Control combinations.

```no_run
use mephi::{Event, EventReader, Keys, MError, TerminalGuard, mouse_enable};

fn main() -> Result<(), MError> {
    let _guard = TerminalGuard::new()?;
    mouse_enable();
    let mut reader = EventReader::new()?;
    loop {
        match reader.poll(100)? {
            Some(Event::Key(key)) if key.modifiers.ctrl && key.key == Keys::Char('q') => break,
            Some(Event::Key(key)) => println!("{key:?}"),
            Some(Event::Mouse(mouse)) => println!("{mouse:?}"),
            Some(Event::Resize(size)) => println!("{} columns, {} rows", size.ws_col, size.ws_row),
            None => continue,
        }
    }
    Ok(())
}
```

Returning normally with Ctrl+Q or unwinding drops the guard. It attempts to
disable mouse reporting and restore stdin. Output errors during mouse setup
and teardown are ignored. Drop is not guaranteed on signal termination,
abort or direct process exit. Terminal signals remain enabled, so use Ctrl+Q
instead of Ctrl+C.

## Timing and limitations

- Poll timeouts are milliseconds. Zero checks immediately, negative waits
  indefinitely and a positive timeout returns `None` if no event arrives.
  Even with zero timeout, Escape decoding can wait up to 20 ms per subsequent
  byte. Collection stops at 64 bytes. A slow sequence can split across events.
- EventReader samples dimensions via ioctl at most 50 ms apart while waiting
  for input, subject to scheduling. Intermediate sizes can be missed.
  Standalone poll_event and read_event only handle keyboard and mouse.
- Keyboard support includes printable ASCII, control bytes, navigation,
  F1–F12 and modified arrows, Home and End. UTF-8 text and extended keyboard
  protocols are unsupported. Some control bytes coincide with special keys.
  Unsupported sequences can return errors. Some I/O errors share MError::Something.

## Verification

Run `cargo test` for noninteractive decoder, layout and example checks.
Run `cargo check --all-targets`, `cargo clippy --all-targets` and
`cargo doc --no-deps` to check the build and documentation.
For a live check run `cargo run` in a terminal, try keys, dragging and scrolling,
resize while idle, then press Ctrl+Q and verify echo and mouse selection return.
