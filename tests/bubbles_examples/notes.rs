//! The `notes` example: a text area, a viewport and a progress bar used
//! together, each with Bubbles' default key map. Typing into the note
//! (several lines, wide characters), scrolling the guide by every key of
//! the viewport's default key map, the bar animating to 100% as the
//! export task reports, and the key maps against Bubbles v2.2.2's own
//! (tests/fixtures/bubbles.tsv).

use super::notes::{self, Focus, HelpKeys, Model};
use super::{check, ms};
use petitcarnets as tea;
use std::fmt::Write as _;
use tea::bubbles::help::KeyMap as _;
use tea::bubbles::key::Binding;
use tea::bubbles::{textarea, viewport};
use tea::style::strip_ansi;
use tea::testing::{TestProgram, assert_golden};
use tea::{Key, KeyCode};

const W: u16 = 60;
const H: u16 = 20;

fn start() -> TestProgram<Model> {
    TestProgram::new(notes::new_model(), W, H)
}

fn enter(test: &mut TestProgram<Model>) {
    test.press(Key::new(KeyCode::Enter));
}

/// The key a binding's key name stands for.
fn key(name: &str) -> Key {
    let key = match name {
        "up" => Key::new(KeyCode::Up),
        "down" => Key::new(KeyCode::Down),
        "left" => Key::new(KeyCode::Left),
        "right" => Key::new(KeyCode::Right),
        "pgup" => Key::new(KeyCode::PgUp),
        "pgdown" => Key::new(KeyCode::PgDown),
        "space" => Key::char(' '),
        _ => match name.strip_prefix("ctrl+") {
            Some(c) => Key::ctrl(c.chars().next().unwrap()),
            None => Key::char(name.chars().next().unwrap()),
        },
    };
    assert!(key == name, "{name} is not {key:?}");
    key
}

#[test]
fn notes_types_a_note_over_several_lines_with_wide_characters() {
    let mut test = start();
    check("notes-start", &test);
    test.type_text("Market: leeks, café crème");
    enter(&mut test);
    test.type_text("日本語のノート、とても長い行は折り返します。まだ続きます。");
    enter(&mut test);
    test.type_text("end");
    check("notes-typed", &test);
    let note = &test.model().note;
    assert_eq!(
        note.value(),
        "Market: leeks, café crème\n日本語のノート、とても長い行は折り返します。まだ続きます。\nend"
    );
    assert_eq!((note.line(), note.column()), (2, 3));
    // Up into the wrapped wide line, then a word back: the cursor lands
    // on a whole wide character.
    test.press(Key::new(KeyCode::Up));
    test.press(Key::new(KeyCode::Left).with_mods(tea::KeyMod::ALT));
    test.type_text("!");
    check("notes-typed-wide", &test);
    assert!(test.model().note.value().contains('!'));
}

/// The viewport's default bindings, every field: the destructuring
/// stops compiling if Bubbles' key map gains one. In the order the test
/// presses them, so that each key moves the guide from where the last
/// left it.
fn viewport_bindings(k: &viewport::KeyMap) -> [&Binding; 8] {
    let viewport::KeyMap {
        page_down,
        page_up,
        half_page_up,
        half_page_down,
        down,
        up,
        left,
        right,
    } = k;
    [
        down,
        half_page_down,
        page_down,
        up,
        half_page_up,
        page_up,
        right,
        left,
    ]
}

/// The guide's rows on the screen: its title and what it shows.
fn guide_rows(test: &TestProgram<Model>) -> String {
    let top = u16::try_from(notes::EDITOR_HEIGHT + 2).unwrap();
    let rows = u16::try_from(test.model().guide.height()).unwrap();
    (top..=top + rows)
        .map(|y| test.screen().row_text(y) + "\n")
        .collect()
}

/// Checks that only the guide's heading rows are styled: a heading's
/// style ends with its line, scrolled sideways or not.
fn assert_only_headings_styled(test: &TestProgram<Model>, when: &str) {
    let top = u16::try_from(notes::EDITOR_HEIGHT + 3).unwrap();
    let rows = u16::try_from(test.model().guide.height()).unwrap();
    let mut headings = 0;
    for y in top..top + rows {
        let row = test.screen().row_text(y);
        let styled: Vec<u16> = (0..W)
            .filter(|&x| !test.screen().cell(x, y).unwrap().style().is_empty())
            .collect();
        let heading = notes::GUIDE
            .lines()
            .filter_map(|l| l.strip_prefix("## ").or_else(|| l.strip_prefix("# ")))
            .any(|h| h.contains(row.trim()) && !row.trim().is_empty());
        if heading {
            headings += 1;
            assert!(styled.contains(&0), "{when}: {row:?} is a heading");
        } else {
            assert!(styled.is_empty(), "{when}: {row:?} styled at {styled:?}");
        }
    }
    assert!(headings > 0, "{when}: a heading shows");
}

#[test]
fn notes_ends_each_heading_style_with_its_line() {
    let mut test = start();
    assert_only_headings_styled(&test, "at the top");
    test.press(Key::new(KeyCode::Tab));
    test.type_text("l");
    assert_only_headings_styled(&test, "scrolled right");
}

#[test]
fn notes_scrolls_the_guide_by_every_key_of_the_viewport_key_map() {
    let mut test = start();
    test.press(Key::new(KeyCode::Tab));
    assert_eq!(test.model().focus, Focus::Guide);
    let keys = viewport::KeyMap::default();
    assert_eq!(test.model().guide.key_map, keys, "Bubbles' defaults");
    let mut shown = format!("start\n{}", guide_rows(&test));
    let mut at = (0, 0);
    // The screen row of "While you write" once the guide is 6 lines down.
    let heading = u16::try_from(notes::EDITOR_HEIGHT + 3 + 4).unwrap();
    let style = |t: &TestProgram<Model>| t.screen().cell(0, heading).unwrap().style();
    let mut whole = String::new();
    for binding in viewport_bindings(&keys) {
        for name in binding.keys() {
            test.press(key(name));
            let guide = &test.model().guide;
            let now = (guide.y_offset(), guide.x_offset());
            assert_ne!(now, at, "{name} scrolls the guide");
            at = now;
            writeln!(shown, "{name}: y {}, x {}", now.0, now.1).unwrap();
            shown += &guide_rows(&test);
            match name.as_str() {
                "b" => whole = style(&test),
                "l" => assert_eq!(
                    style(&test),
                    whole,
                    "a heading cut on the left keeps its style"
                ),
                _ => {}
            }
        }
    }
    assert!(!whole.is_empty(), "the heading is styled");
    // Three keys page down and two page up, each a whole page: nothing
    // hit an end on the way.
    let page = test.model().guide.height();
    assert_eq!(at, (page, 0), "a page from the top");
    assert_golden("notes-scrolled", &shown);
    // The note did not take the keys.
    assert_eq!(test.model().note.value(), "");
}

#[test]
fn notes_shows_the_focused_components_keys() {
    let mut test = start();
    check("notes-help-note", &test);
    test.press(Key::new(KeyCode::Tab));
    test.type_text("?");
    check("notes-help-guide", &test);
    assert!(test.model().help.show_all);
    test.press(Key::new(KeyCode::Tab));
    test.type_text("?");
    assert_eq!(test.model().note.value(), "?", "? types into the note");
    check("notes-help-note-full", &test);
}

#[test]
fn notes_exports_with_the_bar_animating_to_full() {
    let mut test = start();
    test.press(Key::ctrl('s'));
    assert!(test.screen().text().contains("Nothing to export yet."));
    for line in ["first", "second", "third", "fourth"] {
        test.type_text(line);
        enter(&mut test);
    }
    test.type_text("fifth");
    test.press(Key::ctrl('s'));
    assert!(!test.model().keys.export.enabled(), "one export at a time");
    test.advance(notes::STEP + ms(100));
    check("notes-exporting-one", &test);
    assert!(test.model().bar.is_animating());
    test.press(Key::ctrl('s'));
    test.advance(notes::STEP * 2);
    check("notes-exporting-three", &test);
    assert!((test.model().bar.percent() - 0.6).abs() < 1e-9);
    test.advance(ms(3000));
    check("notes-exported", &test);
    let model = test.model();
    assert!(!model.bar.is_animating(), "settled");
    assert_eq!(model.bar.percent(), 1.0);
    assert!(strip_ansi(&model.bar.view()).ends_with("100%"));
    assert_eq!(model.notes, ["first", "second", "third", "fourth", "fifth"]);
    assert!(model.guide.at_bottom(), "the guide shows the new notes");
    assert!(model.keys.export.enabled());
}

/// A Go field name in snake case: `CharacterForward` is
/// `character_forward`.
fn snake(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() && !out.is_empty() {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// The text area's bindings by field name, every field.
fn textarea_bindings(k: &textarea::KeyMap) -> Vec<(&'static str, &Binding)> {
    let textarea::KeyMap {
        character_backward,
        character_forward,
        delete_after_cursor,
        delete_before_cursor,
        delete_character_backward,
        delete_character_forward,
        delete_word_backward,
        delete_word_forward,
        insert_newline,
        line_end,
        line_next,
        line_previous,
        line_start,
        page_up,
        page_down,
        paste,
        word_backward,
        word_forward,
        input_begin,
        input_end,
        uppercase_word_forward,
        lowercase_word_forward,
        capitalize_word_forward,
        transpose_character_backward,
        select_character_forward,
        select_character_backward,
        select_word_forward,
        select_word_backward,
        select_line_up,
        select_line_down,
        select_all,
        copy_selection,
    } = k;
    vec![
        ("character_backward", character_backward),
        ("character_forward", character_forward),
        ("delete_after_cursor", delete_after_cursor),
        ("delete_before_cursor", delete_before_cursor),
        ("delete_character_backward", delete_character_backward),
        ("delete_character_forward", delete_character_forward),
        ("delete_word_backward", delete_word_backward),
        ("delete_word_forward", delete_word_forward),
        ("insert_newline", insert_newline),
        ("line_end", line_end),
        ("line_next", line_next),
        ("line_previous", line_previous),
        ("line_start", line_start),
        ("page_up", page_up),
        ("page_down", page_down),
        ("paste", paste),
        ("word_backward", word_backward),
        ("word_forward", word_forward),
        ("input_begin", input_begin),
        ("input_end", input_end),
        ("uppercase_word_forward", uppercase_word_forward),
        ("lowercase_word_forward", lowercase_word_forward),
        ("capitalize_word_forward", capitalize_word_forward),
        ("transpose_character_backward", transpose_character_backward),
        ("select_character_forward", select_character_forward),
        ("select_character_backward", select_character_backward),
        ("select_word_forward", select_word_forward),
        ("select_word_backward", select_word_backward),
        ("select_line_up", select_line_up),
        ("select_line_down", select_line_down),
        ("select_all", select_all),
        ("copy_selection", copy_selection),
    ]
}

/// The viewport's bindings by field name.
fn viewport_named(k: &viewport::KeyMap) -> Vec<(&'static str, &Binding)> {
    vec![
        ("page_down", &k.page_down),
        ("page_up", &k.page_up),
        ("half_page_up", &k.half_page_up),
        ("half_page_down", &k.half_page_down),
        ("down", &k.down),
        ("up", &k.up),
        ("left", &k.left),
        ("right", &k.right),
    ]
}

/// Bubbles' bindings for `component`, from the fixture: the field, its
/// keys, its help key and text, and whether it is enabled.
fn fixture(component: &str) -> Vec<(String, String, String, String, bool)> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bubbles.tsv");
    let text = std::fs::read_to_string(path).unwrap();
    let rows: Vec<_> = text
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[0] == "keymap" && f[1] == component)
        .map(|f| {
            let s = |i: usize| f[i].to_owned();
            (snake(f[2]), s(3), s(4), s(5), f[6] == "1")
        })
        .collect();
    assert!(!rows.is_empty(), "no {component} key map in the fixture");
    rows
}

/// What a binding says about itself, in the fixture's terms.
fn described(b: &Binding) -> (String, String, String, bool) {
    let help = b.help();
    (
        b.keys().join(" "),
        help.key.clone(),
        help.desc.clone(),
        b.enabled(),
    )
}

fn check_key_map(component: &str, ours: &[(&str, &Binding)]) {
    let go = fixture(component);
    assert_eq!(go.len(), ours.len(), "{component}: the same fields");
    for (field, keys, help_key, help_desc, enabled) in go {
        let Some((_, b)) = ours.iter().find(|(name, _)| *name == field) else {
            panic!("{component}.{field} is missing");
        };
        let want = (keys, help_key, help_desc, enabled);
        assert_eq!(described(b), want, "{component}.{field}");
    }
}

#[test]
fn notes_keeps_bubbles_default_key_maps() {
    let model = notes::new_model();
    check_key_map("textarea", &textarea_bindings(&model.note.key_map));
    check_key_map("viewport", &viewport_named(&model.guide.key_map));
    // The help shows those bindings, not copies that could drift.
    let mut model = model;
    for focus in [Focus::Note, Focus::Guide] {
        model.focus = focus;
        let component: Vec<&Binding> = match focus {
            Focus::Note => textarea_bindings(&model.note.key_map)
                .into_iter()
                .map(|(_, b)| b)
                .collect(),
            Focus::Guide => viewport_bindings(&model.guide.key_map).to_vec(),
        };
        let app = &model.keys;
        let app = [&app.switch, &app.export, &app.help, &app.quit];
        let keys = HelpKeys(&model);
        let shown = keys
            .full_help()
            .into_iter()
            .flatten()
            .chain(keys.short_help());
        for b in shown {
            assert!(
                component.iter().chain(&app).any(|c| **c == b),
                "{focus:?}: {b:?} is not a component's or the app's binding"
            );
        }
    }
}
