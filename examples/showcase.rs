//! A release console: four tabs, each a different Bubbles component,
//! in one program. An original petitcarnets example, not a port of a
//! Bubble Tea one, and the one the README demo and petitcarnets.com
//! show. Ship runs a release pipeline with a spinner and an animated,
//! blended progress bar; Components is a list with fuzzy filtering;
//! Bench is a table of the bytes each renderer writes per frame, from
//! docs/BENCHMARKS.md; Notes is a text area. Click a tab or press tab to
//! switch; the help at the bottom follows the tab.
//!
//! Keys: tab and shift+tab, or 1 to 4, switch tabs; r runs the pipeline
//! again once it is done; / filters the components; ctrl+c quits, and so
//! does q outside the notes and the filter.
//!
//! The pipeline steps on a timer (`tea::tick`), so the tests run it on
//! the virtual clock.
//!
//! `cargo run --example showcase`

use petitcarnets as tea;
use std::time::Duration;
use tea::bubbles::help::{self, KeyMap};
use tea::bubbles::key::Binding;
use tea::bubbles::list::{self, DefaultDelegate, DefaultItem, Item};
use tea::bubbles::table::{self, Column};
use tea::bubbles::{progress, spinner, textarea};
use tea::style::{Border, Color, Position, Style, join_horizontal, strip_ansi, width};

/// How long a pipeline step takes.
pub(crate) const STEP: Duration = Duration::from_millis(450);
/// The margin around everything: rows above and below, columns each side.
const MARGIN: (usize, usize) = (1, 2);
/// The rows that are not the panel's inside: the margins, the tab bar
/// and the blank under it, the panel's border, and the help.
const CHROME: usize = 2 * MARGIN.0 + 2 + 2 + 1;

const AMBER: Color = Color::Rgb(255, 180, 84);
const CYAN: Color = Color::Rgb(92, 207, 230);
const VIOLET: Color = Color::Rgb(167, 139, 250);
const GREEN: Color = Color::Rgb(135, 214, 141);
const MUTED: Color = Color::Palette(244);

const LOGO: Style = Style::new().bold(true).foreground(AMBER);
const ACTIVE: Style = Style::new()
    .bold(true)
    .foreground(Color::Rgb(24, 24, 37))
    .background(AMBER);
const INACTIVE: Style = Style::new().foreground(MUTED);
const HEADING: Style = Style::new().bold(true).foreground(CYAN);
const DONE: Style = Style::new().foreground(GREEN);
const DIM: Style = Style::new().faint(true);
const PANEL: Style = Style::new()
    .border(Border::ROUNDED)
    .border_foreground(VIOLET)
    .padding(0, 1);

/// The tabs, in order.
pub(crate) const TABS: [&str; 4] = ["Ship", "Components", "Bench", "Notes"];

/// The release pipeline: each step's name and what it proves.
pub(crate) const STEPS: [(&str, &str); 7] = [
    ("fmt", "rustfmt, no diff"),
    ("clippy", "pedantic, warnings are errors"),
    ("test", "unit, golden, real-terminal and doc tests"),
    ("miri", "no undefined behaviour in the unsafe module"),
    ("fuzz", "libFuzzer with AddressSanitizer"),
    ("semver", "no unannounced API break"),
    ("package", "zero dependencies in cargo tree"),
];

/// The Bubbles components, with what each is for.
const COMPONENTS: [(&str, &str); 13] = [
    ("list", "Browse and fuzzy-filter items, paginated"),
    ("table", "Rows and columns that scroll and select"),
    ("textinput", "One line of input, with suggestions"),
    ("textarea", "Many lines, wide characters, soft wrap"),
    ("viewport", "Scroll long content, with the mouse too"),
    ("progress", "A bar that springs to its value, blended"),
    ("spinner", "Twelve spinners, or your own frames"),
    ("paginator", "Dots or page numbers"),
    ("help", "Short and full help from your key map"),
    ("key", "Key bindings with help text"),
    ("cursor", "A blinking cursor for any input"),
    ("timer", "A countdown that ticks"),
    ("stopwatch", "Time that counts up"),
];

/// Mean bytes per frame, inline, from docs/BENCHMARKS.md.
const BENCH: [[&str; 4]; 5] = [
    ["counter", "4.2", "2.3", "53.9"],
    ["list", "31.7", "32.4", "236.0"],
    ["log", "659.3", "1230.4", "1253.0"],
    ["spinner", "4.0", "5.0", "37.0"],
    ["full", "1948.0", "1948.0", "1949.0"],
];

/// A component in the Components list.
pub(crate) struct Component {
    name: &'static str,
    about: &'static str,
}

impl Item for Component {
    fn filter_value(&self) -> String {
        self.name.into()
    }
}

impl DefaultItem for Component {
    fn title(&self) -> String {
        self.name.into()
    }

    fn description(&self) -> String {
        self.about.into()
    }
}

pub(crate) enum Msg {
    Spin(spinner::Msg),
    Bar(progress::Msg),
    List(list::Msg),
    Note(textarea::Msg),
    /// A pipeline step has finished.
    Step(usize),
}

pub(crate) struct Keys {
    pub(crate) next: Binding,
    pub(crate) prev: Binding,
    pub(crate) rerun: Binding,
    pub(crate) filter: Binding,
    pub(crate) rows: Binding,
    pub(crate) quit: Binding,
}

impl Default for Keys {
    fn default() -> Self {
        Self {
            next: Binding::new(&["tab"]).with_help("tab", "next tab"),
            prev: Binding::new(&["shift+tab"]).with_help("shift+tab", "previous"),
            rerun: Binding::new(&["r"]).with_help("r", "run again"),
            filter: Binding::new(&["/"]).with_help("/", "filter"),
            rows: Binding::new(&["up", "down"]).with_help("↑/↓", "rows"),
            quit: Binding::new(&["ctrl+c", "q"]).with_help("q", "quit"),
        }
    }
}

pub(crate) struct Model {
    pub(crate) tab: usize,
    pub(crate) done: usize,
    pub(crate) spinner: spinner::Model,
    pub(crate) bar: progress::Model,
    pub(crate) list: list::Model<Component, DefaultDelegate>,
    pub(crate) bench: table::Model,
    pub(crate) note: textarea::Model,
    pub(crate) help: help::Model,
    pub(crate) keys: Keys,
    pub(crate) size: (usize, usize),
}

pub(crate) fn new_model() -> Model {
    let items = COMPONENTS
        .iter()
        .map(|&(name, about)| Component { name, about })
        .collect();
    let mut components = list::Model::new(items, DefaultDelegate::new(), 0, 0);
    components.title = "Bubbles, in Rust".into();
    components.set_show_help(false);
    let mut note = textarea::Model::new();
    note.placeholder = "What will you build?".into();
    note.set_virtual_cursor(false);
    let mut m = Model {
        tab: 0,
        done: 0,
        spinner: spinner::Model::new()
            .with_spinner(spinner::Spinner::DOT)
            .with_style(Style::new().foreground(AMBER)),
        bar: progress::Model::new().with_colors(&[VIOLET, AMBER]),
        list: components,
        bench: bench_table(),
        note,
        help: help::Model::new(),
        keys: Keys::default(),
        size: (0, 0),
    };
    m.sync_keys();
    m
}

fn bench_table() -> table::Model {
    let columns = ["scenario", "petitcarnets", "Bubble Tea", "bubbletea-rs"]
        .map(|t| Column::new(t, t.len().max(8) + 2));
    let rows = BENCH
        .iter()
        .map(|r| r.iter().map(|&c| c.to_owned()).collect())
        .collect();
    table::Model::new()
        .with_columns(columns.to_vec())
        .with_rows(rows)
        .with_focused(true)
}

const fn spin_msg(m: &Msg) -> Option<spinner::Msg> {
    match m {
        Msg::Spin(s) => Some(*s),
        _ => None,
    }
}

const fn bar_msg(m: &Msg) -> Option<progress::Msg> {
    match m {
        Msg::Bar(b) => Some(*b),
        _ => None,
    }
}

const fn list_msg(m: &Msg) -> Option<list::Msg> {
    match m {
        Msg::List(l) => Some(*l),
        _ => None,
    }
}

const fn note_msg(m: &Msg) -> Option<textarea::Msg> {
    match m {
        Msg::Note(n) => Some(*n),
        _ => None,
    }
}

fn step(n: usize) -> tea::Cmd<Msg> {
    tea::tick(STEP, move |_| Msg::Step(n))
}

/// A tab's label as the tab bar draws it.
fn label(i: usize) -> String {
    format!(" {} {} ", i + 1, TABS[i])
}

/// The column the tab bar starts at: after the margin, the logo and a gap.
fn tabs_left() -> usize {
    MARGIN.1 + width("petitcarnets") + 3
}

/// The tab under column `x` of the tab bar's row, if any.
pub(crate) fn tab_at(x: usize) -> Option<usize> {
    let mut left = tabs_left();
    for i in 0..TABS.len() {
        let right = left + width(&label(i));
        if (left..right).contains(&x) {
            return Some(i);
        }
        left = right + 1;
    }
    None
}

impl Model {
    pub(crate) const fn pipeline_done(&self) -> bool {
        self.done == STEPS.len()
    }

    /// The panel's inside: the columns between its padding and the rows
    /// between its border.
    fn inner(&self) -> (usize, usize) {
        let (w, h) = self.size;
        let inner_w = w.saturating_sub(2 * MARGIN.1 + PANEL.horizontal_frame());
        (inner_w, h.saturating_sub(CHROME).max(3))
    }

    fn sync_keys(&mut self) {
        self.keys
            .rerun
            .set_enabled(self.tab == 0 && self.pipeline_done());
        self.keys.filter.set_enabled(self.tab == 1);
        self.keys.rows.set_enabled(self.tab == 2);
        self.keys.quit.set_enabled(self.tab != 3);
    }

    fn layout(&mut self) {
        let w = self.size.0;
        let (inner_w, inner_h) = self.inner();
        self.bar.set_width(inner_w.min(60));
        self.list.set_size(inner_w, inner_h);
        self.bench.set_width(inner_w);
        self.bench
            .set_height(inner_h.saturating_sub(2).min(BENCH.len() + 1));
        self.note.set_width(inner_w);
        self.note.set_height(inner_h.saturating_sub(2));
        self.help.set_width(w.saturating_sub(2 * MARGIN.1));
    }

    /// Whatever the focused tab takes as typing: the notes, or the
    /// filter while it is being written.
    fn typing(&self) -> bool {
        self.tab == 3 || (self.tab == 1 && self.list.setting_filter())
    }

    fn select(&mut self, tab: usize) -> tea::Cmd<Msg> {
        self.tab = tab;
        self.sync_keys();
        if tab == 3 {
            return self.note.focus().map(Msg::Note);
        }
        self.note.blur();
        tea::Cmd::none()
    }

    fn rerun(&mut self) -> tea::Cmd<Msg> {
        self.done = 0;
        self.sync_keys();
        tea::batch([self.bar.set_percent(0.0).map(Msg::Bar), step(0)])
    }

    fn key(&mut self, k: &tea::Key) -> Option<tea::Cmd<Msg>> {
        let n = TABS.len();
        let cmd = if *k == "ctrl+c" || (!self.typing() && self.keys.quit.matches(k)) {
            tea::quit()
        } else if self.keys.next.matches(k) {
            self.select((self.tab + 1) % n)
        } else if self.keys.prev.matches(k) {
            self.select((self.tab + n - 1) % n)
        } else if let Some(t) = self.number(k) {
            self.select(t)
        } else if self.keys.rerun.matches(k) {
            self.rerun()
        } else {
            return None;
        };
        Some(cmd)
    }

    /// The tab a digit key picks, unless the tab takes typing.
    fn number(&self, k: &tea::Key) -> Option<usize> {
        if self.typing() {
            return None;
        }
        (0..TABS.len()).find(|i| *k == (i + 1).to_string().as_str())
    }

    fn click(&mut self, m: &tea::Mouse) -> tea::Cmd<Msg> {
        let tab = (usize::from(m.y) == MARGIN.0)
            .then(|| tab_at(usize::from(m.x)))
            .flatten();
        tab.map_or_else(tea::Cmd::none, |t| self.select(t))
    }

    fn stepped(&mut self, n: usize) -> tea::Cmd<Msg> {
        self.done = n + 1;
        self.sync_keys();
        let done = u32::try_from(self.done).unwrap_or(u32::MAX);
        let total = u32::try_from(STEPS.len()).unwrap_or(u32::MAX);
        let percent = f64::from(done) / f64::from(total);
        let bar = self.bar.set_percent(percent).map(Msg::Bar);
        if self.pipeline_done() {
            return bar;
        }
        tea::batch([bar, step(self.done)])
    }

    fn children(&mut self, msg: &tea::Msg<Msg>) -> tea::Cmd<Msg> {
        let input = !matches!(msg, tea::Msg::App(_));
        let mut cmds = Vec::new();
        if let Some(m) = msg.route(spin_msg) {
            cmds.push(self.spinner.update(&m).map(Msg::Spin));
        }
        if let Some(m) = msg.route(bar_msg) {
            cmds.push(self.bar.update(&m).map(Msg::Bar));
        }
        if let Some(m) = msg.route(list_msg).filter(|_| !input || self.tab == 1) {
            cmds.push(self.list.update(&m).map(Msg::List));
        }
        if let Some(m) = msg.route(note_msg).filter(|_| !input || self.tab == 3) {
            cmds.push(self.note.update(&m).map(Msg::Note));
        }
        if input && self.tab == 2 {
            cmds.push(self.bench.update(msg));
        }
        tea::batch(cmds)
    }

    fn tab_bar(&self) -> String {
        let tabs: Vec<String> = (0..TABS.len())
            .map(|i| {
                let style = if i == self.tab { ACTIVE } else { INACTIVE };
                style.paint(&label(i))
            })
            .collect();
        format!("{}   {}", LOGO.paint("petitcarnets"), tabs.join(" "))
    }

    fn step_line(&self, i: usize) -> String {
        let (name, about) = STEPS[i];
        let mark = match i.cmp(&self.done) {
            std::cmp::Ordering::Less => DONE.paint("✓"),
            std::cmp::Ordering::Equal => self.spinner_frame(),
            std::cmp::Ordering::Greater => DIM.paint("·"),
        };
        let name = format!("{name:<8}");
        let name = if i <= self.done {
            name
        } else {
            DIM.paint(&name)
        };
        format!("{mark} {name} {}", DIM.paint(about))
    }

    /// The spinner's frame without the gap it carries after it.
    fn spinner_frame(&self) -> String {
        let frame = strip_ansi(&self.spinner.view());
        self.spinner.style.paint(frame.trim_end())
    }

    fn ship(&self) -> String {
        let mut lines = vec![HEADING.paint("Shipping petitcarnets"), String::new()];
        lines.extend((0..STEPS.len()).map(|i| self.step_line(i)));
        let status = if self.pipeline_done() {
            DONE.bold(true).paint("Ready to ship: every gate is green.")
        } else {
            DIM.paint(&format!("Step {} of {}", self.done + 1, STEPS.len()))
        };
        lines.extend([String::new(), self.bar.view(), String::new(), status]);
        lines.join("\n")
    }

    fn bench_view(&self) -> String {
        let caption = DIM.paint("Mean bytes per frame, inline, 80x24 (docs/BENCHMARKS.md)");
        format!("{}\n{caption}", self.bench.view())
    }

    fn panel(&self) -> String {
        let (inner_w, inner_h) = self.inner();
        let body = match self.tab {
            0 => self.ship(),
            1 => self.list.view(),
            2 => self.bench_view(),
            _ => format!("{}\n\n{}", HEADING.paint("Notes"), self.note.view()),
        };
        let fitted = tea::style::wrap(&body, inner_w.max(1));
        let lines: Vec<&str> = fitted.lines().take(inner_h).collect();
        let pad = inner_h.saturating_sub(lines.len());
        let body = lines.join("\n") + &"\n".repeat(pad);
        // A style's width counts its padding and its border, as in Lip
        // Gloss v2.
        let w = inner_w + PANEL.horizontal_frame();
        PANEL
            .width(u16::try_from(w).unwrap_or(u16::MAX))
            .render(&body)
    }
}

/// The help for the keys the focused tab uses.
pub(crate) struct HelpKeys<'a>(pub(crate) &'a Model);

impl KeyMap for HelpKeys<'_> {
    fn short_help(&self) -> Vec<Binding> {
        let k = &self.0.keys;
        [&k.next, &k.prev, &k.rerun, &k.filter, &k.rows, &k.quit]
            .into_iter()
            .cloned()
            .collect()
    }

    fn full_help(&self) -> Vec<Vec<Binding>> {
        vec![self.short_help()]
    }
}

impl tea::Model for Model {
    type Msg = Msg;

    fn init(&mut self) -> tea::Cmd<Msg> {
        tea::batch([self.spinner.tick().map(Msg::Spin), step(0)])
    }

    fn update(&mut self, msg: tea::Msg<Msg>) -> tea::Cmd<Msg> {
        if let tea::Msg::KeyPress(k) = &msg {
            if let Some(cmd) = self.key(k) {
                return cmd;
            }
        }
        match msg {
            tea::Msg::WindowSize(size) => {
                self.size = (usize::from(size.width), usize::from(size.height));
                self.layout();
                tea::Cmd::none()
            }
            tea::Msg::MouseClick(m) => self.click(&m),
            tea::Msg::App(Msg::Step(n)) => self.stepped(n),
            msg => self.children(&msg),
        }
    }

    fn view(&self) -> tea::View {
        let help = self.help.view(&HelpKeys(self));
        let screen = [self.tab_bar(), String::new(), self.panel(), help].join("\n");
        let framed = Style::new()
            .margin(
                u16::try_from(MARGIN.0).unwrap_or(1),
                u16::try_from(MARGIN.1).unwrap_or(2),
            )
            .render(&join_horizontal(Position::TOP, &[&screen]));
        tea::View::new(framed)
            .with_alt_screen(true)
            .with_mouse_mode(tea::MouseMode::CellMotion)
    }
}

pub(crate) fn main() -> Result<(), tea::Error> {
    let _ = tea::Program::new(new_model()).run()?;
    Ok(())
}
