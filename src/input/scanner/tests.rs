//! The reader around the decoder: paste across reads, the escape
//! timeout on a simulated clock, and a deterministic fuzz run.

use super::*;
use crate::input::fuzz::{XorShift, check, one};
use crate::input::inputs;
use crate::key::{Key, KeyCode, KeyMod};

fn at(ms: u64) -> Instant {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    *START.get_or_init(Instant::now) + Duration::from_millis(ms)
}

fn feed(reader: &mut Reader, bytes: &[u8], ms: u64) -> Vec<Input> {
    inputs(reader.feed(bytes, at(ms))).collect()
}

fn expire(reader: &mut Reader, ms: u64) -> Vec<Input> {
    inputs(reader.expire(at(ms))).collect()
}

fn press(code: KeyCode, mods: KeyMod) -> Input {
    Input::KeyPress(Key::new(code).with_mods(mods))
}

#[test]
fn a_paste_split_across_reads_arrives_whole() {
    let mut reader = Reader::default();
    assert_eq!(feed(&mut reader, b"\x1b[200~hel", 0), [Input::PasteStart]);
    assert_eq!(feed(&mut reader, b"lo\r\nwor", 1), []);
    assert_eq!(
        feed(&mut reader, b"ld\x1b[20", 2),
        [],
        "the end mark is cut off"
    );
    assert_eq!(
        feed(&mut reader, b"1~x", 3),
        [
            Input::Paste("hello\rworld".replace('\r', "\r\n")),
            Input::PasteEnd,
            Input::KeyPress(Key::char('x')),
        ]
    );
    assert_eq!(reader.deadline(), None);
}

#[test]
fn a_paste_keeps_escape_sequences_as_text_and_drops_bad_bytes() {
    let mut reader = Reader::default();
    let events = feed(&mut reader, b"\x1b[200~a\x1b[Ab\xffc\x1b[201~", 0);
    assert_eq!(
        events,
        [Input::PasteStart],
        "a bad byte might be cut off UTF-8"
    );
    let paste = Input::Paste("a\x1b[Abc".into());
    assert_eq!(expire(&mut reader, 50), [paste, Input::PasteEnd]);
}

#[test]
fn a_lone_escape_waits_for_the_timeout() {
    let mut reader = Reader::default();
    assert_eq!(feed(&mut reader, b"\x1b", 0), []);
    assert_eq!(reader.deadline(), Some(at(50)));
    assert_eq!(expire(&mut reader, 49), [], "too early");
    assert_eq!(expire(&mut reader, 50), [press(KeyCode::Esc, KeyMod::NONE)]);
    assert_eq!(reader.deadline(), None, "nothing left, no timer");
}

#[test]
fn an_escape_followed_in_time_starts_a_sequence() {
    let mut reader = Reader::default();
    assert_eq!(feed(&mut reader, b"\x1b", 0), []);
    assert_eq!(
        feed(&mut reader, b"[A", 10),
        [press(KeyCode::Up, KeyMod::NONE)]
    );
    assert_eq!(feed(&mut reader, b"\x1ba", 20), [], "alt+a might go on");
    assert_eq!(
        expire(&mut reader, 70),
        [press(KeyCode::Char('a'), KeyMod::ALT)]
    );
}

#[test]
fn a_cut_off_sequence_is_dropped_after_the_timeout() {
    let mut reader = Reader::default();
    assert_eq!(
        feed(&mut reader, b"x\x1b[1;", 0),
        [Input::KeyPress(Key::char('x'))]
    );
    assert_eq!(reader.deadline(), Some(at(50)));
    assert_eq!(
        feed(&mut reader, b"5", 30),
        [],
        "more bytes push the deadline"
    );
    assert_eq!(reader.deadline(), Some(at(80)));
    assert_eq!(expire(&mut reader, 80), [], "unknown, so not a key");
    assert_eq!(reader.deadline(), None);
    assert_eq!(
        feed(&mut reader, b"y", 90),
        [Input::KeyPress(Key::char('y'))]
    );
}

/// A random byte.
fn byte(rng: &mut XorShift) -> u8 {
    rng.next().to_le_bytes()[0]
}

/// Bytes the decoder cares about, so random input hits its branches.
const INTERESTING: &[u8] =
    b"\x1b\x1b\x1b[[[]O_P^X;;;::<=>?$~^@umMRAtcy0123456789\x07\x9c\x9b\x8f\x18\xc3\xe2\xf0\x80";

fn random_input(rng: &mut XorShift, corpus: &[Vec<u8>]) -> Vec<u8> {
    let len = rng.below(48);
    match rng.below(3) {
        0 => (0..len).map(|_| byte(rng)).collect(),
        1 => (0..len)
            .map(|_| INTERESTING[rng.below(INTERESTING.len())])
            .collect(),
        _ => {
            let pick = corpus[rng.below(corpus.len())].clone();
            mutate(rng, pick)
        }
    }
}

/// A corpus input with a few bytes flipped, dropped, added or cut.
fn mutate(rng: &mut XorShift, mut bytes: Vec<u8>) -> Vec<u8> {
    for _ in 0..=rng.below(3) {
        let i = rng.below(bytes.len() + 1);
        match rng.below(4) {
            0 if i < bytes.len() => bytes[i] = byte(rng),
            1 if i < bytes.len() => drop(bytes.remove(i)),
            2 => bytes.insert(i, INTERESTING[rng.below(INTERESTING.len())]),
            _ => bytes.truncate(i),
        }
    }
    bytes
}

fn fuzz(runs: u64) {
    let corpus: Vec<Vec<u8>> = crate::input::tests::fixture()
        .into_iter()
        .map(|(chunks, _)| chunks.concat())
        .collect();
    let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
    for _ in 0..runs {
        let bytes = random_input(&mut rng, &corpus);
        check(&mut rng, &bytes);
    }
}

#[test]
fn fuzz_a_hundred_thousand_inputs() {
    fuzz(100_000);
}

/// Run with `cargo test --release --lib -- --ignored fuzz_ten_million`.
#[test]
#[ignore = "takes a while; CI runs it in release"]
fn fuzz_ten_million() {
    fuzz(10_000_000);
}

/// Every input the cargo-fuzz target has found a bug with, committed to
/// `fuzz/regressions/input/`, replayed as the target ran it.
#[test]
fn fuzz_regressions_replay() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/regressions/input");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    for entry in entries {
        one(&std::fs::read(entry.unwrap().path()).unwrap());
    }
}
