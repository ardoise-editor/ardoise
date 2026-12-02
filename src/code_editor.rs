//! A multi-line text editor with a line-number gutter.
//!
//! Adapted from `iced_widget::text_editor` (iced 0.12.3, MIT), which keeps its
//! scroll position and wrapped-line layout private. A gutter that stays
//! aligned needs both — a long line that wraps takes several rows but has one
//! number, and scrolling moves everything — so this copy owns the `Content`
//! and reads the row layout straight from the renderer's text buffer.
//!
//! Differences from the original:
//! - fixed to `iced::Renderer`, whose editor exposes its cosmic-text buffer;
//! - an optional [`Gutter`] drawn in the left padding, from the buffer's layout;
//! - a settable text size;
//! - clicks and drags are offset by the left padding (the original swaps the
//!   two padding components).

use iced::advanced::clipboard::{self, Clipboard};
use iced::advanced::graphics::text::cosmic_text::Cursor as Cursor_;
use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::text::editor::{Cursor, Editor as _, Position, Selection};
use iced::advanced::text::highlighter::{self, Highlighter};
use iced::advanced::text::{self, LineHeight, Renderer as TextRenderer};
use iced::advanced::widget::{self, tree};
use iced::advanced::Shell;
use iced::alignment;
use iced::keyboard::{self, key};
use iced::{
    Background, Border, Color, Element, Event, Font, Length, Padding, Pixels, Point, Rectangle,
    Size, Vector,
};

use crate::folding::{self, Folds, Kind, Regions, Scope};

use std::cell::RefCell;
use std::ops::DerefMut;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use unicode_segmentation::UnicodeSegmentation;

pub use iced::widget::text_editor::{Action, Edit, Motion};

/// The shape of the caret.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CaretShape {
    /// A thin bar between two letters.
    #[default]
    Bar,
    /// A block over the letter.
    Block,
    /// A line under the letter.
    Underline,
}

impl CaretShape {
    /// The shape a setting names (a bar for anything else).
    pub fn named(name: &str) -> Self {
        match name {
            "block" => CaretShape::Block,
            "underline" => CaretShape::Underline,
            _ => CaretShape::Bar,
        }
    }
}

/// How long the caret stays on, then off, when it blinks.
const BLINK: std::time::Duration = std::time::Duration::from_millis(530);

/// How the editor looks: the surface behind the text, the caret and the
/// selection.
#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub background: Background,
    pub border: Border,
    /// The caret.
    pub value: Color,
    pub selection: Color,
}

type Editor = <iced::Renderer as TextRenderer>::Editor;

/// The line-number column of a [`CodeEditor`].
#[derive(Debug, Clone, Copy)]
pub struct Gutter {
    /// Color of the numbers.
    pub text: Color,
    /// Color of the current line's number.
    pub current: Color,
}

/// One line of the blame column: who changed it and when, on a tint that
/// identifies the commit.
#[derive(Debug, Clone)]
pub struct Annotation {
    pub text: String,
    pub tint: Color,
    /// Which entry of [`Annotations::details`] a pointer on it shows.
    pub details: Option<usize>,
}

/// A column of text left of the line numbers (git blame).
#[derive(Debug, Clone)]
pub struct Annotations {
    /// One per line of the buffer.
    pub lines: std::sync::Arc<Vec<Annotation>>,
    pub text: Color,
    /// What a pointer on a line shows, one entry per commit: the first line
    /// is the hash, drawn as a link.
    pub details: std::sync::Arc<Vec<Vec<String>>>,
    pub link: Color,
    pub card_text: Color,
    pub card_background: Color,
    pub card_border: Color,
}

/// Lines that differ from the last commit: a bar between the gutter and the
/// text, a tick beside the scrollbar.
#[derive(Debug, Clone)]
pub struct ChangePaint {
    /// 0-based, sorted.
    pub added: std::sync::Arc<Vec<usize>>,
    pub modified: std::sync::Arc<Vec<usize>>,
    /// The line each removal sits before.
    pub deleted: std::sync::Arc<Vec<usize>>,
    pub added_color: Color,
    pub modified_color: Color,
    pub deleted_color: Color,
    /// The line whose change shows the button that puts it back.
    pub revert: Option<usize>,
    pub popup_background: Color,
    pub popup_border: Color,
    pub popup_text: Color,
}

/// Size of the button that puts a change back.
const REVERT_W: f32 = 30.0;
const REVERT_H: f32 = 26.0;

type RevertHandlers<'a, Message> = (Box<dyn Fn() -> Message + 'a>, Box<dyn Fn() -> Message + 'a>);

/// How long the pointer rests on a blame line before its card shows.
const NOTE_DELAY: std::time::Duration = std::time::Duration::from_secs(1);

/// Width of the blame column.
pub const ANNOTATION_WIDTH: f32 = 210.0;

/// Wash over the cursor's line, with an accent bar on its left edge.
#[derive(Debug, Clone, Copy)]
pub struct LineHighlight {
    pub background: Color,
    pub bar: Color,
}

/// What to paint for an active search: a background behind every match, and
/// a stronger one behind the current match.
#[derive(Debug, Clone)]
pub struct SearchPaint {
    pub query: String,
    pub case_sensitive: bool,
    pub use_regex: bool,
    /// The query compiled once (regex mode), not on every frame.
    pub regex: Option<Arc<regex::Regex>>,
    /// (line, byte range within the line) of the current match.
    pub current: Option<(usize, Range<usize>)>,
    pub color: Color,
    pub current_color: Color,
    pub current_border: Color,
}

/// Colors of the minimap: a miniature of the whole file along the right edge.
#[derive(Debug, Clone, Copy)]
pub struct Minimap {
    /// The miniature lines.
    pub bar: Color,
    /// Wash over the part of the file on screen.
    pub viewport: Color,
    /// Outline of that part.
    pub viewport_border: Color,
    /// Marker for search matches.
    pub marker: Color,
}

/// Bookmarked lines: a flag in the gutter and a tick in the minimap.
#[derive(Debug, Clone)]
pub struct BookmarkPaint {
    /// 0-based, sorted.
    pub lines: Vec<usize>,
    pub color: Color,
}

/// Run marks: a ▶ at the left of the gutter, to click (a plugin's: a service
/// of a compose file…). Without line numbers there is no gutter, so none.
#[derive(Debug, Clone)]
pub struct RunPaint {
    /// 0-based, sorted.
    pub lines: Vec<usize>,
    pub color: Color,
}

/// Width of the zone of a run mark, at the left of the gutter.
const RUN_WIDTH: f32 = 15.0;

/// Folding: a chevron in the gutter at the head of each foldable block, and a
/// marker after a folded one.
#[derive(Debug, Clone)]
pub struct FoldPaint {
    /// What the language folds on.
    pub kind: Kind,
    /// Chevron of a block that is open.
    pub chevron: Color,
    /// Chevron and marker of a folded block.
    pub folded: Color,
    /// Behind the marker.
    pub marker_background: Color,
    /// What the pointer on a chevron explains, one line each.
    pub tooltip: Vec<String>,
    pub tooltip_text: Color,
    pub tooltip_background: Color,
    pub tooltip_border: Color,
}

/// What can be folded in a text (see `Content::fold_state`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FoldState {
    /// A block surrounds the cursor.
    pub here: bool,
    /// The text has blocks.
    pub any: bool,
    /// Some block is folded.
    pub folded: bool,
}

/// What the app can ask of the folds of a [`Content`].
#[derive(Debug, Clone, Copy)]
pub enum FoldCommand {
    /// Fold the block around the cursor, or unfold it.
    AtCursor,
    /// Fold every block (`true`) or unfold them all.
    All(bool),
    /// Fold or unfold the block headed by a line, with its siblings or
    /// everything inside it.
    Line(usize, Scope),
}

/// Width of the minimap.
pub const MINIMAP_WIDTH: f32 = 84.0;
/// Space above and below the miniature.
const MINIMAP_INSET: f32 = 8.0;
/// Width of a miniature character.
const MINIMAP_CHAR: f32 = 0.8;
/// Beyond this many lines the search markers aren't computed (they would
/// cost a scan of the whole file on every redraw).
const MINIMAP_MAX_MARKED_LINES: usize = 20_000;

/// Height of one line of the miniature: 2px, less when the file is too
/// tall to fit.
fn minimap_scale(lines: usize, height: f32) -> f32 {
    let room = (height - 2.0 * MINIMAP_INSET).max(1.0);
    (room / lines.max(1) as f32).min(2.0)
}

/// The line under `y` (relative to the minimap's top).
fn minimap_line_at(y: f32, scale: f32, lines: usize) -> usize {
    (((y - MINIMAP_INSET) / scale).max(0.0) as usize).min(lines.saturating_sub(1))
}

/// Where a line's miniature starts and how long it is, in characters:
/// indentation counts for its width, trailing space doesn't. `None` for a
/// blank line.
fn minimap_span(line: &str) -> Option<(usize, usize)> {
    let mut start = 0;
    for c in line.chars() {
        match c {
            ' ' => start += 1,
            '\t' => start += 4,
            _ => break,
        }
    }
    let body = line.trim();
    (!body.is_empty()).then(|| (start, body.chars().count()))
}

/// Space between the gutter and the text.
const GUTTER_GAP: f32 = 6.0;
/// Width of the strip, at the right edge of the gutter, holding the chevrons.
const CHEVRON_WIDTH: f32 = 22.0;

/// Where the ribbon of a bookmark stands from the left of the gutter, and its
/// width.
const BOOKMARK_LEFT: f32 = 4.0;
const BOOKMARK_WIDTH: f32 = 8.0;
/// What the gutter has besides the digits: the ribbon and room after it, then
/// the chevrons.
const GUTTER_SIDES: f32 = BOOKMARK_LEFT + BOOKMARK_WIDTH + 4.0 + CHEVRON_WIDTH;

/// Width of the gutter for a buffer of `lines` lines at text size `size`.
fn gutter_width(size: f32, lines: usize) -> f32 {
    let digits = lines.max(1).to_string().len().max(2);
    (digits as f32 * size * 0.6 + GUTTER_SIDES).max(54.0)
}

/// Where the text starts, from the widget's top-left corner: past the
/// padding and the gutter.
pub fn text_origin(
    size: f32,
    lines: usize,
    gutter: bool,
    annotated: bool,
    padding: Padding,
) -> Vector {
    let gutter = if gutter {
        gutter_width(size, lines) + GUTTER_GAP + if annotated { ANNOTATION_WIDTH } else { 0.0 }
    } else {
        0.0
    };
    Vector::new(padding.left + gutter, padding.top)
}

/// The minimap's strip along the right edge of the widget.
fn minimap_rect(bounds: Rectangle) -> Rectangle {
    Rectangle {
        x: bounds.x + bounds.width - MINIMAP_WIDTH,
        y: bounds.y,
        width: MINIMAP_WIDTH,
        height: bounds.height,
    }
}

/// Byte ranges of the matches of `paint` in one line of text.
fn line_matches(
    line: &str,
    paint: &SearchPaint,
    regex: Option<&regex::Regex>,
) -> Vec<Range<usize>> {
    if paint.query.is_empty() {
        return Vec::new();
    }
    if paint.use_regex {
        regex
            .map(|re| {
                re.find_iter(line)
                    .filter(|m| !m.is_empty())
                    .map(|m| m.range())
                    .collect()
            })
            .unwrap_or_default()
    } else if paint.case_sensitive {
        line.match_indices(paint.query.as_str())
            .map(|(i, m)| i..i + m.len())
            .collect()
    } else if let Some(re) = regex {
        re.find_iter(line).map(|m| m.range()).collect()
    } else {
        crate::search::find_literal_ci(line, &paint.query)
    }
}

/// A problem to underline: its range (bytes) and the color of its severity.
#[derive(Debug, Clone)]
pub struct DiagMark {
    /// What the app calls it (sent back when the pointer rests on it).
    pub id: usize,
    pub line: usize,
    pub col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub color: Color,
    /// A wavy line under it.
    pub wavy: bool,
    /// A plain line under it.
    pub straight: bool,
    /// A wash over its text, and how strong (0 to 1).
    pub wash: Option<f32>,
    /// Marked in the minimap too (not the spelling: there are too many
    /// misspelled words, in a program above all, for the rest to be seen).
    pub minimap: bool,
}

/// The problems of the file, drawn as underlines or washes (as each one
/// says) and as marks in the minimap.
#[derive(Debug, Clone, Default)]
pub struct DiagPaint {
    pub marks: Vec<DiagMark>,
}

/// How long the pointer rests on a problem before its card opens.
const DIAG_DELAY: std::time::Duration = std::time::Duration::from_millis(350);

type DiagHover<'a, Message> = Box<dyn Fn(Option<(usize, Point)>) -> Message + 'a>;

/// What hears that the pointer rests on a name: (line, byte column, where
/// its card goes), or nothing once it leaves.
type SymbolHover<'a, Message> = Box<dyn Fn(Option<(usize, usize, Point)>) -> Message + 'a>;

/// How long the pointer rests on a name before the card is asked for.
const SYMBOL_DELAY: std::time::Duration = std::time::Duration::from_millis(550);

/// A place of the text in the window: the bottom-left corner of its
/// character and the height of a row (`None` when out of view).
pub type Spot = Option<(Point, f32)>;

/// What hears where the list of completions and the help on parameters
/// hang in the window.
type AnchorHeard<'a, Message> = Box<dyn Fn(Spot, Spot) -> Message + 'a>;

/// Where the list of completions goes: the place of the text it is anchored
/// to, and what hears where that place is in the window (the bottom-left
/// corner of its character and the height of a row; `None` when it is
/// scrolled out of view).
pub struct CompletionHook<'a, Message> {
    /// Where the list hangs, (line, byte column); `None`: no list, its keys
    /// are the editor's.
    pub anchor: Option<(usize, usize)>,
    /// Where the help on the parameters of a call hangs.
    pub hint: Option<(usize, usize)>,
    /// The list's own area in the window: a click there leaves the focus in
    /// the editor.
    pub area: Option<Rectangle>,
    /// The app knows where the list is: when it does not (a list just
    /// opened), the position is told again even if it did not move.
    pub placed: bool,
    pub on_anchor: AnchorHeard<'a, Message>,
}

/// A multi-line text input.
#[allow(missing_debug_implementations)]
/// What the editor paints on the text besides the text itself.
#[derive(Debug, Clone, Copy, Default)]
pub struct ViewMarks {
    /// Vertical lines at each indent step, with their color.
    pub indent_guides: Option<Color>,
    /// Dots for the spaces and a line for the tabs, with their color.
    pub whitespace: Option<Color>,
    /// A box around the bracket at the cursor and its mate.
    pub bracket: Option<Color>,
    /// Columns in a tab.
    pub tab_width: usize,
}

pub struct CodeEditor<'a, Highlighter, Message, Theme = iced::Theme>
where
    Highlighter: text::Highlighter,
{
    /// Something else has the keyboard.
    keys_taken: bool,
    content: &'a Content,
    font: Option<Font>,
    text_size: Option<Pixels>,
    line_height: LineHeight,
    width: Length,
    height: Length,
    padding: Padding,
    gutter: Option<Gutter>,
    line_highlight: Option<LineHighlight>,
    search: Option<SearchPaint>,
    /// Column and color of a vertical page guide.
    guide: Option<(usize, Color)>,
    minimap: Option<Minimap>,
    caret_shape: CaretShape,
    blink: bool,
    bookmarks: Option<BookmarkPaint>,
    runs: Option<RunPaint>,
    on_run: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    changes: Option<ChangePaint>,
    annotations: Option<Annotations>,
    on_annotation: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    folding: Option<FoldPaint>,
    on_fold: Option<Box<dyn Fn(usize, Scope) -> Message + 'a>>,
    /// A click on the bar of a changed line.
    on_change_bar: Option<Box<dyn Fn(usize) -> Message + 'a>>,
    /// What the button that puts a change back says, and what a click
    /// elsewhere says (to close it).
    on_revert: Option<RevertHandlers<'a, Message>>,
    on_definition: Option<Box<dyn Fn() -> Message + 'a>>,
    diagnostics: Option<DiagPaint>,
    on_diagnostic: Option<DiagHover<'a, Message>>,
    on_symbol: Option<SymbolHover<'a, Message>>,
    /// The list of completions is open: its keys are left to it.
    completion: Option<CompletionHook<'a, Message>>,
    style: Style,
    marks: ViewMarks,
    /// Ctrl and the wheel: -1 or 1 for a smaller or larger text.
    on_zoom: Option<Box<dyn Fn(i32) -> Message + 'a>>,
    on_edit: Option<Box<dyn Fn(Action) -> Message + 'a>>,
    highlighter_settings: Highlighter::Settings,
    highlighter_format: fn(&Highlighter::Highlight, &Theme) -> highlighter::Format<Font>,
}

impl<'a, Message, Theme> CodeEditor<'a, highlighter::PlainText, Message, Theme> {
    pub fn new(content: &'a Content) -> Self {
        Self {
            keys_taken: KEYS_TAKEN.with(|k| k.get()),
            content,
            font: None,
            text_size: None,
            line_height: LineHeight::default(),
            width: Length::Fill,
            height: Length::Shrink,
            padding: Padding::new(5.0),
            gutter: None,
            line_highlight: None,
            search: None,
            guide: None,
            minimap: None,
            caret_shape: CaretShape::Bar,
            blink: false,
            bookmarks: None,
            runs: None,
            on_run: None,
            changes: None,
            annotations: None,
            on_annotation: None,
            folding: None,
            on_fold: None,
            on_change_bar: None,
            on_revert: None,
            on_definition: None,
            diagnostics: None,
            on_diagnostic: None,
            on_symbol: None,
            completion: None,
            style: Style {
                background: Background::Color(Color::TRANSPARENT),
                border: Border::default(),
                value: Color::BLACK,
                selection: Color::BLACK,
            },
            marks: ViewMarks::default(),
            on_zoom: None,
            on_edit: None,
            highlighter_settings: (),
            highlighter_format: |_highlight, _theme| highlighter::Format::default(),
        }
    }
}

impl<'a, Highlighter, Message, Theme> CodeEditor<'a, Highlighter, Message, Theme>
where
    Highlighter: text::Highlighter,
{
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets the message produced when an action is performed; without it the
    /// editor is disabled.
    pub fn on_action(mut self, on_edit: impl Fn(Action) -> Message + 'a) -> Self {
        self.on_edit = Some(Box::new(on_edit));
        self
    }

    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.text_size = Some(size.into());
        self
    }

    /// Shows line numbers, aligned with the text however it wraps or scrolls.
    pub fn gutter(mut self, gutter: Gutter) -> Self {
        self.gutter = Some(gutter);
        self
    }

    /// Bars for the lines that changed since the last commit.
    pub fn changes(mut self, changes: ChangePaint) -> Self {
        self.changes = Some(changes);
        self
    }

    /// A blame column left of the line numbers; a click on a line of it
    /// sends `on_click(line)`.
    pub fn annotations(
        mut self,
        annotations: Annotations,
        on_click: impl Fn(usize) -> Message + 'a,
    ) -> Self {
        self.annotations = Some(annotations);
        self.on_annotation = Some(Box::new(on_click));
        self
    }

    pub fn font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    pub fn line_height(mut self, line_height: LineHeight) -> Self {
        self.line_height = line_height;
        self
    }

    /// Washes the cursor's line.
    pub fn line_highlight(mut self, highlight: LineHighlight) -> Self {
        self.line_highlight = Some(highlight);
        self
    }

    /// Paints search matches behind the text.
    pub fn search(mut self, paint: SearchPaint) -> Self {
        self.search = Some(paint);
        self
    }

    /// Draws a vertical guide after `column` characters (monospace fonts).
    pub fn page_guide(mut self, column: usize, color: Color) -> Self {
        self.guide = Some((column, color));
        self
    }

    /// Shows a miniature of the whole file on the right; dragging in it
    /// scrolls the text.
    /// The shape of the caret, and whether it blinks.
    pub fn caret(mut self, shape: CaretShape, blink: bool) -> Self {
        self.caret_shape = shape;
        self.blink = blink;
        self
    }

    pub fn minimap(mut self, minimap: Minimap) -> Self {
        self.minimap = Some(minimap);
        self
    }

    /// Marks lines (see [`BookmarkPaint`]).
    pub fn bookmarks(mut self, bookmarks: BookmarkPaint) -> Self {
        self.bookmarks = Some(bookmarks);
        self
    }

    /// Puts run marks on lines (see [`RunPaint`]); `on_run` hears about a
    /// click on one.
    pub fn runs(mut self, runs: RunPaint, on_run: impl Fn(usize) -> Message + 'a) -> Self {
        self.runs = Some(runs);
        self.on_run = Some(Box::new(on_run));
        self
    }

    /// Underlines problems; `on_hover` hears of the one the pointer rests on
    /// (and where its card goes, in the window), and when it leaves.
    pub fn diagnostics(
        mut self,
        paint: DiagPaint,
        on_hover: impl Fn(Option<(usize, Point)>) -> Message + 'a,
    ) -> Self {
        self.diagnostics = Some(paint);
        self.on_diagnostic = Some(Box::new(on_hover));
        self
    }

    /// The list of completions is open: the arrows, Page Up/Down, Enter, Tab
    /// and Escape are its own (the editor leaves them), and the place it is
    /// anchored to is followed in the window.
    pub fn completion(mut self, hook: CompletionHook<'a, Message>) -> Self {
        self.completion = Some(hook);
        self
    }

    /// Ctrl/Cmd+click on a name: the cursor is put there, then `on_definition`
    /// hears about it.
    pub fn on_definition(mut self, on_definition: impl Fn() -> Message + 'a) -> Self {
        self.on_definition = Some(Box::new(on_definition));
        self
    }

    /// Clicking the bar of a changed line, and the button that then puts the
    /// change back (`close` is what a click anywhere else says).
    pub fn revertible(
        mut self,
        on_bar: impl Fn(usize) -> Message + 'a,
        revert: impl Fn() -> Message + 'a,
        close: impl Fn() -> Message + 'a,
    ) -> Self {
        self.on_change_bar = Some(Box::new(on_bar));
        self.on_revert = Some((Box::new(revert), Box::new(close)));
        self
    }

    /// Lets blocks fold (see [`FoldPaint`]); `on_fold` hears about a click on
    /// a chevron, with how far it reaches.
    pub fn folding(
        mut self,
        paint: FoldPaint,
        on_fold: impl Fn(usize, Scope) -> Message + 'a,
    ) -> Self {
        self.folding = Some(paint);
        self.on_fold = Some(Box::new(on_fold));
        self
    }

    pub fn highlight<H: text::Highlighter>(
        self,
        settings: H::Settings,
        to_format: fn(&H::Highlight, &Theme) -> highlighter::Format<Font>,
    ) -> CodeEditor<'a, H, Message, Theme> {
        CodeEditor {
            keys_taken: self.keys_taken,
            content: self.content,
            font: self.font,
            text_size: self.text_size,
            line_height: self.line_height,
            width: self.width,
            height: self.height,
            padding: self.padding,
            gutter: self.gutter,
            line_highlight: self.line_highlight,
            search: self.search,
            guide: self.guide,
            minimap: self.minimap,
            caret_shape: self.caret_shape,
            blink: self.blink,
            bookmarks: self.bookmarks,
            runs: self.runs,
            on_run: self.on_run,
            changes: self.changes,
            annotations: self.annotations,
            on_annotation: self.on_annotation,
            folding: self.folding,
            on_fold: self.on_fold,
            on_change_bar: self.on_change_bar,
            on_revert: self.on_revert,
            on_definition: self.on_definition,
            diagnostics: self.diagnostics,
            on_diagnostic: self.on_diagnostic,
            on_symbol: self.on_symbol,
            completion: self.completion,
            style: self.style,
            marks: self.marks,
            on_zoom: self.on_zoom,
            on_edit: self.on_edit,
            highlighter_settings: settings,
            highlighter_format: to_format,
        }
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Told when the pointer rests on a name, and when it leaves.
    pub fn on_symbol_hover(
        mut self,
        on_symbol: impl Fn(Option<(usize, usize, Point)>) -> Message + 'a,
    ) -> Self {
        self.on_symbol = Some(Box::new(on_symbol));
        self
    }

    pub fn marks(mut self, marks: ViewMarks) -> Self {
        self.marks = marks;
        self
    }

    pub fn on_zoom(mut self, on_zoom: impl Fn(i32) -> Message + 'a) -> Self {
        self.on_zoom = Some(Box::new(on_zoom));
        self
    }

    /// How many rows to scroll so that the line at `y` (from the minimap's
    /// top) ends up in the middle of the screen.
    fn minimap_scroll(&self, y: f32, height: f32) -> Option<i32> {
        let internal = self.content.0.borrow();
        let buffer = internal.editor.buffer();
        let lines = buffer.lines.len();
        let (first, last) =
            buffer
                .layout_runs()
                .fold(None, |range: Option<(usize, usize)>, run| {
                    Some(match range {
                        Some((a, b)) => (a.min(run.line_i), b.max(run.line_i)),
                        None => (run.line_i, run.line_i),
                    })
                })?;
        let wanted = minimap_line_at(y, minimap_scale(lines, height), lines);
        let target = wanted.saturating_sub((last - first).div_ceil(2));
        // Rows, not lines: a wrapped line takes several (1 if not laid out yet).
        let rows = |from: usize, to: usize| -> i32 {
            buffer.lines[from..to]
                .iter()
                .map(|l| l.layout_opt().as_ref().map_or(1, |v| v.len().max(1)) as i32)
                .sum()
        };
        let delta = if target >= first {
            rows(first, target)
        } else {
            -rows(target, first)
        };
        (delta != 0).then_some(delta)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_minimap(
        &self,
        renderer: &mut iced::Renderer,
        editor: &Editor,
        version: (u64, u64),
        kept: (usize, usize),
        cache: &RefCell<MinimapCache>,
        rect: Rectangle,
        minimap: Minimap,
        regex: Option<&regex::Regex>,
    ) {
        let buffer = editor.buffer();
        let lines = buffer.lines.len();
        let mut cache = cache.borrow_mut();
        if cache.key != Some(version) {
            // Only the lines the edits touched, when they are known.
            let old = std::mem::take(&mut cache.spans);
            let (head, tail) = kept;
            let same = cache.key.is_some_and(|k| k.0 == version.0)
                && head.saturating_add(tail) <= old.len().min(lines);
            cache.spans = (0..lines)
                .map(|i| {
                    if same && i < head {
                        old[i]
                    } else if same && i >= lines - tail {
                        old[old.len() - (lines - i)]
                    } else {
                        minimap_span(buffer.lines[i].text())
                    }
                })
                .collect();
            cache.key = Some(version);
        }
        let scale = minimap_scale(lines, rect.height);
        let top = rect.y + MINIMAP_INSET;
        let quad = |renderer: &mut iced::Renderer, x, y, width, height, color| {
            let bounds = Rectangle {
                x,
                y,
                width,
                height,
            };
            if let Some(bounds) = rect.intersection(&bounds) {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        ..renderer::Quad::default()
                    },
                    color,
                );
            }
        };

        // The part of the file on screen.
        let range = buffer
            .layout_runs()
            .fold(None, |range: Option<(usize, usize)>, run| {
                Some(match range {
                    Some((a, b)) => (a.min(run.line_i), b.max(run.line_i)),
                    None => (run.line_i, run.line_i),
                })
            });
        if let Some((first, last)) = range {
            let band = Rectangle {
                x: rect.x + 0.5,
                y: top + first as f32 * scale,
                width: rect.width - 1.0,
                height: ((last - first + 1) as f32 * scale).max(6.0),
            };
            if let Some(bounds) = rect.intersection(&band) {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds,
                        border: iced::Border {
                            color: minimap.viewport_border,
                            width: 1.0,
                            radius: 0.0.into(),
                        },
                        ..renderer::Quad::default()
                    },
                    minimap.viewport,
                );
            }
        }

        // The lines: one bar each, or one per pixel row when they don't fit
        // (the longest of the lines that share it).
        let group = (1.0 / scale).ceil().max(1.0) as usize;
        let step = group as f32 * scale;
        let max_width = rect.width - 12.0;
        for (row, first) in (0..lines).step_by(group).enumerate() {
            let span = cache.spans[first..(first + group).min(lines)]
                .iter()
                .flatten()
                .copied()
                .fold(None, |acc: Option<(usize, usize)>, (start, len)| {
                    Some(match acc {
                        Some((s, end)) => (s.min(start), end.max(start + len)),
                        None => (start, start + len),
                    })
                });
            let Some((start, end)) = span else { continue };
            let x = start as f32 * MINIMAP_CHAR;
            if x >= max_width {
                continue;
            }
            quad(
                renderer,
                rect.x + 6.0 + x,
                top + row as f32 * step,
                ((end - start) as f32 * MINIMAP_CHAR).clamp(1.5, max_width - x),
                (step * 0.7).max(1.0),
                minimap.bar,
            );
        }

        // Changed lines: a band across the minimap (under the bookmarks'
        // lines), and a tick on the right edge below.
        if let Some(changes) = &self.changes {
            for (lines_of, color) in [
                (&changes.added, changes.added_color),
                (&changes.modified, changes.modified_color),
                (&changes.deleted, changes.deleted_color),
            ] {
                for &line in lines_of.iter().filter(|l| **l <= lines) {
                    quad(
                        renderer,
                        rect.x,
                        top + line as f32 * scale,
                        rect.width,
                        scale.max(2.0),
                        Color {
                            a: color.a * 0.32,
                            ..color
                        },
                    );
                }
            }
        }

        // Bookmarks: a line across the minimap, and a tick on the left edge.
        if let Some(marks) = &self.bookmarks {
            for &line in marks.lines.iter().filter(|l| **l < lines) {
                let y = top + line as f32 * scale;
                quad(
                    renderer,
                    rect.x,
                    y + (scale.max(3.0) - 2.0) / 2.0,
                    rect.width,
                    2.0,
                    Color {
                        a: marks.color.a * 0.8,
                        ..marks.color
                    },
                );
                quad(
                    renderer,
                    rect.x,
                    top + line as f32 * scale,
                    5.0,
                    scale.max(3.0),
                    marks.color,
                );
            }
        }

        // Problems: a band across, and a tick near the right edge.
        if let Some(paint) = &self.diagnostics {
            for mark in paint.marks.iter().filter(|m| m.minimap) {
                if mark.line >= lines {
                    continue;
                }
                let y = top + mark.line as f32 * scale;
                quad(
                    renderer,
                    rect.x,
                    y,
                    rect.width,
                    scale.max(2.0),
                    Color {
                        a: mark.color.a * 0.3,
                        ..mark.color
                    },
                );
                quad(
                    renderer,
                    rect.x + rect.width - 9.0,
                    y,
                    4.0,
                    scale.max(2.0),
                    mark.color,
                );
            }
        }

        // Changed lines: a thin tick on the right edge.
        if let Some(changes) = &self.changes {
            for (lines_of, color) in [
                (&changes.added, changes.added_color),
                (&changes.modified, changes.modified_color),
                (&changes.deleted, changes.deleted_color),
            ] {
                for &line in lines_of.iter().filter(|l| **l <= lines) {
                    quad(
                        renderer,
                        rect.x + rect.width - 3.0,
                        top + line as f32 * scale,
                        3.0,
                        scale.max(2.0),
                        color,
                    );
                }
            }
        }

        // Search matches: a tick on the right edge.
        if let Some(paint) = self
            .search
            .as_ref()
            .filter(|_| lines <= MINIMAP_MAX_MARKED_LINES)
        {
            let search_key = (
                version.0,
                version.1,
                paint.query.clone(),
                paint.case_sensitive,
                paint.use_regex,
            );
            if cache.search_key.as_ref() != Some(&search_key) {
                cache.marked = buffer
                    .lines
                    .iter()
                    .enumerate()
                    .filter(|(_, line)| !line_matches(line.text(), paint, regex).is_empty())
                    .map(|(i, _)| i)
                    .collect();
                cache.search_key = Some(search_key);
            }
            for &i in &cache.marked {
                quad(
                    renderer,
                    rect.x + rect.width - 4.0,
                    top + i as f32 * scale,
                    4.0,
                    scale.max(2.0),
                    minimap.marker,
                );
            }
        }
    }

    fn size_px(&self, renderer: &iced::Renderer) -> f32 {
        self.text_size.unwrap_or_else(|| renderer.default_size()).0
    }

    /// The foldable line whose chevron is under `at` (relative to the
    /// widget).
    /// The line drawn at height `y` (from the widget's top).
    /// Where the bar of the changed lines is, from the editor's left edge.
    fn change_bar_x(&self, size: f32, lines: usize) -> f32 {
        let extra = if self.annotations.is_some() {
            ANNOTATION_WIDTH
        } else {
            0.0
        };
        self.padding.left + gutter_width(size, lines) + extra + 1.0
    }

    /// The button that puts a change back, under its line (from the top
    /// left of the editor).
    fn revert_rect(&self, padding: Padding, renderer: &iced::Renderer) -> Option<Rectangle> {
        let internal = self.content.0.borrow();
        self.revert_rect_in(&internal.editor, padding, self.size_px(renderer))
    }

    /// The same, when the editor is already borrowed (drawing).
    fn revert_rect_in(&self, editor: &Editor, padding: Padding, size: f32) -> Option<Rectangle> {
        let line = self.changes.as_ref()?.revert?;
        let row = self.line_height.to_absolute(Pixels(size)).0;
        let top = editor
            .buffer()
            .layout_runs()
            .find(|run| run.line_i == line && run.line_height > 0.0)?
            .line_top;
        Some(Rectangle {
            x: padding.left,
            y: padding.top + top + row + 2.0,
            width: REVERT_W,
            height: REVERT_H,
        })
    }

    /// The line whose blame column the pointer is in.
    fn note_line_at(
        &self,
        at: Point,
        padding: Padding,
        renderer: &iced::Renderer,
    ) -> Option<usize> {
        self.annotations.as_ref()?;
        let from = self.padding.left;
        if at.x < from || at.x >= from + ANNOTATION_WIDTH - 6.0 {
            return None;
        }
        self.line_at_any_row(at.y, padding, renderer)
    }

    /// The line whose run mark is under `at` (relative to the widget).
    fn run_line_at(&self, at: Point, padding: Padding, renderer: &iced::Renderer) -> Option<usize> {
        let runs = self.runs.as_ref()?;
        self.gutter?;
        let extra = if self.annotations.is_some() {
            ANNOTATION_WIDTH
        } else {
            0.0
        };
        let from = self.padding.left + extra;
        if at.x < from || at.x >= from + RUN_WIDTH {
            return None;
        }
        self.line_at_y(at.y, padding, renderer)
            .filter(|l| runs.lines.binary_search(l).is_ok())
    }

    /// The problem under the pointer (at a point of the widget).
    fn diag_at(&self, at: Point, padding: Padding) -> Option<usize> {
        let paint = self.diagnostics.as_ref()?;
        let internal = self.content.0.borrow();
        let cursor = internal
            .editor
            .buffer()
            .hit(at.x - padding.left, at.y - padding.top)?;
        paint
            .marks
            .iter()
            .filter(|m| {
                let at = (cursor.line, cursor.index);
                let end = if (m.end_line, m.end_col) == (m.line, m.col) {
                    // An empty range stands for the character after it.
                    (m.end_line, m.end_col + 1)
                } else {
                    (m.end_line, m.end_col)
                };
                at >= (m.line, m.col) && at < end
            })
            // The most serious one when several overlap: the first listed.
            .map(|m| m.id)
            .next()
    }

    /// The word under a point of the widget: (line, byte where it starts).
    fn word_at(&self, at: Point, padding: Padding) -> Option<(usize, usize)> {
        let internal = self.content.0.borrow();
        let cursor = internal
            .editor
            .buffer()
            .hit(at.x - padding.left, at.y - padding.top)?;
        let line = internal.editor.line(cursor.line)?;
        let text = line.text;
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let index = cursor.index.min(text.len());
        if !text.get(index..)?.chars().next().is_some_and(word) {
            return None;
        }
        let start = text[..index]
            .char_indices()
            .rev()
            .take_while(|(_, c)| word(*c))
            .last()
            .map_or(index, |(i, _)| i);
        Some((cursor.line, start))
    }

    /// Where the card of the name at (`line`, `col`) goes: under it.
    fn symbol_card_point(
        &self,
        line: usize,
        col: usize,
        bounds: Rectangle,
        padding: Padding,
        renderer: &iced::Renderer,
    ) -> Option<Point> {
        let internal = self.content.0.borrow();
        let row = self
            .line_height
            .to_absolute(Pixels(self.size_px(renderer)))
            .0;
        let run = internal
            .editor
            .buffer()
            .layout_runs()
            .find(|run| run.line_i == line && run.line_height > 0.0)?;
        let (x, _) = run.highlight(
            Cursor_::new(line, col.min(run.text.len())),
            Cursor_::new(line, (col + 1).min(run.text.len())),
        )?;
        Some(Point::new(
            bounds.x + padding.left + x,
            bounds.y + padding.top + run.line_top + row + 2.0,
        ))
    }

    /// Where (line, byte `col`) is in the window: the bottom-left corner of
    /// its character, and the height of a row; `None` out of view.
    fn anchor_point(
        &self,
        (line, col): (usize, usize),
        bounds: Rectangle,
        padding: Padding,
        renderer: &iced::Renderer,
    ) -> Option<(Point, f32)> {
        let internal = self.content.0.borrow();
        let row = self
            .line_height
            .to_absolute(Pixels(self.size_px(renderer)))
            .0;
        internal
            .editor
            .buffer()
            .layout_runs()
            .filter(|run| run.line_i == line && run.line_height > 0.0)
            .find_map(|run| {
                let col = col.min(run.text.len());
                let x = run
                    .highlight(Cursor_::new(line, col), Cursor_::new(line, col))
                    .map(|(x, _)| x)
                    .or_else(|| {
                        // A cursor with no width has no box: the left edge of
                        // the letter it is before (a word at the start of the
                        // line, whose anchor is column 0).
                        run.glyphs.iter().find(|g| g.start >= col).map(|g| g.x)
                    })
                    .or_else(|| {
                        // An empty stretch has no box: the end of the run.
                        let end = run.glyphs.last()?;
                        (end.end <= col).then_some(end.x + end.w)
                    })
                    .or_else(|| run.glyphs.is_empty().then_some(0.0))?;
                let y = run.line_top + row;
                (y > 0.0 && y <= bounds.height - padding.top).then(|| {
                    (
                        Point::new(bounds.x + padding.left + x, bounds.y + padding.top + y),
                        row,
                    )
                })
            })
    }

    /// Where the card of a problem goes: under where it starts.
    fn diag_card_point(
        &self,
        id: usize,
        bounds: Rectangle,
        padding: Padding,
        renderer: &iced::Renderer,
    ) -> Option<Point> {
        let mark = self
            .diagnostics
            .as_ref()?
            .marks
            .iter()
            .find(|m| m.id == id)?;
        let internal = self.content.0.borrow();
        let row = self
            .line_height
            .to_absolute(Pixels(self.size_px(renderer)))
            .0;
        let run = internal
            .editor
            .buffer()
            .layout_runs()
            .find(|run| run.line_i == mark.line && run.line_height > 0.0)?;
        let (x, _) = run.highlight(
            Cursor_::new(mark.line, mark.col.min(run.text.len())),
            Cursor_::new(mark.line, (mark.col + 1).min(run.text.len())),
        )?;
        Some(Point::new(
            bounds.x + padding.left + x,
            bounds.y + padding.top + run.line_top + row + 2.0,
        ))
    }

    /// The cursor for something under the pointer in the gutter: a hand over
    /// what a click does (a chevron, a bar of changes, a bookmark, a blame
    /// line, the button that puts a change back), the plain arrow elsewhere.
    fn gutter_interaction(
        &self,
        at: Point,
        padding: Padding,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let size = self.size_px(renderer);
        let extra = if self.annotations.is_some() {
            ANNOTATION_WIDTH
        } else {
            0.0
        };
        let line = self.line_at_any_row(at.y, padding, renderer);
        let over = |from: f32, to: f32| at.x >= from && at.x < to;
        let hand = self.chevron_line_at(at, padding, renderer).is_some()
            || self.run_line_at(at, padding, renderer).is_some()
            || self.note_line_at(at, padding, renderer).is_some()
            || self
                .revert_rect(padding, renderer)
                .is_some_and(|r| r.contains(at))
            || line.is_some_and(|l| {
                let bar = self.change_bar_x(size, self.content.line_count());
                let changed = self.changes.as_ref().is_some_and(|c| {
                    c.added.binary_search(&l).is_ok()
                        || c.modified.binary_search(&l).is_ok()
                        || c.deleted.binary_search(&l).is_ok()
                });
                let marked = self
                    .bookmarks
                    .as_ref()
                    .is_some_and(|b| b.lines.binary_search(&l).is_ok());
                (changed && over(bar - 0.5, bar + 4.5))
                    || (marked && over(self.padding.left + extra, self.padding.left + extra + 16.0))
            });
        if hand {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::Idle
        }
    }

    /// The line of the buffer shown at height `y`, on any of the rows a
    /// wrapped line takes.
    fn line_at_any_row(
        &self,
        y: f32,
        padding: Padding,
        renderer: &iced::Renderer,
    ) -> Option<usize> {
        let internal = self.content.0.borrow();
        let row = self
            .line_height
            .to_absolute(Pixels(self.size_px(renderer)))
            .0;
        internal
            .editor
            .buffer()
            .layout_runs()
            .find(|run| {
                let top = padding.top + run.line_top;
                run.line_height > 0.0 && y >= top && y < top + row
            })
            .map(|run| run.line_i)
    }

    fn line_at_y(&self, y: f32, padding: Padding, renderer: &iced::Renderer) -> Option<usize> {
        let internal = self.content.0.borrow();
        let size = self.size_px(renderer);
        let row = self.line_height.to_absolute(Pixels(size)).0;
        let mut previous = None;
        for run in internal.editor.buffer().layout_runs() {
            let first = previous != Some(run.line_i);
            previous = Some(run.line_i);
            let top = padding.top + run.line_top;
            if first && run.line_height > 0.0 && y >= top && y < top + row {
                return Some(run.line_i);
            }
        }
        None
    }

    fn chevron_line_at(
        &self,
        at: Point,
        padding: Padding,
        renderer: &iced::Renderer,
    ) -> Option<usize> {
        self.folding.as_ref()?;
        let right = padding.left - GUTTER_GAP;
        if at.x < right - CHEVRON_WIDTH || at.x > right {
            return None;
        }
        let internal = self.content.0.borrow();
        let size = self.size_px(renderer);
        let row = self.line_height.to_absolute(Pixels(size)).0;
        let mut previous = None;
        for run in internal.editor.buffer().layout_runs() {
            let first = previous != Some(run.line_i);
            previous = Some(run.line_i);
            let top = padding.top + run.line_top;
            if first
                && run.line_height > 0.0
                && at.y >= top
                && at.y < top + row
                && internal.regions.at(run.line_i).is_some()
            {
                return Some(run.line_i);
            }
        }
        None
    }

    /// The padding around the text proper: the user's padding plus the gutter.
    fn text_padding(&self, renderer: &iced::Renderer, lines: usize) -> Padding {
        let origin = text_origin(
            self.size_px(renderer),
            lines,
            self.gutter.is_some(),
            self.annotations.is_some(),
            self.padding,
        );
        Padding {
            left: origin.x,
            right: self.padding.right
                + if self.minimap.is_some() {
                    MINIMAP_WIDTH
                } else {
                    0.0
                },
            ..self.padding
        }
    }
}

thread_local! {
    /// Set while the keys are a terminal's (see [`set_keys_taken`]).
    static KEYS_TAKEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Says, before the editors of a window are made, that something else has
/// the keyboard without having been clicked: they let it go.
pub fn set_keys_taken(taken: bool) {
    KEYS_TAKEN.with(|k| k.set(taken));
}

/// The content of a [`CodeEditor`].
pub struct Content(RefCell<Internal>);

/// Identifies a freshly created [`Content`], so the widget can tell that the
/// text it shows was swapped for another one.
static NEXT_CONTENT_ID: AtomicU64 = AtomicU64::new(1);

struct Internal {
    id: u64,
    /// Topmost line edited since the widget last told its highlighter.
    changed_from: Option<usize>,
    /// What the edits since the minimap was last drawn left alone: the lines
    /// before the first (`.0`) and after the last (`.1`) one they touched;
    /// `usize::MAX` for none.
    minimap_kept: std::cell::Cell<(usize, usize)>,
    editor: Editor,
    is_dirty: bool,
    /// Bumped by every edit, to know when cached per-line data is stale.
    revision: u64,
    wrapping: text::Wrapping,
    folds: Folds,
    regions: Arc<Regions>,
    /// (revision, kind) the regions were found for.
    regions_key: Option<(u64, Kind)>,
    /// When the blocks were last worked out.
    regions_at: Option<std::time::Instant>,
    /// The cursor must not stay in folded lines: set by an edit or a jump,
    /// acted on once the regions are up to date.
    reveal_cursor: bool,
    /// The other cursors of a multi-cursor edit, valid while `revision` is
    /// still `extras_revision` (any other edit makes them stale).
    extras: Vec<Caret>,
    extras_revision: u64,
    humps: Humps,
}

/// Where a word stops at its changes of case and its `_` too (CamelHumps).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Humps {
    /// For a double click.
    pub double_click: bool,
    /// For the moves and selections by word at the keyboard.
    pub keyboard: bool,
}

/// A cursor and, if it selects, where the selection started: (line, byte).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caret {
    pub position: (usize, usize),
    pub anchor: Option<(usize, usize)>,
}

/// The carets without the ones that overlap: two selections that share text
/// (or two cursors on the same spot) become one, the first keeping its place
/// (and so its direction). Selections that only touch stay apart.
fn merge_carets(carets: Vec<Caret>) -> Vec<Caret> {
    let mut kept: Vec<Caret> = Vec::with_capacity(carets.len());
    for caret in carets {
        let (s2, e2) = caret.span();
        let hit = kept.iter().position(|k| {
            let (s1, e1) = k.span();
            (s1 < e2 && s2 < e1) || (s1 == s2 && e1 == e2)
        });
        let Some(i) = hit else {
            kept.push(caret);
            continue;
        };
        let (s1, e1) = kept[i].span();
        let (start, end) = (s1.min(s2), e1.max(e2));
        let backwards = kept[i].anchor.is_some_and(|a| a > kept[i].position);
        kept[i] = if start == end {
            Caret {
                position: start,
                anchor: None,
            }
        } else if backwards {
            Caret {
                position: start,
                anchor: Some(end),
            }
        } else {
            Caret {
                position: end,
                anchor: Some(start),
            }
        };
    }
    // A merge can make the result touch-overlap another kept caret.
    if kept.len() > 1 {
        let n = kept.len();
        let again = (0..n).any(|i| {
            (i + 1..n).any(|j| {
                let (s1, e1) = kept[i].span();
                let (s2, e2) = kept[j].span();
                (s1 < e2 && s2 < e1) || (s1 == s2 && e1 == e2)
            })
        });
        if again {
            return merge_carets(kept);
        }
    }
    kept
}

impl Caret {
    /// The ends of what it selects, in order (both at the cursor if nothing).
    pub fn span(&self) -> ((usize, usize), (usize, usize)) {
        match self.anchor {
            Some(a) if a < self.position => (a, self.position),
            Some(a) => (self.position, a),
            None => (self.position, self.position),
        }
    }
}

impl Internal {
    /// Puts the cursor (and the selection) where `caret` says.
    fn set_caret(&mut self, caret: Caret) {
        // `move_to` only ever sets a selection, never clears one.
        if self.editor.cursor().selection.is_some() {
            self.editor.perform(Action::Move(Motion::Left));
        }
        // Stale positions (another cursor's edit moved the text) must never
        // reach the editor: it would split a line out of bounds.
        let at = |(line, column): (usize, usize)| {
            let line = line.min(self.editor.line_count().saturating_sub(1));
            let mut column = self
                .editor
                .line(line)
                .map_or(0, |l| column.min(l.text.len()));
            if let Some(l) = self.editor.line(line) {
                while !l.text.is_char_boundary(column) {
                    column -= 1;
                }
            }
            Position { line, column }
        };
        self.editor.move_to(Cursor {
            position: at(caret.position),
            selection: caret.anchor.map(at),
        });
        self.is_dirty = true;
    }

    /// Selects the word at the cursor (a double click). The library's own
    /// takes two words when the cursor is at an end of one.
    fn select_word(&mut self, humps: bool) {
        let at = self.editor.cursor().position;
        let Some((from, to)) = self
            .editor
            .line(at.line)
            .and_then(|line| word_bounds(&line.text, at.column, humps))
        else {
            return;
        };
        let place = |column| Position {
            line: at.line,
            column,
        };
        self.editor.move_to(Cursor {
            position: place(to),
            selection: Some(place(from)),
        });
    }

    /// A move or a selection by word that stops at the parts of the words.
    /// `false` when it is the library's to do: another action, the end of a
    /// line, or a line where there are no parts to stop at.
    /// Home, as in the IDEs: to the first character of the line that is not
    /// a blank, and from there to its start. On the other rows of a wrapped
    /// line it goes to the start of the row.
    fn smart_home(&mut self, action: Action) {
        let from = self.editor.cursor().position;
        self.editor.perform(action);
        let after = self.editor.cursor();
        if after.position.column != 0 {
            return;
        }
        let line = after.position.line;
        let indent = self.editor.line(line).map_or(0, |l| {
            let blanks = l.text.len() - l.text.trim_start().len();
            // A line of blanks only has no such character.
            if blanks == l.text.len() {
                0
            } else {
                blanks
            }
        });
        if indent == 0 || (from.line == line && from.column == indent) {
            return;
        }
        let position = Position {
            line,
            column: indent,
        };
        let selection = after.selection.filter(|anchor| *anchor != position);
        // `move_to` only ever sets a selection: one that comes back to its
        // start is dropped first.
        if selection.is_none() && after.selection.is_some() {
            self.editor.perform(Action::Move(Motion::Left));
        }
        self.editor.move_to(Cursor {
            position,
            selection,
        });
    }

    fn step_by_part(&mut self, action: &Action) -> bool {
        let (motion, selects) = match action {
            Action::Move(motion) => (*motion, false),
            Action::Select(motion) => (*motion, true),
            _ => return false,
        };
        let forward = match motion {
            Motion::WordRight => true,
            Motion::WordLeft => false,
            _ => return false,
        };
        let from = self.main_caret();
        // A move leaves a selection by one of its ends, as without parts.
        if !selects && from.anchor.is_some() {
            return false;
        }
        let (line, column) = from.position;
        let Some(to) = self
            .editor
            .line(line)
            .and_then(|l| part_step(&l.text, column, forward))
        else {
            return false;
        };
        let position = (line, to);
        let anchor = selects
            .then(|| from.anchor.unwrap_or(from.position))
            .filter(|&anchor| anchor != position);
        self.set_caret(Caret { position, anchor });
        true
    }

    /// Lines picked (a triple click) become an ordinary selection, from one
    /// end to the other: as the editor keeps them, both ends read as the
    /// place clicked, and the selection as empty (Cut and Copy greyed in
    /// the menus).
    fn spell_out_selection(&mut self) {
        let Some(picked) = self.editor.copy().filter(|t| !t.is_empty()) else {
            return;
        };
        // A move to the right leaves the cursor at the end of a selection.
        self.editor.perform(Action::Move(Motion::Right));
        let end = self.editor.cursor().position;
        let above = picked.matches('\n').count();
        let first = picked.split('\n').next().map_or(0, str::len);
        let start = if above == 0 {
            Position {
                line: end.line,
                column: end.column - first,
            }
        } else {
            let line = end.line - above;
            let length = self.editor.line(line).map_or(0, |l| l.text.len());
            Position {
                line,
                column: length - first,
            }
        };
        self.editor.move_to(Cursor {
            position: end,
            selection: Some(start),
        });
    }

    fn main_caret(&self) -> Caret {
        let c = self.editor.cursor();
        Caret {
            position: (c.position.line, c.position.column),
            anchor: c.selection.map(|s| (s.line, s.column)),
        }
    }

    /// Brings the blocks up to date with the text, drops the folds that lost
    /// their block, and tells the editor which lines are folded away.
    fn refresh_folds(&mut self, kind: Kind) {
        // A big file is not scanned again at every keystroke: while nothing
        // is folded, the blocks (only marks in the margin then) wait a moment.
        let big = self.editor.line_count() > 5_000;
        let recent = self
            .regions_at
            .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(300));
        let waits = big
            && recent
            && self.folds.is_empty()
            && self.regions_key.is_some_and(|(_, k)| k == kind);
        if self.regions_key != Some((self.revision, kind)) && !waits {
            self.regions_at = Some(std::time::Instant::now());
            let count = self.editor.line_count();
            self.regions = Arc::new(if count > folding::MAX_LINES {
                Regions::default()
            } else {
                let editor = &self.editor;
                Regions::find(
                    (0..count)
                        .filter_map(|i| editor.line(i))
                        .map(|line| line.text),
                    kind,
                )
            });
            self.regions_key = Some((self.revision, kind));
            self.folds.prune(&self.regions);
        }
        if std::mem::take(&mut self.reveal_cursor) {
            let line = self.editor.cursor().position.line;
            let _ = self.folds.reveal(&self.regions, line);
        }
        self.editor
            .set_hidden_lines(self.folds.hidden(&self.regions));
    }

    /// If the cursor is in folded lines, moves it out: below them when it
    /// was moving down from `from`, else to the header.
    fn step_out_of_folds(&mut self, from: usize) {
        if self.folds.is_empty() {
            return;
        }
        let cursor = self.editor.cursor();
        let line = cursor.position.line;
        let hidden = self.folds.hidden(&self.regions);
        let Some(range) = hidden.iter().find(|r| r.contains(&line)) else {
            return;
        };
        let target = if line >= from {
            range.end
        } else {
            range.start - 1
        };
        let Some(text) = self.editor.line(target) else {
            return;
        };
        let mut column = cursor.position.column.min(text.text.len());
        while !text.text.is_char_boundary(column) {
            column -= 1;
        }
        drop(text);
        // `move_to` only ever sets a selection, never clears one; here the
        // selection (if any) is meant to stay.
        self.editor.move_to(Cursor {
            position: Position {
                line: target,
                column,
            },
            selection: cursor.selection,
        });
    }
}

/// Ordered (line, byte) ends of a selection.
pub type SelectionRange = ((usize, usize), (usize, usize));

impl Content {
    pub fn new() -> Self {
        Self::with_text("")
    }

    pub fn with_text(text: &str) -> Self {
        // The buffer keeps one line per `\n`, so a final newline would show
        // as an extra empty line; the app writes one back when it saves.
        let text = text.strip_suffix('\n').unwrap_or(text);
        Self(RefCell::new(Internal {
            id: NEXT_CONTENT_ID.fetch_add(1, Ordering::Relaxed),
            changed_from: None,
            minimap_kept: std::cell::Cell::new((usize::MAX, usize::MAX)),
            editor: Editor::with_text(text),
            is_dirty: true,
            revision: 0,
            wrapping: text::Wrapping::Word,
            folds: Folds::default(),
            regions: Arc::default(),
            regions_key: None,
            regions_at: None,
            reveal_cursor: false,
            extras: Vec::new(),
            extras_revision: 0,
            humps: Humps::default(),
        }))
    }

    pub fn set_humps(&self, humps: Humps) {
        self.0.borrow_mut().humps = humps;
    }

    /// Selects the whole word at the cursor, its parts together.
    pub fn select_whole_word(&mut self) {
        self.clear_extras();
        let internal = self.0.get_mut();
        internal.select_word(false);
        internal.is_dirty = true;
    }

    /// Runs an action. With several cursors, an edit or a move applies to
    /// each of them; a click goes back to one.
    pub fn perform(&mut self, action: Action) {
        if !self.extra_carets().is_empty() {
            match &action {
                Action::Edit(_) | Action::Move(_) | Action::Select(_) => {
                    self.perform_multi(action, false);
                    return;
                }
                Action::Click(_) | Action::SelectWord | Action::SelectLine => self.clear_extras(),
                _ => {}
            }
        }
        self.perform_one(action);
    }

    /// The other cursors, if still valid.
    pub fn extra_carets(&self) -> Vec<Caret> {
        let internal = self.0.borrow();
        if internal.extras_revision == internal.revision {
            internal.extras.clone()
        } else {
            Vec::new()
        }
    }

    /// Puts the other cursors back (as an undo restores them): those that
    /// are not in the text any more, or on the main cursor, are left out.
    pub fn set_extra_carets(&self, carets: &[Caret]) {
        let valid = |(line, col): (usize, usize)| {
            self.line(line)
                .is_some_and(|t| col <= t.len() && t.is_char_boundary(col))
        };
        let main = self.cursor_position();
        let kept: Vec<Caret> = carets
            .iter()
            .filter(|c| valid(c.position) && c.position != main)
            .filter(|c| c.anchor.is_none_or(valid))
            .copied()
            .collect();
        let mut internal = self.0.borrow_mut();
        internal.extras = kept;
        internal.extras_revision = internal.revision;
    }

    /// How many cursors there are.
    pub fn cursor_count(&self) -> usize {
        1 + self.extra_carets().len()
    }

    pub fn clear_extras(&self) {
        self.0.borrow_mut().extras.clear();
    }

    /// A cursor more at (`line`, `col`); on a cursor that is there, it goes.
    pub fn add_cursor(&self, line: usize, col: usize) {
        let count = self.line_count();
        if count == 0 {
            return;
        }
        let line = line.min(count - 1);
        let col = {
            let Some(text) = self.line(line) else { return };
            let mut col = col.min(text.len());
            while !text.is_char_boundary(col) {
                col -= 1;
            }
            col
        };
        let mut extras = self.extra_carets();
        let before = extras.len();
        extras.retain(|c| c.position != (line, col));
        if extras.len() == before && self.cursor_position() != (line, col) {
            extras.push(Caret {
                position: (line, col),
                anchor: None,
            });
        }
        let mut internal = self.0.borrow_mut();
        internal.extras = extras;
        internal.extras_revision = internal.revision;
        internal.is_dirty = true;
    }

    /// A cursor more where the point (in the text area) is; on a cursor that
    /// is there, it goes.
    pub fn add_cursor_at_point(&self, point: Point) {
        let (main, mut extras) = (self.0.borrow().main_caret(), self.extra_carets());
        let clicked = {
            let mut internal = self.0.borrow_mut();
            internal.editor.perform(Action::Click(point));
            let clicked = internal.main_caret().position;
            internal.set_caret(main);
            clicked
        };
        let before = extras.len();
        extras.retain(|c| c.position != clicked);
        if extras.len() == before && clicked != main.position {
            extras.push(Caret {
                position: clicked,
                anchor: None,
            });
        }
        let mut internal = self.0.borrow_mut();
        internal.extras = extras;
        internal.extras_revision = internal.revision;
        internal.is_dirty = true;
    }

    /// Where a point of the text area is, as (line, byte), without moving
    /// the cursor.
    pub fn position_at(&self, point: Point) -> (usize, usize) {
        let mut internal = self.0.borrow_mut();
        let main = internal.main_caret();
        internal.editor.perform(Action::Click(point));
        let at = internal.main_caret().position;
        internal.set_caret(main);
        at
    }

    /// A block of text selected from one place to another: a cursor on each
    /// line between, selecting the same columns. The cursor is the one of
    /// the line of `to`.
    pub fn column_select(&self, from: (usize, usize), to: (usize, usize), tab: usize) {
        let column =
            |line: usize, byte: usize| self.line(line).map_or(0, |t| visual_column(&t, byte, tab));
        let (a, b) = (column(from.0, from.1), column(to.0, to.1));
        let (left, right) = (a.min(b), a.max(b));
        let byte =
            |line: usize, n: usize| self.line(line).map_or(0, |t| byte_at_column(&t, n, tab));
        let (top, bottom) = (from.0.min(to.0), from.0.max(to.0));
        let mut carets: Vec<Caret> = (top..=bottom)
            .map(|l| {
                let (start, end) = (byte(l, left), byte(l, right));
                Caret {
                    position: (l, end),
                    anchor: (start != end).then_some((l, start)),
                }
            })
            .collect();
        // The one of the pointer's line first: it is the cursor.
        let first = carets
            .iter()
            .position(|c| c.position.0 == to.0)
            .unwrap_or(0);
        carets.swap(0, first);
        let mut internal = self.0.borrow_mut();
        if let Some((main, rest)) = carets.split_first() {
            internal.set_caret(*main);
            internal.extras = rest.to_vec();
        }
        internal.extras_revision = internal.revision;
    }

    /// A cursor in the line above (or below) each one, at the same column.
    pub fn add_cursor_vertically(&self, down: bool, tab: usize) {
        let mut all = vec![self.0.borrow().main_caret()];
        all.extend(self.extra_carets());
        let last = self.line_count().saturating_sub(1);
        for caret in all {
            let (line, col) = caret.position;
            let target = if down {
                (line < last).then_some(line + 1)
            } else {
                line.checked_sub(1)
            };
            if let Some(target) = target {
                let col = match (self.line(line), self.line(target)) {
                    (Some(from), Some(to)) => {
                        byte_at_column(&to, visual_column(&from, col, tab), tab)
                    }
                    _ => col,
                };
                self.add_cursor(target, col);
            }
        }
    }

    /// The word under the cursor, or, with a selection, its next occurrence
    /// after the last cursor (all of them with `all`) gets a cursor with it
    /// selected.
    pub fn add_next_occurrence(&mut self, all: bool) {
        // The selection of a double click is a word the editor tracks, not
        // two ends: make it a plain one (or select the word at the cursor).
        let had_selection = self.0.borrow().editor.cursor().selection.is_some();
        let (line, col) = self.cursor_position();
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let mut whole_word = false;
        let found = {
            let Some(text) = self.line(line) else { return };
            match self
                .selection()
                .filter(|s| !s.is_empty() && !s.contains('\n'))
            {
                Some(needle) if had_selection => text
                    .match_indices(needle.as_str())
                    .map(|(i, _)| i)
                    .find(|i| *i == col || i + needle.len() == col)
                    .map(|i| (i, needle.len())),
                _ => {
                    whole_word = true;
                    let col = col.min(text.len());
                    let start = text[..col]
                        .char_indices()
                        .rev()
                        .take_while(|(_, c)| word(*c))
                        .last()
                        .map_or(col, |(i, _)| i);
                    let end = text[col..]
                        .char_indices()
                        .take_while(|(_, c)| word(*c))
                        .last()
                        .map_or(col, |(i, c)| col + i + c.len_utf8());
                    (end > start).then_some((start, end - start))
                }
            }
        };
        let Some((start, len)) = found else { return };
        self.select_bytes(line, start, len);
        if !had_selection && !all {
            return;
        }
        let Some(needle) = self.selection().filter(|s| !s.is_empty()) else {
            return;
        };
        // Started from a word (or selecting a whole word): only whole words.
        let whole_word = whole_word || needle.chars().all(word);
        let main = self.0.borrow().main_caret();
        let mut carets = vec![main];
        carets.extend(self.extra_carets());
        let line_count = self.line_count();
        let mut found: Vec<Caret> = Vec::new();
        let last = carets.iter().map(|c| c.span().1).max().unwrap_or((0, 0));
        // From the last cursor to the end, then from the start.
        // (the cursor's own line is walked again, up to the cursor).
        let order: Vec<usize> = (last.0..line_count).chain(0..=last.0).collect();
        let wrapped_line = order.len() - 1;
        'lines: for (n, &l) in order.iter().enumerate() {
            let Some(text) = self.line(l) else { continue };
            let mut from = if n == 0 { last.1 } else { 0 };
            while let Some(i) = text.get(from..).and_then(|t| t.find(&needle)) {
                let start = (l, from + i);
                let end = (l, from + i + needle.len());
                from = end.1;
                if whole_word
                    && (text[..start.1].chars().next_back().is_some_and(word)
                        || text[end.1..].chars().next().is_some_and(word))
                {
                    continue;
                }
                if n == wrapped_line && n != 0 && start.1 >= last.1 {
                    break;
                }
                if carets.iter().any(|c| c.span().0 == start) {
                    continue;
                }
                found.push(Caret {
                    position: end,
                    anchor: Some(start),
                });
                if !all {
                    break 'lines;
                }
            }
        }
        if found.is_empty() {
            return;
        }
        let mut extras = self.extra_carets();
        extras.extend(found);
        let mut internal = self.0.borrow_mut();
        internal.extras = extras;
        internal.extras_revision = internal.revision;
        internal.is_dirty = true;
    }

    /// What the selections hold, one per line when there are several
    /// cursors; the selection of the cursor when there is one.
    pub fn selection_all(&self) -> Option<String> {
        let extras = self.extra_carets();
        if extras.is_empty() {
            return self.selection();
        }
        let mut carets = vec![self.0.borrow().main_caret()];
        carets.extend(extras);
        carets.sort_by_key(|c| c.span().0);
        let pieces: Vec<String> = carets
            .iter()
            .filter(|c| c.anchor.is_some())
            .map(|c| {
                let (a, b) = c.span();
                self.text_between(a, b)
            })
            .collect();
        (!pieces.is_empty()).then(|| pieces.join("\n"))
    }

    /// Each selection replaced by what `f` makes of its own text, and kept
    /// selected; a cursor with nothing selected stays as it is.
    pub fn map_selections(&mut self, f: impl Fn(&str) -> String) {
        // One cursor: its selection may be a word or lines (a double or a
        // triple click), whose ends only the editor knows.
        if self.extra_carets().is_empty() {
            if let Some(old) = self.selection() {
                let new = f(&old);
                if new != old {
                    self.perform_one(Action::Edit(Edit::Paste(Arc::new(new))));
                }
            }
            return;
        }
        let mut all = vec![self.0.borrow().main_caret()];
        all.extend(self.extra_carets());
        let all = merge_carets(all);
        let starts = self.line_starts();
        let offset = |p: (usize, usize)| starts[p.0.min(starts.len() - 1)] + p.1;
        let mut order: Vec<usize> = (0..all.len()).collect();
        order.sort_by_key(|&i| all[i].span().0);
        // From the last to the first: an edit never moves the ones before,
        // and moves the ones after by what it adds or takes away.
        let mut done: Vec<(usize, usize, usize)> = Vec::with_capacity(all.len());
        for &i in order.iter().rev() {
            let caret = all[i];
            let (a, b) = caret.span();
            let (from, to) = (offset(a), offset(b));
            if caret.anchor.is_none() || a == b {
                done.push((i, from, to));
                continue;
            }
            let old = self.text_between(a, b);
            let new = f(&old);
            if new == old {
                done.push((i, from, to));
                continue;
            }
            self.0.get_mut().set_caret(caret);
            self.perform_one(Action::Edit(Edit::Paste(Arc::new(new.clone()))));
            let delta = new.len() as isize - old.len() as isize;
            for d in &mut done {
                d.1 = (d.1 as isize + delta) as usize;
                d.2 = (d.2 as isize + delta) as usize;
            }
            done.push((i, from, from + new.len()));
        }
        done.sort_by_key(|d| d.0);
        let starts = self.line_starts();
        let at = |offset: usize| {
            let line = starts.partition_point(|s| *s <= offset).saturating_sub(1);
            (line, offset - starts[line])
        };
        let carets: Vec<Caret> = done
            .into_iter()
            .map(|(i, from, to)| {
                let (start, end) = (at(from), at(to));
                let backwards = all[i].anchor.is_some_and(|a| a > all[i].position);
                match (from == to, backwards) {
                    (true, _) => Caret {
                        position: start,
                        anchor: None,
                    },
                    (false, true) => Caret {
                        position: start,
                        anchor: Some(end),
                    },
                    (false, false) => Caret {
                        position: end,
                        anchor: Some(start),
                    },
                }
            })
            .collect();
        self.keep_carets(carets);
    }

    fn text_between(&self, a: (usize, usize), b: (usize, usize)) -> String {
        let mut out = String::new();
        for l in a.0..=b.0 {
            let Some(text) = self.line(l) else { break };
            let from = if l == a.0 { a.1.min(text.len()) } else { 0 };
            let to = if l == b.0 {
                b.1.min(text.len())
            } else {
                text.len()
            };
            out.push_str(text.get(from..to).unwrap_or(""));
            if l < b.0 {
                out.push('\n');
            }
        }
        out
    }

    /// The bytes (line breaks counted) of the lines `from..=to`.
    fn lines_len(&self, from: usize, to: usize) -> usize {
        (from..=to)
            .map_while(|l| self.line(l).map(|t| t.len() + 1))
            .sum()
    }

    fn line_starts(&self) -> Vec<usize> {
        let mut at = 0;
        self.lines()
            .map(|l| {
                let start = at;
                at += l.len() + 1;
                start
            })
            .collect()
    }

    /// An action done at every cursor. `auto_indent`: Enter keeps the
    /// indentation of the line it breaks.
    pub fn perform_multi(&mut self, action: Action, auto_indent: bool) {
        let mut all = vec![self.0.borrow().main_caret()];
        all.extend(self.extra_carets());
        match action {
            Action::Edit(edit) => self.multi_edit(all, edit, auto_indent),
            Action::Move(_) | Action::Select(_) => {
                let mut moved = Vec::with_capacity(all.len());
                for caret in all {
                    self.0.get_mut().set_caret(caret);
                    self.perform_raw(action.clone());
                    moved.push(self.0.borrow().main_caret());
                }
                self.keep_carets(moved);
            }
            other => self.perform_one(other),
        }
    }

    /// The first caret becomes the cursor, the others the extra ones (two on
    /// the same spot are one).
    fn keep_carets(&mut self, carets: Vec<Caret>) {
        let carets = merge_carets(carets);
        let internal = self.0.get_mut();
        if let Some((main, rest)) = carets.split_first() {
            internal.set_caret(*main);
            internal.extras = rest.to_vec();
        }
        internal.extras_revision = internal.revision;
    }

    fn multi_edit(&mut self, all: Vec<Caret>, edit: Edit, auto_indent: bool) {
        let all = merge_carets(all);
        let starts = self.line_starts();
        let offset = |p: (usize, usize)| starts[p.0.min(starts.len() - 1)] + p.1;
        let start_of = |c: &Caret| offset(c.span().0);
        let mut ascending: Vec<usize> = (0..all.len()).collect();
        ascending.sort_by_key(|&i| start_of(&all[i]));
        // A text with as many lines as cursors goes one line to each.
        let pieces: Option<Vec<String>> = match &edit {
            Edit::Paste(text) => {
                let text = normalize_pasted(text);
                let lines: Vec<String> = text.split('\n').map(str::to_string).collect();
                (lines.len() == all.len()).then_some(lines)
            }
            _ => None,
        };
        let mut piece_of = vec![None; all.len()];
        if let Some(lines) = pieces {
            for (rank, &i) in ascending.iter().enumerate() {
                piece_of[i] = Some(lines[rank].clone());
            }
        }
        // From the last to the first: an edit never moves the ones before.
        // A result is kept less the shift of the edits so far, so that the
        // later ones move all of them at once (adding `shift` at the end).
        let mut results: Vec<(usize, isize)> = Vec::new();
        let mut shift = 0isize;
        for &i in ascending.iter().rev() {
            let caret = all[i];
            // An edit only touches the lines from the one before its start
            // (Backspace) to the one after its end (Delete).
            let first = caret.span().0 .0.saturating_sub(1);
            let last = caret.span().1 .0 + 1;
            let lines_before = self.line_count();
            let before = self.lines_len(first, last);
            self.0.get_mut().set_caret(caret);
            let (at_line, at_col) = caret.span().0;
            let indent = match (&edit, auto_indent) {
                (Edit::Enter, true) => self
                    .line(at_line)
                    .map(|l| {
                        let ws: String =
                            l.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
                        ws[..ws.len().min(at_col)].to_string()
                    })
                    .unwrap_or_default(),
                _ => String::new(),
            };
            let this = match &piece_of[i] {
                Some(piece) => Edit::Paste(Arc::new(piece.clone())),
                None => edit.clone(),
            };
            self.perform_one(Action::Edit(this));
            if !indent.is_empty() {
                self.perform_one(Action::Edit(Edit::Paste(Arc::new(indent))));
            }
            let grown = self.line_count() as isize - lines_before as isize;
            let after = self.lines_len(first, (last as isize + grown).max(first as isize) as usize);
            shift += after as isize - before as isize;
            let here = self.0.borrow().editor.cursor().position;
            // The lines before `first` are as they were.
            let at = starts.get(first).copied().unwrap_or(0)
                + (first..here.line)
                    .map_while(|l| self.line(l).map(|t| t.len() + 1))
                    .sum::<usize>()
                + here.column;
            results.push((i, at as isize - shift));
        }
        results.sort_by_key(|r| r.0);
        let starts = self.line_starts();
        let carets: Vec<Caret> = results
            .into_iter()
            .map(|(_, at)| {
                let at = (at + shift).max(0) as usize;
                let line = starts.partition_point(|s| *s <= at).saturating_sub(1);
                Caret {
                    position: (line, at - starts[line]),
                    anchor: None,
                }
            })
            .collect();
        self.keep_carets(carets);
    }

    pub fn perform_one(&mut self, action: Action) {
        // cosmic-text drops one trailing control character from every pasted
        // segment (meant for the newline), which eats a final tab, and keeps
        // the `\r` of Windows line endings.
        if let Action::Edit(Edit::Paste(text)) = &action {
            let text = normalize_pasted(text);
            if text
                .chars()
                .next_back()
                .is_some_and(|c| c != '\n' && c.is_control())
            {
                // A sentinel keeps the tab; it is deleted right after.
                self.perform_raw(Action::Edit(Edit::Paste(Arc::new(format!("{text}x")))));
                self.perform_raw(Action::Edit(Edit::Backspace));
            } else {
                self.perform_raw(Action::Edit(Edit::Paste(Arc::new(text))));
            }
            return;
        }
        self.perform_raw(action);
    }

    fn perform_raw(&mut self, action: Action) {
        let internal = self.0.get_mut();
        let from = internal.editor.cursor().position.line;
        let lines_before = internal.editor.line_count();
        let moves_cursor = !matches!(action, Action::Edit(_) | Action::Scroll { .. });
        // Remember the topmost line an edit may touch (the selection can
        // start above the cursor), for the highlighter.
        let touched = matches!(action, Action::Edit(_)).then(|| {
            let cursor = internal.editor.cursor();
            let line = cursor.position.line;
            let above = cursor
                .selection
                .map_or(0, |anchor| anchor.line.abs_diff(line));
            line.saturating_sub(above)
        });
        if touched.is_some() {
            internal.revision += 1;
            // An edit joins or splits with a neighbour line (Backspace,
            // Delete): one more line each side.
            let cursor = internal.editor.cursor();
            let line = cursor.position.line;
            let other = cursor.selection.map_or(line, |a| a.line);
            let (head, tail) = (
                line.min(other).saturating_sub(1),
                (lines_before - 1 - line.max(other).min(lines_before - 1)).saturating_sub(1),
            );
            let (h, t) = internal.minimap_kept.get();
            internal.minimap_kept.set((h.min(head), t.min(tail)));
        }
        match action {
            Action::SelectWord => internal.select_word(internal.humps.double_click),
            Action::SelectLine => {
                internal.editor.perform(action);
                internal.spell_out_selection();
            }
            Action::Move(Motion::Home) | Action::Select(Motion::Home) => {
                internal.smart_home(action)
            }
            action => {
                if !(internal.humps.keyboard && internal.step_by_part(&action)) {
                    internal.editor.perform(action);
                }
            }
        }
        if let Some(before) = touched {
            let after = internal.editor.cursor().position.line;
            let top = before.min(after);
            internal.changed_from = Some(internal.changed_from.map_or(top, |c| c.min(top)));
            // Folds below the edit move with their lines.
            let delta = internal.editor.line_count() as isize - lines_before as isize;
            internal.folds.shift(top, delta);
            internal.reveal_cursor = true;
        } else if moves_cursor {
            internal.step_out_of_folds(from);
        }
        internal.is_dirty = true;
    }

    pub fn line_count(&self) -> usize {
        self.0.borrow().editor.line_count()
    }

    /// Puts the cursor at (`line`, byte `col`) and, with `len_bytes`, selects
    /// that many bytes of the text after it (a selection may span lines).
    ///
    /// The position is set directly on the editor: no motion, no layout, so
    /// the cost doesn't depend on where in the file it is.
    pub fn select_bytes(&mut self, line: usize, col: usize, len_bytes: usize) {
        let line = line.min(self.line_count().saturating_sub(1));
        let start = (line, col);
        let end = if len_bytes == 0 {
            None
        } else {
            // Walk the lines the selection covers to find where it ends.
            let (mut line_i, mut at, mut left) = (line, col, len_bytes);
            loop {
                let Some(text) = self.line(line_i) else {
                    break Some((line_i.saturating_sub(1), usize::MAX));
                };
                let rest = text.len().saturating_sub(at);
                if left <= rest {
                    break Some((line_i, at + left));
                }
                left -= rest + 1;
                line_i += 1;
                at = 0;
            }
        };
        let internal = self.0.get_mut();
        // `move_to` only ever sets a selection, never clears one.
        if internal.editor.cursor().selection.is_some() {
            internal.editor.perform(Action::Move(Motion::Left));
        }
        let at = |(line, column)| Position { line, column };
        internal.editor.move_to(match end {
            Some(end) => Cursor {
                position: at(end),
                selection: Some(at(start)),
            },
            None => Cursor {
                position: at(start),
                selection: None,
            },
        });
        // A jump (search, go to line, bookmark) opens what hides its target.
        internal.reveal_cursor = true;
        internal.is_dirty = true;
    }

    /// Folds or unfolds blocks, for a text of the given kind.
    pub fn fold(&self, kind: Kind, command: FoldCommand) {
        let mut internal = self.0.borrow_mut();
        internal.refresh_folds(kind);
        let regions = Arc::clone(&internal.regions);
        match command {
            FoldCommand::AtCursor => {
                let line = internal.editor.cursor().position.line;
                if let Some(block) = regions.innermost(line) {
                    internal.folds.toggle(&regions, block, Scope::One);
                }
            }
            FoldCommand::All(fold) => internal.folds.set_all(&regions, fold),
            FoldCommand::Line(line, scope) => {
                if let Some(block) = regions.at(line) {
                    internal.folds.toggle(&regions, block, scope);
                }
            }
        }
        internal.refresh_folds(kind);
        internal.step_out_of_folds(usize::MAX);
        internal.refresh_folds(kind);
    }

    /// Whether there is any text at all (a line with something other than
    /// blanks, or more than one line).
    pub fn has_text(&self) -> bool {
        let internal = self.0.borrow();
        internal.editor.line_count() > 1
            || internal
                .editor
                .line(0)
                .is_some_and(|line| !line.text.trim().is_empty())
    }

    /// What can be folded now, for the menus: whether there is a block
    /// around the cursor, whether the text has blocks at all, whether
    /// something is folded.
    pub fn fold_state(&self, kind: Kind) -> FoldState {
        let mut internal = self.0.borrow_mut();
        internal.refresh_folds(kind);
        let line = internal.editor.cursor().position.line;
        FoldState {
            here: internal.regions.innermost(line).is_some(),
            any: !internal.regions.is_empty(),
            folded: !internal.folds.is_empty(),
        }
    }

    /// The lines folded away now.
    #[cfg(test)]
    fn hidden_lines(&self) -> Vec<Range<usize>> {
        let internal = self.0.borrow();
        internal.folds.hidden(&internal.regions)
    }

    pub fn line(&self, index: usize) -> Option<impl std::ops::Deref<Target = str> + '_> {
        std::cell::Ref::filter_map(self.0.borrow(), |internal| {
            match internal.editor.line(index)?.text {
                std::borrow::Cow::Borrowed(text) => Some(text),
                std::borrow::Cow::Owned(_) => None,
            }
        })
        .ok()
    }

    pub fn lines(&self) -> impl Iterator<Item = impl std::ops::Deref<Target = str> + '_> {
        struct Lines<'a> {
            internal: std::cell::Ref<'a, Internal>,
            current: usize,
        }

        impl<'a> Iterator for Lines<'a> {
            type Item = std::cell::Ref<'a, str>;

            fn next(&mut self) -> Option<Self::Item> {
                let line =
                    std::cell::Ref::filter_map(std::cell::Ref::clone(&self.internal), |internal| {
                        match internal.editor.line(self.current)?.text {
                            std::borrow::Cow::Borrowed(text) => Some(text),
                            std::borrow::Cow::Owned(_) => None,
                        }
                    })
                    .ok()?;
                self.current += 1;
                Some(line)
            }
        }

        Lines {
            internal: self.0.borrow(),
            current: 0,
        }
    }

    /// The text, lines joined with `'\n'` and always ending in a newline.
    pub fn text(&self) -> String {
        let mut text = self
            .lines()
            .enumerate()
            .fold(String::new(), |mut contents, (i, line)| {
                if i > 0 {
                    contents.push('\n');
                }
                contents.push_str(&line);
                contents
            });
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text
    }

    /// The selection as ordered (line, byte) ends; no text is copied.
    pub fn selection_range(&self) -> Option<SelectionRange> {
        let cursor = self.0.borrow().editor.cursor();
        let anchor = cursor.selection?;
        let (a, b) = (
            (anchor.line, anchor.column),
            (cursor.position.line, cursor.position.column),
        );
        if a == b {
            return None;
        }
        Some(if a < b { (a, b) } else { (b, a) })
    }

    /// Characters and lines in the selection, counted without copying it.
    pub fn selection_counts(&self) -> Option<(usize, usize)> {
        let (start, end) = self.selection_range()?;
        let mut chars = 0;
        for line_i in start.0..=end.0 {
            let line = self.line(line_i)?;
            let from = if line_i == start.0 { start.1 } else { 0 };
            let to = if line_i == end.0 { end.1 } else { line.len() };
            chars += line.get(from..to)?.chars().count();
            if line_i != end.0 {
                chars += 1;
            }
        }
        Some((chars, end.0 - start.0 + 1))
    }

    /// Word wrapping on or off (long lines then run off the edge).
    pub fn set_wrapping(&self, wrapping: bool) {
        self.0.borrow_mut().wrapping = if wrapping {
            text::Wrapping::Word
        } else {
            text::Wrapping::None
        };
    }

    /// The line of the buffer shown at height `y` of the text area (the top
    /// of the first visible row is 0).
    pub fn line_at_y(&self, y: f32) -> Option<usize> {
        let internal = self.0.borrow();
        internal
            .editor
            .buffer()
            .layout_runs()
            .find(|run| {
                run.line_height > 0.0 && y >= run.line_top && y < run.line_top + run.line_height
            })
            .map(|run| run.line_i)
    }

    /// Which buffer this is (a new one when the text is replaced as a whole).
    pub fn id(&self) -> u64 {
        self.0.borrow().id
    }

    /// Bumped by every edit.
    pub fn revision(&self) -> u64 {
        self.0.borrow().revision
    }

    pub fn selection(&self) -> Option<String> {
        self.0.borrow().editor.copy()
    }

    /// The cursor's line with its line break, for copying or cutting
    /// without a selection; `None` with several cursors.
    pub fn current_line(&self) -> Option<String> {
        if !self.extra_carets().is_empty() {
            return None;
        }
        let (line, _) = self.cursor_position();
        let text = self.line(line)?.to_string();
        Some(text + "\n")
    }

    /// Selects the cursor's line with one line break (the one before it
    /// on the last line), so that deleting it takes the line away.
    pub fn select_current_line(&self) {
        let (line, _) = self.cursor_position();
        let Some(len) = self.line(line).map(|l| l.len()) else {
            return;
        };
        let (from, to) = if line + 1 < self.line_count() {
            ((line, 0), (line + 1, 0))
        } else if line > 0 {
            let before = self.line(line - 1).map_or(0, |l| l.len());
            ((line - 1, before), (line, len))
        } else {
            ((0, 0), (0, len))
        };
        if from != to {
            self.0.borrow_mut().set_caret(Caret {
                position: to,
                anchor: Some(from),
            });
        }
    }

    /// The cursor as (line, byte index within the line).
    pub fn cursor_position(&self) -> (usize, usize) {
        let position = self.0.borrow().editor.cursor().position;
        (position.line, position.column)
    }
}

/// What Enter writes after the line break between `before` and `after` (the
/// text of the line around the cursor), for a line indented by `indent`:
/// the indentation of the new line, one `unit` deeper after `{`, `(`, `[` (or
/// `:` when `colon`); and, when the break splits a pair `{|}`, the
/// indentation of the line for the closer that goes under it.
pub fn smart_enter(
    before: &str,
    after: &str,
    indent: &str,
    unit: &str,
    colon: bool,
) -> (String, Option<String>) {
    let last = before.trim_end().chars().next_back();
    let deeper = matches!(last, Some('{' | '(' | '[')) || (colon && last == Some(':'));
    if !deeper {
        // In Python, nothing of the block comes after `return` and its like:
        // the next line is one level back.
        if colon && after.trim().is_empty() && leaves_block(before) {
            let back = indent
                .strip_suffix(unit)
                .unwrap_or_else(|| &indent[..indent.len().saturating_sub(unit.len())]);
            return (back.to_string(), None);
        }
        return (indent.to_string(), None);
    }
    let inner = format!("{indent}{unit}");
    let splits = matches!(
        (before.chars().next_back(), after.chars().next()),
        (Some('{'), Some('}')) | (Some('('), Some(')')) | (Some('['), Some(']'))
    );
    (inner, splits.then(|| indent.to_string()))
}

/// Whether a line of Python is a whole statement that leaves its block:
/// `return x`, `raise …`, `pass`, `break`, `continue`.
fn leaves_block(line: &str) -> bool {
    let line = line.trim();
    let word = line
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or_default();
    if !matches!(word, "return" | "raise" | "pass" | "break" | "continue") {
        return false;
    }
    // It goes on over the next line: an open bracket, or a `\`. The brackets
    // in strings and comments don't count.
    let (mut open, mut quote, mut escaped) = (0i32, None, false);
    for c in line.chars() {
        match quote {
            Some(q) => {
                if c == q && !escaped {
                    quote = None;
                }
                escaped = c == '\\' && !escaped;
            }
            None => match c {
                '"' | '\'' => quote = Some(c),
                '#' => break,
                '(' | '[' | '{' => open += 1,
                ')' | ']' | '}' => open -= 1,
                _ => {}
            },
        }
    }
    open <= 0 && !line.ends_with('\\')
}

/// A pasted text as the buffer wants it: only `\n` between lines.
fn normalize_pasted(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Moves the cursor to the start of logical line `target`.
pub fn goto_line_start(content: &mut Content, target: usize) {
    content.select_bytes(target, 0, 0);
}

impl Default for Content {
    fn default() -> Self {
        Self::new()
    }
}

struct State<Highlighter: text::Highlighter> {
    is_focused: bool,
    /// Since when the caret has not moved: it blinks from there.
    caret_since: std::cell::Cell<std::time::Instant>,
    last_click: Option<mouse::Click>,
    drag_click: Option<mouse::click::Kind>,
    partial_scroll: f32,
    /// A drag that started in the minimap.
    minimap_drag: bool,
    /// Where a block selection started (Alt+Shift and a drag).
    column_anchor: Option<(usize, usize)>,
    modifiers: keyboard::Modifiers,
    /// The line whose chevron the pointer is on.
    hovered_fold: Option<usize>,
    /// The line whose blame the pointer is on.
    hovered_note: Option<usize>,
    /// Since when the pointer rests on it (the card shows after a moment).
    note_since: std::cell::Cell<Option<std::time::Instant>>,
    /// The problem the pointer rests on, since when, and whether its card
    /// was asked for.
    hovered_diag: Option<usize>,
    diag_since: Option<std::time::Instant>,
    diag_shown: bool,
    /// The name the pointer rests on (line, start of the word), since when,
    /// and whether its card was asked for.
    hovered_symbol: Option<(usize, usize)>,
    symbol_since: Option<std::time::Instant>,
    symbol_shown: bool,
    /// Where the list of completions and the help on parameters were last
    /// said to be.
    completion_anchor: Option<(Spot, Spot)>,
    /// The position was told again for a list the app had not placed: once.
    anchor_retold: bool,
    highlighter: RefCell<Highlighter>,
    highlighter_settings: Highlighter::Settings,
    highlighter_format_address: usize,
    /// The `Content` the highlighter has been following.
    content_id: u64,
    /// Per-line data of the minimap, recomputed only after an edit.
    minimap_cache: RefCell<MinimapCache>,
}

/// What the minimap derives from the text: it costs a pass over the whole
/// file, so it is kept until the text or the search changes.
#[derive(Default)]
struct MinimapCache {
    /// (content id, revision) the spans were computed for.
    key: Option<(u64, u64)>,
    spans: Vec<Option<(usize, usize)>>,
    /// (content id, revision, query, case, regex) the marked lines are for.
    search_key: Option<(u64, u64, String, bool, bool)>,
    marked: Vec<usize>,
}

impl<'a, Highlighter, Message, Theme> iced::advanced::Widget<Message, Theme, iced::Renderer>
    for CodeEditor<'a, Highlighter, Message, Theme>
where
    Highlighter: text::Highlighter,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Highlighter>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            is_focused: false,
            caret_since: std::cell::Cell::new(std::time::Instant::now()),
            last_click: None,
            drag_click: None,
            partial_scroll: 0.0,
            minimap_drag: false,
            column_anchor: None,
            modifiers: keyboard::Modifiers::default(),
            hovered_fold: None,
            hovered_note: None,
            note_since: std::cell::Cell::new(None),
            hovered_diag: None,
            diag_since: None,
            diag_shown: false,
            hovered_symbol: None,
            symbol_since: None,
            symbol_shown: false,
            completion_anchor: None,
            anchor_retold: false,
            highlighter: RefCell::new(Highlighter::new(&self.highlighter_settings)),
            highlighter_settings: self.highlighter_settings.clone(),
            highlighter_format_address: self.highlighter_format as usize,
            content_id: self.content.0.borrow().id,
            minimap_cache: RefCell::default(),
        })
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: self.height,
        }
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let mut internal = self.content.0.borrow_mut();
        let state = tree.state.downcast_mut::<State<Highlighter>>();

        if state.highlighter_format_address != self.highlighter_format as usize {
            state.highlighter.borrow_mut().change_line(0);
            state.highlighter_format_address = self.highlighter_format as usize;
        }

        // The highlighter remembers how far it got; a different `Content` is
        // new text, so it must start over (iced's own widget forgets this and
        // leaves a swapped-in buffer uncolored).
        if state.content_id != internal.id {
            state.highlighter.borrow_mut().change_line(0);
            state.content_id = internal.id;
        }

        if state.highlighter_settings != self.highlighter_settings {
            state
                .highlighter
                .borrow_mut()
                .update(&self.highlighter_settings);
            state.highlighter_settings = self.highlighter_settings.clone();
        }

        if let Some(line) = internal.changed_from.take() {
            state.highlighter.borrow_mut().change_line(line);
        }

        if let Some(paint) = &self.folding {
            internal.refresh_folds(paint.kind);
        }

        let limits = limits.height(self.height);
        let padding = self.text_padding(renderer, internal.editor.line_count());
        let wrapping = internal.wrapping;
        internal.editor.update(
            limits.shrink(padding).max(),
            self.font.unwrap_or_else(|| renderer.default_font()),
            self.text_size.unwrap_or_else(|| renderer.default_size()),
            self.line_height,
            wrapping,
            state.highlighter.borrow_mut().deref_mut(),
        );

        match self.height {
            Length::Fill | Length::FillPortion(_) | Length::Fixed(_) => {
                layout::Node::new(limits.max())
            }
            Length::Shrink => {
                let min_bounds = internal.editor.min_bounds();
                layout::Node::new(
                    limits
                        .height(min_bounds.height)
                        .max()
                        .expand(Size::new(0.0, padding.y())),
                )
            }
        }
    }

    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Some(on_edit) = self.on_edit.as_ref() else {
            return;
        };

        let state = tree.state.downcast_mut::<State<Highlighter>>();
        if self.keys_taken {
            // No caret, and nothing of what is typed. A click gives the
            // keyboard back (the app says so before the next event).
            if matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed { .. }) | Event::InputMethod(_)
            ) {
                state.is_focused = false;
                return;
            }
            if matches!(
                event,
                Event::Window(iced::window::Event::RedrawRequested(_))
            ) {
                state.is_focused = false;
            }
        }
        let padding = self.text_padding(renderer, self.content.line_count());

        // A caret that blinks asks to be drawn again at each turn; a key or
        // a click starts it on.
        if self.blink && state.is_focused {
            if matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed { .. })
                    | Event::Mouse(mouse::Event::ButtonPressed(_))
            ) {
                state.caret_since.set(std::time::Instant::now());
            }
            shell.request_redraw_at(std::time::Instant::now() + BLINK);
        }

        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.modifiers = *modifiers;
        }

        if let Some(hook) = &self.completion {
            // Where they go, told again whenever it moves.
            let spot = |at: Option<(usize, usize)>| {
                at.and_then(|at| self.anchor_point(at, layout.bounds(), padding, renderer))
            };
            let spots = (spot(hook.anchor), spot(hook.hint));
            // A list just opened at the place the last one was: the app does
            // not know where it is yet, tell it once more.
            let retell = !hook.placed && !state.anchor_retold;
            state.anchor_retold = !hook.placed;
            if state.completion_anchor != Some(spots) || retell {
                state.completion_anchor = Some(spots);
                shell.publish((hook.on_anchor)(spots.0, spots.1));
            }
            // The list takes its keys; the help on parameters only Escape
            // (which closes it rather than leave the editor).
            let taken = if hook.anchor.is_some() {
                completion_key(event)
            } else {
                matches!(
                    event,
                    Event::Keyboard(keyboard::Event::KeyPressed {
                        key: keyboard::Key::Named(key::Named::Escape),
                        ..
                    })
                )
            };
            if taken {
                return;
            }
            // A click on the list is not a click outside the editor.
            if let (Event::Mouse(mouse::Event::ButtonPressed(_)), Some(area), Some(at)) =
                (event, hook.area, cursor.land().position())
            {
                if area.contains(at) {
                    return;
                }
            }
        } else {
            state.completion_anchor = None;
        }

        if self.annotations.is_some() {
            let hovered = cursor
                .position_in(layout.bounds())
                .and_then(|at| self.note_line_at(at, padding, renderer));
            if hovered != state.hovered_note {
                state.hovered_note = hovered;
                state
                    .note_since
                    .set(hovered.map(|_| std::time::Instant::now()));
                shell.request_redraw();
                // And again once the card is due.
                if hovered.is_some() {
                    shell.request_redraw_at(
                        std::time::Instant::now()
                            + NOTE_DELAY
                            + std::time::Duration::from_millis(20),
                    );
                }
            }
        }

        if let Some(on_diagnostic) = &self.on_diagnostic {
            let bounds = layout.bounds();
            let over = cursor
                .position_in(bounds)
                .filter(|at| at.x >= padding.left && at.x < bounds.width - padding.right);
            let hovered = over.and_then(|at| self.diag_at(at, padding));
            if hovered != state.hovered_diag {
                if state.diag_shown {
                    shell.publish(on_diagnostic(None));
                    state.diag_shown = false;
                }
                state.hovered_diag = hovered;
                state.diag_since = hovered.map(|_| std::time::Instant::now());
                if hovered.is_some() {
                    shell.request_redraw_at(
                        std::time::Instant::now()
                            + DIAG_DELAY
                            + std::time::Duration::from_millis(20),
                    );
                }
            } else if let (Some(id), Some(since), false) =
                (hovered, state.diag_since, state.diag_shown)
            {
                if since.elapsed() >= DIAG_DELAY {
                    if let Some(point) = self.diag_card_point(id, bounds, padding, renderer) {
                        shell.publish(on_diagnostic(Some((id, point))));
                        state.diag_shown = true;
                    }
                }
            }
        }

        if let Some(on_symbol) = &self.on_symbol {
            let bounds = layout.bounds();
            // Typing or scrolling closes the card.
            if state.symbol_shown
                && matches!(
                    event,
                    Event::Keyboard(keyboard::Event::KeyPressed { .. })
                        | Event::Mouse(mouse::Event::WheelScrolled { .. })
                        | Event::Mouse(mouse::Event::ButtonPressed(_))
                )
            {
                shell.publish(on_symbol(None));
                state.symbol_shown = false;
                state.hovered_symbol = None;
            }
            let over = cursor.position_in(bounds).filter(|at| {
                at.x >= padding.left && at.x < bounds.width - padding.right - MINIMAP_WIDTH
            });
            let hovered = over.and_then(|at| self.word_at(at, padding));
            if hovered != state.hovered_symbol {
                if state.symbol_shown {
                    shell.publish(on_symbol(None));
                    state.symbol_shown = false;
                }
                state.hovered_symbol = hovered;
                state.symbol_since = hovered.map(|_| std::time::Instant::now());
                if hovered.is_some() {
                    shell.request_redraw_at(
                        std::time::Instant::now()
                            + SYMBOL_DELAY
                            + std::time::Duration::from_millis(20),
                    );
                }
            } else if let (Some((line, col)), Some(since), false) =
                (hovered, state.symbol_since, state.symbol_shown)
            {
                if since.elapsed() >= SYMBOL_DELAY {
                    if let Some(point) =
                        self.symbol_card_point(line, col, bounds, padding, renderer)
                    {
                        shell.publish(on_symbol(Some((line, col, point))));
                        state.symbol_shown = true;
                    }
                }
            }
        }

        if self.folding.is_some() {
            let hovered = cursor
                .position_in(layout.bounds())
                .and_then(|at| self.chevron_line_at(at, padding, renderer));
            if hovered != state.hovered_fold {
                state.hovered_fold = hovered;
                shell.request_redraw();
            }
        }

        if let (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), Some(changes)) =
            (event, &self.changes)
        {
            if let (Some(at), Some(on_bar), Some((revert, close))) = (
                cursor.position_in(layout.bounds()),
                &self.on_change_bar,
                &self.on_revert,
            ) {
                let bar = self.change_bar_x(self.size_px(renderer), self.content.line_count());
                // The bar's own 3 px and the pixel around it: the chevron ends just
                // before it and the text starts after the gap.
                let on_bar_column = at.x >= bar - 0.5 && at.x < bar + 4.5;
                let line = self.line_at_any_row(at.y, padding, renderer).filter(|l| {
                    changes.added.binary_search(l).is_ok()
                        || changes.modified.binary_search(l).is_ok()
                        || changes.deleted.binary_search(l).is_ok()
                });
                if let (true, Some(line)) = (on_bar_column, line) {
                    shell.publish(on_bar(line));
                    shell.capture_event();
                    return;
                }
                if changes.revert.is_some() {
                    if self
                        .revert_rect(padding, renderer)
                        .is_some_and(|r| r.contains(at))
                    {
                        shell.publish(revert());
                        shell.capture_event();
                        return;
                    }
                    // Anywhere else closes it, and the click goes on.
                    shell.publish(close());
                }
            }
        }

        if let (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), Some(on_fold)) =
            (event, &self.on_fold)
        {
            let bounds = layout.bounds();
            if let Some(line) = cursor
                .position_in(bounds)
                .and_then(|at| self.chevron_line_at(at, padding, renderer))
            {
                let modifiers = state.modifiers;
                let scope = if modifiers.alt() {
                    Scope::Subtree
                } else if modifiers.command() {
                    Scope::Siblings
                } else {
                    Scope::One
                };
                shell.publish(on_fold(line, scope));
                shell.capture_event();
                return;
            }
        }

        if let (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), Some(on_run)) =
            (event, &self.on_run)
        {
            if let Some(line) = cursor
                .position_in(layout.bounds())
                .and_then(|at| self.run_line_at(at, padding, renderer))
            {
                shell.publish(on_run(line));
                shell.capture_event();
                return;
            }
        }

        if let (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), Some(on_note)) =
            (event, &self.on_annotation)
        {
            let bounds = layout.bounds();
            if let Some(at) = cursor.position_in(bounds) {
                let from = self.padding.left;
                if at.x >= from && at.x < from + ANNOTATION_WIDTH - 6.0 {
                    if let Some(line) = self.line_at_y(at.y, padding, renderer) {
                        shell.publish(on_note(line));
                        shell.capture_event();
                        return;
                    }
                }
            }
        }

        if self.minimap.is_some() {
            let rect = minimap_rect(layout.bounds());
            let target = match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    if cursor.is_over(rect) =>
                {
                    state.minimap_drag = true;
                    cursor.position().map(|p| p.y)
                }
                Event::Mouse(mouse::Event::CursorMoved { position }) if state.minimap_drag => {
                    Some(position.y)
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                    if state.minimap_drag =>
                {
                    state.minimap_drag = false;
                    shell.capture_event();
                    return;
                }
                _ => None,
            };
            if let Some(y) = target {
                if let Some(lines) = self.minimap_scroll(y - rect.y, rect.height) {
                    shell.publish(on_edit(Action::Scroll { lines }));
                }
                shell.capture_event();
                return;
            }
        }

        if let (Event::Mouse(mouse::Event::WheelScrolled { delta }), Some(zoom)) =
            (event, &self.on_zoom)
        {
            if state.modifiers.command() && cursor.is_over(layout.bounds()) {
                let y = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => *y,
                    mouse::ScrollDelta::Pixels { y, .. } => *y / 20.0,
                };
                if y != 0.0 {
                    shell.publish(zoom(y.signum() as i32));
                    shell.capture_event();
                    return;
                }
            }
        }

        // A block selection follows the pointer.
        if let (Some(anchor), Event::Mouse(mouse::Event::CursorMoved { .. })) =
            (state.column_anchor, event)
        {
            if let Some(at) = cursor.position_in(layout.bounds()) {
                let point = at - Vector::new(padding.left, padding.top);
                self.content.column_select(
                    anchor,
                    self.content.position_at(point),
                    self.marks.tab_width,
                );
                shell.request_redraw();
            }
            shell.capture_event();
            return;
        }
        if let (Some(_), Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))) =
            (state.column_anchor, event)
        {
            state.column_anchor = None;
            return;
        }

        let Some(update) = Update::from_event(event, state, layout.bounds(), padding, cursor)
        else {
            return;
        };

        match update {
            // Alt, Shift and a click: a block selection starts.
            Update::Click(click)
                if state.modifiers.alt()
                    && state.modifiers.shift()
                    && click.kind() == mouse::click::Kind::Single =>
            {
                state.is_focused = true;
                let at = self.content.position_at(click.position());
                state.column_anchor = Some(at);
                self.content.column_select(at, at, self.marks.tab_width);
                shell.request_redraw();
            }
            // Alt and a click: one more cursor there.
            Update::Click(click)
                if state.modifiers.alt() && click.kind() == mouse::click::Kind::Single =>
            {
                state.is_focused = true;
                self.content.add_cursor_at_point(click.position());
                shell.request_redraw();
            }
            Update::Click(click) => {
                let action = match click.kind() {
                    mouse::click::Kind::Single => Action::Click(click.position()),
                    mouse::click::Kind::Double => Action::SelectWord,
                    mouse::click::Kind::Triple => Action::SelectLine,
                };

                state.is_focused = true;
                state.last_click = Some(click);
                state.drag_click = Some(click.kind());

                shell.publish(on_edit(action));
                if let (Some(on_definition), mouse::click::Kind::Single) =
                    (&self.on_definition, click.kind())
                {
                    if state.modifiers.command() && !state.modifiers.shift() {
                        shell.publish(on_definition());
                    }
                }
            }
            Update::Scroll(lines) => {
                let lines = lines + state.partial_scroll;
                state.partial_scroll = lines.fract();

                shell.publish(on_edit(Action::Scroll {
                    lines: lines as i32,
                }));
            }
            // Presses and releases outside the text area also belong to the
            // widgets after this one (a button of the status bar): they are
            // not captured.
            Update::Unfocus => {
                state.is_focused = false;
                state.drag_click = None;
                return;
            }
            Update::Release => {
                state.drag_click = None;
                return;
            }
            Update::Action(action) => {
                shell.publish(on_edit(action));
            }
            Update::Copy => {
                if let Some(selection) = self
                    .content
                    .selection_all()
                    .or_else(|| self.content.current_line())
                {
                    clipboard.write(clipboard::Kind::Standard, selection);
                }
            }
            Update::Cut => {
                if let Some(selection) = self.content.selection_all() {
                    clipboard.write(clipboard::Kind::Standard, selection);
                    shell.publish(on_edit(Action::Edit(cut_edit(self.content))));
                } else if let Some(line) = self.content.current_line() {
                    // No selection: the whole line goes.
                    clipboard.write(clipboard::Kind::Standard, line);
                    self.content.select_current_line();
                    if self.content.selection().is_some() {
                        shell.publish(on_edit(Action::Edit(Edit::Delete)));
                    }
                }
            }
            Update::DeleteWord(edit, motion) => {
                // A selection is what goes; else the word is selected first,
                // by the same steps as a selection by word.
                if self.content.selection_all().is_none() {
                    shell.publish(on_edit(Action::Select(motion)));
                }
                shell.publish(on_edit(Action::Edit(edit)));
            }
            Update::Paste => {
                if let Some(contents) = clipboard.read(clipboard::Kind::Standard) {
                    shell.publish(on_edit(Action::Edit(Edit::Paste(Arc::new(contents)))));
                }
            }
        }

        shell.capture_event();
    }

    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();

        let mut internal = self.content.0.borrow_mut();
        let state = tree.state.downcast_ref::<State<Highlighter>>();

        internal.editor.highlight(
            self.font.unwrap_or_else(|| renderer.default_font()),
            state.highlighter.borrow_mut().deref_mut(),
            |highlight| (self.highlighter_format)(highlight, theme),
        );

        let appearance = self.style;

        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: appearance.border,
                ..renderer::Quad::default()
            },
            appearance.background,
        );

        let padding = self.text_padding(renderer, internal.editor.line_count());
        let origin = bounds.position() + Vector::new(padding.left, padding.top);

        let size = self.size_px(renderer);
        let row_height = self.line_height.to_absolute(Pixels(size)).0;
        let cursor_line = internal.editor.cursor().position.line;

        // Behind the text: the page guide, the cursor line's wash and the
        // search matches. (Text is always painted above quads.)
        if let Some((column, color)) = self.guide {
            // JetBrains Mono's advance is 0.6 em.
            let x = origin.x + column as f32 * size * 0.6;
            if x < bounds.x + bounds.width {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x,
                            y: bounds.y,
                            width: 1.0,
                            height: bounds.height,
                        },
                        ..renderer::Quad::default()
                    },
                    color,
                );
            }
        }
        let regex = self.search.as_ref().and_then(|p| p.regex.clone());
        for run in internal.editor.buffer().layout_runs() {
            if run.line_height <= 0.0 {
                continue;
            }
            let top = bounds.y + padding.top + run.line_top;
            if let Some(highlight) = self.line_highlight.filter(|_| run.line_i == cursor_line) {
                let left = origin.x - GUTTER_GAP;
                let band = Rectangle {
                    x: left,
                    y: top,
                    width: bounds.x + bounds.width
                        - if self.minimap.is_some() {
                            MINIMAP_WIDTH
                        } else {
                            0.0
                        }
                        - left,
                    height: row_height,
                };
                if let Some(band) = bounds.intersection(&band) {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: band,
                            ..renderer::Quad::default()
                        },
                        highlight.background,
                    );
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle { width: 2.0, ..band },
                            ..renderer::Quad::default()
                        },
                        highlight.bar,
                    );
                }
            }
            if let Some(paint) = &self.search {
                for range in line_matches(run.text, paint, regex.as_deref()) {
                    let current = paint
                        .current
                        .as_ref()
                        .is_some_and(|(l, r)| *l == run.line_i && *r == range);
                    let span = run.highlight(
                        Cursor_::new(run.line_i, range.start),
                        Cursor_::new(run.line_i, range.end),
                    );
                    let Some((x, width)) = span else { continue };
                    let rect = Rectangle {
                        x: origin.x + x,
                        y: top,
                        width,
                        height: row_height,
                    };
                    let Some(rect) = bounds.intersection(&rect) else {
                        continue;
                    };
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: rect,
                            border: iced::Border {
                                color: if current {
                                    paint.current_border
                                } else {
                                    Color::TRANSPARENT
                                },
                                width: if current { 1.0 } else { 0.0 },
                                radius: 0.0.into(),
                            },
                            ..renderer::Quad::default()
                        },
                        if current {
                            paint.current_color
                        } else {
                            paint.color
                        },
                    );
                }
            }
        }

        // Indent guides, whitespace marks and the bracket pair: monospace
        // columns, as the page guide.
        let marks = self.marks;
        if marks.indent_guides.is_some() || marks.whitespace.is_some() {
            let cell = size * 0.6;
            let tab = marks.tab_width.max(1);
            let mut previous_lead = 0usize;
            for run in internal.editor.buffer().layout_runs() {
                if run.line_height <= 0.0 {
                    continue;
                }
                let top = bounds.y + padding.top + run.line_top;
                let blank = run.text.trim().is_empty();
                // Width of the indentation, in columns.
                let mut lead = 0usize;
                for c in run.text.chars() {
                    match c {
                        ' ' => lead += 1,
                        '\t' => lead += tab - lead % tab,
                        _ => break,
                    }
                }
                let lead = if blank { previous_lead } else { lead };
                if !blank {
                    previous_lead = lead;
                }
                if let Some(color) = marks.indent_guides {
                    let mut col = 0;
                    while col < lead {
                        let x = origin.x + col as f32 * cell;
                        if let Some(rect) = bounds.intersection(&Rectangle {
                            x,
                            y: top,
                            width: 1.0,
                            height: row_height,
                        }) {
                            renderer.fill_quad(
                                renderer::Quad {
                                    bounds: rect,
                                    ..renderer::Quad::default()
                                },
                                color,
                            );
                        }
                        col += tab;
                    }
                }
                if let Some(color) = marks.whitespace {
                    // Only the glyphs of this visual row: `run.text` holds
                    // the whole line, wrapped or not.
                    for glyph in run.glyphs {
                        let x = origin.x + glyph.x;
                        if x > bounds.x + bounds.width {
                            break;
                        }
                        match run.text.get(glyph.start..glyph.end) {
                            Some(" ") => {
                                if let Some(rect) = bounds.intersection(&Rectangle {
                                    x: x + glyph.w / 2.0 - 1.0,
                                    y: top + row_height / 2.0 - 1.0,
                                    width: 2.0,
                                    height: 2.0,
                                }) {
                                    renderer.fill_quad(
                                        renderer::Quad {
                                            bounds: rect,
                                            ..renderer::Quad::default()
                                        },
                                        color,
                                    );
                                }
                            }
                            Some("\t") => {
                                if let Some(rect) = bounds.intersection(&Rectangle {
                                    x: x + 2.0,
                                    y: top + row_height / 2.0,
                                    width: (glyph.w - 4.0).max(1.0),
                                    height: 1.0,
                                }) {
                                    renderer.fill_quad(
                                        renderer::Quad {
                                            bounds: rect,
                                            ..renderer::Quad::default()
                                        },
                                        color,
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        if let Some(color) = marks.bracket {
            if let Some((a, b)) = bracket_pair(&internal.editor) {
                for run in internal.editor.buffer().layout_runs() {
                    if run.line_height <= 0.0 {
                        continue;
                    }
                    let top = bounds.y + padding.top + run.line_top;
                    for (line, col) in [a, b] {
                        if run.line_i != line {
                            continue;
                        }
                        let Some((x, width)) =
                            run.highlight(Cursor_::new(line, col), Cursor_::new(line, col + 1))
                        else {
                            continue;
                        };
                        if let Some(rect) = bounds.intersection(&Rectangle {
                            x: origin.x + x,
                            y: top,
                            width,
                            height: row_height,
                        }) {
                            renderer.fill_quad(
                                renderer::Quad {
                                    bounds: rect,
                                    border: iced::Border {
                                        color,
                                        width: 1.0,
                                        radius: 2.0.into(),
                                    },
                                    ..renderer::Quad::default()
                                },
                                Color { a: 0.18, ..color },
                            );
                        }
                    }
                }
            }
        }

        if let Some(paint) = &self.diagnostics {
            for run in internal.editor.buffer().layout_runs() {
                if run.line_height <= 0.0 {
                    continue;
                }
                let top = bounds.y + padding.top + run.line_top;
                for mark in paint
                    .marks
                    .iter()
                    .filter(|m| (m.line..=m.end_line).contains(&run.line_i))
                {
                    let from = if run.line_i == mark.line { mark.col } else { 0 };
                    let to = if run.line_i == mark.end_line {
                        mark.end_col
                    } else {
                        run.text.len()
                    };
                    // An empty range is drawn under the next character.
                    let to = if to <= from {
                        run.text
                            .get(from..)
                            .and_then(|r| r.chars().next())
                            .map_or(from, |c| from + c.len_utf8())
                    } else {
                        to
                    };
                    let (from, to) = (from.min(run.text.len()), to.min(run.text.len()));
                    let Some((x, width)) =
                        run.highlight(Cursor_::new(run.line_i, from), Cursor_::new(run.line_i, to))
                    else {
                        continue;
                    };
                    if let Some(strength) = mark.wash {
                        if let Some(rect) = bounds.intersection(&Rectangle {
                            x: origin.x + x,
                            y: top,
                            width,
                            height: row_height,
                        }) {
                            renderer.fill_quad(
                                renderer::Quad {
                                    bounds: rect,
                                    border: iced::Border {
                                        radius: 0.0.into(),
                                        ..iced::Border::default()
                                    },
                                    ..renderer::Quad::default()
                                },
                                Color {
                                    a: strength,
                                    ..mark.color
                                },
                            );
                        }
                    }
                    // The wavy line under the text.
                    let base = top + row_height - 3.0;
                    let mut step = 0.0;
                    while mark.wavy && step < width {
                        let piece = Rectangle {
                            x: origin.x + x + step,
                            y: base
                                + if ((step / 2.0) as usize).is_multiple_of(2) {
                                    0.0
                                } else {
                                    1.5
                                },
                            width: 2.0_f32.min(width - step),
                            height: 1.2,
                        };
                        if let Some(piece) = bounds.intersection(&piece) {
                            renderer.fill_quad(
                                renderer::Quad {
                                    bounds: piece,
                                    ..renderer::Quad::default()
                                },
                                mark.color,
                            );
                        }
                        step += 2.0;
                    }
                    if mark.straight {
                        if let Some(line) = bounds.intersection(&Rectangle {
                            x: origin.x + x,
                            y: base + 0.5,
                            width,
                            height: 1.5,
                        }) {
                            renderer.fill_quad(
                                renderer::Quad {
                                    bounds: line,
                                    ..renderer::Quad::default()
                                },
                                mark.color,
                            );
                        }
                    }
                }
            }
        }

        // The lines at the edges stick out of the editor by a part of
        // theirs: cut at its own bounds, not at the window's.
        if let Some(clip) = bounds.intersection(viewport) {
            renderer.fill_editor(&internal.editor, origin, style.text_color, clip);
        }

        let translation = Vector::new(bounds.x + padding.left, bounds.y + padding.top);
        let caret_height = (size * 1.3).min(row_height);

        if state.is_focused {
            match internal.editor.selection() {
                Selection::Caret(position) => {
                    let position = position + translation;
                    // A blinking caret is off for a turn out of two.
                    let lit = !self.blink
                        || (state.caret_since.get().elapsed().as_millis() / BLINK.as_millis())
                            .is_multiple_of(2);

                    if lit && bounds.contains(position) {
                        // A letter of a fixed-width font is about 0.6 of its size wide.
                        let letter = size * 0.6;
                        let (x, y, width, height) = match self.caret_shape {
                            CaretShape::Bar => (
                                position.x,
                                // A caret a little shorter than the row,
                                // centred in it.
                                position.y + (row_height - caret_height) / 2.0,
                                2.0,
                                caret_height,
                            ),
                            CaretShape::Block => (
                                position.x,
                                position.y + (row_height - caret_height) / 2.0,
                                letter,
                                caret_height,
                            ),
                            CaretShape::Underline => (
                                position.x,
                                position.y + (row_height + caret_height) / 2.0 - 2.0,
                                letter,
                                2.0,
                            ),
                        };
                        let color = if self.caret_shape == CaretShape::Block {
                            // Over the letter: it stays readable.
                            Color {
                                a: 0.55,
                                ..self.style.value
                            }
                        } else {
                            self.style.value
                        };
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: Rectangle {
                                    x,
                                    y,
                                    width,
                                    height,
                                },
                                ..renderer::Quad::default()
                            },
                            color,
                        );
                    }
                }
                Selection::Range(ranges) => {
                    for range in ranges
                        .into_iter()
                        .filter_map(|range| bounds.intersection(&(range + translation)))
                    {
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: range,
                                ..renderer::Quad::default()
                            },
                            self.style.selection,
                        );
                    }
                }
            }
        }

        if state.is_focused && internal.extras_revision == internal.revision {
            for caret in internal.extras.iter() {
                let (from, to) = caret.span();
                for run in internal.editor.buffer().layout_runs() {
                    if run.line_height <= 0.0 {
                        continue;
                    }
                    let top = bounds.y + padding.top + run.line_top;
                    if caret.anchor.is_some() && (from.0..=to.0).contains(&run.line_i) {
                        let a = if run.line_i == from.0 { from.1 } else { 0 };
                        let b = if run.line_i == to.0 {
                            to.1
                        } else {
                            run.text.len()
                        };
                        if let Some((x, width)) =
                            run.highlight(Cursor_::new(run.line_i, a), Cursor_::new(run.line_i, b))
                        {
                            if let Some(rect) = bounds.intersection(&Rectangle {
                                x: origin.x + x,
                                y: top,
                                width,
                                height: row_height,
                            }) {
                                renderer.fill_quad(
                                    renderer::Quad {
                                        bounds: rect,
                                        ..renderer::Quad::default()
                                    },
                                    self.style.selection,
                                );
                            }
                        }
                    }
                    if caret.position.0 == run.line_i {
                        let x = if run.glyphs.is_empty() {
                            Some(0.0)
                        } else {
                            run.highlight(
                                Cursor_::new(run.line_i, caret.position.1),
                                Cursor_::new(run.line_i, caret.position.1),
                            )
                            .map(|(x, _)| x)
                        };
                        if let Some(x) = x {
                            if let Some(rect) = bounds.intersection(&Rectangle {
                                x: origin.x + x,
                                y: top + (row_height - caret_height) / 2.0,
                                width: 2.0,
                                height: caret_height,
                            }) {
                                renderer.fill_quad(
                                    renderer::Quad {
                                        bounds: rect,
                                        ..renderer::Quad::default()
                                    },
                                    self.style.value,
                                );
                            }
                        }
                    }
                }
            }
        }

        if let Some(gutter) = self.gutter {
            let extra = if self.annotations.is_some() {
                ANNOTATION_WIDTH
            } else {
                0.0
            };
            let width = gutter_width(size, internal.editor.line_count()) + extra;
            let column = Rectangle {
                x: bounds.x + self.padding.left,
                y: bounds.y,
                width,
                height: bounds.height,
            };
            let clip = column.intersection(viewport).unwrap_or(column);
            let mut previous = None;
            // One layout run per visual row: a wrapped line produces several
            // runs sharing a `line_i`, and only the first gets its number.
            for run in internal.editor.buffer().layout_runs() {
                if previous == Some(run.line_i) || run.line_height <= 0.0 {
                    continue;
                }
                previous = Some(run.line_i);

                if let Some(fold) = &self.folding {
                    if internal.regions.at(run.line_i).is_some() {
                        let folded = internal.folds.is_folded(run.line_i);
                        {
                            let side = row_height.min(CHEVRON_WIDTH - 2.0);
                            let button = Rectangle {
                                x: column.x + width - CHEVRON_WIDTH / 2.0 - side / 2.0,
                                y: bounds.y
                                    + padding.top
                                    + run.line_top
                                    + (row_height - side) / 2.0,
                                width: side,
                                height: side,
                            };
                            if let Some(visible) = clip.intersection(&button) {
                                renderer.fill_quad(
                                    renderer::Quad {
                                        bounds: visible,
                                        border: iced::Border {
                                            radius: 0.0.into(),
                                            ..iced::Border::default()
                                        },
                                        ..renderer::Quad::default()
                                    },
                                    if folded {
                                        fold.marker_background
                                    } else {
                                        Color {
                                            a: fold.marker_background.a * 0.6,
                                            ..fold.marker_background
                                        }
                                    },
                                );
                            }
                            renderer.fill_text(
                                text::Text {
                                    content: if folded { "▸" } else { "▾" }.to_string(),
                                    bounds: Size::new(CHEVRON_WIDTH, row_height),
                                    size: Pixels(size * 1.5),
                                    line_height: self.line_height,
                                    font: self.font.unwrap_or(Font::MONOSPACE),
                                    align_x: text::Alignment::Center,
                                    align_y: alignment::Vertical::Center,
                                    shaping: text::Shaping::Advanced,
                                    wrapping: text::Wrapping::None,
                                },
                                Point::new(
                                    column.x + width - CHEVRON_WIDTH / 2.0,
                                    bounds.y + padding.top + run.line_top + row_height / 2.0,
                                ),
                                if folded { fold.folded } else { fold.chevron },
                                clip,
                            );
                        }
                    }
                }

                if let Some(blame) = &self.annotations {
                    if let Some(note) = blame.lines.get(run.line_i) {
                        let strip = Rectangle {
                            x: column.x,
                            y: bounds.y + padding.top + run.line_top,
                            width: extra - 6.0,
                            height: row_height,
                        };
                        if let Some(visible) = clip.intersection(&strip) {
                            renderer.fill_quad(
                                renderer::Quad {
                                    bounds: visible,
                                    ..renderer::Quad::default()
                                },
                                note.tint,
                            );
                        }
                        renderer.fill_text(
                            text::Text {
                                content: note.text.clone(),
                                bounds: Size::new(extra - 16.0, row_height),
                                size: Pixels(size * 0.85),
                                line_height: self.line_height,
                                font: self.font.unwrap_or(Font::MONOSPACE),
                                align_x: text::Alignment::Left,
                                align_y: alignment::Vertical::Center,
                                shaping: text::Shaping::Advanced,
                                wrapping: text::Wrapping::None,
                            },
                            Point::new(
                                column.x + 6.0,
                                bounds.y + padding.top + run.line_top + row_height / 2.0,
                            ),
                            blame.text,
                            strip.intersection(&clip).unwrap_or(clip),
                        );
                    }
                }

                let number = (run.line_i + 1).to_string();
                renderer.fill_text(
                    text::Text {
                        content: number.clone(),
                        bounds: Size::new(width - CHEVRON_WIDTH, row_height),
                        size: Pixels(size),
                        line_height: self.line_height,
                        font: self.font.unwrap_or(Font::MONOSPACE),
                        align_x: text::Alignment::Right,
                        align_y: alignment::Vertical::Center,
                        shaping: text::Shaping::Basic,
                        wrapping: text::Wrapping::None,
                    },
                    // With right/centre alignment the position is the anchor of
                    // the text, not the corner of its bounds.
                    Point::new(
                        column.x + width - CHEVRON_WIDTH,
                        bounds.y + padding.top + run.line_top + row_height / 2.0,
                    ),
                    if run.line_i == cursor_line {
                        gutter.current
                    } else {
                        gutter.text
                    },
                    clip,
                );
            }
        }

        if let (Some(changes), Some(_)) = (&self.changes, self.gutter) {
            // Between the numbers and the text, on every row of a changed line.
            let extra = if self.annotations.is_some() {
                ANNOTATION_WIDTH
            } else {
                0.0
            };
            let x = bounds.x
                + self.padding.left
                + gutter_width(size, internal.editor.line_count())
                + extra
                + 1.0;
            let mut previous = None;
            for run in internal.editor.buffer().layout_runs() {
                if run.line_height <= 0.0 {
                    continue;
                }
                let first = previous != Some(run.line_i);
                previous = Some(run.line_i);
                let color = if changes.added.binary_search(&run.line_i).is_ok() {
                    Some(changes.added_color)
                } else if changes.modified.binary_search(&run.line_i).is_ok() {
                    Some(changes.modified_color)
                } else {
                    None
                };
                let y = bounds.y + padding.top + run.line_top;
                if let Some(color) = color {
                    let bar = Rectangle {
                        x,
                        y,
                        width: 3.0,
                        height: row_height,
                    };
                    if let Some(bar) = bounds.intersection(&bar) {
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: bar,
                                ..renderer::Quad::default()
                            },
                            color,
                        );
                    }
                }
                // Lines removed just before this one: a small wedge on its top edge.
                if first && changes.deleted.binary_search(&run.line_i).is_ok() {
                    let wedge = Rectangle {
                        x,
                        y: y - 1.0,
                        width: 7.0,
                        height: 2.0,
                    };
                    if let Some(wedge) = bounds.intersection(&wedge) {
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: wedge,
                                ..renderer::Quad::default()
                            },
                            changes.deleted_color,
                        );
                    }
                }
            }
        }

        if let (Some(runs), Some(_)) = (&self.runs, self.gutter) {
            let x = bounds.x
                + self.padding.left
                + if self.annotations.is_some() {
                    ANNOTATION_WIDTH
                } else {
                    0.0
                };
            let mut previous = None;
            for run in internal.editor.buffer().layout_runs() {
                if previous == Some(run.line_i) || run.line_height <= 0.0 {
                    continue;
                }
                previous = Some(run.line_i);
                if runs.lines.binary_search(&run.line_i).is_err() {
                    continue;
                }
                renderer.fill_text(
                    text::Text {
                        content: "▶".to_string(),
                        bounds: Size::new(RUN_WIDTH, row_height),
                        size: Pixels(size * 0.85),
                        line_height: self.line_height,
                        font: self.font.unwrap_or(Font::MONOSPACE),
                        align_x: text::Alignment::Center,
                        align_y: alignment::Vertical::Center,
                        shaping: text::Shaping::Advanced,
                        wrapping: text::Wrapping::None,
                    },
                    Point::new(
                        x + RUN_WIDTH / 2.0,
                        bounds.y + padding.top + run.line_top + row_height / 2.0,
                    ),
                    runs.color,
                    bounds,
                );
            }
        }

        if let Some(marks) = &self.bookmarks {
            // A small flag at the left edge of the gutter (or of the text,
            // without line numbers), on the first row of each marked line.
            let x = bounds.x
                + self.padding.left
                + BOOKMARK_LEFT
                + if self.annotations.is_some() {
                    ANNOTATION_WIDTH
                } else {
                    0.0
                };
            let mut previous = None;
            for run in internal.editor.buffer().layout_runs() {
                if previous == Some(run.line_i) || run.line_height <= 0.0 {
                    continue;
                }
                previous = Some(run.line_i);
                // A run mark takes the place of the flag on its line (the
                // minimap still shows the bookmark).
                let runs = self.runs.as_ref().filter(|_| self.gutter.is_some());
                if marks.lines.binary_search(&run.line_i).is_err()
                    || runs.is_some_and(|r| r.lines.binary_search(&run.line_i).is_ok())
                {
                    continue;
                }
                // The ribbon of the bookmarks panel: a body with a notch cut
                // in its foot, in 2 px steps.
                let height = 12.0_f32.min(row_height);
                let top = bounds.y + padding.top + run.line_top + (row_height - height) / 2.0;
                let width = BOOKMARK_WIDTH;
                let body = height - 6.0;
                let mut pieces = vec![(0.0, 0.0, width, body)];
                for (step, gap) in [2.0_f32, 4.0, 6.0].into_iter().enumerate() {
                    let y = body + step as f32 * 2.0;
                    let side = (width - gap) / 2.0;
                    pieces.push((0.0, y, side, 2.0));
                    pieces.push((width - side, y, side, 2.0));
                }
                for (dx, dy, w, h) in pieces {
                    let piece = Rectangle {
                        x: x + dx,
                        y: top + dy,
                        width: w,
                        height: h,
                    };
                    if let Some(piece) = bounds.intersection(&piece) {
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: piece,
                                ..renderer::Quad::default()
                            },
                            marks.color,
                        );
                    }
                }
            }
        }

        // After a folded block's header, a marker for what is hidden.
        if let Some(fold) = &self.folding {
            let runs: Vec<_> = internal.editor.buffer().layout_runs().collect();
            for (i, run) in runs.iter().enumerate() {
                let last_row = runs.get(i + 1).is_none_or(|next| next.line_i != run.line_i);
                if !last_row || run.line_height <= 0.0 || !internal.folds.is_folded(run.line_i) {
                    continue;
                }
                let height = (row_height - 8.0).max(6.0);
                let pill = Rectangle {
                    x: origin.x + run.line_w + 8.0,
                    y: bounds.y + padding.top + run.line_top + (row_height - height) / 2.0,
                    width: 26.0,
                    height,
                };
                if let Some(visible) = bounds.intersection(&pill) {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: visible,
                            border: iced::Border {
                                radius: 0.0.into(),
                                ..iced::Border::default()
                            },
                            ..renderer::Quad::default()
                        },
                        fold.marker_background,
                    );
                    renderer.fill_text(
                        text::Text {
                            content: "⋯".to_string(),
                            bounds: pill.size(),
                            size: Pixels(size * 0.9),
                            line_height: self.line_height,
                            font: self.font.unwrap_or(Font::MONOSPACE),
                            align_x: text::Alignment::Center,
                            align_y: alignment::Vertical::Center,
                            shaping: text::Shaping::Advanced,
                            wrapping: text::Wrapping::None,
                        },
                        pill.center(),
                        fold.folded,
                        visible,
                    );
                }
            }
        }

        // What the chevron under the pointer can do, in a layer of its own
        // (text and quads of the layer below would hide it).
        if let (Some(line), Some(fold)) = (state.hovered_fold, &self.folding) {
            let top = internal
                .editor
                .buffer()
                .layout_runs()
                .find(|run| run.line_i == line && run.line_height > 0.0)
                .map(|run| bounds.y + padding.top + run.line_top);
            if let Some(top) = top.filter(|_| !fold.tooltip.is_empty()) {
                let text_size = 12.0;
                let row = 18.0;
                let pad = 8.0;
                let chars = fold.tooltip.iter().map(|l| l.chars().count()).max();
                let width = chars.unwrap_or(0) as f32 * text_size * 0.66 + 2.0 * pad;
                let height = fold.tooltip.len() as f32 * row + 2.0 * pad;
                let x = bounds.x + padding.left + 4.0;
                let y = (top + row_height + 2.0).min(bounds.y + bounds.height - height - 4.0);
                let card = Rectangle {
                    x,
                    y,
                    width,
                    height,
                };
                renderer.with_layer(bounds, |renderer| {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: card,
                            border: iced::Border {
                                color: fold.tooltip_border,
                                width: 1.0,
                                radius: 0.0.into(),
                            },
                            ..renderer::Quad::default()
                        },
                        fold.tooltip_background,
                    );
                    for (i, line) in fold.tooltip.iter().enumerate() {
                        renderer.fill_text(
                            text::Text {
                                content: line.clone(),
                                bounds: Size::new(width - 2.0 * pad, row),
                                size: Pixels(text_size),
                                line_height: LineHeight::Absolute(Pixels(row)),
                                font: self.font.unwrap_or(Font::MONOSPACE),
                                align_x: text::Alignment::Left,
                                align_y: alignment::Vertical::Top,
                                shaping: text::Shaping::Advanced,
                                wrapping: text::Wrapping::None,
                            },
                            Point::new(x + pad, y + pad + i as f32 * row),
                            fold.tooltip_text,
                            card,
                        );
                    }
                });
            }
        }

        // What the pointer on a blame line says of its commit.
        let note_due = state
            .note_since
            .get()
            .is_some_and(|since| since.elapsed() >= NOTE_DELAY);
        if let (Some(line), Some(notes), true) = (state.hovered_note, &self.annotations, note_due) {
            let lines = notes
                .lines
                .get(line)
                .and_then(|n| n.details)
                .and_then(|i| notes.details.get(i));
            let top = internal
                .editor
                .buffer()
                .layout_runs()
                .find(|run| run.line_i == line && run.line_height > 0.0)
                .map(|run| bounds.y + padding.top + run.line_top);
            if let (Some(top), Some(lines)) = (top, lines) {
                let text_size = 12.5;
                let row = 18.0;
                let pad = 10.0;
                let chars = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
                let width = (chars as f32 * text_size * 0.6 + 2.0 * pad).min(bounds.width - 20.0);
                let height = lines.len() as f32 * row + 2.0 * pad;
                let x = bounds.x + self.padding.left + 12.0;
                let y = (top + row_height + 2.0)
                    .min(bounds.y + bounds.height - height - 4.0)
                    .max(bounds.y);
                let card = Rectangle {
                    x,
                    y,
                    width,
                    height,
                };
                renderer.with_layer(bounds, |renderer| {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: card,
                            border: iced::Border {
                                color: notes.card_border,
                                width: 1.0,
                                radius: 0.0.into(),
                            },
                            ..renderer::Quad::default()
                        },
                        notes.card_background,
                    );
                    for (i, text_line) in lines.iter().enumerate() {
                        renderer.fill_text(
                            text::Text {
                                content: text_line.clone(),
                                bounds: Size::new(width - 2.0 * pad, row),
                                size: Pixels(text_size),
                                line_height: LineHeight::Absolute(Pixels(row)),
                                font: self.font.unwrap_or(Font::MONOSPACE),
                                align_x: text::Alignment::Left,
                                align_y: alignment::Vertical::Top,
                                shaping: text::Shaping::Advanced,
                                wrapping: text::Wrapping::None,
                            },
                            Point::new(x + pad, y + pad + i as f32 * row),
                            // The hash is drawn like a link.
                            if i == 0 { notes.link } else { notes.card_text },
                            card,
                        );
                    }
                });
            }
        }

        if let (Some(changes), Some(rect)) = (
            &self.changes,
            self.revert_rect_in(&internal.editor, padding, size),
        ) {
            let rect = Rectangle {
                x: bounds.x + rect.x,
                y: bounds.y + rect.y,
                ..rect
            };
            renderer.with_layer(bounds, |renderer| {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: rect,
                        border: iced::Border {
                            color: changes.popup_border,
                            width: 1.0,
                            radius: 0.0.into(),
                        },
                        ..renderer::Quad::default()
                    },
                    changes.popup_background,
                );
                renderer.fill_text(
                    text::Text {
                        content: "↶".to_string(),
                        bounds: rect.size(),
                        size: Pixels(size * 1.3),
                        line_height: LineHeight::Absolute(Pixels(rect.height)),
                        font: self.font.unwrap_or(Font::MONOSPACE),
                        align_x: text::Alignment::Center,
                        align_y: alignment::Vertical::Center,
                        shaping: text::Shaping::Advanced,
                        wrapping: text::Wrapping::None,
                    },
                    rect.center(),
                    changes.popup_text,
                    rect,
                );
            });
        }

        if let Some(minimap) = self.minimap {
            self.draw_minimap(
                renderer,
                &internal.editor,
                (internal.id, internal.revision),
                internal.minimap_kept.replace((usize::MAX, usize::MAX)),
                &state.minimap_cache,
                minimap_rect(bounds),
                minimap,
                regex.as_deref(),
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let is_disabled = self.on_edit.is_none();
        let state = tree.state.downcast_ref::<State<Highlighter>>();

        let on_revert_button = cursor.position_in(layout.bounds()).is_some_and(|at| {
            let padding = self.text_padding(renderer, self.content.line_count());
            self.revert_rect(padding, renderer)
                .is_some_and(|r| r.contains(at))
        });
        if (self.minimap.is_some() && cursor.is_over(minimap_rect(layout.bounds())))
            || on_revert_button
        {
            mouse::Interaction::Pointer
        } else if let Some(at) = cursor
            .position_in(layout.bounds())
            .filter(|_| self.gutter.is_some())
            .filter(|at| {
                // Left of the text: the gutter (and the blame column).
                at.x < self.text_padding(renderer, self.content.line_count()).left
            })
        {
            let padding = self.text_padding(renderer, self.content.line_count());
            self.gutter_interaction(at, padding, renderer)
        } else if cursor.is_over(layout.bounds()) {
            if is_disabled {
                mouse::Interaction::NotAllowed
            } else if self.on_definition.is_some() && state.modifiers.command() {
                // A click now goes to the definition.
                mouse::Interaction::Pointer
            } else {
                mouse::Interaction::Text
            }
        } else {
            mouse::Interaction::default()
        }
    }
}

impl<'a, Highlighter, Message, Theme> From<CodeEditor<'a, Highlighter, Message, Theme>>
    for Element<'a, Message, Theme, iced::Renderer>
where
    Highlighter: text::Highlighter,
    Message: 'a,
    Theme: 'a,
{
    fn from(editor: CodeEditor<'a, Highlighter, Message, Theme>) -> Self {
        Self::new(editor)
    }
}

enum Update {
    Click(mouse::Click),
    Scroll(f32),
    Unfocus,
    Release,
    Action(Action),
    Copy,
    Cut,
    Paste,
    /// Ctrl (Option on macOS) with Backspace or Delete: the word before or
    /// after the cursor goes.
    DeleteWord(Edit, Motion),
}

/// The bracket at the cursor (or just before it) and the one it closes or
/// opens, as (line, byte) positions; it looks a few thousand characters far.
fn bracket_pair(editor: &Editor) -> Option<((usize, usize), (usize, usize))> {
    const REACH: usize = 20_000;
    let cursor = editor.cursor();
    let (line, col) = (cursor.position.line, cursor.position.column);
    let text = editor.line(line)?.text;
    let after = text
        .get(col..)
        .and_then(|t| t.chars().next())
        .map(|c| (c, col));
    let before = text
        .get(..col)
        .and_then(|t| t.chars().next_back())
        .map(|c| (c, col - c.len_utf8()));
    for (ch, at) in [after, before].into_iter().flatten() {
        let (open, close, forward) = match ch {
            '(' => ('(', ')', true),
            '[' => ('[', ']', true),
            '{' => ('{', '}', true),
            ')' => ('(', ')', false),
            ']' => ('[', ']', false),
            '}' => ('{', '}', false),
            _ => continue,
        };
        let mut depth = 0i32;
        let mut budget = REACH;
        if forward {
            for l in line..editor.line_count() {
                let t = editor.line(l)?.text;
                let from = if l == line { at } else { 0 };
                for (i, c) in t.get(from..)?.char_indices() {
                    budget = budget.checked_sub(1)?;
                    if c == open {
                        depth += 1;
                    } else if c == close {
                        depth -= 1;
                        if depth == 0 {
                            return Some(((line, at), (l, from + i)));
                        }
                    }
                }
            }
        } else {
            for l in (0..=line).rev() {
                let t = editor.line(l)?.text;
                let to = if l == line { at + 1 } else { t.len() };
                for (i, c) in t.get(..to)?.char_indices().rev() {
                    budget = budget.checked_sub(1)?;
                    if c == close {
                        depth += 1;
                    } else if c == open {
                        depth -= 1;
                        if depth == 0 {
                            return Some(((l, i), (line, at)));
                        }
                    }
                }
            }
        }
    }
    None
}

impl Update {
    fn from_event<H: Highlighter>(
        event: &Event,
        state: &State<H>,
        bounds: Rectangle,
        padding: Padding,
        cursor: mouse::Cursor,
    ) -> Option<Self> {
        let action = |action| Some(Update::Action(action));
        let edit = |edit| action(Action::Edit(edit));
        // Positions are relative to the text area, past the padding.
        let inset = Vector::new(padding.left, padding.top);

        match event {
            Event::Mouse(event) => match event {
                mouse::Event::ButtonPressed(mouse::Button::Left) => {
                    if let Some(cursor_position) = cursor.position_in(bounds) {
                        let click = mouse::Click::new(
                            cursor_position - inset,
                            mouse::Button::Left,
                            state.last_click,
                        );
                        Some(Update::Click(click))
                    } else if state.is_focused {
                        Some(Update::Unfocus)
                    } else {
                        None
                    }
                }
                mouse::Event::ButtonReleased(mouse::Button::Left) => Some(Update::Release),
                mouse::Event::CursorMoved { .. } => match state.drag_click {
                    Some(mouse::click::Kind::Single) => {
                        let cursor_position = cursor.position_in(bounds)? - inset;
                        action(Action::Drag(cursor_position))
                    }
                    _ => None,
                },
                mouse::Event::WheelScrolled { delta } if cursor.is_over(bounds) => {
                    Some(Update::Scroll(match delta {
                        mouse::ScrollDelta::Lines { y, .. } => {
                            if y.abs() > 0.0 {
                                y.signum() * -(y.abs() * 4.0).max(1.0)
                            } else {
                                0.0
                            }
                        }
                        mouse::ScrollDelta::Pixels { y, .. } => -y / 4.0,
                    }))
                }
                _ => None,
            },
            Event::Keyboard(event) => match event {
                keyboard::Event::KeyPressed {
                    key,
                    modifiers,
                    text,
                    ..
                } if state.is_focused => {
                    match key.as_ref() {
                        keyboard::Key::Named(key::Named::Enter) => {
                            return edit(Edit::Enter);
                        }
                        keyboard::Key::Named(key::Named::Backspace) => {
                            if is_jump_modifier_pressed(*modifiers) {
                                return Some(Self::DeleteWord(Edit::Backspace, Motion::WordLeft));
                            }
                            return edit(Edit::Backspace);
                        }
                        keyboard::Key::Named(key::Named::Delete) => {
                            if is_jump_modifier_pressed(*modifiers) {
                                return Some(Self::DeleteWord(Edit::Delete, Motion::WordRight));
                            }
                            return edit(Edit::Delete);
                        }
                        // Escape belongs to the app (back to one cursor,
                        // popups closed); the editor keeps the focus so that
                        // typing goes on right after it.
                        keyboard::Key::Named(key::Named::Escape) => {
                            return None;
                        }
                        keyboard::Key::Character("c") if modifiers.command() => {
                            return Some(Self::Copy);
                        }
                        keyboard::Key::Character("x") if modifiers.command() => {
                            return Some(Self::Cut);
                        }
                        keyboard::Key::Character("v")
                            if modifiers.command() && !modifiers.alt() =>
                        {
                            return Some(Self::Paste);
                        }
                        _ => {}
                    }

                    // A shortcut (Ctrl/Cmd+key) types nothing; AltGr, which
                    // some systems report as Ctrl+Alt, still does.
                    // Neither does Alt+key, but on macOS, where it types
                    // characters (AltGr is not Alt elsewhere).
                    let typing_shortcut = (modifiers.command() && !modifiers.alt())
                        || (!cfg!(target_os = "macos") && modifiers.alt() && !modifiers.command());
                    if let Some(text) = text {
                        if let Some(c) = text.chars().find(|c| !c.is_control()) {
                            if typing_shortcut {
                                return None;
                            }
                            return edit(Edit::Insert(c));
                        }
                    }

                    if let keyboard::Key::Named(named_key) = key.as_ref() {
                        // Alt+Up / Alt+Down move the line, Alt+Left / Alt+Right
                        // go back and forward (app shortcuts). On macOS Alt+arrows
                        // move by word, as before.
                        let app_arrow = if cfg!(target_os = "macos") {
                            matches!(named_key, key::Named::ArrowUp | key::Named::ArrowDown)
                        } else {
                            matches!(
                                named_key,
                                key::Named::ArrowUp
                                    | key::Named::ArrowDown
                                    | key::Named::ArrowLeft
                                    | key::Named::ArrowRight
                            )
                        };
                        if modifiers.alt() && app_arrow {
                            return None;
                        }
                        if let Some(motion) = motion(named_key) {
                            let motion = if is_jump_modifier_pressed(*modifiers) {
                                motion.widen()
                            } else {
                                motion
                            };

                            return action(if modifiers.shift() {
                                Action::Select(motion)
                            } else {
                                Action::Move(motion)
                            });
                        }
                    }

                    None
                }
                _ => None,
            },
            _ => None,
        }
    }
}

/// The edit that takes the cut text away. With several cursors, Delete
/// would also remove the next character at the cursors without a
/// selection; pasting nothing empties the selections and leaves those
/// cursors alone.
fn cut_edit(content: &Content) -> Edit {
    if content.extra_carets().is_empty() {
        Edit::Delete
    } else {
        Edit::Paste(Arc::new(String::new()))
    }
}

/// A key the open list of completions takes: the arrows up and down, Page
/// Up/Down, Enter, Tab and Escape, without Ctrl or Alt.
fn completion_key(event: &Event) -> bool {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event else {
        return false;
    };
    !modifiers.command()
        && !modifiers.alt()
        && matches!(
            key.as_ref(),
            keyboard::Key::Named(
                key::Named::ArrowUp
                    | key::Named::ArrowDown
                    | key::Named::PageUp
                    | key::Named::PageDown
                    | key::Named::Enter
                    | key::Named::Tab
                    | key::Named::Escape
            )
        )
}

/// Whether the editor itself handles this key combination (a shortcut bound
/// to it could never fire while the editor has the focus). `key` is the
/// name an app shortcut uses.
pub fn consumes_key(key: &str, ctrl: bool, alt: bool) -> bool {
    match key {
        "Return" | "Backspace" | "Delete" | "Home" | "End" | "PageUp" | "PageDown" => true,
        // Alt+arrows are left to the app (see `Update::from_event`).
        "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" => !alt,
        "c" | "x" | "v" => ctrl && !alt,
        _ => false,
    }
}

fn motion(key: key::Named) -> Option<Motion> {
    match key {
        key::Named::ArrowLeft => Some(Motion::Left),
        key::Named::ArrowRight => Some(Motion::Right),
        key::Named::ArrowUp => Some(Motion::Up),
        key::Named::ArrowDown => Some(Motion::Down),
        key::Named::Home => Some(Motion::Home),
        key::Named::End => Some(Motion::End),
        key::Named::PageUp => Some(Motion::PageUp),
        key::Named::PageDown => Some(Motion::PageDown),
        _ => None,
    }
}

fn is_jump_modifier_pressed(modifiers: keyboard::Modifiers) -> bool {
    if cfg!(target_os = "macos") {
        modifiers.alt()
    } else {
        modifiers.control()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_text_is_not_laid_out_as_a_whole() {
        use iced::advanced::text::Editor as _;
        let text = "let value = some_call(first, second); // a comment\n".repeat(100_000);
        let started = std::time::Instant::now();
        let mut content = Content::with_text(&text);
        let lay_out = |content: &mut Content| {
            content.0.get_mut().editor.update(
                Size::new(800.0, 600.0),
                Font::MONOSPACE,
                Pixels(14.0),
                LineHeight::default(),
                text::Wrapping::Word,
                &mut highlighter::PlainText,
            );
        };
        let laid_out = |content: &Content| {
            let internal = content.0.borrow();
            let lines = &internal.editor.buffer().lines;
            lines.iter().filter(|l| l.layout_opt().is_some()).count()
        };
        lay_out(&mut content);
        eprintln!(
            "opened in {:?}, {} lines laid out",
            started.elapsed(),
            laid_out(&content)
        );
        assert!(laid_out(&content) < 200);

        // The end of the file, a jump to a line, and back: only what shows.
        content.perform(Action::Move(Motion::DocumentEnd));
        lay_out(&mut content);
        assert!(content.line_at_y(1.0).unwrap() > 99_900);
        content.select_bytes(50_000, 0, 0);
        lay_out(&mut content);
        assert!((49_900..=50_000).contains(&content.line_at_y(1.0).unwrap()));
        content.perform(Action::Scroll { lines: 30_000 });
        lay_out(&mut content);
        assert!(content.line_at_y(1.0).unwrap() > 79_000);
        content.perform(Action::Scroll { lines: -70_000 });
        lay_out(&mut content);
        assert!(content.line_at_y(1.0).unwrap() < 11_000);
        assert!(laid_out(&content) < 1_000, "{}", laid_out(&content));

        // The cursor, far from what shows, after every line lost its layout
        // (a change of font): asking where it is must not fail.
        content.0.get_mut().editor.update(
            Size::new(800.0, 600.0),
            Font::DEFAULT,
            Pixels(14.0),
            LineHeight::default(),
            text::Wrapping::Word,
            &mut highlighter::PlainText,
        );
        let _ = content.0.borrow().editor.selection();
    }

    #[test]
    fn home_goes_to_the_text_of_the_line_then_to_its_start() {
        let mut content = Content::with_text("fn a() {\n    let x = 1;\n    \n}\n");
        let press = |content: &mut Content, action| {
            content.perform(action);
            (content.cursor_position(), content.selection())
        };
        content.select_bytes(1, 9, 0);
        let home = || Action::Move(Motion::Home);
        assert_eq!(press(&mut content, home()).0, (1, 4));
        assert_eq!(press(&mut content, home()).0, (1, 0));
        assert_eq!(press(&mut content, home()).0, (1, 4));
        // With Shift, the selection follows, and goes when it comes back.
        content.select_bytes(1, 9, 0);
        let select = || Action::Select(Motion::Home);
        assert_eq!(
            press(&mut content, select()),
            ((1, 4), Some("let x".to_string()))
        );
        assert_eq!(
            press(&mut content, select()),
            ((1, 0), Some("    let x".to_string()))
        );
        content.select_bytes(1, 4, 0);
        press(&mut content, Action::Select(Motion::Right));
        assert_eq!(press(&mut content, select()), ((1, 4), None));
        // Without indentation, and on a line of blanks: the start.
        content.select_bytes(0, 5, 0);
        assert_eq!(press(&mut content, home()).0, (0, 0));
        content.select_bytes(2, 4, 0);
        assert_eq!(press(&mut content, home()).0, (2, 0));
    }

    #[test]
    fn python_goes_back_a_level_after_what_leaves_the_block() {
        let enter = |before: &str, after: &str, python| {
            smart_enter(before, after, "        ", "    ", python)
                .0
                .len()
        };
        for line in [
            "        return",
            "        return a + b",
            "        return \"(\"  # done",
            "        raise ValueError('x')",
            "        pass",
            "        break",
            "        continue",
        ] {
            assert_eq!(enter(line, "", true), 4, "{line}");
        }
        // Not over several lines, nor in the middle of one, nor a name that
        // starts the same, nor in another language.
        assert_eq!(enter("        return (", "", true), 12);
        assert_eq!(enter("        return [a,", "", true), 8);
        assert_eq!(enter("        return a \\", "", true), 8);
        assert_eq!(enter("        return ", "value", true), 8);
        assert_eq!(enter("        returned = 1", "", true), 8);
        assert_eq!(enter("        return", "", false), 8);
        assert_eq!(smart_enter("pass", "", "", "    ", true).0, "");
    }

    #[test]
    fn a_selection_from_far_above_the_view_is_drawn_where_the_lines_are() {
        use iced::advanced::text::editor::{Editor as _, Selection};
        let mut content = Content::with_text(&"abc\n".repeat(5_000));
        let lay_out = |content: &mut Content| {
            content.0.get_mut().editor.update(
                Size::new(800.0, 600.0),
                Font::MONOSPACE,
                Pixels(10.0),
                LineHeight::Absolute(Pixels(20.0)),
                text::Wrapping::Word,
                &mut highlighter::PlainText,
            );
        };
        lay_out(&mut content);
        content.perform(Action::SelectAll);
        lay_out(&mut content);
        let Selection::Range(regions) = content.0.borrow().editor.selection() else {
            panic!("a selection");
        };
        // The rows that show are highlighted where they are.
        let shown: Vec<f32> = regions
            .iter()
            .map(|r| r.y)
            .filter(|y| (0.0..580.0).contains(y))
            .collect();
        assert!(shown.len() >= 28, "{shown:?}");
        assert!(shown.windows(2).all(|w| (w[1] - w[0] - 20.0).abs() < 0.1));
    }

    /// The real widget: clicked, it takes the keys; once something else
    /// has the keyboard (a terminal that just opened), it takes none.
    #[test]
    fn an_editor_hears_nothing_while_the_keys_are_taken() {
        use iced_test::core::renderer::Headless;
        use iced_test::runtime::user_interface::{Cache, UserInterface};
        let content = Content::with_text("abc");
        let mut renderer = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(<iced::Renderer as Headless>::new(
                Font::DEFAULT,
                Pixels(14.0),
                Some("tiny-skia"),
            ))
            .expect("a renderer without a screen");
        let mut cache = Cache::default();
        let mut run = |taken: bool, events: &[Event]| -> usize {
            set_keys_taken(taken);
            let editor: iced::Element<'_, Action> = CodeEditor::new(&content)
                .height(Length::Fill)
                .on_action(|action| action)
                .into();
            let mut ui = UserInterface::build(
                editor,
                Size::new(300.0, 100.0),
                std::mem::take(&mut cache),
                &mut renderer,
            );
            let mut actions = Vec::new();
            let _ = ui.update(
                events,
                mouse::Cursor::Available(Point::new(20.0, 10.0)),
                &mut renderer,
                &mut iced::advanced::clipboard::Null,
                &mut actions,
            );
            cache = ui.into_cache();
            set_keys_taken(false);
            actions
                .iter()
                .filter(|a| !matches!(a, Action::Click(_)))
                .count()
        };
        let click = [Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))];
        let enter = [key_event(key::Named::Enter, keyboard::Modifiers::empty())];
        run(false, &click);
        assert_eq!(run(false, &enter), 1, "clicked, it takes the keys");
        assert_eq!(run(true, &enter), 0, "the keys are a terminal's");
        // And it stays without them until clicked again.
        assert_eq!(run(false, &enter), 0);
        run(false, &click);
        assert_eq!(run(false, &enter), 1);
    }

    fn key_event(key: key::Named, modifiers: keyboard::Modifiers) -> Event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key),
            modified_key: keyboard::Key::Named(key),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })
    }

    const JSON: &str = "{\n  \"a\": [\n    1,\n    2\n  ],\n  \"b\": 1\n}\n";

    fn json_kind() -> Kind {
        Kind::of(Some("json"))
    }

    /// A text with its inner array folded: lines 2 and 3 are hidden.
    fn folded_json() -> Content {
        let mut content = Content::with_text(JSON);
        content.select_bytes(1, 0, 0);
        content.fold(json_kind(), FoldCommand::AtCursor);
        content
    }

    #[test]
    fn folding_the_block_at_the_cursor_hides_its_lines() {
        let content = folded_json();
        assert_eq!(content.hidden_lines(), vec![2..4]);
        content.fold(json_kind(), FoldCommand::AtCursor);
        assert!(content.hidden_lines().is_empty());
    }

    #[test]
    fn fold_all_and_a_click_on_a_chevron() {
        let content = Content::with_text(JSON);
        content.fold(json_kind(), FoldCommand::All(true));
        assert_eq!(content.hidden_lines(), vec![1..6]);
        content.fold(json_kind(), FoldCommand::All(false));
        content.fold(json_kind(), FoldCommand::Line(1, Scope::One));
        assert_eq!(content.hidden_lines(), vec![2..4]);
    }

    #[test]
    fn folding_moves_a_cursor_that_was_inside_to_the_header() {
        let mut content = Content::with_text(JSON);
        content.select_bytes(2, 1, 0);
        content.fold(json_kind(), FoldCommand::All(true));
        assert_eq!(content.cursor_position(), (0, 1));
    }

    #[test]
    fn a_fold_follows_the_lines_added_above_it() {
        let mut content = folded_json();
        content.select_bytes(0, 0, 0);
        content.perform(Action::Edit(Edit::Enter));
        content.fold(json_kind(), FoldCommand::Line(99, Scope::One));
        assert_eq!(content.hidden_lines(), vec![3..5]);
    }

    #[test]
    fn jumping_into_a_fold_opens_it() {
        let mut content = folded_json();
        content.select_bytes(3, 0, 0);
        content.fold(json_kind(), FoldCommand::Line(99, Scope::One));
        assert!(content.hidden_lines().is_empty());
    }

    fn focused_state() -> State<highlighter::PlainText> {
        State {
            is_focused: true,
            caret_since: std::cell::Cell::new(std::time::Instant::now()),
            last_click: None,
            drag_click: None,
            partial_scroll: 0.0,
            minimap_drag: false,
            column_anchor: None,
            modifiers: keyboard::Modifiers::default(),
            hovered_fold: None,
            hovered_note: None,
            note_since: std::cell::Cell::new(None),
            completion_anchor: None,
            anchor_retold: false,
            hovered_diag: None,
            diag_since: None,
            diag_shown: false,
            hovered_symbol: None,
            symbol_since: None,
            symbol_shown: false,
            highlighter: RefCell::new(highlighter::PlainText::new(&())),
            highlighter_settings: (),
            highlighter_format_address: 0,
            content_id: 0,
            minimap_cache: RefCell::default(),
        }
    }

    #[test]
    fn ctrl_backspace_and_ctrl_delete_ask_for_a_word() {
        let jump = if cfg!(target_os = "macos") {
            keyboard::Modifiers::ALT
        } else {
            keyboard::Modifiers::CTRL
        };
        for (key, motion) in [
            (key::Named::Backspace, Motion::WordLeft),
            (key::Named::Delete, Motion::WordRight),
        ] {
            assert!(matches!(
                from_key(key, jump),
                Some(Update::DeleteWord(_, m)) if m == motion
            ));
            assert!(matches!(
                from_key(key, keyboard::Modifiers::default()),
                Some(Update::Action(Action::Edit(_)))
            ));
        }
    }

    fn from_key(key: key::Named, modifiers: keyboard::Modifiers) -> Option<Update> {
        Update::from_event(
            &key_event(key, modifiers),
            &focused_state(),
            Rectangle::new(Point::ORIGIN, Size::new(100.0, 100.0)),
            Padding::ZERO,
            mouse::Cursor::Unavailable,
        )
    }

    #[test]
    fn alt_arrows_reach_the_app_but_plain_arrows_move_the_cursor() {
        assert!(from_key(key::Named::ArrowUp, keyboard::Modifiers::ALT).is_none());
        assert!(from_key(key::Named::ArrowDown, keyboard::Modifiers::ALT).is_none());
        assert!(matches!(
            from_key(key::Named::ArrowUp, keyboard::Modifiers::empty()),
            Some(Update::Action(Action::Move(Motion::Up)))
        ));
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn alt_and_a_letter_types_nothing_but_alt_gr_does() {
        let typed = |modifiers| {
            Update::from_event(
                &Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Character("j".into()),
                    modified_key: keyboard::Key::Character("j".into()),
                    physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
                    location: keyboard::Location::Standard,
                    modifiers,
                    text: Some("j".into()),
                    repeat: false,
                }),
                &focused_state(),
                Rectangle::new(Point::ORIGIN, Size::new(100.0, 100.0)),
                Padding::ZERO,
                mouse::Cursor::Unavailable,
            )
        };
        assert!(typed(keyboard::Modifiers::ALT).is_none());
        // Windows tells AltGr as Ctrl+Alt.
        assert!(typed(keyboard::Modifiers::CTRL | keyboard::Modifiers::ALT).is_some());
        assert!(typed(keyboard::Modifiers::empty()).is_some());
    }

    #[test]
    fn escape_is_left_to_the_app_and_keeps_the_focus() {
        assert!(from_key(key::Named::Escape, keyboard::Modifiers::empty()).is_none());
    }

    #[test]
    fn consumed_keys_are_known() {
        assert!(!consumes_key("ArrowUp", false, true));
        assert!(!consumes_key("ArrowLeft", false, true));
        assert!(consumes_key("ArrowLeft", false, false));
        assert!(consumes_key("ArrowUp", false, false));
        assert!(consumes_key("c", true, false));
        assert!(!consumes_key("d", true, false));
    }

    #[test]
    fn minimap_lines_fit_the_height_but_never_exceed_two_pixels() {
        assert_eq!(minimap_scale(10, 800.0), 2.0);
        // 1000 lines in 800 - 16 px.
        assert!((minimap_scale(1000, 800.0) - 0.784).abs() < 1e-3);
        assert!(minimap_scale(0, 800.0) > 0.0);
    }

    #[test]
    fn minimap_position_maps_back_to_a_line() {
        let scale = minimap_scale(1000, 800.0);
        assert_eq!(minimap_line_at(0.0, scale, 1000), 0);
        assert_eq!(minimap_line_at(800.0, scale, 1000), 999);
        let y = MINIMAP_INSET + 500.0 * scale + 0.1;
        assert_eq!(minimap_line_at(y, scale, 1000), 500);
        assert_eq!(minimap_line_at(5.0, 2.0, 0), 0);
    }

    #[test]
    fn minimap_span_counts_indentation_but_not_blank_lines() {
        assert_eq!(minimap_span("fn main() {"), Some((0, 11)));
        assert_eq!(minimap_span("    let x = 1;  "), Some((4, 10)));
        assert_eq!(minimap_span("\tx"), Some((4, 1)));
        assert_eq!(minimap_span("   "), None);
        assert_eq!(minimap_span(""), None);
    }

    #[test]
    fn gutter_has_a_minimum_width_and_grows_with_the_line_count() {
        assert_eq!(gutter_width(16.0, 5), gutter_width(16.0, 99));
        // Two digits of a small text fit in the least width.
        assert_eq!(gutter_width(12.0, 5), 54.0);
        assert!(gutter_width(16.0, 999) > gutter_width(16.0, 99));
        assert!(gutter_width(16.0, 9999) > gutter_width(16.0, 999));
        assert!(gutter_width(30.0, 999) > gutter_width(12.0, 999));
    }
}

#[cfg(test)]
mod multi_tests {
    use super::*;

    fn type_char(content: &mut Content, c: char) {
        content.perform(Action::Edit(Edit::Insert(c)));
    }

    #[test]
    fn typing_goes_to_every_cursor() {
        let mut content = Content::with_text("a\nb\nc");
        content.add_cursor(1, 0);
        content.add_cursor(2, 0);
        assert_eq!(content.cursor_count(), 3);
        type_char(&mut content, 'x');
        assert_eq!(content.text(), "xa\nxb\nxc\n");
        type_char(&mut content, 'y');
        assert_eq!(content.text(), "xya\nxyb\nxyc\n");
        assert_eq!(content.cursor_count(), 3);
    }

    #[test]
    fn two_cursors_on_a_line_keep_their_places() {
        let mut content = Content::with_text("ab cd");
        content.add_cursor(0, 3);
        // The cursor is at the start: one before "ab", one before "cd".
        type_char(&mut content, '-');
        assert_eq!(content.text(), "-ab -cd\n");
        content.perform(Action::Edit(Edit::Backspace));
        assert_eq!(content.text(), "ab cd\n");
    }

    #[test]
    fn enter_at_each_cursor_and_backspace_join() {
        let mut content = Content::with_text("ab\ncd");
        content.add_cursor(1, 1);
        content.perform_multi(Action::Edit(Edit::Enter), false);
        assert_eq!(content.text(), "\nab\nc\nd\n");
    }

    #[test]
    fn backspace_at_line_starts_joins_lines_and_keeps_every_cursor() {
        let mut content = Content::with_text("a\nb\nc\nd");
        content.add_cursor(1, 0);
        content.add_cursor(3, 0);
        content.perform_multi(Action::Edit(Edit::Backspace), false);
        assert_eq!(content.text(), "ab\ncd\n");
        type_char(&mut content, '-');
        // The cursor on the first line had nothing to join with.
        assert_eq!(content.text(), "-a-b\nc-d\n");
    }

    #[test]
    fn a_line_without_selection_is_copied_and_cut_with_its_break() {
        let mut content = Content::with_text("a\nbb\nc");
        content.select_bytes(1, 1, 0);
        assert_eq!(content.current_line().as_deref(), Some("bb\n"));
        content.select_current_line();
        content.perform(Action::Edit(Edit::Delete));
        assert_eq!(content.text(), "a\nc\n");
        // The last line takes the break before it.
        content.select_bytes(1, 0, 0);
        content.select_current_line();
        content.perform(Action::Edit(Edit::Delete));
        assert_eq!(content.text(), "a\n");
        // With several cursors there is no line to copy.
        let two = Content::with_text("a\nb");
        two.add_cursor(1, 0);
        assert_eq!(two.current_line(), None);
    }

    #[test]
    fn enter_indents_deeper_after_an_opener_and_splits_a_pair() {
        let enter = |b, a| smart_enter(b, a, "  ", "    ", false);
        assert_eq!(enter("  if x {", ""), ("      ".into(), None));
        assert_eq!(enter("  f(", ""), ("      ".into(), None));
        assert_eq!(enter("  f(", ")"), ("      ".into(), Some("  ".into())));
        assert_eq!(enter("  x = 1", ""), ("  ".into(), None));
        // A colon only counts where asked for.
        assert_eq!(enter("  if x:", "").0, "  ");
        assert_eq!(smart_enter("if x:", "", "", "\t", true).0, "\t");
        assert_eq!(
            smart_enter("{", "}", "", "\t", false),
            ("\t".into(), Some("".into()))
        );
    }

    #[test]
    fn a_click_goes_back_to_one_cursor() {
        let mut content = Content::with_text("a\nb");
        content.add_cursor(1, 0);
        content.perform(Action::Click(Point::new(1.0, 1.0)));
        assert_eq!(content.cursor_count(), 1);
    }

    #[test]
    fn an_edit_from_elsewhere_makes_the_extra_cursors_stale() {
        let mut content = Content::with_text("a\nb");
        content.add_cursor(1, 0);
        content.perform_one(Action::Edit(Edit::Insert('z')));
        assert_eq!(content.cursor_count(), 1);
    }

    #[test]
    fn the_next_occurrence_gets_a_cursor_and_all_with_all() {
        let mut content = Content::with_text("foo bar foo\nfoo");
        content.select_bytes(0, 0, 3);
        content.add_next_occurrence(false);
        assert_eq!(content.cursor_count(), 2);
        content.add_next_occurrence(true);
        assert_eq!(content.cursor_count(), 3);
        type_char(&mut content, 'x');
        assert_eq!(content.text(), "x bar x\nx\n");
        assert_eq!(content.selection_all(), None);
    }

    #[test]
    fn copying_with_several_cursors_gives_a_line_each() {
        let mut content = Content::with_text("foo bar foo");
        content.select_bytes(0, 0, 3);
        content.add_next_occurrence(false);
        assert_eq!(content.selection_all().as_deref(), Some("foo\nfoo"));
    }

    #[test]
    fn cutting_with_several_cursors_leaves_the_cursors_without_a_selection_alone() {
        let mut content = Content::with_text("foo bar foo\nxy");
        content.select_bytes(0, 0, 3);
        content.add_next_occurrence(false);
        content.add_cursor(1, 0);
        assert_eq!(content.cursor_count(), 3);
        content.perform(Action::Edit(cut_edit(&content)));
        assert_eq!(content.text(), " bar \nxy\n");
        assert_eq!(content.cursor_count(), 3);
    }

    #[test]
    fn a_text_of_as_many_lines_goes_one_to_each_cursor() {
        let mut content = Content::with_text("a\nb");
        content.add_cursor(1, 0);
        content.perform(Action::Edit(Edit::Paste(Arc::new("1\n2".into()))));
        assert_eq!(content.text(), "1a\n2b\n");
    }

    #[test]
    fn cursors_above_and_below() {
        let mut content = Content::with_text("aa\nbb\ncc");
        content.select_bytes(1, 1, 0);
        content.add_cursor_vertically(true, 4);
        content.add_cursor_vertically(false, 4);
        assert_eq!(content.cursor_count(), 3);
    }

    #[test]
    fn the_bracket_at_the_cursor_finds_its_mate() {
        let content = Content::with_text("f(a, [b])\n{\n  x\n}");
        let mut c = content;
        c.select_bytes(0, 1, 0);
        let pair = bracket_pair(&c.0.borrow().editor);
        assert_eq!(pair, Some(((0, 1), (0, 8))));
        c.select_bytes(0, 9, 0);
        let pair = bracket_pair(&c.0.borrow().editor);
        assert_eq!(pair, Some(((0, 1), (0, 8))));
        c.select_bytes(1, 0, 0);
        assert_eq!(bracket_pair(&c.0.borrow().editor), Some(((1, 0), (3, 0))));
        c.select_bytes(2, 2, 0);
        assert_eq!(bracket_pair(&c.0.borrow().editor), None);
    }
}

/// The visible column of byte `byte` in `text`: a tab goes to the next
/// multiple of `tab`, wide characters take two columns.
fn visual_column(text: &str, byte: usize, tab: usize) -> usize {
    let tab = tab.max(1);
    let end = byte.min(text.len());
    text.char_indices()
        .take_while(|(i, _)| *i < end)
        .fold(0, |col, (_, c)| {
            if c == '\t' {
                (col / tab + 1) * tab
            } else {
                col + unicode_width::UnicodeWidthChar::width(c).unwrap_or(0)
            }
        })
}

/// The byte of `text` at the visible column `target` (the end of the line
/// when it is shorter).
fn byte_at_column(text: &str, target: usize, tab: usize) -> usize {
    let tab = tab.max(1);
    let mut col = 0;
    for (i, c) in text.char_indices() {
        if col >= target {
            return i;
        }
        col = if c == '\t' {
            (col / tab + 1) * tab
        } else {
            col + unicode_width::UnicodeWidthChar::width(c).unwrap_or(0)
        };
    }
    text.len()
}

#[cfg(test)]
mod column_tests {
    use super::*;

    #[test]
    fn a_block_selects_the_same_columns_on_each_line() {
        let mut content = Content::with_text("abcd\nefgh\nij");
        content.column_select((0, 1), (2, 2), 4);
        assert_eq!(content.cursor_count(), 3);
        assert_eq!(content.selection_all().as_deref(), Some("b\nf\nj"));
        content.perform(Action::Edit(Edit::Delete));
        assert_eq!(content.text(), "acd\negh\ni\n");
    }

    #[test]
    fn a_block_follows_visible_columns() {
        let content = Content::with_text("\tab\n    cd");
        content.column_select((0, 1), (1, 5), 4);
        assert_eq!(content.selection_all().as_deref(), Some("a\nc"));
        let mut content = Content::with_text("éé\nabc");
        content.select_bytes(0, 4, 0);
        content.add_cursor_vertically(true, 4);
        assert_eq!(content.extra_carets()[0].position, (1, 2));
    }

    #[test]
    fn an_empty_block_is_a_column_of_cursors() {
        let mut content = Content::with_text("abc\nabc");
        content.column_select((0, 1), (1, 1), 4);
        assert_eq!(content.cursor_count(), 2);
        content.perform(Action::Edit(Edit::Insert('-')));
        assert_eq!(content.text(), "a-bc\na-bc\n");
    }
}

#[cfg(test)]
mod multi_cursor_regressions {
    use super::*;

    fn type_char(content: &mut Content, c: char) {
        content.perform(Action::Edit(Edit::Insert(c)));
    }

    #[test]
    fn a_word_goes_with_its_selection_and_by_parts_with_camel_humps() {
        let delete = |humps: bool, column: usize, motion, edit| {
            let mut content = Content::with_text("let monNom = 1;");
            content.set_humps(Humps {
                double_click: false,
                keyboard: humps,
            });
            content.select_bytes(0, column, 0);
            content.perform(Action::Select(motion));
            content.perform(Action::Edit(edit));
            content.text().trim_end().to_string()
        };
        let back = |humps| delete(humps, 10, Motion::WordLeft, Edit::Backspace);
        assert_eq!(back(false), "let  = 1;");
        assert_eq!(back(true), "let mon = 1;");
        let forward = delete(false, 4, Motion::WordRight, Edit::Delete);
        assert_eq!(forward, "let  = 1;");
    }

    #[test]
    fn the_ribbon_of_a_bookmark_never_touches_a_line_number() {
        for size in [8.0_f32, 12.5, 14.0, 32.0] {
            for lines in [1_usize, 99, 118, 999, 1_000, 25_000, 1_000_000] {
                // Numbers end where the chevrons start, in a font whose
                // digits are 0.6 of its size wide.
                let digits = lines.to_string().len() as f32;
                let number_left = gutter_width(size, lines) - CHEVRON_WIDTH - digits * size * 0.6;
                assert!(
                    number_left >= BOOKMARK_LEFT + BOOKMARK_WIDTH + 3.9,
                    "{lines} lines at {size}: {number_left}"
                );
            }
        }
    }

    #[test]
    fn next_occurrence_of_a_word_skips_longer_words() {
        let mut content = Content::with_text("count account count");
        content.select_bytes(0, 0, 0);
        content.add_next_occurrence(false);
        content.add_next_occurrence(false);
        assert_eq!(content.cursor_count(), 2);
        assert_eq!(content.extra_carets()[0].span().0, (0, 14));
    }

    #[test]
    fn undo_after_typing_at_several_cursors_restores_the_text() {
        let mut content = Content::with_text("a\nb\nc");
        content.add_cursor(1, 0);
        content.add_cursor(2, 0);
        type_char(&mut content, 'x');
        assert_eq!(content.text(), "xa\nxb\nxc\n");
        crate::editor::set_buffer_text(&mut content, "a\nb\nc\n");
        assert_eq!(content.text(), "a\nb\nc\n");
    }

    #[test]
    fn overlapping_selections_never_touch_unselected_lines() {
        let mut content = Content::with_text("a\nb\nc\nd\ne");
        content.add_cursor(1, 0);
        content.perform(Action::Select(Motion::Down));
        content.perform(Action::Select(Motion::Down));
        type_char(&mut content, 'x');
        assert!(content.text().contains("d\ne"));
    }

    #[test]
    fn select_all_occurrences_includes_the_cursor_line() {
        let mut content = Content::with_text("foo(foo)");
        content.select_bytes(0, 4, 3);
        content.add_next_occurrence(true);
        assert_eq!(content.cursor_count(), 2);
    }
}

/// The bytes of the word at byte `col` of `line`: the run of characters of
/// one kind there (letters, digits and `_`; blanks; or signs). Between a
/// word and something else, the word is taken. `None` on an empty line.
/// With `humps`, only the part of the word at `col`.
fn word_bounds(line: &str, col: usize, humps: bool) -> Option<(usize, usize)> {
    let kind = |c: char| {
        if c.is_alphanumeric() || c == '_' {
            2
        } else if c.is_whitespace() {
            0
        } else {
            1
        }
    };
    let after = line.get(col..)?.chars().next();
    let before = line[..col].chars().next_back();
    let picked = match (before.map(kind), after.map(kind)) {
        (Some(b), Some(a)) => a.max(b),
        (b, a) => a.or(b)?,
    };
    let from = line[..col]
        .char_indices()
        .rev()
        .take_while(|&(_, c)| kind(c) == picked)
        .last()
        .map_or(col, |(i, _)| i);
    let to = col
        + line[col..]
            .find(|c| kind(c) != picked)
            .unwrap_or(line.len() - col);
    if !humps || picked != 2 {
        return Some((from, to));
    }
    let parts = word_parts(&line[from..to]);
    // The part going on after `col`, else the one that ends there; on `_`
    // only, those.
    let around = |&&(start, end): &&(usize, usize)| from + start <= col && col <= from + end;
    let part = parts.iter().rev().find(around);
    Some(match part {
        Some(&(start, end)) => (from + start, from + end),
        None => underscores_at(&line[from..to], col - from)
            .map_or((from, to), |(start, end)| (from + start, from + end)),
    })
}

/// The parts of a name, `_` left out: a part starts at a capital that
/// follows a small letter or a digit, and at the last capital of a run that
/// small letters follow (`HTMLParser` is `HTML` and `Parser`).
fn word_parts(word: &str) -> Vec<(usize, usize)> {
    let mut parts = Vec::new();
    let mut start = None;
    let mut previous: Option<char> = None;
    let mut chars = word.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c == '_' {
            parts.extend(start.take().map(|s| (s, at)));
            previous = None;
            continue;
        }
        let breaks = c.is_uppercase()
            && previous.is_some_and(|p| {
                !p.is_uppercase() || chars.peek().is_some_and(|&(_, n)| n.is_lowercase())
            });
        if breaks {
            parts.extend(start.replace(at).map(|s| (s, at)));
        } else {
            start.get_or_insert(at);
        }
        previous = Some(c);
    }
    parts.extend(start.map(|s| (s, word.len())));
    parts
}

/// The run of `_` around byte `col` of `word`.
fn underscores_at(word: &str, col: usize) -> Option<(usize, usize)> {
    let from = word[..col].trim_end_matches('_').len();
    let to = word.len() - word[col..].trim_start_matches('_').len();
    (from < to).then_some((from, to))
}

/// Where a move by word from byte `col` of `line` stops when words have
/// parts: the end of the next one going `forward`, the start of the one
/// before going back, else the end of the line that way. `None` at that end,
/// and on a line with neither capital nor `_` (the library's move is the
/// same there, and knows the right-to-left scripts).
fn part_step(line: &str, col: usize, forward: bool) -> Option<usize> {
    let edge = if forward { line.len() } else { 0 };
    if col == edge || !line.chars().any(|c| c == '_' || c.is_uppercase()) {
        return None;
    }
    let mut parts = line.unicode_word_indices().flat_map(|(at, word)| {
        word_parts(word)
            .into_iter()
            .map(move |(start, end)| (at + start, at + end))
    });
    let found = if forward {
        parts.map(|(_, end)| end).find(|&end| end > col)
    } else {
        parts
            .by_ref()
            .map(|(start, _)| start)
            .take_while(|&start| start < col)
            .last()
    };
    Some(found.unwrap_or(edge))
}

#[cfg(test)]
mod picked_selection_tests {
    use super::*;

    const BOTH: Humps = Humps {
        double_click: true,
        keyboard: true,
    };

    fn picked_at(line: &str, col: usize, humps: Humps) -> String {
        let mut content = Content::with_text(line);
        content.set_humps(humps);
        content.select_bytes(0, col, 0);
        content.perform(Action::SelectWord);
        content.selection().unwrap_or_default()
    }

    /// The columns the cursor stops at, one word move after the other.
    fn stops(line: &str, humps: Humps, motion: Motion, from: usize) -> Vec<usize> {
        let mut content = Content::with_text(line);
        content.set_humps(humps);
        content.select_bytes(0, from, 0);
        let mut stops = Vec::new();
        loop {
            let before = content.cursor_position();
            content.perform(Action::Move(motion));
            let after = content.cursor_position();
            if after == before || after.0 != 0 {
                return stops;
            }
            stops.push(after.1);
        }
    }

    #[test]
    fn a_double_click_takes_one_part_of_a_word_when_asked() {
        for (line, col, part) in [
            ("coucouCestmoi", 2, "coucou"),
            ("coucouCestmoi", 9, "Cestmoi"),
            ("coucouCestmoi", 6, "Cestmoi"),
            ("coucouCestmoi", 13, "Cestmoi"),
            ("HTMLParser", 1, "HTML"),
            ("HTMLParser", 7, "Parser"),
            ("version2Final", 3, "version2"),
            ("version2Final", 10, "Final"),
            ("mon_nom", 1, "mon"),
            // Just before and just after the `_`: the letters win.
            ("mon_nom", 3, "mon"),
            ("mon_nom", 4, "nom"),
            ("a __ b", 3, "__"),
            ("maÉtape", 1, "ma"),
            ("maÉtape", 5, "Étape"),
            ("MAX_SIZE", 5, "SIZE"),
        ] {
            assert_eq!(picked_at(line, col, BOTH), part, "{line} at {col}");
        }
        for line in ["coucouCestmoi", "mon_nom"] {
            assert_eq!(picked_at(line, 2, Humps::default()), line);
        }
    }

    #[test]
    fn moves_by_word_stop_at_the_parts_when_asked() {
        let line = "getHTMLParser(mon_nom) fin";
        assert_eq!(
            stops(line, BOTH, Motion::WordRight, 0),
            [3, 7, 13, 17, 21, 26]
        );
        assert_eq!(
            stops(line, BOTH, Motion::WordLeft, line.len()),
            [23, 18, 14, 7, 3, 0]
        );
        let whole = stops(line, Humps::default(), Motion::WordRight, 0);
        assert_eq!(whole, [13, 21, 26]);
        // Each option is on its own.
        let click_only = Humps {
            keyboard: false,
            ..BOTH
        };
        assert_eq!(stops(line, click_only, Motion::WordRight, 0), whole);
        let keys_only = Humps {
            double_click: false,
            ..BOTH
        };
        assert_eq!(picked_at("monNom", 1, keys_only), "monNom");
    }

    #[test]
    fn a_selection_by_word_grows_and_shrinks_one_part_at_a_time() {
        let mut content = Content::with_text("coucouCestMoi\nsuite");
        content.set_humps(BOTH);
        content.select_bytes(0, 0, 0);
        for expected in [Some("coucou"), Some("coucouCest")] {
            content.perform(Action::Select(Motion::WordRight));
            assert_eq!(content.selection().as_deref(), expected);
        }
        content.perform(Action::Select(Motion::WordLeft));
        assert_eq!(content.selection().as_deref(), Some("coucou"));
        content.perform(Action::Select(Motion::WordLeft));
        assert_eq!(content.selection_range(), None);
        assert_eq!(content.cursor_position(), (0, 0));
        // At the end of a line, the move goes on to the next one.
        content.select_bytes(0, 13, 0);
        content.perform(Action::Move(Motion::WordRight));
        assert_eq!(content.cursor_position(), (1, 0));
    }

    #[test]
    fn several_cursors_move_by_part_together() {
        let mut content = Content::with_text("unDeux\nunDeux");
        content.set_humps(BOTH);
        content.select_bytes(0, 0, 0);
        content.add_cursor(1, 0);
        content.perform(Action::Move(Motion::WordRight));
        assert_eq!(content.cursor_position(), (0, 2));
        assert_eq!(content.extra_carets()[0].position, (1, 2));
    }

    #[test]
    fn the_whole_word_can_be_asked_for_whatever_the_option() {
        let mut content = Content::with_text("monNom");
        content.set_humps(BOTH);
        content.select_bytes(0, 1, 0);
        content.select_whole_word();
        assert_eq!(content.selection().as_deref(), Some("monNom"));
    }

    #[test]
    fn a_double_or_triple_click_makes_a_selection_with_two_ends() {
        for (line, col, action, expected, range) in [
            (0, 1, Action::SelectWord, "hello", ((0, 0), (0, 5))),
            // At the start and at the end of the word.
            (0, 6, Action::SelectWord, "world", ((0, 6), (0, 11))),
            (0, 5, Action::SelectWord, "hello", ((0, 0), (0, 5))),
            (0, 11, Action::SelectWord, "world", ((0, 6), (0, 11))),
            (1, 2, Action::SelectWord, "un", ((1, 0), (1, 2))),
            (1, 7, Action::SelectWord, "été", ((1, 4), (1, 9))),
            (1, 2, Action::SelectLine, "un  été", ((1, 0), (1, 9))),
        ] {
            let mut content = Content::with_text("hello world\nun  été\n");
            content.select_bytes(line, col, 0);
            content.perform(action);
            assert_eq!(content.selection().as_deref(), Some(expected));
            assert_eq!(content.selection_range(), Some(range), "{expected}");
            assert_eq!(content.cursor_position(), range.1);
        }
    }

    #[test]
    fn an_empty_line_picked_has_nothing_selected() {
        let mut content = Content::with_text("a\n\nb\n");
        content.select_bytes(1, 0, 0);
        content.perform(Action::SelectLine);
        assert_eq!(content.selection_range(), None);
        assert_eq!(content.cursor_position(), (1, 0));
    }
}
