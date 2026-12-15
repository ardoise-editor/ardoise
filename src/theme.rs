//! Visual identity for Ardoise: "Nocturne".
//!
//! One flat dark grey background (IntelliJ's), square panels that touch,
//! split by hairlines (as in Zed), and one warm coral accent (a darker coral
//! in the light theme). Style helpers take
//! `dark: bool` directly instead of deriving colors from `iced::Theme`, since
//! the two custom themes only carry the base palette and we want exact
//! control over surfaces, borders and hairlines.

use iced::widget::{button, container, pick_list, scrollable, slider, text_input};
use iced::{font, Background, Border, Color, Font, Shadow, Theme, Vector};

pub const ACCENT_DARK: Color = rgb(0xFF, 0x9B, 0x6B);
pub const ACCENT_LIGHT: Color = rgb(0xD2, 0x56, 0x1F);

// Radii (px): nothing is rounded; the constants stay so that a radius can be
// given back to a kind of element in one place.
pub const R_PANEL: f32 = 0.0;
pub const R_PALETTE: f32 = 0.0;
pub const R_ROW: f32 = 0.0;
pub const R_SM: f32 = 0.0;
pub const R_MENU_TITLE: f32 = 0.0;
pub const R_PILL: f32 = 0.0;
/// The corners of a popin: the only rounded surfaces of the editor.
pub const R_POPIN: f32 = 10.0;
/// The corners of what is inside a popin: buttons, fields, tiles.
pub const R_POPIN_CONTROL: f32 = 6.0;

// Fonts. The files are embedded and registered at startup (see `main.rs`).
pub const UI: Font = Font::with_name("Instrument Sans");
pub const MONO: Font = Font::with_name("JetBrains Mono");

/// The families of the fixed-width fonts installed, sorted (read once).
pub fn installed_mono_fonts() -> &'static [String] {
    static FONTS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    FONTS.get_or_init(|| {
        let system = iced::advanced::graphics::text::font_system();
        let Ok(mut system) = system.write() else {
            return Vec::new();
        };
        let mut names: Vec<String> = system
            .raw()
            .db()
            .faces()
            .filter(|face| face.monospaced)
            .filter_map(|face| face.families.first().map(|(name, _)| name.clone()))
            .collect();
        names.sort_unstable_by_key(|n| n.to_lowercase());
        names.dedup();
        names
    })
}

/// The font of the text of the editor: the family the settings name (it must
/// be installed; one that is not falls back to the default font), else the
/// bundled one. A name is kept for the life of the app: a font names itself
/// with a `&'static str`.
pub fn editor_font(family: &str) -> Font {
    static NAMES: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let family = family.trim();
    if family.is_empty() {
        return MONO;
    }
    let Ok(mut names) = NAMES.lock() else {
        return MONO;
    };
    let name = match names.iter().find(|n| **n == family) {
        Some(name) => *name,
        None => {
            let name: &'static str = Box::leak(family.to_string().into_boxed_str());
            names.push(name);
            name
        }
    };
    Font::with_name(name)
}

pub const UI_MEDIUM: Font = Font {
    weight: font::Weight::Medium,
    ..UI
};
pub const UI_SEMIBOLD: Font = Font {
    weight: font::Weight::Semibold,
    ..UI
};
pub const UI_BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..UI
};
pub const UI_ITALIC: Font = Font {
    style: font::Style::Italic,
    ..UI
};
pub const UI_BOLD_ITALIC: Font = Font {
    weight: font::Weight::Bold,
    style: font::Style::Italic,
    ..UI
};

/// Every embedded font file, for `iced::Settings::fonts`.
pub fn font_files() -> Vec<std::borrow::Cow<'static, [u8]>> {
    [
        &include_bytes!("../assets/fonts/InstrumentSans-Regular.ttf")[..],
        &include_bytes!("../assets/fonts/InstrumentSans-Medium.ttf")[..],
        &include_bytes!("../assets/fonts/InstrumentSans-SemiBold.ttf")[..],
        &include_bytes!("../assets/fonts/InstrumentSans-Bold.ttf")[..],
        &include_bytes!("../assets/fonts/InstrumentSans-Italic.ttf")[..],
        &include_bytes!("../assets/fonts/InstrumentSans-BoldItalic.ttf")[..],
        &include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf")[..],
        &include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf")[..],
        // The icons before the files' names.
        iced_fonts::NERD_FONT_BYTES,
        iced_fonts::LUCIDE_FONT_BYTES,
    ]
    .into_iter()
    .map(std::borrow::Cow::Borrowed)
    .collect()
}

/// The theme of the widgets that follow the toolkit's palette (lists,
/// fields): the high contrast one when it is on.
pub fn toolkit_theme(dark: bool) -> Theme {
    if high_contrast() {
        let p = contrast_palette(dark);
        return Theme::custom(
            if dark {
                "Ardoise High Contrast".to_string()
            } else {
                "Ardoise High Contrast Light".to_string()
            },
            iced::theme::Palette {
                background: p.bg,
                text: p.text,
                primary: p.accent,
                success: if dark {
                    rgb(0x7D, 0xFF, 0x9A)
                } else {
                    rgb(0x00, 0x62, 0x20)
                },
                danger: contrast_error(dark),
                warning: if dark {
                    rgb(0xFF, 0xE0, 0x6E)
                } else {
                    rgb(0x6B, 0x45, 0x00)
                },
            },
        );
    }
    if dark {
        ink_dark()
    } else {
        ink_light()
    }
}

pub fn ink_dark() -> Theme {
    Theme::custom(
        "Ardoise Nocturne".to_string(),
        iced::theme::Palette {
            background: rgb(0x07, 0x09, 0x0E),
            text: rgb(0xE9, 0xEC, 0xF4),
            primary: ACCENT_DARK,
            success: rgb(0x9B, 0xE3, 0xA4),
            danger: rgb(0xFF, 0x6B, 0x6B),
            warning: rgb(0xF5, 0xD0, 0x7A),
        },
    )
}

pub fn ink_light() -> Theme {
    Theme::custom(
        "Ardoise Nocturne Light".to_string(),
        iced::theme::Palette {
            background: rgb(0xE9, 0xEC, 0xF3),
            text: rgb(0x13, 0x17, 0x24),
            primary: ACCENT_LIGHT,
            success: rgb(0x1E, 0x8A, 0x4A),
            danger: rgb(0xC0, 0x42, 0x2D),
            warning: rgb(0x98, 0x6E, 0x0A),
        },
    )
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

/// Concrete color tokens for one mode (dark or light).
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    /// Window background, input fields.
    pub bg: Color,
    /// Sidebar.
    pub surface: Color,
    /// Editor panel, cards.
    pub panel: Color,
    /// Menus, search card, palette.
    pub elevated: Color,
    pub hover: Color,
    /// Hairlines.
    pub border: Color,
    /// Borders of floating cards.
    pub border_strong: Color,
    pub text: Color,
    pub muted: Color,
    /// Line numbers.
    pub gutter: Color,
    pub accent: Color,
    /// Text on an accent background.
    pub accent_ink: Color,
    pub accent_soft: Color,
    pub current_line: Color,
    pub search_match: Color,
    pub scrim: Color,
    /// The bar of the tabs, behind the ones that are not open.
    pub tabs: Color,
}

thread_local! {
    /// Set while the widgets of a popin are made: they take rounded corners.
    static IN_POPIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Makes the widgets of `build` as the ones of a popin: their styles, taken
/// while it runs, have the corners of the controls of a popin.
pub fn in_popin<T>(build: impl FnOnce() -> T) -> T {
    let before = IN_POPIN.with(|c| c.replace(true));
    let built = build();
    IN_POPIN.with(|c| c.set(before));
    built
}

/// The corner of a control: rounded in a popin, sharp elsewhere.
fn r_control() -> f32 {
    if IN_POPIN.with(|c| c.get()) {
        R_POPIN_CONTROL
    } else {
        R_ROW
    }
}

/// `style` with the corner of the controls of the place it was made in.
fn rounded(mut style: button::Style, radius: f32) -> button::Style {
    if radius > 0.0 {
        style.border.radius = radius.into();
    }
    style
}

/// The text that sits on a popin: lighter than `muted`, which is short of
/// contrast on the color of a popin (4.5:1 wanted).
pub fn muted_strong(dark: bool) -> Color {
    if high_contrast() {
        return palette(dark).muted;
    }
    if dark {
        rgb(0xA3, 0xAA, 0xC0)
    } else {
        rgb(0x59, 0x61, 0x77)
    }
}

/// The secondary text: `muted`, or the lighter one inside a popin.
pub fn secondary(dark: bool) -> Color {
    if IN_POPIN.with(|c| c.get()) {
        muted_strong(dark)
    } else {
        palette(dark).muted
    }
}

/// The high contrast themes are on: pure black or white, bright accents and
/// strong borders (at least 7:1 for the text). One switch for the whole app,
/// since every widget asks for its colors by `palette(dark)`.
static HIGH_CONTRAST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_high_contrast(on: bool) {
    HIGH_CONTRAST.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn high_contrast() -> bool {
    HIGH_CONTRAST.load(std::sync::atomic::Ordering::Relaxed)
}

fn contrast_palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: rgb(0x00, 0x00, 0x00),
            surface: rgb(0x00, 0x00, 0x00),
            panel: rgb(0x00, 0x00, 0x00),
            elevated: rgb(0x14, 0x14, 0x14),
            hover: rgba(0xFF, 0xFF, 0xFF, 0.18),
            border: rgb(0x9A, 0x9A, 0x9A),
            border_strong: rgb(0xFF, 0xFF, 0xFF),
            text: rgb(0xFF, 0xFF, 0xFF),
            muted: rgb(0xD6, 0xD6, 0xD6),
            gutter: rgb(0xC0, 0xC0, 0xC0),
            accent: rgb(0xFF, 0xD6, 0x0A),
            accent_ink: rgb(0x00, 0x00, 0x00),
            accent_soft: rgba(0xFF, 0xD6, 0x0A, 0.24),
            current_line: rgba(0xFF, 0xFF, 0xFF, 0.14),
            search_match: rgba(0xFF, 0xD6, 0x0A, 0.5),
            scrim: rgba(0x00, 0x00, 0x00, 0.8),
            tabs: rgb(0x0A, 0x0A, 0x0A),
        }
    } else {
        Palette {
            bg: rgb(0xFF, 0xFF, 0xFF),
            surface: rgb(0xFF, 0xFF, 0xFF),
            panel: rgb(0xFF, 0xFF, 0xFF),
            elevated: rgb(0xFF, 0xFF, 0xFF),
            hover: rgba(0x00, 0x00, 0x00, 0.16),
            border: rgb(0x4A, 0x4A, 0x4A),
            border_strong: rgb(0x00, 0x00, 0x00),
            text: rgb(0x00, 0x00, 0x00),
            muted: rgb(0x33, 0x33, 0x33),
            gutter: rgb(0x40, 0x40, 0x40),
            accent: rgb(0x00, 0x33, 0xCC),
            accent_ink: rgb(0xFF, 0xFF, 0xFF),
            accent_soft: rgba(0x00, 0x33, 0xCC, 0.14),
            current_line: rgba(0x00, 0x00, 0x00, 0.10),
            search_match: rgba(0xFF, 0xC8, 0x00, 0.6),
            scrim: rgba(0x00, 0x00, 0x00, 0.5),
            tabs: rgb(0xF0, 0xF0, 0xF0),
        }
    }
}

pub fn palette(dark: bool) -> Palette {
    if high_contrast() {
        return contrast_palette(dark);
    }
    if dark {
        Palette {
            bg: rgb(0x19, 0x1A, 0x1C),
            surface: rgb(0x19, 0x1A, 0x1C),
            panel: rgb(0x19, 0x1A, 0x1C),
            elevated: rgb(0x2B, 0x2D, 0x30),
            hover: rgba(0xFF, 0xFF, 0xFF, 0.05),
            border: rgb(0x2B, 0x2D, 0x30),
            border_strong: rgb(0x39, 0x3B, 0x40),
            text: rgb(0xE9, 0xEC, 0xF4),
            muted: rgb(0x8C, 0x94, 0xA9),
            gutter: rgb(0x7C, 0x83, 0x96),
            accent: ACCENT_DARK,
            accent_ink: rgb(0x1A, 0x0C, 0x05),
            accent_soft: rgba(0xFF, 0x9B, 0x6B, 0.14),
            current_line: rgba(0xFF, 0xFF, 0xFF, 0.035),
            search_match: rgba(0xFF, 0xC8, 0x50, 0.28),
            scrim: rgba(0x00, 0x00, 0x00, 0.5),
            tabs: rgb(0x21, 0x22, 0x25),
        }
    } else {
        Palette {
            bg: rgb(0xE9, 0xEC, 0xF3),
            surface: rgb(0xF7, 0xF8, 0xFB),
            panel: rgb(0xFF, 0xFF, 0xFF),
            elevated: rgb(0xFF, 0xFF, 0xFF),
            hover: rgba(0x13, 0x17, 0x24, 0.05),
            border: rgb(0xDD, 0xE1, 0xEA),
            border_strong: rgb(0xC9, 0xCF, 0xDC),
            text: rgb(0x13, 0x17, 0x24),
            muted: rgb(0x63, 0x6A, 0x7E),
            gutter: rgb(0x70, 0x76, 0x84),
            accent: ACCENT_LIGHT,
            accent_ink: rgb(0xFF, 0xFF, 0xFF),
            accent_soft: rgba(0xD2, 0x56, 0x1F, 0.10),
            current_line: rgba(0x00, 0x00, 0x00, 0.035),
            search_match: rgba(0xFF, 0xBE, 0x28, 0.45),
            scrim: rgba(0x1E, 0x1E, 0x32, 0.22),
            tabs: rgb(0xEE, 0xF0, 0xF5),
        }
    }
}

/// Syntax highlighting colors.
#[derive(Debug, Clone, Copy)]
pub struct Syntax {
    pub keyword: Color,
    pub string: Color,
    pub function: Color,
    pub number: Color,
    pub comment: Color,
    pub type_: Color,
}

fn contrast_syntax(dark: bool) -> Syntax {
    if dark {
        Syntax {
            keyword: rgb(0xFF, 0xB0, 0x80),
            string: rgb(0x9E, 0xFF, 0xAE),
            function: rgb(0x8F, 0xD0, 0xFF),
            number: rgb(0xFF, 0xE0, 0x6E),
            comment: rgb(0xC8, 0xC8, 0xC8),
            type_: rgb(0xD8, 0xBC, 0xFF),
        }
    } else {
        Syntax {
            keyword: rgb(0x9C, 0x2E, 0x00),
            string: rgb(0x00, 0x62, 0x20),
            function: rgb(0x00, 0x30, 0xB0),
            number: rgb(0x6B, 0x45, 0x00),
            comment: rgb(0x40, 0x40, 0x40),
            type_: rgb(0x5A, 0x1E, 0xB0),
        }
    }
}

pub fn syntax(dark: bool) -> Syntax {
    if high_contrast() {
        return contrast_syntax(dark);
    }
    if dark {
        Syntax {
            keyword: rgb(0xFF, 0x9B, 0x6B),
            string: rgb(0x9B, 0xE3, 0xA4),
            function: rgb(0x7C, 0xB6, 0xFF),
            number: rgb(0xF5, 0xD0, 0x7A),
            comment: rgb(0x80, 0x87, 0x99),
            type_: rgb(0xC4, 0xA6, 0xFF),
        }
    } else {
        Syntax {
            keyword: rgb(0xC5, 0x51, 0x1D),
            string: rgb(0x1D, 0x87, 0x49),
            function: rgb(0x25, 0x63, 0xC9),
            number: rgb(0x98, 0x6E, 0x0A),
            comment: rgb(0x70, 0x76, 0x84),
            type_: rgb(0x7A, 0x4F, 0xD0),
        }
    }
}

fn border(color: Color, width: f32, radius: f32) -> Border {
    Border {
        color,
        width,
        radius: radius.into(),
    }
}

fn no_border() -> Border {
    border(Color::TRANSPARENT, 0.0, 0.0)
}

/// Shadow of the floating elements (search card, menus, palette).
fn float_shadow(dark: bool) -> Shadow {
    if dark {
        Shadow {
            color: rgba(0, 0, 0, 0.5),
            offset: Vector::new(0.0, 18.0),
            blur_radius: 50.0,
        }
    } else {
        Shadow {
            color: rgba(30, 30, 50, 0.14),
            offset: Vector::new(0.0, 14.0),
            blur_radius: 40.0,
        }
    }
}

/// A flat, transparent container (title bar, toolbar, status bar).
pub fn bar(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: None,
        border: no_border(),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// The window background behind the floating panels.
pub fn window(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.bg)),
        border: no_border(),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// The sidebar panel: a square surface, split from its neighbors by
/// hairlines.
pub fn panel(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.surface)),
        border: no_border(),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// The editor panel.
pub fn editor_panel(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.panel)),
        border: no_border(),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// A settings card: rows on the panel color, separated by hairlines, in a
/// rounded frame.
pub fn settings_card(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.panel)),
        border: border(p.border, 1.0, R_PANEL),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// The bar of the tabs.
pub fn tab_bar(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(p.tabs)),
        ..container::Style::default()
    }
}

/// A tab: the open one has the editor's color and joins it.
/// A color laid faintly over a background (none: over nothing): what
/// belongs to a data source of that color, as JetBrains draws it.
pub fn tinted(under: Option<Background>, tint: [u8; 3], dark: bool) -> Background {
    let alpha = if dark { 0.22 } else { 0.16 };
    let [r, g, b] = tint.map(|c| f32::from(c) / 255.0);
    match under {
        Some(Background::Color(c)) => Background::Color(Color {
            r: c.r + (r - c.r) * alpha,
            g: c.g + (g - c.g) * alpha,
            b: c.b + (b - c.b) * alpha,
            a: c.a.max(alpha),
        }),
        _ => Background::Color(Color::from_rgba(r, g, b, alpha)),
    }
}

pub fn tab_frame(dark: bool, open: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        background: open.then_some(Background::Color(p.panel)),
        ..container::Style::default()
    }
}

/// The square button of a tab, lit under the pointer.
pub fn tab(dark: bool, open: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    let p = palette(dark);
    move |_theme, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button_appearance(
            (hovered && !open).then_some(p.hover),
            if open { p.text } else { p.muted },
            no_border(),
        )
    }
}

/// A floating card (dropdown menus, context menu, search card, dialogs).
pub fn card(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.elevated)),
        border: border(p.border_strong, 1.0, R_PANEL),
        shadow: float_shadow(dark),
        ..container::Style::default()
    }
}

/// The command palette box.
pub fn palette_card(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.elevated)),
        border: border(p.border_strong, 1.0, R_PALETTE),
        shadow: float_shadow(dark),
        ..container::Style::default()
    }
}

/// A control with its tooltip below it: the name of a button that is only a
/// picto or a sign.
pub fn with_tip<'a, M: 'a>(
    dark: bool,
    content: impl Into<iced::Element<'a, M>>,
    label: String,
) -> iced::Element<'a, M> {
    iced::widget::tooltip(
        content,
        container(iced::widget::text(label).size(12))
            .padding([4, 8])
            .style(tooltip(dark)),
        iced::widget::tooltip::Position::Bottom,
    )
    .gap(4)
    .into()
}

/// A tooltip bubble.
pub fn tooltip(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.elevated)),
        border: border(p.border_strong, 1.0, R_SM),
        shadow: Shadow {
            color: rgba(0, 0, 0, 0.3),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 12.0,
        },
        ..container::Style::default()
    }
}

/// A tiny bordered badge (the `esc` hint of the palette).
pub fn badge(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.muted),
        background: None,
        border: border(p.border, 1.0, 5.0),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// A small filled circle (state dots), sized by the container.
/// The label of a group of tabs: a pill tinted with the project's color.
pub fn group_label(color: Color) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(Color {
                a: if hovered { 0.30 } else { 0.18 },
                ..color
            })),
            text_color: color,
            border: iced::Border {
                color: Color { a: 0.55, ..color },
                width: 1.0,
                radius: 0.0.into(),
            },
            ..button::Style::default()
        }
    }
}

/// A plain block of a color, square.
pub fn dot_square(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(color)),
        ..container::Style::default()
    }
}

pub fn dot(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        text_color: None,
        background: Some(Background::Color(color)),
        border: border(Color::TRANSPARENT, 0.0, R_PILL),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// A 1px rule (set the thickness with `Space`).
pub fn rule(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: None,
        background: Some(Background::Color(p.border)),
        border: no_border(),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// The line between two groups of a menu: on a card, whose color the
/// hairline of the panels may have.
pub fn menu_rule(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(p.border_strong)),
        ..container::Style::default()
    }
}

/// A rounded field (inputs, selects, segmented controls) on the window
/// background, with a hairline or an accent (focus) border.
pub fn field(dark: bool, focused: bool, radius: f32) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.bg)),
        border: border(if focused { p.accent } else { p.border }, 1.0, radius),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// A muted "eyebrow" label color (section headers like FICHIERS).
pub fn muted_text(dark: bool) -> Color {
    palette(dark).muted
}

pub fn accent_color(dark: bool) -> Color {
    palette(dark).accent
}

/// Bottom error panel (shown when a formatter returns an error).
pub fn error_panel(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let error = error_color(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(error),
        background: None,
        border: no_border(),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

fn contrast_error(dark: bool) -> Color {
    if dark {
        rgb(0xFF, 0x80, 0x80)
    } else {
        rgb(0xB0, 0x00, 0x20)
    }
}

pub fn error_color(dark: bool) -> Color {
    if high_contrast() {
        return contrast_error(dark);
    }
    if dark {
        rgb(0xFF, 0x6B, 0x6B)
    } else {
        rgb(0xC0, 0x42, 0x2D)
    }
}

/// Accent-tinted banner (shown during async operations like formatting).
pub fn accent_banner(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.accent),
        background: Some(Background::Color(p.accent_soft)),
        border: no_border(),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// Fenced code block inside the Markdown preview.
pub fn code_block(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.bg)),
        border: border(p.border, 1.0, R_ROW),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// Block quote inside the Markdown preview: a soft accent callout.
pub fn quote_block(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.accent_soft)),
        border: border(Color::TRANSPARENT, 0.0, R_ROW),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// A table's outer frame in the Markdown preview: a plain 1px outline, no
/// fill. The header/body divider is the same hairline, drawn separately.
pub fn table_border(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: None,
        border: border(p.border, 1.0, R_SM),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

fn button_appearance(background: Option<Color>, text: Color, border: Border) -> button::Style {
    button::Style {
        background: background.map(Background::Color),
        text_color: text,
        border,
        shadow: Shadow::default(),
        snap: false,
    }
}

/// A disabled button: its active look, faded.
fn dimmed(mut style: button::Style) -> button::Style {
    style.background = style.background.map(|b| match b {
        Background::Color(c) => Background::Color(Color { a: c.a * 0.5, ..c }),
        other => other,
    });
    style.text_color.a *= 0.5;
    style.border.color.a *= 0.5;
    style
}

/// Ghost button used in toolbars and menu items: transparent, a soft accent
/// wash when active/open, a subtle tint on hover.
pub struct GhostButton {
    pub dark: bool,
    pub active: bool,
}

impl GhostButton {
    fn look(&self, hovered: bool) -> button::Style {
        let p = palette(self.dark);
        let background = if self.active {
            Some(p.accent_soft)
        } else if hovered {
            Some(p.hover)
        } else {
            None
        };
        button_appearance(
            background,
            if self.active { p.accent } else { p.text },
            border(Color::TRANSPARENT, 0.0, R_ROW),
        )
    }
}

impl GhostButton {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        let r = r_control();
        move |_theme, status| {
            rounded(
                match status {
                    button::Status::Active => self.active(),
                    button::Status::Hovered => self.hovered(),
                    button::Status::Pressed => self.pressed(),
                    button::Status::Disabled => dimmed(self.active()),
                },
                r,
            )
        }
    }

    fn active(&self) -> button::Style {
        self.look(false)
    }

    fn hovered(&self) -> button::Style {
        self.look(true)
    }

    fn pressed(&self) -> button::Style {
        self.hovered()
    }
}

/// A menu entry (dropdown, context menu, palette row): small radius; the
/// hovered or highlighted one gets the soft accent wash and accent text.
pub struct MenuItem {
    pub dark: bool,
    pub radius: f32,
    pub highlighted: bool,
}

impl MenuItem {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_theme, status| match status {
            button::Status::Active => self.active(),
            button::Status::Hovered => self.hovered(),
            button::Status::Pressed => self.pressed(),
            button::Status::Disabled => dimmed(self.active()),
        }
    }

    fn active(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(
            self.highlighted.then_some(p.accent_soft),
            if self.highlighted { p.accent } else { p.text },
            border(Color::TRANSPARENT, 0.0, self.radius),
        )
    }

    fn hovered(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(
            Some(p.accent_soft),
            p.accent,
            border(Color::TRANSPARENT, 0.0, self.radius),
        )
    }

    fn pressed(&self) -> button::Style {
        self.hovered()
    }
}

/// A title of the menu bar (File, Edit…): muted, small radius.
pub struct MenuTitle {
    pub dark: bool,
    pub open: bool,
}

impl MenuTitle {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_theme, status| match status {
            button::Status::Active => self.active(),
            button::Status::Hovered => self.hovered(),
            button::Status::Pressed => self.pressed(),
            button::Status::Disabled => dimmed(self.active()),
        }
    }

    fn active(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(
            self.open.then_some(p.accent_soft),
            if self.open { p.accent } else { p.muted },
            border(Color::TRANSPARENT, 0.0, R_MENU_TITLE),
        )
    }

    fn hovered(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(
            Some(if self.open { p.accent_soft } else { p.hover }),
            if self.open { p.accent } else { p.text },
            border(Color::TRANSPARENT, 0.0, R_MENU_TITLE),
        )
    }

    fn pressed(&self) -> button::Style {
        self.hovered()
    }
}

/// A segment of a segmented control (Brut/Aperçu/Divisé, 2/4/8, Sombre/Clair):
/// the active one is an accent wash.
pub struct Segment {
    pub dark: bool,
    pub active: bool,
    pub radius: f32,
}

impl Segment {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_theme, status| match status {
            button::Status::Active => self.active(),
            button::Status::Hovered => self.hovered(),
            button::Status::Pressed => self.pressed(),
            button::Status::Disabled => dimmed(self.active()),
        }
    }

    fn active(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(
            self.active.then_some(p.accent_soft),
            if self.active { p.accent } else { p.muted },
            border(Color::TRANSPARENT, 0.0, self.radius),
        )
    }

    fn hovered(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(
            Some(if self.active { p.accent_soft } else { p.hover }),
            if self.active { p.accent } else { p.text },
            border(Color::TRANSPARENT, 0.0, self.radius),
        )
    }

    fn pressed(&self) -> button::Style {
        self.hovered()
    }
}

/// A small toggle chip (`.*`, `Aa`).
pub struct Chip {
    pub dark: bool,
    pub active: bool,
}

impl Chip {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_theme, status| match status {
            button::Status::Active => self.active(),
            button::Status::Hovered => self.hovered(),
            button::Status::Pressed => self.pressed(),
            button::Status::Disabled => dimmed(self.active()),
        }
    }

    fn active(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(
            self.active.then_some(p.accent_soft),
            if self.active { p.accent } else { p.muted },
            border(Color::TRANSPARENT, 0.0, R_SM),
        )
    }

    fn hovered(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(
            Some(if self.active { p.accent_soft } else { p.hover }),
            if self.active { p.accent } else { p.text },
            border(Color::TRANSPARENT, 0.0, R_SM),
        )
    }

    fn pressed(&self) -> button::Style {
        self.hovered()
    }
}

/// A button outlined by a hairline (Formater le code, Remplacer).
pub struct Outline {
    pub dark: bool,
}

impl Outline {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        let r = r_control();
        move |_theme, status| {
            rounded(
                match status {
                    button::Status::Active => self.active(),
                    button::Status::Hovered => self.hovered(),
                    button::Status::Pressed => self.pressed(),
                    button::Status::Disabled => self.disabled(),
                },
                r,
            )
        }
    }

    fn active(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(None, p.text, border(p.border, 1.0, R_ROW))
    }

    fn hovered(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(Some(p.hover), p.text, border(p.border_strong, 1.0, R_ROW))
    }

    fn pressed(&self) -> button::Style {
        self.hovered()
    }

    fn disabled(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(None, p.muted, border(p.border, 1.0, R_ROW))
    }
}

/// The primary action: accent fill, dark ink.
pub struct Primary {
    pub dark: bool,
}

impl Primary {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        let r = r_control();
        move |_theme, status| {
            rounded(
                match status {
                    button::Status::Active => self.active(),
                    button::Status::Hovered => self.hovered(),
                    button::Status::Pressed => self.pressed(),
                    button::Status::Disabled => dimmed(self.active()),
                },
                r,
            )
        }
    }

    fn active(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(
            Some(p.accent),
            p.accent_ink,
            border(Color::TRANSPARENT, 0.0, R_ROW),
        )
    }

    fn hovered(&self) -> button::Style {
        let p = palette(self.dark);
        button_appearance(
            Some(Color {
                a: 0.88,
                ..p.accent
            }),
            p.accent_ink,
            border(Color::TRANSPARENT, 0.0, R_ROW),
        )
    }

    fn pressed(&self) -> button::Style {
        self.hovered()
    }
}

/// The action that matters without ending anything (Apply, Install):
/// a wash of the accent, a line of it.
pub struct Tonal {
    pub dark: bool,
}

impl Tonal {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        let r = r_control();
        move |_theme, status| {
            let p = palette(self.dark);
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let wash = Color {
                a: if hovered { 0.28 } else { 0.16 },
                ..p.accent
            };
            let look = rounded(
                button_appearance(Some(wash), p.accent, border(p.accent, 1.0, R_ROW)),
                r,
            );
            if status == button::Status::Disabled {
                dimmed(look)
            } else {
                look
            }
        }
    }
}

/// A button style, boxed: to choose one at run time.
pub type ButtonLook = Box<dyn Fn(&Theme, button::Status) -> button::Style>;

/// What a state pill says by its color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Installed, found, on.
    Good,
    /// Not installed.
    Warn,
    /// Manual.
    Accent,
    /// Automatic, absent, off.
    Quiet,
    /// What comes in: blue.
    Info,
    /// What fails or cannot be undone: red.
    Danger,
    /// A change in place: violet.
    Violet,
}

/// A small pill that tells a state: the ink of the tone on a wash of it.
pub fn pill(dark: bool, tone: Tone) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    let ink = pill_ink(dark, tone);
    let wash = match tone {
        Tone::Accent => p.accent,
        Tone::Quiet => p.muted,
        _ => ink,
    };
    move |_theme: &Theme| container::Style {
        text_color: Some(ink),
        background: Some(Background::Color(Color { a: 0.14, ..wash })),
        border: border(Color::TRANSPARENT, 0.0, 10.0),
        ..container::Style::default()
    }
}

/// The ink of a pill.
pub fn pill_ink(dark: bool, tone: Tone) -> Color {
    let p = palette(dark);
    match (tone, dark) {
        (Tone::Good, true) => rgb(0x9B, 0xE3, 0xA4),
        (Tone::Good, false) => rgb(0x1E, 0x7B, 0x34),
        (Tone::Warn, true) => rgb(0xF5, 0xC2, 0x6B),
        (Tone::Warn, false) => rgb(0x8A, 0x5A, 0x00),
        (Tone::Accent, true) => rgb(0xFF, 0xB7, 0x94),
        (Tone::Accent, false) => p.accent,
        (Tone::Quiet, _) => muted_strong(dark),
        (Tone::Info, true) => rgb(0x6B, 0xA6, 0xFF),
        (Tone::Info, false) => rgb(0x2F, 0x6F, 0xD6),
        (Tone::Danger, _) => error_color(dark),
        (Tone::Violet, true) => rgb(0xC4, 0xA6, 0xFF),
        (Tone::Violet, false) => rgb(0x6B, 0x45, 0xC4),
    }
}

/// A badge on the corner of a button: the tone itself, the dark ink on it.
pub fn corner_badge(dark: bool, tone: Tone) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    let wash = match tone {
        Tone::Accent => p.accent,
        Tone::Quiet => p.border_strong,
        _ => pill_ink(dark, tone),
    };
    let ink = match tone {
        Tone::Quiet => p.text,
        _ => p.accent_ink,
    };
    move |_theme: &Theme| container::Style {
        text_color: Some(ink),
        background: Some(Background::Color(wash)),
        border: border(Color::TRANSPARENT, 0.0, 8.0),
        ..container::Style::default()
    }
}

/// A note across a panel: a wash of its tone and a line of it.
pub fn notice(dark: bool, tone: Tone) -> impl Fn(&Theme) -> container::Style {
    let ink = pill_ink(dark, tone);
    let p = palette(dark);
    let (wash, line) = match tone {
        Tone::Quiet => (p.bg, p.border_strong),
        _ => (Color { a: 0.10, ..ink }, Color { a: 0.45, ..ink }),
    };
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(wash)),
        border: border(line, 1.0, 8.0),
        ..container::Style::default()
    }
}

/// A block of a panel of a plugin: a card on the dark ground of the rows.
pub fn plugin_card(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(if dark { p.bg } else { p.surface })),
        border: border(p.border_strong, 1.0, 8.0),
        ..container::Style::default()
    }
}

/// A card to choose, in a row of them: a line, the accent on the one chosen.
pub struct RadioCard {
    pub dark: bool,
    pub selected: bool,
}

impl RadioCard {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_theme, status| {
            let p = palette(self.dark);
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let (fill, line) = if self.selected {
                (
                    Some(Color {
                        a: 0.12,
                        ..p.accent
                    }),
                    p.accent,
                )
            } else {
                (hovered.then_some(p.hover), p.border_strong)
            };
            rounded(button_appearance(fill, p.text, border(line, 1.0, 8.0)), 8.0)
        }
    }
}

/// A destructive action that is not the end of a popin (Uninstall, Remove):
/// red ink on a wash of red, a line of it.
pub struct DangerTonal {
    pub dark: bool,
}

impl DangerTonal {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        let r = r_control();
        move |_theme, status| {
            let red = error_color(self.dark);
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let look = rounded(
                button_appearance(
                    Some(Color {
                        a: if hovered { 0.24 } else { 0.14 },
                        ..red
                    }),
                    red,
                    border(Color { a: 0.55, ..red }, 1.0, R_ROW),
                ),
                r,
            );
            if status == button::Status::Disabled {
                dimmed(look)
            } else {
                look
            }
        }
    }
}

/// The round “?” of the help: a hairline circle, the accent when the pointer
/// is over it.
pub struct HelpMark {
    pub dark: bool,
}

impl HelpMark {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_theme, status| {
            let p = palette(self.dark);
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let (ink, line) = if hovered {
                (p.accent, p.accent)
            } else {
                (muted_strong(self.dark), p.border_strong)
            };
            button_appearance(
                hovered.then_some(Color {
                    a: 0.14,
                    ..p.accent
                }),
                ink,
                border(line, 1.0, 9.0),
            )
        }
    }
}

/// The bubble of a help: darker than the popin, its own hairline.
pub fn help_bubble(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    let fill = if dark { rgb(0x1E, 0x1F, 0x23) } else { p.panel };
    let line = if dark {
        rgb(0x4A, 0x4D, 0x54)
    } else {
        p.border_strong
    };
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(fill)),
        border: border(line, 1.0, 8.0),
        shadow: Shadow {
            color: rgba(0, 0, 0, 0.35),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 16.0,
        },
        ..container::Style::default()
    }
}

/// A tab of a popin: muted text, the open one lit (its line is drawn under
/// it by the caller).
pub struct PopinTab {
    pub dark: bool,
    pub open: bool,
}

impl PopinTab {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_theme, status| {
            let p = palette(self.dark);
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button_appearance(
                None,
                if self.open || hovered {
                    p.text
                } else {
                    p.muted
                },
                no_border(),
            )
        }
    }
}

/// The line under a tab of a popin: the accent for the open one.
pub fn popin_tab_line(dark: bool, open: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: open.then_some(Background::Color(p.accent)),
        ..container::Style::default()
    }
}

/// A tile of a choice (the type of a data source): hairline, the chosen one
/// in the accent.
pub struct Tile {
    pub dark: bool,
    pub on: bool,
}

impl Tile {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        let r = r_control();
        move |_theme, status| {
            let p = palette(self.dark);
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let (background, line, ink) = if self.on {
                (Some(p.accent_soft), p.accent, p.text)
            } else if hovered {
                (Some(p.hover), p.border_strong, p.text)
            } else {
                (Some(p.bg), p.border_strong, p.muted)
            };
            button_appearance(background, ink, border(line, 1.0, r))
        }
    }
}

/// A destructive action: error fill, the ink of the primary action.
pub struct Danger {
    pub dark: bool,
}

impl Danger {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        let r = r_control();
        move |_theme, status| {
            let p = palette(self.dark);
            let fill = error_color(self.dark);
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let look = button_appearance(
                Some(Color {
                    a: if hovered { 0.88 } else { 1.0 },
                    ..fill
                }),
                p.accent_ink,
                border(Color::TRANSPARENT, 0.0, R_ROW),
            );
            let look = rounded(look, r);
            if status == button::Status::Disabled {
                dimmed(look)
            } else {
                look
            }
        }
    }
}

/// Sidebar file-row button: selected rows get a soft accent wash.
pub struct SidebarRow {
    pub dark: bool,
    pub selected: bool,
}

impl SidebarRow {
    fn look(&self, hovered: bool) -> button::Style {
        let p = palette(self.dark);
        let background = if self.selected {
            Some(p.accent_soft)
        } else if hovered {
            Some(p.hover)
        } else {
            None
        };
        button_appearance(
            background,
            if self.selected { p.accent } else { p.text },
            border(Color::TRANSPARENT, 0.0, R_ROW),
        )
    }
}

impl SidebarRow {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        let r = r_control();
        move |_theme, status| {
            rounded(
                match status {
                    button::Status::Active => self.active(),
                    button::Status::Hovered => self.hovered(),
                    button::Status::Pressed => self.pressed(),
                    button::Status::Disabled => dimmed(self.active()),
                },
                r,
            )
        }
    }

    fn active(&self) -> button::Style {
        self.look(false)
    }

    fn hovered(&self) -> button::Style {
        self.look(true)
    }

    fn pressed(&self) -> button::Style {
        self.hovered()
    }
}

/// Switch (toggle) button; the knob is laid out by the caller, see
/// `switch` in `preferences`.
pub struct SwitchTrack {
    pub dark: bool,
    pub on: bool,
}

impl SwitchTrack {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        move |_theme, status| match status {
            button::Status::Active => self.active(),
            button::Status::Hovered => self.hovered(),
            button::Status::Pressed => self.pressed(),
            button::Status::Disabled => dimmed(self.active()),
        }
    }

    fn active(&self) -> button::Style {
        let p = palette(self.dark);
        if self.on {
            button_appearance(Some(p.accent), p.accent_ink, border(p.accent, 1.0, 10.0))
        } else {
            button_appearance(Some(p.bg), p.muted, border(p.border_strong, 1.0, 10.0))
        }
    }

    fn hovered(&self) -> button::Style {
        self.active()
    }

    fn pressed(&self) -> button::Style {
        self.active()
    }
}

/// The knob of a switch.
pub fn switch_knob(dark: bool, on: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: None,
        background: Some(Background::Color(if on { p.accent_ink } else { p.muted })),
        border: border(Color::TRANSPARENT, 0.0, 7.0),
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

/// Text input: a rounded field on the window background; accent border when
/// focused (or always, for the primary search field).
pub struct Field {
    pub dark: bool,
    pub accent: bool,
    pub radius: f32,
}

impl Field {
    pub fn new(dark: bool) -> Self {
        Self {
            dark,
            accent: false,
            radius: r_control(),
        }
    }
}

impl Field {
    pub fn style(self) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
        move |_theme, status| {
            let p = palette(self.dark);
            let border = match status {
                text_input::Status::Focused { .. } => border(p.accent, 1.0, self.radius),
                _ => border(
                    if self.accent { p.accent } else { p.border },
                    1.0,
                    self.radius,
                ),
            };
            text_input::Style {
                background: Background::Color(p.bg),
                border,
                icon: p.muted,
                placeholder: p.muted,
                value: p.text,
                selection: input_selection(self.dark),
            }
        }
    }
}

/// `accent_soft` (a 10-14% wash) is all but invisible as a selection.
fn input_selection(dark: bool) -> Color {
    Color {
        a: 0.28,
        ..palette(dark).accent
    }
}

/// A bare text input, for embedding in a container that draws the field.
pub struct BareField {
    pub dark: bool,
}

impl BareField {
    pub fn style(self) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
        move |_theme, _status| {
            let p = palette(self.dark);
            text_input::Style {
                background: Background::Color(Color::TRANSPARENT),
                border: no_border(),
                icon: p.muted,
                placeholder: p.muted,
                value: p.text,
                selection: input_selection(self.dark),
            }
        }
    }
}

/// Slider: a 4px rail filled with the accent, a round light handle.
pub struct Slider {
    pub dark: bool,
}

impl Slider {
    pub fn style(self) -> impl Fn(&Theme, slider::Status) -> slider::Style {
        move |_theme, status| {
            let p = palette(self.dark);
            let handle = match status {
                slider::Status::Dragged => p.accent,
                _ => p.text,
            };
            slider::Style {
                rail: slider::Rail {
                    backgrounds: (
                        Background::Color(p.accent),
                        Background::Color(p.border_strong),
                    ),
                    width: 4.0,
                    border: border(Color::TRANSPARENT, 0.0, 2.0),
                },
                handle: slider::Handle {
                    shape: slider::HandleShape::Rectangle {
                        width: 10,
                        border_radius: 0.0.into(),
                    },
                    background: Background::Color(handle),
                    border_width: 0.0,
                    border_color: Color::TRANSPARENT,
                },
            }
        }
    }
}

/// Select (pick list): a field with a chevron.
pub struct Select {
    pub dark: bool,
}

impl Select {
    pub fn style(self) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
        self.inked(None)
    }

    /// The same, the option chosen written in the ink of a tone.
    pub fn inked(
        self,
        tone: Option<Tone>,
    ) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
        let r = r_control();
        move |_theme, status| {
            let p = palette(self.dark);
            let line = match status {
                pick_list::Status::Active => p.border,
                _ => p.border_strong,
            };
            pick_list::Style {
                text_color: tone.map_or(p.text, |t| pill_ink(self.dark, t)),
                placeholder_color: p.muted,
                handle_color: p.muted,
                background: Background::Color(p.bg),
                border: border(line, 1.0, r),
            }
        }
    }

    pub fn menu_style(self) -> impl Fn(&Theme) -> iced::overlay::menu::Style {
        move |_theme| {
            let p = palette(self.dark);
            iced::overlay::menu::Style {
                text_color: p.text,
                background: Background::Color(p.elevated),
                border: border(p.border_strong, 1.0, R_ROW),
                selected_text_color: p.accent,
                selected_background: Background::Color(p.accent_soft),
                shadow: Shadow::default(),
            }
        }
    }
}

/// The card of a popin: the elevated color, a hairline, rounded corners.
pub fn popin_card(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        text_color: Some(p.text),
        background: Some(Background::Color(p.elevated)),
        border: border(p.border_strong, 1.0, R_POPIN),
        shadow: float_shadow(dark),
        ..container::Style::default()
    }
}

/// The tile of the picto of a header: a soft wash of the accent, or of red
/// for a loss.
pub fn popin_tile(dark: bool, danger: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    let color = if danger { error_color(dark) } else { p.accent };
    move |_theme: &Theme| container::Style {
        text_color: Some(color),
        background: Some(Background::Color(if danger {
            Color { a: 0.14, ..color }
        } else {
            p.accent_soft
        })),
        border: border(Color::TRANSPARENT, 0.0, 8.0),
        ..container::Style::default()
    }
}

/// The footer of a popin: a darker band, rounded at the bottom like the card.
pub fn popin_footer(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(p.tabs)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: iced::border::Radius::default()
                .bottom_left(R_POPIN - 1.0)
                .bottom_right(R_POPIN - 1.0),
        },
        ..container::Style::default()
    }
}

/// A 1px hairline inside a popin (its own color is the popin's, so the
/// plain rule would vanish): under the header, over the footer.
pub fn popin_rule(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.border_strong)),
        ..container::Style::default()
    }
}

/// How a button that is only a picto looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconTone {
    /// Grey at rest, lit under the pointer: the tools of a bar or a row.
    Muted,
    /// The main action of a bar (the "+").
    Accent,
    /// A destructive action.
    Danger,
    /// With a hairline, in the footer of a popin.
    Outline,
}

/// A button that is only a picto, square, with sharp corners.
pub struct IconButton {
    pub dark: bool,
    pub tone: IconTone,
}

impl IconButton {
    pub fn style(self) -> impl Fn(&Theme, button::Status) -> button::Style {
        let r = r_control();
        move |_theme, status| {
            let p = palette(self.dark);
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let rest = match self.tone {
                IconTone::Muted => p.muted,
                IconTone::Accent => p.accent,
                IconTone::Danger => error_color(self.dark),
                IconTone::Outline => p.text,
            };
            let ink = if hovered && self.tone == IconTone::Muted {
                p.text
            } else {
                rest
            };
            let line = if self.tone == IconTone::Outline {
                border(if hovered { p.muted } else { p.border_strong }, 1.0, R_ROW)
            } else {
                border(Color::TRANSPARENT, 0.0, R_ROW)
            };
            let look = rounded(button_appearance(hovered.then_some(p.hover), ink, line), r);
            if status == button::Status::Disabled {
                dimmed(look)
            } else {
                look
            }
        }
    }
}

/// The dimmed backdrop behind modal dialogs and the palette.
pub fn scrim(dark: bool) -> impl Fn(&Theme) -> container::Style {
    let p = palette(dark);
    move |_theme| container::Style {
        background: Some(Background::Color(p.scrim)),
        ..container::Style::default()
    }
}

/// Slim scrollbars that stay out of the way.
pub struct Scrollbar {
    pub dark: bool,
}

impl Scrollbar {
    pub fn style(self) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
        move |theme, status| {
            let p = palette(self.dark);
            let strong = matches!(
                status,
                scrollable::Status::Dragged { .. }
                    | scrollable::Status::Hovered {
                        is_vertical_scrollbar_hovered: true,
                        ..
                    }
            );
            let rail = scrollable::Rail {
                background: None,
                border: no_border(),
                scroller: scrollable::Scroller {
                    background: Background::Color(if strong { p.muted } else { p.border_strong }),
                    border: border(Color::TRANSPARENT, 0.0, 4.0),
                },
            };
            scrollable::Style {
                container: container::Style::default(),
                vertical_rail: rail,
                horizontal_rail: rail,
                gap: None,
                ..scrollable::default(theme, status)
            }
        }
    }
}

/// The code editor: transparent (the panel behind it provides the surface),
/// accent caret and selection.
pub fn editor_style(dark: bool) -> crate::code_editor::Style {
    let p = palette(dark);
    crate::code_editor::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: no_border(),
        value: p.accent,
        selection: Color {
            a: 0.28,
            ..p.accent
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG contrast ratio of two opaque colors.
    fn contrast(a: Color, b: Color) -> f32 {
        let channel = |c: f32| {
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let luminance =
            |c: Color| 0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b);
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn the_secondary_text_is_readable_wherever_it_stands() {
        for dark in [true, false] {
            let p = palette(dark);
            for (name, ground) in [
                ("panel", p.panel),
                ("surface", p.surface),
                ("window", p.bg),
                ("tabs", p.tabs),
                ("menus", p.elevated),
            ] {
                let muted = contrast(p.muted, ground);
                assert!(muted >= 4.5, "{name} (dark: {dark}): {muted}");
            }
            // Still weaker than the text, and the numbers than it.
            assert!(contrast(p.muted, p.panel) < contrast(p.text, p.panel));
            assert!(contrast(p.gutter, p.panel) <= contrast(p.muted, p.panel));
        }
    }

    #[test]
    fn code_colors_are_readable_on_the_editor_panel() {
        for dark in [true, false] {
            let (p, s) = (palette(dark), syntax(dark));
            for (name, color) in [
                ("keyword", s.keyword),
                ("string", s.string),
                ("function", s.function),
                ("number", s.number),
                ("comment", s.comment),
                ("type", s.type_),
            ] {
                assert!(contrast(color, p.panel) >= 4.5, "{name} (dark: {dark})");
            }
            // The line numbers are read: the same as a text.
            assert!(contrast(p.gutter, p.panel) >= 4.5, "gutter (dark: {dark})");
        }
    }

    #[test]
    fn the_high_contrast_themes_reach_seven_to_one_everywhere_it_matters() {
        for dark in [true, false] {
            let (p, s) = (contrast_palette(dark), contrast_syntax(dark));
            for (name, color) in [
                ("text", p.text),
                ("muted", p.muted),
                ("accent", p.accent),
                ("gutter", p.gutter),
                ("keyword", s.keyword),
                ("string", s.string),
                ("function", s.function),
                ("number", s.number),
                ("comment", s.comment),
                ("type", s.type_),
                ("error", contrast_error(dark)),
            ] {
                assert!(contrast(color, p.panel) >= 7.0, "{name} (dark: {dark})");
            }
            // Borders, and the text on a button that is on.
            assert!(contrast(p.border, p.panel) >= 3.0, "border (dark: {dark})");
            assert!(
                contrast(p.accent_ink, p.accent) >= 7.0,
                "ink (dark: {dark})"
            );
        }
    }

    #[test]
    fn palettes_follow_the_design_tokens() {
        let d = palette(true);
        assert_eq!(d.bg, rgb(0x19, 0x1A, 0x1C));
        assert_eq!(d.panel, d.bg, "one background, as IntelliJ");
        assert_eq!(d.accent, ACCENT_DARK);
        let l = palette(false);
        assert_eq!(l.panel, rgb(0xFF, 0xFF, 0xFF));
        assert_eq!(l.accent, ACCENT_LIGHT);
        assert_ne!(d.accent, l.accent);
    }

    #[test]
    fn syntax_colors_differ_between_modes() {
        assert_ne!(syntax(true).keyword, syntax(false).keyword);
        assert_eq!(syntax(true).keyword, palette(true).accent);
    }

    #[test]
    fn every_embedded_font_is_a_plausible_truetype_file() {
        // Only the size and the TrueType header are checked (not the name
        // table): a truncated or wrong file would silently fall back to a
        // system font.
        for bytes in font_files() {
            assert!(bytes.len() > 10_000);
            assert_eq!(&bytes[..4], &[0, 1, 0, 0], "not a TrueType file");
        }
    }

    #[test]
    fn the_red_and_violet_tones_have_their_own_ink_in_both_modes() {
        for dark in [true, false] {
            assert_eq!(pill_ink(dark, Tone::Danger), error_color(dark));
            let violet = pill_ink(dark, Tone::Violet);
            for other in [Tone::Good, Tone::Warn, Tone::Info, Tone::Danger] {
                assert_ne!(violet, pill_ink(dark, other));
            }
        }
    }
}
