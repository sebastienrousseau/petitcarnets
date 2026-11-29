//! Mode sequences, and how a change of view turns modes on and off.

use super::*;
use crate::backend::TestBackend;
use crate::color::Rgb;
use crate::mouse::MouseMode;
use crate::view::{ProgressBar, ProgressBarState, View};

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn each_mode_has_bubble_teas_bytes() {
    let cases = [
        (TerminalMode::BracketedPaste, "\x1b[?2004h", "\x1b[?2004l"),
        (TerminalMode::ReportFocus, "\x1b[?1004h", "\x1b[?1004l"),
        (
            TerminalMode::MouseCellMotion,
            "\x1b[?1002h\x1b[?1006h",
            "\x1b[?1002l\x1b[?1003l\x1b[?1006l",
        ),
        (
            TerminalMode::MouseAllMotion,
            "\x1b[?1003h\x1b[?1006h",
            "\x1b[?1002l\x1b[?1003l\x1b[?1006l",
        ),
        (
            TerminalMode::KeyboardEnhancements(3),
            "\x1b[>4;2m\x1b[>3u",
            "\x1b[>4m\x1b[<u",
        ),
        (TerminalMode::KeyboardFlags(31), "\x1b[>4;2m\x1b[=31;1u", ""),
        (TerminalMode::AltScreen, "\x1b[?1049h", "\x1b[?1049l"),
        (TerminalMode::NoAutowrap, "\x1b[?7l", "\x1b[?7h"),
        (TerminalMode::UnicodeCore, "\x1b[?2027h", "\x1b[?2027l"),
        (
            TerminalMode::SavedTitle,
            "\x1b[22;2t",
            "\x1b]2;\x07\x1b[23;2t",
        ),
        (TerminalMode::CursorStyle(6), "\x1b[6 q", "\x1b[0 q"),
        (
            TerminalMode::ForegroundColor(Rgb::new(1, 2, 255)),
            "\x1b]10;#0102ff\x07",
            "\x1b]110\x07",
        ),
        (
            TerminalMode::BackgroundColor(Rgb::new(0, 0, 0)),
            "\x1b]11;#000000\x07",
            "\x1b]111\x07",
        ),
        (
            TerminalMode::CursorColor(Rgb::new(16, 32, 48)),
            "\x1b]12;#102030\x07",
            "\x1b]112\x07",
        ),
        (
            TerminalMode::ProgressBar(ProgressBar::new(ProgressBarState::Warning, 120)),
            "\x1b]9;4;4;100\x07",
            "\x1b]9;4;0\x07",
        ),
    ];
    for (mode, on, off) in cases {
        assert_eq!(text(&mode.sequence(true)), on, "{mode:?} on");
        assert_eq!(text(&mode.sequence(false)), off, "{mode:?} off");
    }
}

#[test]
fn keyboard_flags_always_disambiguate() {
    assert_eq!(KeyboardEnhancements::default().flags(), 1);
    let all = KeyboardEnhancements::new()
        .report_event_types(true)
        .report_alternate_keys(true)
        .report_all_keys_as_escape_codes(true)
        .report_associated_text(true);
    assert_eq!(all.flags(), 31);
    assert_eq!(
        KeyboardEnhancements::new()
            .report_alternate_keys(true)
            .flags(),
        5
    );
    let report = KeyboardEnhancementsReport { flags: 3 };
    assert!(report.supports_key_disambiguation() && report.supports_event_types());
    assert!(!report.supports_alternate_keys() && !report.supports_associated_text());
    assert!(!KeyboardEnhancementsReport { flags: -1 }.supports_key_disambiguation());
}

/// The bytes `views`, applied in turn and then cleared, write.
fn applied(views: &[View]) -> Vec<String> {
    let mut backend = TestBackend::new(10, 3);
    let screen = backend.screen();
    let mut modes = Modes::default();
    let mut out = Vec::new();
    let mut seen = 0;
    let mut step = |modes: &mut Modes, backend: &mut TestBackend, view: Option<&View>| {
        match view {
            Some(view) => modes.apply(view, backend).unwrap(),
            None => modes.clear(backend).unwrap(),
        }
        let raw = screen.raw();
        out.push(raw[seen..].to_string());
        seen = raw.len();
    };
    for view in views {
        step(&mut modes, &mut backend, Some(view));
    }
    step(&mut modes, &mut backend, None);
    out
}

#[test]
fn a_view_change_turns_on_and_off_only_what_changed() {
    let plain = View::default();
    let cell = View::default().with_mouse_mode(MouseMode::CellMotion);
    let all = cell
        .clone()
        .with_mouse_mode(MouseMode::AllMotion)
        .with_report_focus(true);
    let steps = applied(&[plain.clone(), plain, cell, all.clone(), all]);
    assert_eq!(
        steps[0], "\x1b[?7l\x1b[?2004h\x1b[>4;2m\x1b[>1u",
        "autowrap goes off first, for the renderer"
    );
    assert_eq!(steps[1], "", "same view, nothing written");
    assert_eq!(steps[2], "\x1b[?1002h\x1b[?1006h");
    assert_eq!(
        steps[3],
        "\x1b[?1004h\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?1003h\x1b[?1006h"
    );
    assert_eq!(steps[4], "");
    assert_eq!(
        steps[5], "\x1b[>4m\x1b[<u\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?1004l\x1b[?2004l\x1b[?7h",
        "the end turns everything off, newest first"
    );
}

#[test]
fn title_colours_cursor_and_progress_follow_the_view() {
    use crate::view::Cursor;
    let plain = View::default();
    let dressed = View::default()
        .with_window_title("hi")
        .with_foreground_color(Rgb::new(255, 0, 0))
        .with_cursor(Cursor::new(0, 0).with_blink(false))
        .with_progress_bar(ProgressBar::new(ProgressBarState::Default, 40));
    let steps = applied(&[plain.clone(), dressed.clone(), dressed, plain]);
    assert_eq!(
        steps[1],
        "\x1b]10;#ff0000\x07\x1b[2 q\x1b]9;4;1;40\x07\x1b[22;2t\x1b]2;hi\x07"
    );
    assert_eq!(steps[2], "");
    assert_eq!(
        steps[3], "\x1b]110\x07\x1b[0 q\x1b]9;4;0\x07\x1b]2;\x07",
        "an emptied title is written as Bubble Tea writes it"
    );
    assert!(
        steps[4].contains("\x1b]2;\x07\x1b[23;2t"),
        "the saved title comes back"
    );
}

#[test]
fn switching_screens_pops_and_pushes_the_keyboard_entry() {
    let mut backend = TestBackend::new(10, 3);
    let screen = backend.screen();
    let mut modes = Modes::default();
    modes.apply(&View::default(), &mut backend).unwrap();
    let before = screen.raw().len();
    modes.switch_screen(true, &mut backend).unwrap();
    modes.apply(&View::default(), &mut backend).unwrap();
    assert_eq!(
        &screen.raw()[before..],
        "\x1b[>4m\x1b[<u\x1b[?1049h\x1b[>4;2m\x1b[>1u"
    );
    modes.clear(&mut backend).unwrap();
    assert!(screen.raw().ends_with("\x1b[?1049l\x1b[?7h"));
}

#[test]
fn clearing_before_any_view_writes_nothing() {
    assert_eq!(applied(&[]), [""]);
}

#[test]
fn mode_settings_round_trip() {
    for v in 0..=u8::MAX {
        assert_eq!(u8::from(ModeSetting::from(v)), v);
    }
    assert_eq!(ModeSetting::from(2), ModeSetting::Reset);
}

#[test]
fn a_hand_over_turns_everything_off_and_back_on_in_the_first_order() {
    let mut backend = TestBackend::new(10, 3);
    let screen = backend.screen();
    let mut modes = Modes::default();
    modes.switch_screen(true, &mut backend).unwrap();
    let view = View::default()
        .with_mouse_mode(MouseMode::CellMotion)
        .with_window_title("t");
    modes.apply(&view, &mut backend).unwrap();
    let before = screen.raw().len();
    modes.release(&mut backend).unwrap();
    let off = screen.raw()[before..].to_string();
    assert_eq!(
        off,
        "\x1b[>4m\x1b[<u\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?2004l\
         \x1b]2;\x07\x1b[23;2t\x1b[?7h\x1b[?1049l"
    );
    let before = screen.raw().len();
    modes.resume(&mut backend).unwrap();
    assert_eq!(
        &screen.raw()[before..],
        "\x1b[?1049h\x1b[?7l\x1b[22;2t\x1b[?2004h\x1b[?1002h\x1b[?1006h\x1b[>4;2m\x1b[>1u\
         \x1b]2;t\x07"
    );
    modes.clear(&mut backend).unwrap();
    assert!(screen.raw().ends_with(&off), "the end turns off the same");
}

#[test]
fn view_colours_come_down_to_the_profile() {
    let mut backend = TestBackend::new(10, 3);
    let screen = backend.screen();
    let mut modes = Modes::default();
    modes.set_color_profile(crate::color::ColorProfile::Ansi256);
    let view = View::default().with_background_color(Rgb::new(0x12, 0x34, 0x56));
    modes.apply(&view, &mut backend).unwrap();
    assert!(
        screen.raw().contains("\x1b]11;#005f5f\x07"),
        "{:?}",
        screen.raw()
    );
    let mut modes = Modes::default();
    modes.set_color_profile(crate::color::ColorProfile::Ascii);
    let before = screen.raw().len();
    modes.apply(&view, &mut backend).unwrap();
    assert!(!screen.raw()[before..].contains("\x1b]11;"));
}

#[test]
fn each_enhancement_sets_its_own_flag_once() {
    let e = KeyboardEnhancements::new();
    assert_eq!(
        e.report_event_types(true).report_event_types(true).flags(),
        3
    );
    assert_eq!(e.report_all_keys_as_escape_codes(true).flags(), 9);
    assert_eq!(
        e.report_all_keys_as_escape_codes(true)
            .report_all_keys_as_escape_codes(true)
            .flags(),
        9
    );
    assert_eq!(
        e.report_associated_text(true)
            .report_associated_text(true)
            .flags(),
        17
    );
}

#[test]
fn an_enhancement_turned_off_clears_only_its_flag() {
    let all = KeyboardEnhancements::new()
        .report_event_types(true)
        .report_alternate_keys(true);
    assert_eq!(all.report_event_types(false).flags(), 1 | 4);
    assert_eq!(all.report_alternate_keys(false).flags(), 1 | 2);
    assert_eq!(
        KeyboardEnhancements::new()
            .report_associated_text(false)
            .flags(),
        1
    );
}

#[test]
fn a_report_reads_each_flag_on_its_own() {
    let support = |flags| {
        let r = KeyboardEnhancementsReport { flags };
        [
            r.supports_key_disambiguation(),
            r.supports_event_types(),
            r.supports_alternate_keys(),
            r.supports_all_keys_as_escape_codes(),
            r.supports_associated_text(),
        ]
    };
    assert_eq!(support(0), [false; 5]);
    assert_eq!(support(1), [true, false, false, false, false]);
    assert_eq!(support(2), [true, true, false, false, false]);
    assert_eq!(support(4), [true, false, true, false, false]);
    assert_eq!(support(8), [true, false, false, true, false]);
    assert_eq!(support(16), [true, false, false, false, true]);
    assert_eq!(support(31), [true; 5]);
    assert_eq!(support(-1), [false, true, true, true, true], "bits of -1");
}
