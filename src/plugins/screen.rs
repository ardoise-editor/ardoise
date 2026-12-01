//! A terminal screen of a plugin: the grid of cells it sent, drawn on a
//! canvas. While it has the focus, the keys become the bytes a terminal
//! sends; they, the size the screen has, the wheel and a paste go back to
//! the plugin. A selection is copied, a `file:line` opened with a click.

use ardoise_plugin::ui::{MouseMode, Run, Screen as Grid, ScreenAction, ScreenInput, TermColor};
use iced::keyboard::{self, key::Named, Key};
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Text};
use iced::{Color, Element, Length, Pixels, Point, Rectangle, Size, Theme};
use serde_json::json;

use super::{PanelKey, PluginMsg};
use crate::app::Message;
use crate::menus::Entry;
use crate::theme;
/// The width of the menu of a screen.
const MENU_WIDTH: f32 = 280.0;

pub const FONT_SIZE: f32 = 13.0;
/// JetBrains Mono's advance is 0.6 em.
const CELL_W: f32 = FONT_SIZE * 0.6;
const CELL_H: f32 = 18.0;
/// While a selection is dragged past an edge, a line more is shown this
/// often.
const AUTOSCROLL: std::time::Duration = std::time::Duration::from_millis(50);

/// The text of a screen: its font, its size, and the room of a cell.
#[derive(Debug, Clone, Copy)]
struct Metrics {
    font: iced::Font,
    size: f32,
    w: f32,
    h: f32,
}

/// The advance of a character of a fixed-width font, in em.
fn advance(font: iced::Font) -> f32 {
    use iced::advanced::graphics::text::Paragraph;
    use iced::advanced::text::{Paragraph as _, Text};
    thread_local!(static KNOWN: std::cell::RefCell<Vec<(iced::Font, f32)>> =
        const { std::cell::RefCell::new(Vec::new()) });
    if font == theme::MONO {
        return CELL_W / FONT_SIZE;
    }
    let known = KNOWN.with(|k| k.borrow().iter().find(|(f, _)| *f == font).map(|(_, a)| *a));
    if let Some(known) = known {
        return known;
    }
    let measured = Paragraph::with_text(Text {
        content: "MMMMMMMMMM",
        bounds: Size::new(f32::INFINITY, f32::INFINITY),
        size: Pixels(100.0),
        line_height: iced::widget::text::LineHeight::default(),
        font,
        align_x: iced::advanced::text::Alignment::Left,
        align_y: iced::alignment::Vertical::Top,
        shaping: iced::advanced::text::Shaping::Advanced,
        wrapping: iced::advanced::text::Wrapping::None,
    })
    .min_width()
        / 1000.0;
    let measured = if measured > 0.1 { measured } else { 0.6 };
    KNOWN.with(|k| k.borrow_mut().push((font, measured)));
    measured
}

fn metrics(grid: &Grid) -> Metrics {
    let size = grid
        .font_size
        .map_or(FONT_SIZE, |s| f32::from(s.clamp(8, 32)));
    let font = grid.font.as_deref().map_or(theme::MONO, theme::editor_font);
    Metrics {
        font,
        size,
        w: size * advance(font),
        h: (size * CELL_H / FONT_SIZE).round(),
    }
}
const PAD_X: f32 = 10.0;
const PAD_Y: f32 = 6.0;

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn paste_message(key: &PanelKey, id: &str, bracketed: bool) -> Message {
    Message::Plugin(PluginMsg::ScreenPaste(
        key.0.clone(),
        key.1.clone(),
        id.to_string(),
        bracketed,
    ))
}

/// The shortcut of an entry of the menu, as it is written: a letter goes
/// with Ctrl+Shift, a page key with Ctrl (Cmd for both on macOS).
fn chord_label(key: &str) -> String {
    let mac = cfg!(target_os = "macos");
    match key {
        "PageUp" | "PageDown" if mac => format!("⌘{key}"),
        "PageUp" | "PageDown" => format!("Ctrl+{key}"),
        letter if mac => format!("⌘{}", letter.to_uppercase()),
        letter => format!("Ctrl+Shift+{}", letter.to_uppercase()),
    }
}

/// The right click of a screen: Copy and Paste, then what its plugin offers.
fn menu_entries(
    key: &PanelKey,
    id: &str,
    bracketed: bool,
    actions: &[ScreenAction],
    selected: Option<&str>,
) -> Vec<Entry> {
    use crate::app::context_menus::keyed;
    let mut entries = vec![
        keyed(
            selected.is_some(),
            t!("menu.edit_copy"),
            chord_label("c"),
            Message::Plugin(PluginMsg::ScreenCopy(
                selected.unwrap_or_default().to_string(),
            )),
        ),
        keyed(
            true,
            t!("menu.edit_paste"),
            chord_label("v"),
            paste_message(key, id, bracketed),
        ),
    ];
    if !actions.is_empty() {
        entries.push(Entry::Separator);
    }
    for (i, action) in actions.iter().enumerate() {
        if action.separated && i > 0 {
            entries.push(Entry::Separator);
        }
        let message = Message::Plugin(PluginMsg::ScreenAction(
            key.0.clone(),
            key.1.clone(),
            id.to_string(),
            action.action.clone(),
        ));
        entries.push(Entry::Item {
            label: action.label.clone(),
            shortcut: action.key.as_deref().map(chord_label),
            enabled: true,
            message,
        });
    }
    entries
}

/// The bytes that tell a program the mouse did something: `button` is the
/// code of the xterm protocol (0 left, 64 and 65 the wheel, +32 for motion),
/// `release` ends a press; the cell is counted from 0.
fn mouse_report(sgr: bool, button: u8, release: bool, (row, col): (u16, u16)) -> Vec<u8> {
    let (x, y) = (col + 1, row + 1);
    if sgr {
        format!("\x1b[<{button};{x};{y}{}", if release { 'm' } else { 'M' }).into_bytes()
    } else {
        // The older way: a release has no button, and the places stop where
        // a byte does.
        let code = if release { 3 } else { button };
        let byte = |n: u16| (n.min(223) + 32) as u8;
        vec![0x1b, b'[', b'M', code + 32, byte(x), byte(y)]
    }
}

/// What a link of the screen leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Target {
    Web(String),
    /// A word that names a file, with its line if it gives one.
    File(String),
}

/// A link: the cells it covers, (row, from, end excluded), and where it
/// leads.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Link {
    cells: Vec<(u16, u16, u16)>,
    target: Target,
}

/// The address `text` starts with, without what ends the sentence it is in.
fn trimmed_address(text: &str) -> &str {
    let mut end = text.len();
    while let Some(last) = text[..end].chars().next_back() {
        let unmatched = |open: char, close: char| {
            last == close && text[..end].matches(open).count() < text[..end].matches(close).count()
        };
        if ".,;:!?'\"".contains(last)
            || unmatched('(', ')')
            || unmatched('[', ']')
            || unmatched('{', '}')
        {
            end -= last.len_utf8();
        } else {
            break;
        }
    }
    &text[..end]
}

fn web_addresses() -> &'static regex::Regex {
    static ADDRESS: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    ADDRESS.get_or_init(|| regex::Regex::new(r#"https?://[^\s<>"'`]+"#).expect("a valid pattern"))
}

/// Where a word of the screen names a file that is there.
pub(crate) fn file_named(word: &str, dir: &std::path::Path) -> Option<crate::places::Location> {
    if let Some(at) = crate::places::location_with(word, dir, &mut |p| p.is_file()) {
        return Some(at);
    }
    let name = word.trim_end_matches([':', '.']);
    let path = dir.join(name);
    (!name.is_empty() && path.is_file()).then_some(crate::places::Location {
        path,
        line: 1,
        col: 1,
    })
}

// ─── Keys ───────────────────────────────────────────────────────────────────

/// The bytes a terminal sends for a key press, if it sends any.
pub fn encode_key(
    key: &Key,
    modifiers: keyboard::Modifiers,
    text: Option<&str>,
    application_cursor: bool,
) -> Option<Vec<u8>> {
    let (shift, alt, ctrl) = (modifiers.shift(), modifiers.alt(), modifiers.control());
    // xterm's modifier parameter: 1 + shift + 2 alt + 4 ctrl.
    let param = 1 + u8::from(shift) + 2 * u8::from(alt) + 4 * u8::from(ctrl);
    let csi = |final_byte: char| -> Vec<u8> {
        if param > 1 {
            format!("\x1b[1;{param}{final_byte}").into_bytes()
        } else if application_cursor {
            format!("\x1bO{final_byte}").into_bytes()
        } else {
            format!("\x1b[{final_byte}").into_bytes()
        }
    };
    let tilde = |n: u8| -> Vec<u8> {
        if param > 1 {
            format!("\x1b[{n};{param}~").into_bytes()
        } else {
            format!("\x1b[{n}~").into_bytes()
        }
    };
    let function = |n: u8| -> Vec<u8> {
        match n {
            1..=4 => {
                let letter = (b'P' + n - 1) as char;
                if param > 1 {
                    format!("\x1b[1;{param}{letter}").into_bytes()
                } else {
                    format!("\x1bO{letter}").into_bytes()
                }
            }
            _ => tilde(match n {
                5 => 15,
                6 => 17,
                7 => 18,
                8 => 19,
                9 => 20,
                10 => 21,
                11 => 23,
                _ => 24,
            }),
        }
    };

    if let Key::Named(named) = key {
        let bytes = match named {
            Named::Enter => vec![b'\r'],
            Named::Tab if shift => b"\x1b[Z".to_vec(),
            Named::Tab => vec![b'\t'],
            Named::Backspace if alt => vec![0x1b, 0x7f],
            // A word back, as Ctrl+W does in the shells.
            Named::Backspace if ctrl => vec![0x17],
            Named::Backspace => vec![0x7f],
            Named::Escape => vec![0x1b],
            Named::Space if ctrl => vec![0],
            Named::Space => b" ".to_vec(),
            Named::ArrowUp => csi('A'),
            Named::ArrowDown => csi('B'),
            Named::ArrowRight => csi('C'),
            Named::ArrowLeft => csi('D'),
            Named::Home => csi('H'),
            Named::End => csi('F'),
            Named::Insert => tilde(2),
            Named::Delete => tilde(3),
            Named::PageUp => tilde(5),
            Named::PageDown => tilde(6),
            Named::F1 => function(1),
            Named::F2 => function(2),
            Named::F3 => function(3),
            Named::F4 => function(4),
            Named::F5 => function(5),
            Named::F6 => function(6),
            Named::F7 => function(7),
            Named::F8 => function(8),
            Named::F9 => function(9),
            Named::F10 => function(10),
            Named::F11 => function(11),
            Named::F12 => function(12),
            _ => return None,
        };
        return Some(bytes);
    }

    let Key::Character(typed) = key else {
        return None;
    };
    let mut chars = typed.chars();
    let first = chars.next()?;
    // Control + a letter (or one of a few symbols) is a control character.
    if ctrl && chars.next().is_none() {
        let control = match first.to_ascii_lowercase() {
            c @ 'a'..='z' => Some(c as u8 - b'a' + 1),
            '@' | ' ' | '2' => Some(0),
            '[' | '3' => Some(0x1b),
            '\\' | '4' => Some(0x1c),
            ']' | '5' => Some(0x1d),
            '^' | '6' => Some(0x1e),
            '_' | '-' | '7' => Some(0x1f),
            _ => None,
        };
        if let Some(byte) = control {
            let mut out = Vec::with_capacity(2);
            if alt {
                out.push(0x1b);
            }
            out.push(byte);
            return Some(out);
        }
    }
    // What the layout produced (dead keys, AltGr…), else the key itself.
    let produced = text
        .filter(|t| !t.is_empty() && !t.chars().any(char::is_control))
        .unwrap_or(typed.as_str());
    let mut out = Vec::new();
    if alt && !ctrl {
        out.push(0x1b);
    }
    out.extend_from_slice(produced.as_bytes());
    Some(out)
}

// ─── Colors ─────────────────────────────────────────────────────────────────

/// The 16 ANSI colors.
fn ansi(index: u8, dark: bool) -> Color {
    const DARK: [(u8, u8, u8); 16] = [
        (0x1b, 0x1d, 0x23),
        (0xf0, 0x6b, 0x6b),
        (0x8f, 0xd1, 0x8f),
        (0xe6, 0xc0, 0x6a),
        (0x6e, 0xa8, 0xff),
        (0xc6, 0x8a, 0xe8),
        (0x5e, 0xcf, 0xd1),
        (0xd0, 0xd3, 0xda),
        (0x5c, 0x61, 0x70),
        (0xff, 0x8a, 0x8a),
        (0xa8, 0xe8, 0xa8),
        (0xf5, 0xd5, 0x8a),
        (0x8f, 0xc0, 0xff),
        (0xdb, 0xa6, 0xf5),
        (0x84, 0xe3, 0xe5),
        (0xf2, 0xf3, 0xf6),
    ];
    const LIGHT: [(u8, u8, u8); 16] = [
        (0x1b, 0x1d, 0x23),
        (0xc6, 0x28, 0x28),
        (0x2e, 0x7d, 0x32),
        (0x9a, 0x6a, 0x00),
        (0x1b, 0x5f, 0xc6),
        (0x8e, 0x3a, 0xb8),
        (0x00, 0x7c, 0x85),
        (0x5c, 0x61, 0x70),
        (0x80, 0x85, 0x92),
        (0xd9, 0x3a, 0x3a),
        (0x3d, 0x9a, 0x42),
        (0xb0, 0x7d, 0x00),
        (0x2e, 0x74, 0xe0),
        (0xa4, 0x4f, 0xd0),
        (0x00, 0x96, 0xa0),
        (0x1b, 0x1d, 0x23),
    ];
    let (r, g, b) = if dark { DARK } else { LIGHT }[usize::from(index & 15)];
    Color::from_rgb8(r, g, b)
}

/// One of the 256 indexed colors: the 16 ANSI ones, a 6×6×6 cube, a gray ramp.
fn indexed(index: u8, dark: bool) -> Color {
    match index {
        0..=15 => ansi(index, dark),
        16..=231 => {
            let n = index - 16;
            let level = |v: u8| if v == 0 { 0 } else { 55 + 40 * v };
            Color::from_rgb8(level(n / 36), level(n / 6 % 6), level(n % 6))
        }
        _ => {
            let v = 8 + 10 * (index - 232);
            Color::from_rgb8(v, v, v)
        }
    }
}

// ─── The canvas ─────────────────────────────────────────────────────────────

/// The terminal on a canvas.
/// A selection by dragging, in cells (row, column) of the visible screen.
#[derive(Default)]
struct Drag {
    anchor: Option<(u64, u16)>,
    head: Option<(u64, u16)>,
    dragging: bool,
    /// A program that asked for the mouse has the button down.
    reported: bool,
    modifiers: keyboard::Modifiers,
    /// A word or a line picked by clicks: it may be one cell long.
    whole: bool,
}

/// Cells from one to another, both included: (line, column).
pub type Range = ((u64, u16), (u64, u16));

impl Drag {
    /// The selected cells in reading order, the lines numbered as the screen
    /// does.
    fn range(&self) -> Option<Range> {
        let (a, b) = (self.anchor?, self.head?);
        if a == b && !self.whole {
            return None;
        }
        Some(if a <= b { (a, b) } else { (b, a) })
    }

    /// Nothing selected any more.
    fn reset(&mut self) {
        *self = Drag {
            modifiers: self.modifiers,
            ..Drag::default()
        };
    }
}

/// What was just picked on a screen (`range` is `None` for nothing).
#[derive(Debug, Clone)]
pub struct Picked {
    pub plugin: String,
    pub panel: String,
    pub screen: String,
    pub range: Option<Range>,
    /// The text of what shows of it.
    pub text: Option<String>,
    /// The plugin keeps the selection: it is told.
    pub kept_by_plugin: bool,
}

fn grid_size(bounds: Size, m: &Metrics) -> (u16, u16) {
    let cols = ((bounds.width - 2.0 * PAD_X) / m.w).floor().max(2.0) as u16;
    let rows = ((bounds.height - 2.0 * PAD_Y) / m.h).floor().max(1.0) as u16;
    (rows, cols)
}

fn cell_at(point: Point, rows: u16, cols: u16, m: &Metrics) -> (u16, u16) {
    let col = ((point.x - PAD_X) / m.w).floor().max(0.0) as u16;
    let row = ((point.y - PAD_Y) / m.h).floor().max(0.0) as u16;
    (row.min(rows - 1), col.min(cols - 1))
}

/// The screen of a panel of a plugin.
pub fn view<'a>(
    key: &PanelKey,
    grid: &'a Grid,
    dark: bool,
    focused: bool,
    selected: Option<String>,
) -> Element<'a, Message> {
    let canvas = Canvas::new(ScreenView {
        key: key.clone(),
        grid,
        dark,
        focused,
    })
    .width(Length::Fill)
    .height(
        grid.height
            .map_or(Length::Fill, |h| Length::Fixed(f32::from(h))),
    );
    let key = key.clone();
    let opened = Message::Plugin(PluginMsg::ScreenFocus(
        key.0.clone(),
        key.1.clone(),
        grid.id.clone(),
        true,
    ));
    // The plugin says what is selected when it keeps the selection.
    let selected = grid
        .selection
        .as_ref()
        .map(|s| s.text.clone())
        .or(selected)
        .filter(|text| !text.is_empty());
    crate::submenu::context_menu(canvas, opened, move || {
        let entries = menu_entries(
            &key,
            &grid.id,
            grid.bracketed_paste,
            &grid.menu,
            selected.as_deref(),
        );
        crate::submenu::Menu {
            card: crate::app::context_menus::plain(&entries, MENU_WIDTH, dark),
            subs: Vec::new(),
            submenu: None,
        }
    })
}

struct ScreenView<'a> {
    key: PanelKey,
    grid: &'a Grid,
    dark: bool,
    focused: bool,
}

impl ScreenView<'_> {
    fn send(&self, input: ScreenInput) -> Message {
        Message::Plugin(PluginMsg::Ui(
            self.key.0.clone(),
            self.key.1.clone(),
            self.grid.id.clone(),
            Some(json!(input)),
        ))
    }

    fn write(&self, bytes: Vec<u8>) -> Message {
        self.send(ScreenInput::Input { bytes })
    }

    fn focus(&self, on: bool) -> Message {
        Message::Plugin(PluginMsg::ScreenFocus(
            self.key.0.clone(),
            self.key.1.clone(),
            self.grid.id.clone(),
            on,
        ))
    }

    /// A line, one character a column; `\0` for the second column of a
    /// wide one.
    fn cells(&self, row: u16) -> Vec<char> {
        let mut cells: Vec<char> = vec![' '; self.grid.size.1 as usize];
        let Some(runs) = self.grid.lines.get(row as usize) else {
            return cells;
        };
        for run in runs {
            let mut col = run.col as usize;
            for c in run.text.chars() {
                if let Some(cell) = cells.get_mut(col) {
                    *cell = c;
                }
                if run.wide {
                    if let Some(cell) = cells.get_mut(col + 1) {
                        *cell = '\0';
                    }
                }
                col += if run.wide { 2 } else { 1 };
            }
        }
        cells
    }

    /// The text of a line from a column to another (end excluded).
    fn text_between(&self, row: u16, from: u16, to: u16) -> String {
        let cells = self.cells(row);
        let (from, to) = (from as usize, (to as usize).min(cells.len()));
        if from >= to {
            return String::new();
        }
        cells[from..to]
            .iter()
            .filter(|c| **c != '\0')
            .collect::<String>()
            .trim_end()
            .to_string()
    }

    /// The columns of a line where `needle` is, in lower case.
    fn marks(&self, row: u16, needle: &[char]) -> Vec<(u16, u16)> {
        let mut found = Vec::new();
        if needle.is_empty() {
            return found;
        }
        let cells: Vec<char> = self.cells(row).into_iter().map(lower).collect();
        let mut col = 0;
        while col + needle.len() <= cells.len() {
            if cells[col..col + needle.len()] == *needle {
                found.push((col as u16, (col + needle.len()) as u16));
                col += needle.len();
            } else {
                col += 1;
            }
        }
        found
    }

    /// The text of what is selected.
    fn selection(&self, drag: &Drag) -> Option<String> {
        let range = self.shown_range(drag)?;
        let kept = self.grid.selection.as_ref();
        let text = match kept.filter(|s| (s.from, s.to) == range) {
            Some(same) => same.text.clone(),
            None => self.selected_text(range),
        };
        Some(text).filter(|text| !text.is_empty())
    }

    /// Says what is now selected (`drag` holds it).
    fn selected(&self, drag: &Drag) -> Message {
        let range = drag.range();
        Message::Plugin(PluginMsg::ScreenSelected(Box::new(Picked {
            plugin: self.key.0.clone(),
            panel: self.key.1.clone(),
            screen: self.grid.id.clone(),
            range,
            text: range
                .map(|r| self.selected_text(r))
                .filter(|t| !t.is_empty()),
            kept_by_plugin: self.kept_by_plugin(),
        })))
    }

    fn action(&self, action: &str) -> Message {
        Message::Plugin(PluginMsg::ScreenAction(
            self.key.0.clone(),
            self.key.1.clone(),
            self.grid.id.clone(),
            action.to_string(),
        ))
    }

    /// The link at a cell: a web address, or the name of a file that is
    /// there. A wrapped line is read as one.
    fn link_at(&self, row: u16, col: u16) -> Option<Link> {
        let rows = self.grid.size.0;
        if row >= rows {
            return None;
        }
        let mut first = row;
        while first > 0 && self.wraps(first - 1) {
            first -= 1;
        }
        let mut last = row;
        while last + 1 < rows && self.wraps(last) {
            last += 1;
        }
        let mut chars: Vec<(char, u16, u16)> = Vec::new();
        for r in first..=last {
            chars.extend(
                self.cells(r)
                    .into_iter()
                    .enumerate()
                    .filter(|(_, c)| *c != '\0')
                    .map(|(c, ch)| (ch, r, c as u16)),
            );
        }
        // The second column of a wide character is the character.
        let at = chars.iter().rposition(|(_, r, c)| *r == row && *c <= col)?;
        let line: String = chars.iter().map(|c| c.0).collect();
        let byte = |index: usize| line.char_indices().nth(index).map_or(line.len(), |c| c.0);
        // The cells of some bytes of `line`, if the pointer is on them.
        let covered = |from: usize, to: usize| -> Option<Vec<(u16, u16, u16)>> {
            let start = line[..from].chars().count();
            let end = start + line[from..to].chars().count();
            if !(start..end).contains(&at) {
                return None;
            }
            let mut spans: Vec<(u16, u16, u16)> = Vec::new();
            for (_, r, c) in &chars[start..end] {
                match spans.last_mut() {
                    Some(span) if span.0 == *r => span.2 = c + 1,
                    _ => spans.push((*r, *c, c + 1)),
                }
            }
            Some(spans)
        };
        for found in web_addresses().find_iter(&line) {
            let address = trimmed_address(found.as_str());
            if let Some(cells) = covered(found.start(), found.start() + address.len()) {
                return Some(Link {
                    cells,
                    target: Target::Web(address.to_string()),
                });
            }
        }
        let part = |c: char| !c.is_whitespace() && !"'\"`<>|".contains(c);
        if !part(chars[at].0) {
            return None;
        }
        let mut from = at;
        while from > 0 && part(chars[from - 1].0) {
            from -= 1;
        }
        let mut to = at + 1;
        while to < chars.len() && part(chars[to].0) {
            to += 1;
        }
        let raw = &line[byte(from)..byte(to)];
        let word = raw
            .trim_start_matches(['(', '[', '{'])
            .trim_end_matches([',', ';', ':', '.']);
        let word = match word.strip_suffix([']', '}']) {
            Some(inner) => inner,
            None if word.ends_with(')') && !word.contains('(') => &word[..word.len() - 1],
            None => word,
        };
        let dir = self.grid.dir.clone().unwrap_or_default();
        let target = if file_named(word, &dir).is_some() {
            word.to_string()
        } else if line.contains("File \"")
            && crate::places::location_with(&line, &dir, &mut |p| p.is_file()).is_some()
        {
            // `File "a.py", line 3`: the line says it as a whole.
            line.trim().to_string()
        } else {
            return None;
        };
        let start = byte(from) + raw.find(word)?;
        Some(Link {
            cells: covered(start, start + word.len())?,
            target: Target::File(target),
        })
    }

    fn open(&self, target: &Target) -> Message {
        let (Target::Web(word) | Target::File(word)) = target;
        let dir = self.grid.dir.clone().unwrap_or_default();
        Message::Plugin(PluginMsg::ScreenOpen(word.clone(), dir))
    }

    fn paste(&self) -> Message {
        paste_message(&self.key, &self.grid.id, self.grid.bracketed_paste)
    }

    /// The word (a path or an address is one) at a cell: its first and last
    /// columns.
    fn word_range(&self, row: u16, col: u16) -> (u16, u16) {
        let cells = self.cells(row);
        let last = cells.len().saturating_sub(1);
        let col = (col as usize).min(last);
        let part = |c: char| !c.is_whitespace() && !"'\"`()[]{}<>|,;".contains(c);
        if !part(cells[col]) {
            return (col as u16, col as u16);
        }
        let mut start = col;
        while start > 0 && part(cells[start - 1]) {
            start -= 1;
        }
        let mut end = col;
        while end < last && part(cells[end + 1]) {
            end += 1;
        }
        (start as u16, end as u16)
    }

    /// The number of the first visible line.
    fn top(&self) -> u64 {
        self.grid.top.unwrap_or(0)
    }

    /// The plugin keeps the selection: it may go beyond what shows.
    fn kept_by_plugin(&self) -> bool {
        self.grid.top.is_some()
    }

    fn wraps(&self, row: u16) -> bool {
        self.grid
            .wrapped
            .get(row as usize)
            .copied()
            .unwrap_or(false)
    }

    /// The text of the visible part of a range: a wrapped line stays one.
    fn selected_text(&self, ((l0, c0), (l1, c1)): Range) -> String {
        let (cols, top) = (self.grid.size.1, self.top());
        let last = l1.min(top + u64::from(self.grid.size.0.saturating_sub(1)));
        let mut out = String::new();
        for line in l0.max(top)..=last {
            let row = (line - top) as u16;
            let from = if line == l0 { c0 } else { 0 };
            let to = if line == l1 {
                c1.saturating_add(1)
            } else {
                cols
            };
            if self.wraps(row) && line != last {
                out.extend(
                    self.cells(row)
                        .into_iter()
                        .skip(from as usize)
                        .filter(|c| *c != '\0'),
                );
            } else {
                out.push_str(&self.text_between(row, from, to));
                if line != last {
                    out.push('\n');
                }
            }
        }
        out
    }

    /// What is selected: what the user is picking, else what the plugin
    /// keeps.
    fn shown_range(&self, drag: &Drag) -> Option<Range> {
        drag.range()
            .or_else(|| self.grid.selection.as_ref().map(|s| (s.from, s.to)))
    }
}

/// What the widget remembers of the screen it shows. Another terminal in
/// the same place starts from nothing.
#[derive(Default)]
struct State {
    /// The screen all this is about.
    shown: String,
    drag: Drag,
    /// The size last sent.
    sent: Option<(u16, u16)>,
    /// To tell a double and a triple click.
    last_click: Option<iced::advanced::mouse::Click>,
    /// The part of a line the wheel moved and did not scroll yet.
    wheel: f32,
    /// A drag past the top (1) or the bottom (-1) goes on into the history.
    autoscroll: i32,
    scrolled_at: Option<std::time::Instant>,
    /// The cell under the pointer, for the links.
    hover: Option<(u16, u16)>,
    /// The selection the plugin last showed.
    kept: Option<Range>,
}

impl canvas::Program<Message> for ScreenView<'_> {
    type State = State;

    fn update(
        &self,
        state: &mut State,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        if state.shown != self.grid.id {
            let modifiers = state.drag.modifiers;
            *state = State {
                shown: self.grid.id.clone(),
                ..State::default()
            };
            state.drag.modifiers = modifiers;
        }
        // What the plugin says is selected takes over.
        let kept = self.grid.selection.as_ref().map(|s| (s.from, s.to));
        if kept != state.kept {
            state.kept = kept;
            if !state.drag.dragging {
                state.drag.reset();
            }
        }
        let m = metrics(self.grid);
        let (rows, cols) = grid_size(bounds.size(), &m);
        // The program gets the room the screen has.
        if (rows, cols) == self.grid.size {
            state.sent = None;
        } else if state.sent != Some((rows, cols)) {
            state.sent = Some((rows, cols));
            return Some(canvas::Action::publish(
                self.send(ScreenInput::Resize { rows, cols }),
            ));
        }
        let top = self.top();
        let line_at = |row: u16| top + u64::from(row);
        let drag = &mut state.drag;
        // A program that asked for the mouse (vim, htop, tmux) gets it; the
        // Shift key keeps the selection for the terminal.
        let mode = self.grid.mouse;
        let sgr = self.grid.mouse_sgr;
        let reporting = mode != MouseMode::None && !drag.modifiers.shift();
        match event {
            iced::Event::Keyboard(keyboard::Event::ModifiersChanged(modified)) => {
                drag.modifiers = *modified;
                state.hover.map(|_| canvas::Action::request_redraw())
            }
            iced::Event::Window(iced::window::Event::RedrawRequested(now))
                if drag.dragging && state.autoscroll != 0 =>
            {
                if state
                    .scrolled_at
                    .is_some_and(|at| now.duration_since(at) < AUTOSCROLL)
                {
                    return Some(canvas::Action::request_redraw_at(*now + AUTOSCROLL));
                }
                state.scrolled_at = Some(*now);
                // The line about to show is selected with the others.
                drag.head = Some(if state.autoscroll > 0 {
                    (top.saturating_sub(1), 0)
                } else {
                    (line_at(rows), cols.saturating_sub(1))
                });
                Some(canvas::Action::publish(self.send(ScreenInput::Scroll {
                    lines: state.autoscroll,
                })))
            }
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if reporting && self.focused && cursor.position_in(bounds).is_some() =>
            {
                let cell = cell_at(cursor.position_in(bounds)?, rows, cols, &m);
                drag.reported = true;
                Some(
                    canvas::Action::publish(self.write(mouse_report(sgr, 0, false, cell)))
                        .and_capture(),
                )
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if drag.reported =>
            {
                drag.reported = false;
                if mode != MouseMode::Press {
                    if let Some(at) = cursor.position_in(bounds) {
                        let cell = cell_at(at, rows, cols, &m);
                        return Some(
                            canvas::Action::publish(self.write(mouse_report(sgr, 0, true, cell)))
                                .and_capture(),
                        );
                    }
                }
                Some(canvas::Action::capture())
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { position })
                if drag.reported
                    && matches!(mode, MouseMode::ButtonMotion | MouseMode::AnyMotion) =>
            {
                let at = Point::new(position.x - bounds.x, position.y - bounds.y);
                let report = mouse_report(sgr, 32, false, cell_at(at, rows, cols, &m));
                Some(canvas::Action::publish(self.write(report)).and_capture())
            }
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if drag.modifiers.command() && cursor.position_in(bounds).is_some() =>
            {
                // Command (Ctrl elsewhere) and a click on a link: opens it.
                let (row, col) = cell_at(cursor.position_in(bounds)?, rows, cols, &m);
                Some(match self.link_at(row, col) {
                    Some(link) => canvas::Action::publish(self.open(&link.target)).and_capture(),
                    None => canvas::Action::capture(),
                })
            }
            // The middle button pastes what was selected (not on macOS).
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Middle))
                if !reporting
                    && !cfg!(target_os = "macos")
                    && cursor.position_in(bounds).is_some() =>
            {
                Some(
                    canvas::Action::publish(Message::Plugin(PluginMsg::ScreenPastePrimary(
                        self.key.0.clone(),
                        self.key.1.clone(),
                        self.grid.id.clone(),
                        self.grid.bracketed_paste,
                    )))
                    .and_capture(),
                )
            }
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(at) = cursor.position_in(bounds) {
                    let (row, col) = cell_at(at, rows, cols, &m);
                    let click = iced::advanced::mouse::Click::new(
                        at,
                        mouse::Button::Left,
                        state.last_click,
                    );
                    state.last_click = Some(click);
                    // Twice: the word. Three times: the line.
                    let picked = match click.kind() {
                        iced::advanced::mouse::click::Kind::Single => None,
                        iced::advanced::mouse::click::Kind::Double => {
                            Some(self.word_range(row, col))
                        }
                        iced::advanced::mouse::click::Kind::Triple => {
                            Some((0, cols.saturating_sub(1)))
                        }
                    };
                    if let Some((from, to)) = picked {
                        drag.reset();
                        drag.anchor = Some((line_at(row), from));
                        drag.head = Some((line_at(row), to));
                        drag.whole = true;
                        return Some(canvas::Action::publish(self.selected(drag)).and_capture());
                    }
                    drag.reset();
                    drag.anchor = Some((line_at(row), col));
                    drag.head = drag.anchor;
                    drag.dragging = true;
                    state.autoscroll = 0;
                    let action = if self.focused {
                        canvas::Action::request_redraw()
                    } else {
                        canvas::Action::publish(self.focus(true))
                    };
                    return Some(action.and_capture());
                }
                // A click elsewhere takes the keyboard back (the click goes on).
                drag.reset();
                self.focused
                    .then(|| canvas::Action::publish(self.focus(false)))
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { position }) if drag.dragging => {
                let at = Point::new(position.x - bounds.x, position.y - bounds.y);
                let (row, col) = cell_at(at, rows, cols, &m);
                drag.head = Some((line_at(row), col));
                // Past an edge, the history comes (a full-screen program
                // has none).
                state.autoscroll = if !self.kept_by_plugin() || self.grid.alternate {
                    0
                } else if at.y < 0.0 {
                    1
                } else if at.y > bounds.height {
                    -1
                } else {
                    0
                };
                Some(canvas::Action::request_redraw())
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let hover = cursor
                    .position_in(bounds)
                    .map(|at| cell_at(at, rows, cols, &m));
                if hover == state.hover {
                    return None;
                }
                let was = state.hover.and_then(|(r, c)| self.link_at(r, c));
                state.hover = hover;
                let is = hover.and_then(|(r, c)| self.link_at(r, c));
                (was != is).then(canvas::Action::request_redraw)
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if drag.dragging =>
            {
                drag.dragging = false;
                state.autoscroll = 0;
                if drag.range().is_none() {
                    drag.reset();
                }
                Some(canvas::Action::publish(self.selected(drag)))
            }
            iced::Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                cursor.position_in(bounds)?;
                // A touchpad moves by small steps: they add up.
                state.wheel += match delta {
                    mouse::ScrollDelta::Lines { y, .. } => y * 3.0,
                    mouse::ScrollDelta::Pixels { y, .. } => y / m.h,
                };
                let lines = state.wheel.trunc() as i32;
                if lines == 0 {
                    return Some(canvas::Action::capture());
                }
                state.wheel -= lines as f32;
                let message = if reporting {
                    let cell = cell_at(cursor.position_in(bounds)?, rows, cols, &m);
                    let button = if lines > 0 { 64 } else { 65 };
                    let one = mouse_report(sgr, button, false, cell);
                    self.write(one.repeat(lines.unsigned_abs().min(10) as usize))
                } else if self.grid.alternate {
                    // A full-screen program (less, vim) has no history: the
                    // wheel moves its cursor instead.
                    let key: &[u8] = if lines > 0 { b"\x1b[A" } else { b"\x1b[B" };
                    self.write(key.repeat(lines.unsigned_abs().min(10) as usize))
                } else {
                    // The selection stays with its lines; without their
                    // numbers it can't.
                    if self.grid.top.is_none() {
                        drag.reset();
                    }
                    self.send(ScreenInput::Scroll { lines })
                };
                Some(canvas::Action::publish(message).and_capture())
            }
            iced::Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                text,
                ..
            }) if self.focused => {
                // Copy and paste: Cmd+C / Cmd+V on macOS, Ctrl+Shift+C / V
                // elsewhere (plain Ctrl+C belongs to the shell).
                let mac = cfg!(target_os = "macos");
                let command = if mac {
                    modifiers.command() && !modifiers.control()
                } else {
                    modifiers.control()
                };
                let chord = command && (mac || modifiers.shift());
                let copy = |drag: &Drag| match self.selection(drag) {
                    Some(text) => {
                        canvas::Action::publish(Message::Plugin(PluginMsg::ScreenCopy(text)))
                            .and_capture()
                    }
                    None => canvas::Action::capture(),
                };
                let paste = || canvas::Action::publish(self.paste()).and_capture();
                if chord {
                    if let Key::Character(c) = key {
                        match c.to_lowercase().as_str() {
                            "c" => return Some(copy(drag)),
                            "v" => return Some(paste()),
                            _ => {}
                        }
                    }
                }
                // The shortcuts of the plugin: a letter with the chord, a
                // page key with Ctrl.
                let page = command && !modifiers.shift();
                let asked = self.grid.menu.iter().find(|action| {
                    let Some(wanted) = action.key.as_deref() else {
                        return false;
                    };
                    match key {
                        Key::Character(typed) => {
                            chord && typed.to_lowercase() == wanted.to_lowercase()
                        }
                        Key::Named(Named::PageUp) => page && wanted == "PageUp",
                        Key::Named(Named::PageDown) => page && wanted == "PageDown",
                        _ => false,
                    }
                });
                if let Some(asked) = asked {
                    let message = self.action(&asked.action);
                    drag.reset();
                    return Some(canvas::Action::publish(message).and_capture());
                }
                // The older keys to copy and paste, and those of the
                // history (a full-screen program keeps these ones).
                match key {
                    Key::Named(Named::Insert) if modifiers.control() && !modifiers.shift() => {
                        return Some(copy(drag));
                    }
                    Key::Named(Named::Insert) if modifiers.shift() && !modifiers.control() => {
                        return Some(paste());
                    }
                    Key::Named(turn @ (Named::PageUp | Named::PageDown))
                        if modifiers.shift() && !self.grid.alternate =>
                    {
                        let by = i32::from(rows.saturating_sub(1).max(1));
                        let lines = if *turn == Named::PageUp { by } else { -by };
                        if self.grid.top.is_none() {
                            drag.reset();
                        }
                        let scroll = self.send(ScreenInput::Scroll { lines });
                        return Some(canvas::Action::publish(scroll).and_capture());
                    }
                    _ => {}
                }
                if mac && modifiers.command() {
                    // Other Cmd chords are the app's.
                    return None;
                }
                let bytes = encode_key(key, *modifiers, text.as_deref(), self.grid.app_cursor)?;
                drag.reset();
                Some(canvas::Action::publish(self.write(bytes)).and_capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let p = theme::palette(self.dark);
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), p.panel);
        let m = metrics(self.grid);
        let mine = state.shown == self.grid.id;
        let nothing = Drag::default();
        let drag = if mine { &state.drag } else { &nothing };
        let top = self.top();
        let selection = self.shown_range(drag);
        let selected = |row: u16, col: u16| {
            let cell = (top + u64::from(row), col);
            selection.is_some_and(|(start, end)| cell >= start && cell <= end)
        };
        let link = state
            .hover
            .filter(|_| mine)
            .and_then(|(row, col)| self.link_at(row, col));
        let (rows, cols) = grid_size(bounds.size(), &m);
        let needle: Vec<char> = self.grid.highlight.chars().map(lower).collect();
        for (row, runs) in self.grid.lines.iter().enumerate().take(rows as usize) {
            let row = row as u16;
            let y = PAD_Y + f32::from(row) * m.h;
            // What the plugin found, else wherever the searched text is.
            let marks: Vec<(u16, u16, bool)> = if self.grid.marks.is_empty() {
                self.marks(row, &needle)
                    .into_iter()
                    .map(|(a, b)| (a, b, false))
                    .collect()
            } else {
                self.grid
                    .marks
                    .iter()
                    .filter(|mark| mark.row == row)
                    .map(|mark| (mark.start, mark.end, mark.current))
                    .collect()
            };
            for run in runs {
                draw_run(&mut frame, run, y, self.dark, &m, |col| {
                    if selected(row, col) {
                        return Some((p.accent_soft, p.text));
                    }
                    let mark = marks.iter().find(|(a, b, _)| (*a..*b).contains(&col))?;
                    Some(if mark.2 {
                        (p.accent, p.accent_ink)
                    } else {
                        (p.search_match, p.text)
                    })
                });
            }
            // Selected blanks (between the runs) show too.
            if let Some(((l0, c0), (l1, c1))) = selection {
                let line = top + u64::from(row);
                if (l0..=l1).contains(&line) {
                    let from = if line == l0 { c0 } else { 0 };
                    let to = if line == l1 { c1 } else { u16::MAX };
                    for col in from..=to.min(cols.saturating_sub(1)) {
                        let covered = runs.iter().any(|r| {
                            let width = if r.wide {
                                2
                            } else {
                                r.text.chars().count() as u16
                            };
                            (r.col..r.col + width).contains(&col)
                        });
                        if !covered {
                            frame.fill_rectangle(
                                Point::new(PAD_X + f32::from(col) * m.w, y),
                                Size::new(m.w, m.h),
                                p.accent_soft,
                            );
                        }
                    }
                }
            }
        }
        // The link under the pointer is underlined.
        for (row, from, to) in link.iter().flat_map(|l| l.cells.iter()) {
            frame.fill_rectangle(
                Point::new(
                    PAD_X + f32::from(*from) * m.w,
                    PAD_Y + f32::from(*row + 1) * m.h - 2.0,
                ),
                Size::new(f32::from(to - from) * m.w, 1.0),
                p.accent,
            );
        }
        if let Some((row, col)) = self.grid.cursor {
            let at = Point::new(PAD_X + f32::from(col) * m.w, PAD_Y + f32::from(row) * m.h);
            if self.focused {
                frame.fill_rectangle(at, Size::new(m.w, m.h), Color { a: 0.55, ..p.text });
            } else {
                frame.stroke_rectangle(
                    Point::new(at.x + 0.5, at.y + 0.5),
                    Size::new(m.w - 1.0, m.h - 1.0),
                    canvas::Stroke::default().with_color(p.muted),
                );
            }
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        // A hand over a link that a click would open.
        let on_link = state.drag.modifiers.command()
            && state.shown == self.grid.id
            && state
                .hover
                .is_some_and(|(row, col)| self.link_at(row, col).is_some());
        if on_link && cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else if cursor.is_over(bounds) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::default()
        }
    }
}

fn term_color(c: Option<TermColor>, default: Color, dark: bool) -> Color {
    match c {
        None => default,
        Some(TermColor::Idx(n)) => indexed(n, dark),
        Some(TermColor::Rgb(r, g, b)) => Color::from_rgb8(r, g, b),
    }
}

/// Draws a run, cell by cell where a cell is selected or marked (`over`
/// gives its background and its ink), in one text otherwise.
fn draw_run(
    frame: &mut Frame,
    run: &Run,
    y: f32,
    dark: bool,
    m: &Metrics,
    over: impl Fn(u16) -> Option<(Color, Color)>,
) {
    let p = theme::palette(dark);
    let mut fg = term_color(run.fg, p.text, dark);
    let mut bg = run.bg.map(|b| term_color(Some(b), p.panel, dark));
    if run.inverse {
        let shown_bg = bg.unwrap_or(p.panel);
        bg = Some(fg);
        fg = shown_bg;
    }
    if run.dim {
        fg.a = 0.6;
    }
    let width = if run.wide { 2 } else { 1 };
    let mut font = m.font;
    if run.bold {
        font.weight = iced::font::Weight::Medium;
    }
    let glyphs: Vec<char> = run.text.chars().collect();
    let plain = (0..glyphs.len()).all(|i| over(run.col + (i * width) as u16).is_none());
    let x0 = PAD_X + f32::from(run.col) * m.w;
    let text = |frame: &mut Frame, content: String, x: f32, color: Color| {
        frame.fill_text(Text {
            content,
            position: Point::new(x, y),
            color,
            size: Pixels(m.size),
            line_height: iced::widget::text::LineHeight::Absolute(Pixels(m.h)),
            font,
            shaping: iced::widget::text::Shaping::Advanced,
            ..Text::default()
        });
    };
    if let Some(color) = bg {
        frame.fill_rectangle(
            Point::new(x0, y),
            Size::new((glyphs.len() * width) as f32 * m.w, m.h),
            color,
        );
    }
    if plain {
        text(frame, run.text.clone(), x0, fg);
    } else {
        for (i, c) in glyphs.iter().enumerate() {
            let col = run.col + (i * width) as u16;
            let x = PAD_X + f32::from(col) * m.w;
            let ink = match over(col) {
                Some((back, ink)) => {
                    frame.fill_rectangle(
                        Point::new(x, y),
                        Size::new(width as f32 * m.w, m.h),
                        back,
                    );
                    ink
                }
                None => fg,
            };
            text(frame, c.to_string(), x, ink);
        }
    }
    if run.underline {
        frame.fill_rectangle(
            Point::new(x0, y + m.h - 2.0),
            Size::new((glyphs.len() * width) as f32 * m.w, 1.0),
            fg,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::Modifiers;

    fn key(c: &str) -> Key {
        Key::Character(c.into())
    }

    fn bytes(key: Key, modifiers: Modifiers, text: Option<&str>) -> Option<Vec<u8>> {
        encode_key(&key, modifiers, text, false)
    }

    #[test]
    fn typed_characters_go_through_as_utf8() {
        assert_eq!(
            bytes(key("a"), Modifiers::empty(), Some("a")),
            Some(b"a".to_vec())
        );
        assert_eq!(
            bytes(key("é"), Modifiers::empty(), Some("é")),
            Some("é".as_bytes().to_vec())
        );
        // The layout's own output wins (Shift, AltGr…).
        assert_eq!(
            bytes(key("a"), Modifiers::SHIFT, Some("A")),
            Some(b"A".to_vec())
        );
    }

    #[test]
    fn control_letters_are_control_characters() {
        assert_eq!(bytes(key("c"), Modifiers::CTRL, None), Some(vec![3]));
        assert_eq!(bytes(key("d"), Modifiers::CTRL, None), Some(vec![4]));
        assert_eq!(bytes(key("z"), Modifiers::CTRL, None), Some(vec![26]));
        assert_eq!(bytes(key("["), Modifiers::CTRL, None), Some(vec![0x1b]));
    }

    #[test]
    fn alt_prefixes_an_escape() {
        assert_eq!(
            bytes(key("b"), Modifiers::ALT, Some("b")),
            Some(vec![0x1b, b'b'])
        );
        assert_eq!(
            bytes(Key::Named(Named::Backspace), Modifiers::ALT, None),
            Some(vec![0x1b, 0x7f])
        );
    }

    #[test]
    fn named_keys_send_their_sequences() {
        let named = |n| bytes(Key::Named(n), Modifiers::empty(), None);
        assert_eq!(named(Named::Enter), Some(b"\r".to_vec()));
        assert_eq!(named(Named::Backspace), Some(vec![0x7f]));
        assert_eq!(named(Named::Tab), Some(b"\t".to_vec()));
        assert_eq!(named(Named::Escape), Some(vec![0x1b]));
        assert_eq!(named(Named::ArrowUp), Some(b"\x1b[A".to_vec()));
        assert_eq!(named(Named::Delete), Some(b"\x1b[3~".to_vec()));
        assert_eq!(named(Named::PageUp), Some(b"\x1b[5~".to_vec()));
        assert_eq!(named(Named::F1), Some(b"\x1bOP".to_vec()));
        assert_eq!(named(Named::F5), Some(b"\x1b[15~".to_vec()));
        assert_eq!(
            bytes(Key::Named(Named::Tab), Modifiers::SHIFT, None),
            Some(b"\x1b[Z".to_vec())
        );
        // Modifiers on an arrow: xterm's parameter.
        assert_eq!(
            bytes(Key::Named(Named::ArrowRight), Modifiers::CTRL, None),
            Some(b"\x1b[1;5C".to_vec())
        );
    }

    #[test]
    fn full_screen_programs_get_application_cursor_keys() {
        assert_eq!(
            encode_key(&Key::Named(Named::ArrowUp), Modifiers::empty(), None, true),
            Some(b"\x1bOA".to_vec())
        );
    }

    #[test]
    fn indexed_colors_cover_the_cube_and_the_gray_ramp() {
        assert_eq!(indexed(16, true), Color::from_rgb8(0, 0, 0));
        assert_eq!(indexed(231, true), Color::from_rgb8(255, 255, 255));
        assert_eq!(indexed(196, true), Color::from_rgb8(255, 0, 0));
        assert_eq!(indexed(232, true), Color::from_rgb8(8, 8, 8));
        assert_eq!(indexed(255, true), Color::from_rgb8(238, 238, 238));
    }

    #[test]
    fn the_grid_follows_the_size_of_the_canvas() {
        assert_eq!(
            grid_size(Size::new(800.0, 300.0), &metrics(&Grid::default())),
            (16, 100)
        );
        // Never smaller than something that can show a prompt.
        assert_eq!(
            grid_size(Size::new(1.0, 1.0), &metrics(&Grid::default())),
            (1, 2)
        );
    }

    #[test]
    fn a_selection_is_in_reading_order() {
        let drag = Drag {
            anchor: Some((3, 5)),
            head: Some((1, 2)),
            dragging: false,
            ..Drag::default()
        };
        assert_eq!(drag.range(), Some(((1, 2), (3, 5))));
        let click = Drag {
            anchor: Some((1, 1)),
            head: Some((1, 1)),
            dragging: false,
            ..Drag::default()
        };
        assert_eq!(click.range(), None);
    }

    #[test]
    fn the_mouse_is_reported_the_way_the_program_asked() {
        let sgr = mouse_report(true, 0, false, (4, 9));
        assert_eq!(sgr, b"\x1b[<0;10;5M");
        let release = mouse_report(true, 0, true, (4, 9));
        assert_eq!(release, b"\x1b[<0;10;5m");
        let old = mouse_report(false, 64, false, (0, 0));
        assert_eq!(old, vec![0x1b, b'[', b'M', 96, 33, 33]);
    }

    #[test]
    fn the_text_of_the_runs_is_put_back_in_its_columns() {
        let grid = Grid {
            id: "t".into(),
            size: (2, 12),
            lines: vec![
                vec![
                    Run {
                        col: 0,
                        text: "ls".into(),
                        ..Run::default()
                    },
                    Run {
                        col: 4,
                        text: "日".into(),
                        wide: true,
                        ..Run::default()
                    },
                    Run {
                        col: 6,
                        text: "a.rs".into(),
                        ..Run::default()
                    },
                ],
                vec![Run {
                    col: 1,
                    text: "ok".into(),
                    ..Run::default()
                }],
            ],
            ..Grid::default()
        };
        let view = ScreenView {
            key: ("p".into(), "t".into()),
            grid: &grid,
            dark: true,
            focused: true,
        };
        // A wide character takes two columns, and no space of its own in the text.
        assert_eq!(view.text_between(0, 0, 12), "ls  日a.rs");
        assert_eq!(view.selected_text(((0, 6), (1, 2))), "a.rs\n ok");
        let Message::Plugin(PluginMsg::Ui(_, _, id, Some(value))) =
            view.send(ScreenInput::Resize { rows: 3, cols: 9 })
        else {
            panic!("an event of the screen");
        };
        assert_eq!(id, "t");
        assert_eq!(value["kind"], "resize");
    }

    fn grid_of(lines: &[&str]) -> Grid {
        Grid {
            id: "screen".into(),
            size: (lines.len() as u16, 40),
            lines: lines
                .iter()
                .map(|text| {
                    vec![Run {
                        col: 0,
                        text: text.to_string(),
                        ..Run::default()
                    }]
                })
                .collect(),
            menu: vec![ScreenAction {
                label: "Find".into(),
                action: "find".into(),
                key: Some("f".into()),
                separated: false,
            }],
            ..Grid::default()
        }
    }

    fn bounds() -> Rectangle {
        Rectangle::new(Point::ORIGIN, Size::new(CELL_W * 40.0 + 2.0 * PAD_X, 400.0))
    }

    #[cfg(not(target_os = "macos"))]
    /// What the screen sends for events, one after the other.
    fn played(grid: &Grid, events: &[(iced::Event, Point)]) -> Vec<PluginMsg> {
        use canvas::Program;
        let view = ScreenView {
            key: ("p".into(), "terminal".into()),
            grid,
            dark: true,
            focused: true,
        };
        let bounds = bounds();
        let mut state = State {
            shown: grid.id.clone(),
            ..State::default()
        };
        // The grid is taken to fit: no size is asked first.
        let mut grid = grid.clone();
        grid.size = grid_size(bounds.size(), &metrics(&grid));
        let view = ScreenView {
            grid: &grid,
            ..view
        };
        events
            .iter()
            .filter_map(|(event, at)| {
                let cursor = mouse::Cursor::Available(*at);
                let (message, ..) = view.update(&mut state, event, bounds, cursor)?.into_inner();
                match message? {
                    Message::Plugin(m) if !matches!(m, PluginMsg::Ui(..)) => Some(m),
                    _ => None,
                }
            })
            .collect()
    }

    fn at(row: u16, col: u16) -> Point {
        Point::new(
            PAD_X + (f32::from(col) + 0.5) * CELL_W,
            PAD_Y + (f32::from(row) + 0.5) * CELL_H,
        )
    }

    #[cfg(not(target_os = "macos"))]
    fn click(row: u16, col: u16) -> [(iced::Event, Point); 2] {
        let button = mouse::Button::Left;
        [
            (
                iced::Event::Mouse(mouse::Event::ButtonPressed(button)),
                at(row, col),
            ),
            (
                iced::Event::Mouse(mouse::Event::ButtonReleased(button)),
                at(row, col),
            ),
        ]
    }

    #[cfg(not(target_os = "macos"))]
    fn chord(key: Key, modifiers: keyboard::Modifiers) -> (iced::Event, Point) {
        let event = keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        };
        (iced::Event::Keyboard(event), Point::ORIGIN)
    }

    #[cfg(not(target_os = "macos"))]
    fn copied(messages: &[PluginMsg]) -> Vec<&str> {
        messages
            .iter()
            .filter_map(|m| match m {
                PluginMsg::ScreenCopy(text) => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_double_click_selects_a_word_and_the_shortcuts_copy_and_paste_it() {
        let grid = grid_of(&["$ cat (src/a.rs:3) done"]);
        let shortcut = |c: &str| {
            chord(
                Key::Character(c.into()),
                keyboard::Modifiers::CTRL | keyboard::Modifiers::SHIFT,
            )
        };
        let mut events = Vec::new();
        events.extend(click(0, 9));
        events.extend(click(0, 9));
        events.push(shortcut("c"));
        events.push(chord(Key::Named(Named::Insert), keyboard::Modifiers::CTRL));
        events.push(shortcut("v"));
        events.push(shortcut("f"));
        let sent = played(&grid, &events);
        assert_eq!(copied(&sent), ["src/a.rs:3", "src/a.rs:3"]);
        assert!(sent.iter().any(|m| matches!(
            m,
            PluginMsg::ScreenSelected(picked) if picked.text.as_deref() == Some("src/a.rs:3")
        )));
        assert!(sent.iter().any(|m| matches!(m, PluginMsg::ScreenPaste(..))));
        assert!(sent
            .iter()
            .any(|m| matches!(m, PluginMsg::ScreenAction(.., action) if action == "find")));
        // A third click takes the line.
        let mut events = Vec::new();
        for _ in 0..3 {
            events.extend(click(0, 3));
        }
        events.push(shortcut("c"));
        assert_eq!(copied(&played(&grid, &events)), ["$ cat (src/a.rs:3) done"]);
        // A drag too, and Ctrl+Shift+C copies it.
        let button = mouse::Button::Left;
        let drag = [
            (
                iced::Event::Mouse(mouse::Event::ButtonPressed(button)),
                at(0, 2),
            ),
            (
                iced::Event::Mouse(mouse::Event::CursorMoved { position: at(0, 4) }),
                at(0, 4),
            ),
            (
                iced::Event::Mouse(mouse::Event::ButtonReleased(button)),
                at(0, 4),
            ),
            shortcut("c"),
        ];
        assert_eq!(copied(&played(&grid, &drag)), ["cat"]);
    }

    #[test]
    fn the_right_click_offers_to_copy_paste_and_what_the_plugin_adds() {
        let grid = grid_of(&["abc"]);
        let key: PanelKey = ("p".into(), "terminal".into());
        let entries = |selected| menu_entries(&key, "screen", false, &grid.menu, selected);
        let labels: Vec<(String, bool)> = entries(None)
            .iter()
            .filter_map(|e| match e {
                Entry::Item { label, enabled, .. } => Some((label.clone(), *enabled)),
                _ => None,
            })
            .collect();
        assert_eq!(
            labels,
            [
                (t!("menu.edit_copy").to_string(), false),
                (t!("menu.edit_paste").to_string(), true),
                ("Find".to_string(), true)
            ]
        );
        assert!(matches!(
            &entries(Some("abc"))[0],
            Entry::Item { enabled: true, message: Message::Plugin(PluginMsg::ScreenCopy(t)), .. }
                if t == "abc"
        ));
    }

    /// A screen whose plugin numbers its lines, as it fits `bounds()`.
    fn numbered(lines: &[&str], top: u64) -> Grid {
        let mut grid = grid_of(lines);
        grid.id = "screen:1".into();
        grid.size = grid_size(bounds().size(), &metrics(&grid));
        grid.top = Some(top);
        grid
    }

    /// One event on a screen that keeps its state.
    fn on(grid: &Grid, state: &mut State, event: iced::Event, at: Point) -> Option<PluginMsg> {
        use canvas::Program;
        let view = ScreenView {
            key: ("p".into(), "terminal".into()),
            grid,
            dark: true,
            focused: true,
        };
        let cursor = mouse::Cursor::Available(at);
        let (message, ..) = view.update(state, &event, bounds(), cursor)?.into_inner();
        match message? {
            Message::Plugin(m) => Some(m),
            _ => None,
        }
    }

    fn input_of(message: &PluginMsg) -> Option<ScreenInput> {
        let PluginMsg::Ui(_, _, _, Some(value)) = message else {
            return None;
        };
        serde_json::from_value(value.clone()).ok()
    }

    fn redraw() -> iced::Event {
        iced::Event::Window(iced::window::Event::RedrawRequested(
            std::time::Instant::now(),
        ))
    }

    fn pressed(button: mouse::Button) -> iced::Event {
        iced::Event::Mouse(mouse::Event::ButtonPressed(button))
    }

    fn released() -> iced::Event {
        iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
    }

    fn moved(to: Point) -> iced::Event {
        iced::Event::Mouse(mouse::Event::CursorMoved { position: to })
    }

    fn held(modifiers: keyboard::Modifiers) -> iced::Event {
        iced::Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers))
    }

    #[test]
    fn each_terminal_shown_in_the_same_place_gets_the_size_of_the_panel() {
        let mut state = State::default();
        for id in ["screen:1", "screen:2", "screen:3"] {
            let mut grid = numbered(&["a"], 0);
            grid.id = id.into();
            let fit = grid.size;
            grid.size = (24, 80);
            let asked = on(&grid, &mut state, redraw(), Point::ORIGIN);
            assert_eq!(
                asked.as_ref().and_then(input_of),
                Some(ScreenInput::Resize {
                    rows: fit.0,
                    cols: fit.1
                }),
                "{id}"
            );
            // Asked once, until it is done.
            assert!(on(&grid, &mut state, redraw(), Point::ORIGIN).is_none());
        }
    }

    #[test]
    fn the_small_moves_of_a_touchpad_add_up_to_lines() {
        let grid = numbered(&["a"], 0);
        let mut state = State::default();
        let mut scrolled = 0;
        for _ in 0..30 {
            let step = iced::Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Pixels { x: 0.0, y: 6.0 },
            });
            if let Some(ScreenInput::Scroll { lines }) = on(&grid, &mut state, step, at(0, 1))
                .as_ref()
                .and_then(input_of)
            {
                scrolled += lines;
            }
        }
        // 180 pixels of lines 18 high.
        assert!((9..=10).contains(&scrolled), "{scrolled}");
    }

    #[test]
    fn a_selection_stays_on_its_lines_and_goes_on_beyond_the_screen() {
        let grid = numbered(&["alpha beta", "gamma"], 100);
        let mut state = State::default();
        on(&grid, &mut state, pressed(mouse::Button::Left), at(0, 0));
        on(&grid, &mut state, moved(at(0, 4)), at(0, 4));
        let Some(PluginMsg::ScreenSelected(picked)) = on(&grid, &mut state, released(), at(0, 4))
        else {
            panic!("a selection is told");
        };
        assert_eq!(picked.range, Some(((100, 0), (100, 4))));
        assert!(picked.kept_by_plugin);
        // The text moved up a line: the selection is the plugin's, with the
        // same text.
        let mut later = numbered(&["gamma", "new output"], 101);
        later.selection = Some(ardoise_plugin::ui::ScreenSelection {
            from: (100, 0),
            to: (100, 4),
            text: "alpha".into(),
        });
        on(&later, &mut state, redraw(), Point::ORIGIN);
        let view = ScreenView {
            key: ("p".into(), "terminal".into()),
            grid: &later,
            dark: true,
            focused: true,
        };
        assert_eq!(view.selection(&state.drag).as_deref(), Some("alpha"));
        // The wheel keeps it.
        let wheel = iced::Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
        });
        on(&later, &mut state, wheel, at(0, 1));
        assert_eq!(view.selection(&state.drag).as_deref(), Some("alpha"));
        // A drag past the top asks for the history, a line at a time.
        let mut state = State::default();
        on(&grid, &mut state, pressed(mouse::Button::Left), at(1, 3));
        let above = Point::new(at(0, 0).x, -20.0);
        on(&grid, &mut state, moved(above), above);
        let asked = on(&grid, &mut state, redraw(), above);
        assert_eq!(
            asked.as_ref().and_then(input_of),
            Some(ScreenInput::Scroll { lines: 1 })
        );
        let Some(PluginMsg::ScreenSelected(picked)) = on(&grid, &mut state, released(), above)
        else {
            panic!("a selection is told");
        };
        assert_eq!(picked.range, Some(((99, 0), (101, 3))));
    }

    #[test]
    fn a_wrapped_line_is_copied_as_one() {
        let mut grid = numbered(&["abcd", "efgh", "next"], 0);
        // A wrapped line fills the width of the screen.
        grid.size.1 = 4;
        grid.wrapped = vec![true, false, false];
        let view = ScreenView {
            key: ("p".into(), "terminal".into()),
            grid: &grid,
            dark: true,
            focused: true,
        };
        assert_eq!(view.selected_text(((0, 2), (2, 1))), "cdefgh\nne");
    }

    #[test]
    fn web_addresses_and_files_are_links_and_ctrl_click_opens_them() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/a.rs"), "").unwrap();
        std::fs::write(dir.path().join("Makefile"), "").unwrap();
        let width = numbered(&["a"], 0).size.1 as usize;
        // An address as long as the screen, which goes on in the next line.
        let start = format!("{:a<width$}", "http://example.com/");
        let mut grid = numbered(
            &[
                "see (https://example.com/a_(b).html).",
                "--> src/a.rs:3:7, Makefile: nothing/here",
                &start,
                "ng/path",
            ],
            0,
        );
        grid.dir = Some(dir.path().to_path_buf());
        grid.wrapped = vec![false, false, true, false];
        let view = ScreenView {
            key: ("p".into(), "terminal".into()),
            grid: &grid,
            dark: true,
            focused: true,
        };
        let link = |row, col| view.link_at(row, col);
        let web = link(0, 12).expect("an address");
        assert_eq!(
            web.target,
            Target::Web("https://example.com/a_(b).html".into())
        );
        assert_eq!(web.cells, [(0, 5, 35)]);
        assert!(link(0, 1).is_none() && link(0, 36).is_none());
        assert_eq!(
            link(1, 6).expect("a place").target,
            Target::File("src/a.rs:3:7".into())
        );
        assert_eq!(
            link(1, 20).expect("a file").target,
            Target::File("Makefile".into())
        );
        assert!(link(1, 32).is_none(), "no such file");
        // A wrapped address is one, on both lines.
        let long = link(3, 2).expect("wrapped");
        assert_eq!(long.target, Target::Web(format!("{start}ng/path")));
        assert_eq!(long.cells, [(2, 0, width as u16), (3, 0, 7)]);
        let mut state = State::default();
        on(
            &grid,
            &mut state,
            held(keyboard::Modifiers::CTRL),
            at(0, 12),
        );
        let opened = on(&grid, &mut state, pressed(mouse::Button::Left), at(0, 12));
        if !cfg!(target_os = "macos") {
            assert!(matches!(
                opened,
                Some(PluginMsg::ScreenOpen(word, _)) if word.starts_with("https://")
            ));
        }
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn the_middle_button_pastes_and_the_page_keys_change_of_terminal() {
        let mut grid = numbered(&["a"], 0);
        grid.menu = vec![ScreenAction {
            label: "Next".into(),
            action: "next_tab".into(),
            key: Some("PageDown".into()),
            separated: false,
        }];
        let mut state = State::default();
        assert!(matches!(
            on(&grid, &mut state, pressed(mouse::Button::Middle), at(0, 1)),
            Some(PluginMsg::ScreenPastePrimary(..))
        ));
        let (event, _) = chord(Key::Named(Named::PageDown), keyboard::Modifiers::CTRL);
        assert!(matches!(
            on(&grid, &mut state, event, Point::ORIGIN),
            Some(PluginMsg::ScreenAction(.., action)) if action == "next_tab"
        ));
        assert_eq!(chord_label("PageDown"), "Ctrl+PageDown");
        assert_eq!(chord_label("f"), "Ctrl+Shift+F");
        // Ctrl+Backspace takes a word back, Backspace a character.
        assert_eq!(
            bytes(
                Key::Named(Named::Backspace),
                keyboard::Modifiers::CTRL,
                None
            ),
            Some(vec![0x17])
        );
        assert_eq!(
            bytes(
                Key::Named(Named::Backspace),
                keyboard::Modifiers::empty(),
                None
            ),
            Some(vec![0x7f])
        );
    }

    #[test]
    fn a_font_and_a_size_make_the_cells() {
        let mut grid = numbered(&["a"], 0);
        let usual = metrics(&grid);
        assert_eq!((usual.w, usual.h), (CELL_W, CELL_H));
        grid.font_size = Some(20);
        let large = metrics(&grid);
        assert!(large.w > usual.w && large.h > usual.h);
        let room = Size::new(800.0, 300.0);
        assert!(grid_size(room, &large).0 < grid_size(room, &usual).0);
    }
}
