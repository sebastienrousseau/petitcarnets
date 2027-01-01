//! The decoder against Bubble Tea's own: every line of
//! `tests/fixtures/input.tsv`, written by `scripts/input-fixture` from Go,
//! must come out the same here.

use super::scanner::Scanner;
use super::*;
use crate::mouse::Mouse;
use std::fmt::Write as _;

/// Bytes as lower-case hex.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Hex back to bytes.
fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

/// A code as the fixture writes it.
fn code(c: KeyCode) -> String {
    match c.rune() {
        r if r >= 0x11_0000 => format!("K{}", r - 0x11_0000),
        r => format!("U+{r:04X}"),
    }
}

fn key(k: &Key) -> String {
    let opt = |c: Option<KeyCode>| c.map_or_else(|| "-".to_string(), code);
    format!(
        "code={} text={} mod={} shifted={} base={} repeat={} str={} ks={}",
        code(k.code),
        hex(k.text.as_bytes()),
        k.mods.bits(),
        opt(k.shifted_code),
        opt(k.base_code),
        k.is_repeat,
        hex(k.to_string().as_bytes()),
        hex(k.keystroke().as_bytes()),
    )
}

fn mouse(kind: &str, m: &Mouse, text: &str) -> String {
    format!(
        "{kind} x={} y={} button={} mod={} str={}",
        m.x,
        m.y,
        m.button.name(),
        m.mods.bits(),
        hex(text.as_bytes())
    )
}

fn colour(kind: &str, c: crate::color::Rgb) -> String {
    format!(
        "{kind} #{:02x}{:02x}{:02x} dark={}",
        c.r,
        c.g,
        c.b,
        c.is_dark()
    )
}

/// An event as the fixture writes it.
fn event(e: &Event) -> String {
    match e {
        Event::Input(input) => input_text(input),
        Event::Unknown => "other UnknownEvent".into(),
        Event::Other(name) => format!("other {name}"),
        Event::NoColour("ForegroundColorEvent") => "fg nil".into(),
        Event::NoColour("BackgroundColorEvent") => "bg nil".into(),
        Event::NoColour(_) => "cursor-colour nil".into(),
        Event::Ignored | Event::Multi(_) => format!("unexpected {e:?}"),
    }
}

fn input_text(input: &Input) -> String {
    match input {
        Input::KeyPress(k) => format!("press {}", key(k)),
        Input::KeyRelease(k) => format!("release {}", key(k)),
        Input::MouseClick(m) => mouse("click", m, &m.to_string()),
        Input::MouseRelease(m) => mouse("mouse-release", m, &m.to_string()),
        Input::MouseWheel(m) => mouse("wheel", m, &m.to_string()),
        Input::MouseMotion(m) => mouse("motion", m, &m.motion_string()),
        Input::Paste(p) => format!("paste {}", hex(p.as_bytes())),
        Input::PasteStart => "paste-start".into(),
        Input::PasteEnd => "paste-end".into(),
        input => reply_text(input),
    }
}

fn reply_text(input: &Input) -> String {
    match input {
        Input::Focus => "focus".into(),
        Input::Blur => "blur".into(),
        Input::CursorPosition { x, y } => format!("cursor x={x} y={y}"),
        Input::KeyboardEnhancements(r) => format!("keyboard flags={}", r.flags),
        Input::ModeReport { mode, value } => {
            let (dec, n) = match mode {
                crate::mode::ReportedMode::Dec(n) => (true, n),
                crate::mode::ReportedMode::Ansi(n) => (false, n),
            };
            format!("mode dec={dec} mode={n} value={}", u8::from(*value))
        }
        // Go names the status reply; here both reach the program alike.
        Input::UnknownOsc {
            command: Some(7501),
            data,
        } if data.starts_with('?') => "other ProgramStatusSupportEvent".into(),
        Input::UnknownOsc { .. } => "other UnknownOscEvent".into(),
        Input::TerminalVersion(v) => format!("version {}", hex(v.as_bytes())),
        Input::ForegroundColor(c) => colour("fg", *c),
        Input::BackgroundColor(c) => colour("bg", *c),
        Input::CursorColor(c) => colour("cursor-colour", *c),
        input => other_reply_text(input),
    }
}

/// A list of numbers, comma separated.
fn ints(v: &[i64]) -> String {
    v.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn other_reply_text(input: &Input) -> String {
    match input {
        Input::Clipboard { content, selection } => format!(
            "clipboard sel={} content={}",
            u8::from(*selection),
            hex(content.as_bytes())
        ),
        Input::Capability(c) => format!("capability {}", hex(c.as_bytes())),
        Input::PrimaryDeviceAttributes(v) => format!("da1 {}", ints(v)),
        Input::SecondaryDeviceAttributes(v) => format!("da2 {}", ints(v)),
        Input::TertiaryDeviceAttributes(id) => format!("da3 {}", hex(id.as_bytes())),
        Input::ColorScheme(crate::msg::ColorScheme::Dark) => "scheme dark".into(),
        Input::ColorScheme(crate::msg::ColorScheme::Light) => "scheme light".into(),
        Input::Resize(s) => format!("window-size w={} h={}", s.width, s.height),
        Input::PixelSize(s) => format!("pixel-size w={} h={}", s.width, s.height),
        Input::CellSize(s) => format!("cell-size w={} h={}", s.width, s.height),
        other => format!("unexpected {other:?}"),
    }
}

/// Feeds `chunks` as Go's reader does: one scan per read, then one
/// expired scan at the end of input.
pub(super) fn replay(chunks: &[Vec<u8>]) -> Vec<Event> {
    let mut scanner = Scanner::default();
    let (mut pending, mut events) = (Vec::new(), Vec::new());
    for chunk in chunks {
        pending.extend_from_slice(chunk);
        let used = scanner.scan(&pending, false, &mut events);
        let _ = pending.drain(..used);
    }
    let _ = scanner.scan(&pending, true, &mut events);
    events
}

/// The fixture's lines: input chunks and the expected line.
pub(super) fn fixture() -> Vec<(Vec<Vec<u8>>, String)> {
    let text = include_str!("../../tests/fixtures/input.tsv");
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|line| {
            let input = line.split('\t').next().unwrap();
            let chunks = input.split(' ').map(unhex).collect();
            (chunks, line.to_string())
        })
        .collect()
}

/// The line the Rust decoder writes for `chunks`.
fn line(chunks: &[Vec<u8>]) -> String {
    let input: Vec<String> = chunks.iter().map(|c| hex(c)).collect();
    let mut fields = vec![input.join(" ")];
    fields.extend(replay(chunks).iter().map(event));
    fields.join("\t")
}

#[test]
fn every_fixture_line_matches_bubble_tea() {
    let lines = fixture();
    assert!(lines.len() >= 500, "{} lines", lines.len());
    let wrong: Vec<String> = lines
        .iter()
        .filter_map(|(chunks, want)| {
            let got = line(chunks);
            (got != *want).then(|| format!("want {want}\n got {got}"))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of {} lines differ:\n{}",
        wrong.len(),
        lines.len(),
        wrong.join("\n")
    );
}

/// What an OSC that petitcarnets does not read becomes.
fn unknown_osc(bytes: &[u8]) -> Option<(usize, Option<u32>, String)> {
    match strings::osc(bytes) {
        (n, Event::Input(Input::UnknownOsc { command, data })) => Some((n, command, data)),
        _ => None,
    }
}

#[test]
fn an_unknown_osc_is_handed_on_split_at_the_first_semicolon() {
    for (bytes, command, data) in [
        (&b"\x1b]7501;select=4\x1b\\"[..], Some(7501), "select=4"),
        (b"\x1b]7501;a;b\x07", Some(7501), "a;b"),
        (b"\x9d99;x\x9c", Some(99), "x"),
        (b"\x1b]lname\x07", None, "lname"),
        (b"\x1b]1;\xff\x07", Some(1), "\u{fffd}"),
        (b"\x1b]104\x07", Some(104), ""),
        // A number too long for a command is no command.
        (b"\x1b]4294967296;x\x07", None, "x"),
    ] {
        let want = Some((bytes.len(), command, data.to_owned()));
        assert_eq!(unknown_osc(bytes), want, "{bytes:?}");
    }
}

#[test]
fn a_cancelled_or_unfinished_osc_is_not_handed_on() {
    for bytes in [
        &b"\x1b]7501;select=4"[..],
        b"\x1b]7501;select=4\x18",
        b"\x1b]7501;select=4\x1bx",
        b"\x1b]7501;\x07",
    ] {
        assert_eq!(unknown_osc(bytes), None, "{bytes:?}");
    }
}
