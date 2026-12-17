use crate::MError;
use crate::ffi::*;

#[test]
fn printable_ascii() {
    for byte in b'!'..=b'~' {
        assert_eq!(key_match(byte), Ok(KeyEvent::new(Keys::Char(byte as char))));
    }
}
#[test]
fn special_keys() {
    for (byte, key) in [
        (10, Keys::Enter),
        (13, Keys::Enter),
        (8, Keys::Backspace),
        (127, Keys::Backspace),
        (9, Keys::Tab),
        (32, Keys::Space),
        (27, Keys::Escape),
    ] {
        assert_eq!(key_match(byte), Ok(KeyEvent::new(key)));
    }
}
#[test]
fn flow_control_keys() {
    for (byte, ch) in [(17, 'q'), (19, 's')] {
        let event = key_match(byte).unwrap();
        assert_eq!(event.key, Keys::Char(ch));
        assert!(event.modifiers.ctrl);
    }
}
#[test]
fn navigation() {
    for (suffix, key) in [
        ("A", Keys::Up),
        ("B", Keys::Down),
        ("C", Keys::Right),
        ("D", Keys::Left),
        ("H", Keys::Home),
        ("F", Keys::End),
        ("2~", Keys::Insert),
        ("3~", Keys::Delete),
        ("5~", Keys::PageUp),
        ("6~", Keys::PageDown),
    ] {
        assert_eq!(
            seq_match(format!("\x1b[{suffix}").as_bytes()),
            Ok(KeyEvent::new(key))
        );
    }
}
#[test]
fn function_keys() {
    for (i, suffix) in [
        "OP", "OQ", "OR", "OS", "[15~", "[17~", "[18~", "[19~", "[20~", "[21~", "[23~", "[24~",
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(
            seq_match(format!("\x1b{suffix}").as_bytes()),
            Ok(KeyEvent::new(Keys::Func(i as u8 + 1)))
        );
    }
}
fn expected(mask: u8) -> Modifiers {
    Modifiers {
        shift: matches!(mask, 1 | 3 | 5 | 7),
        alt: matches!(mask, 2 | 3 | 6 | 7),
        ctrl: mask >= 4,
    }
}
#[test]
fn keyboard_modifiers() {
    for mask in 0..8 {
        let key = seq_match(format!("\x1b[1;{}D", mask + 1).as_bytes()).unwrap();
        assert_eq!(key.key, Keys::Left);
        assert_eq!(key.modifiers, expected(mask));
    }
}
#[test]
fn invalid_keys() {
    for byte in [0, 28, 128, 255] {
        assert!(key_match(byte).is_err());
    }
    for seq in [
        "",
        "\x1b",
        "\x1b[",
        "\x1bO",
        "\x1b[1;",
        "\x1b[1;0A",
        "\x1b[1;9B",
        "\x1b[1;2Z",
        "\x1b[99~",
        "[A",
    ] {
        assert_eq!(seq_match(seq.as_bytes()), Err(MError::UnknownSeq));
    }
}
fn mouse(body: &str) -> Result<MouseEvt, MError> {
    mouse_match(format!("\x1b[<{body}").as_bytes())
}
#[test]
fn buttons() {
    for (code, btn) in [
        (0, MouseBtn::Left),
        (1, MouseBtn::Middle),
        (2, MouseBtn::Right),
    ] {
        assert_eq!(
            mouse(&format!("{code};1;1M")).unwrap().action,
            MouseAct::Press(btn)
        );
        assert_eq!(
            mouse(&format!("{code};1;1m")).unwrap().action,
            MouseAct::Release(btn)
        );
        assert_eq!(
            mouse(&format!("{};1;1M", code + 32)).unwrap().action,
            MouseAct::Drag(btn)
        );
    }
}
#[test]
fn motion_and_wheel() {
    for (code, action) in [
        (35, MouseAct::Move),
        (64, MouseAct::ScrollUp),
        (65, MouseAct::ScrollDown),
    ] {
        assert_eq!(mouse(&format!("{code};1;1M")).unwrap().action, action);
    }
}
#[test]
fn mouse_modifiers() {
    for mask in 0..8 {
        let event = mouse(&format!("{};1;1M", 4 * mask + 2)).unwrap();
        assert_eq!(event.action, MouseAct::Press(MouseBtn::Right));
        assert_eq!(event.modifiers, expected(mask));
    }
}
#[test]
fn cell_coordinates() {
    for (body, col, row) in [
        ("0;1;1M", 0, 0),
        ("0;123;45M", 122, 44),
        ("0;65535;1M", 65534, 0),
    ] {
        let event = mouse(body).unwrap();
        assert_eq!((event.col, event.row), (col, row));
    }
}
#[test]
fn malformed_reports() {
    for seq in ["", "\x1b[", "\x1b[M0;1;1M", "<0;1;1M"] {
        assert!(mouse_match(seq.as_bytes()).is_err());
    }
    for body in [
        "",
        "M",
        "0;1;1",
        "0;1;1x",
        "0;1M",
        "0;1;1;2M",
        ";1;1M",
        "0;;1M",
        "0;1;M",
        "x;1;1M",
        "0;+1;1M",
        "0;1;-2M",
        "0;0;1M",
        "0;1;0M",
        "65536;1;1M",
        "0;65536;1M",
        "0;1;999999999999M",
    ] {
        assert_eq!(mouse(body), Err(MError::UnknownSeq), "{body}");
    }
}
#[test]
fn unsupported_actions() {
    for body in [
        "3;1;1M", "66;1;1M", "67;1;1M", "96;1;1M", "128;1;1M", "256;1;1M", "32;1;1m", "64;1;1m",
    ] {
        assert!(mouse(body).is_err(), "{body}");
    }
}
#[test]
#[cfg(all(target_arch = "x86_64", target_os = "linux", target_env = "gnu"))]
fn linux_layout() {
    assert_eq!(size_of::<Termios>(), 60);
    assert_eq!(size_of::<Winsize>(), 8);
    assert_eq!(size_of::<crate::raw::PollFd>(), 8);
    assert_eq!(std::mem::offset_of!(Termios, c_cc), 17);
    assert_eq!(std::mem::offset_of!(Termios, c_ispeed), 52);
}

#[test]
fn noncanonical_settings_preserve_other_flags() {
    use crate::constants::{ECHO, ICANON, IXON, VMIN, VTIME};
    let original = Termios {
        c_iflag: u32::MAX,
        c_oflag: 1,
        c_cflag: 2,
        c_lflag: u32::MAX,
        c_line: 0,
        c_cc: [9; 32],
        c_ispeed: 3,
        c_ospeed: 4,
    };
    let settings = noncanonical_mode(original);
    assert_eq!(settings.c_iflag, !IXON);
    assert_eq!(settings.c_lflag, !(ICANON | ECHO));
    let mut expected = original.c_cc;
    expected[VMIN] = 1;
    expected[VTIME] = 0;
    assert_eq!(settings.c_cc, expected);
}
