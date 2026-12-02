//! The `showcase` example: four components in one program. The
//! pipeline runs to the end on the virtual clock and runs again on r;
//! tabs switch by key, by digit and by mouse; the list filters; the
//! table moves; the notes take typing, q included; and every panel fits
//! the screen.

use super::check;
use super::showcase::{self, Model, STEP, STEPS, TABS};
use petitcarnets as tea;
use tea::style::{strip_ansi, width};
use tea::testing::TestProgram;
use tea::{Input, Key, KeyCode, Mouse, MouseButton};

const W: u16 = 72;
const H: u16 = 20;

fn start() -> TestProgram<Model> {
    TestProgram::new(showcase::new_model(), W, H)
}

fn tab(test: &mut TestProgram<Model>) {
    test.press(Key::new(KeyCode::Tab));
}

/// Runs the pipeline to the end and lets the bar settle.
fn finish(test: &mut TestProgram<Model>) {
    let steps = u32::try_from(STEPS.len()).unwrap();
    test.advance(STEP * steps);
    assert!(test.wait_for(STEP * 10, |t| !t.model().bar.is_animating()));
}

/// No row of the screen is wider than the screen.
fn fits(test: &TestProgram<Model>) {
    let screen = test.screen().text();
    for row in screen.lines() {
        assert!(width(row) <= usize::from(W), "too wide: {row:?}");
    }
}

#[test]
fn showcase_runs_the_pipeline_to_the_end_and_again() {
    let mut test = start();
    check("showcase-start", &test);
    assert_eq!(test.model().done, 0);
    finish(&mut test);
    assert!(test.model().pipeline_done());
    check("showcase-shipped", &test);
    test.type_text("r");
    assert_eq!(test.model().done, 0);
    finish(&mut test);
    assert!(test.model().pipeline_done());
}

#[test]
fn showcase_switches_tabs_by_key_digit_and_mouse() {
    let mut test = start();
    for want in [1, 2, 3, 0] {
        tab(&mut test);
        assert_eq!(test.model().tab, want);
    }
    test.press(Key::new(KeyCode::Tab).with_mods(tea::KeyMod::SHIFT));
    assert_eq!(test.model().tab, 3);
    test.type_text("3");
    // The notes take the digit as text.
    assert_eq!(test.model().tab, 3);
    assert_eq!(test.model().note.value(), "3");
    tab(&mut test);
    test.type_text("3");
    assert_eq!(test.model().tab, 2);
    for (i, _) in TABS.iter().enumerate() {
        let x = (0..W).find(|&x| showcase::tab_at(usize::from(x)) == Some(i));
        let x = x.unwrap();
        test.input(Input::MouseClick(Mouse::new(x, 1, MouseButton::Left)));
        assert_eq!(test.model().tab, i);
    }
    // A click off the tab bar changes nothing.
    test.input(Input::MouseClick(Mouse::new(30, 5, MouseButton::Left)));
    assert_eq!(test.model().tab, TABS.len() - 1);
}

#[test]
fn showcase_filters_components_and_escape_then_tab_moves_one_tab() {
    let mut test = start();
    tab(&mut test);
    test.type_text("/ta");
    check("showcase-filter", &test);
    let shown = strip_ansi(&test.screen().text());
    assert!(shown.contains("table") && shown.contains("textarea"));
    assert!(!shown.contains("spinner"));
    // While the filter is being written, q is text, not quit.
    test.type_text("q");
    assert!(test.model().list.setting_filter());
    // Esc ends the filter, then tab moves one tab. (Sent in one read,
    // the two bytes are alt+tab, as in Bubble Tea, so they go apart.)
    test.bytes("\x1b");
    test.advance(STEP);
    assert!(!test.model().list.setting_filter());
    test.bytes("\t");
    assert_eq!(test.model().tab, 2);
}

#[test]
fn showcase_moves_the_bench_table_and_types_notes_that_fit() {
    let mut test = start();
    test.type_text("3");
    test.press(Key::new(KeyCode::Down));
    test.press(Key::new(KeyCode::Down));
    check("showcase-bench", &test);
    fits(&test);
    test.type_text("4");
    test.type_text("q is a letter here");
    check("showcase-notes", &test);
    fits(&test);
    assert_eq!(test.model().note.value(), "q is a letter here");
    // The text area stays inside the panel: the screen less the margins,
    // the border and the padding.
    let inside = usize::from(W) - 2 * 2 - 2 - 2;
    let note = tea::style::block_width(&test.model().note.view());
    assert!(note <= inside, "note {note} wide, panel {inside}");
    tab(&mut test);
    test.type_text("q");
    assert!(test.wait_finished(STEP));
}

#[test]
fn showcase_fits_every_tab_on_a_small_screen() {
    let mut test = TestProgram::new(showcase::new_model(), 50, 14);
    for _ in TABS {
        fits(&test);
        tab(&mut test);
    }
    test.press(Key::ctrl('c'));
    assert!(test.wait_finished(STEP));
}

#[test]
fn showcase_notes_fit_at_every_width() {
    for columns in [40_u16, 72, 99, 108, 111, 140] {
        let mut test = TestProgram::new(showcase::new_model(), columns, 24);
        test.type_text("4");
        test.type_text("Bubble Tea v2, in Rust");
        let inside = usize::from(columns) - 2 * 2 - 2 - 2;
        let note = tea::style::block_width(&test.model().note.view());
        assert!(
            note <= inside,
            "{columns} columns: note {note}, panel {inside}"
        );
    }
}
