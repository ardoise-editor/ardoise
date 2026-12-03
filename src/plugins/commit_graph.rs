//! A history of commits as a plugin gives it (see `Node::Commits`): each
//! row with the graph of the branches drawn in colored lanes, its branches
//! and tags as pills, then the subject, the author, the date and the hash.

use ardoise_plugin::ui::{CommitRow, GraphCell, MenuItem, Tone};
use iced::widget::canvas::{Canvas, Frame, Path, Program, Stroke};
use iced::widget::{button, column, container, row, text, Space};
use iced::{mouse, Alignment, Color, Element, Length, Point, Rectangle, Renderer, Theme};
use serde_json::json;

use super::render::ui;
use super::{PanelKey, PluginMsg};
use crate::app::Message;
use crate::theme as se_theme;

/// The height of a row and the width of a lane.
const ROW: f32 = 28.0;
const LANE: f32 = 14.0;

/// The colors the lanes cycle through: the accent first, as the design.
fn lane_color(index: u16, dark: bool) -> Color {
    const DARK: [u32; 8] = [
        0xFF9B6B, 0x6BA6FF, 0x9BE3A4, 0xF5C26B, 0xC39BFF, 0xFF7EB6, 0x6BE3E3, 0xA3AAC0,
    ];
    const LIGHT: [u32; 8] = [
        0xD9622B, 0x2F6FD6, 0x2E9E48, 0xB7801C, 0x7B4BD1, 0xC23A7A, 0x1E9A9A, 0x5B6378,
    ];
    let rgb = if dark { DARK } else { LIGHT }[index as usize % 8];
    Color::from_rgb8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

struct Graph {
    cell: GraphCell,
    dark: bool,
    /// The row picked: its dot is drawn bigger.
    picked: bool,
}

fn x_of(lane: u16) -> f32 {
    LANE / 2.0 + lane as f32 * LANE
}

impl Program<Message> for Graph {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let (h, mid) = (bounds.height, bounds.height / 2.0);
        let dot = Point::new(x_of(self.cell.lane), mid);
        let line = |color: u16| {
            Stroke::default()
                .with_color(lane_color(color, self.dark))
                .with_width(2.0)
        };
        for (lane, color) in &self.cell.through {
            let x = x_of(*lane);
            frame.stroke(
                &Path::line(Point::new(x, 0.0), Point::new(x, h)),
                line(*color),
            );
        }
        // A lane that joins or leaves the dot bends toward it.
        let bend = |from: Point, to: Point| {
            Path::new(|p| {
                p.move_to(from);
                if (from.x - to.x).abs() < 0.5 {
                    p.line_to(to);
                } else {
                    let middle = (from.y + to.y) / 2.0;
                    p.bezier_curve_to(Point::new(from.x, middle), Point::new(to.x, middle), to);
                }
            })
        };
        for (lane, color) in &self.cell.from_above {
            frame.stroke(&bend(Point::new(x_of(*lane), 0.0), dot), line(*color));
        }
        for (lane, color) in &self.cell.to_below {
            frame.stroke(&bend(dot, Point::new(x_of(*lane), h)), line(*color));
        }
        let color = lane_color(self.cell.color, self.dark);
        let radius = if self.picked { 5.0 } else { 4.0 };
        frame.fill(&Path::circle(dot, radius), color);
        if self.picked {
            frame.stroke(
                &Path::circle(dot, radius + 1.5),
                Stroke::default().with_color(color).with_width(1.0),
            );
        }
        vec![frame.into_geometry()]
    }
}

/// The colored pill of a branch or a tag.
fn ref_pill<'a>(label: &str, tone: Tone, dark: bool) -> Element<'a, Message> {
    container(
        text(label.to_string())
            .size(11.5)
            .wrapping(iced::widget::text::Wrapping::None)
            .shaping(iced::widget::text::Shaping::Advanced),
    )
    .padding([1, 7])
    .style(se_theme::pill(dark, super::render::tone_of(tone)))
    .into()
}

/// How the rows are drawn.
struct Look<'a> {
    dark: bool,
    width: f32,
    with_author: bool,
    with_date: bool,
    marked: &'a [String],
    reorder: bool,
    /// The row a dragged one would land before.
    over: Option<String>,
}

#[allow(clippy::too_many_arguments)]
pub fn view<'a>(
    plugins: &'a super::Plugins,
    key: &PanelKey,
    id: &'a str,
    rows: &'a [CommitRow],
    selected: Option<&'a str>,
    menu: &'a [MenuItem],
    (marked, reorder): (&'a [String], bool),
    dark: bool,
) -> Element<'a, Message> {
    let lanes = rows
        .iter()
        .flat_map(|r| {
            std::iter::once(r.graph.lane)
                .chain(r.graph.through.iter().map(|l| l.0))
                .chain(r.graph.from_above.iter().map(|l| l.0))
                .chain(r.graph.to_below.iter().map(|l| l.0))
        })
        .max()
        .map_or(1, |m| m + 1)
        .min(24);
    let width = lanes as f32 * LANE + 6.0;
    let over = plugins
        .commit_drag
        .as_ref()
        .filter(|(k, list, _, _)| k == key && list == id)
        .and_then(|(_, _, from, over)| over.clone().filter(|o| o != from));
    let key = key.clone();
    iced::widget::responsive(move |size| {
        // A narrow list drops the author, then the date: the subject first.
        let look = Look {
            dark,
            width,
            with_author: size.width >= 760.0,
            with_date: size.width >= 520.0,
            marked,
            reorder,
            over: over.clone(),
        };
        rows_view(&key, id, rows, selected, menu, &look)
    })
    .into()
}

fn rows_view<'a>(
    key: &PanelKey,
    id: &'a str,
    rows: &'a [CommitRow],
    selected: Option<&'a str>,
    menu: &'a [MenuItem],
    look: &Look<'a>,
) -> Element<'a, Message> {
    let dark = look.dark;
    let p = se_theme::palette(dark);
    column(rows.iter().map(|r| {
        let picked = selected == Some(r.id.as_str());
        let lit = picked || look.marked.contains(&r.id);
        let ink = if r.dim { p.muted } else { p.text };
        let mut line = row![Canvas::new(Graph {
            cell: r.graph.clone(),
            dark,
            picked: lit,
        })
        .width(Length::Fixed(look.width))
        .height(Length::Fixed(ROW))]
        .spacing(6)
        .align_y(Alignment::Center);
        // Its branches and tags, then its subject: what does not fit is cut.
        let mut middle = row![].spacing(6).align_y(Alignment::Center);
        for badge in &r.refs {
            middle = middle.push(ref_pill(&badge.text, badge.tone, dark));
        }
        middle = middle.push(
            text(r.subject.clone())
                .size(13)
                .color(ink)
                .wrapping(iced::widget::text::Wrapping::None),
        );
        line = line.push(container(middle).width(Length::Fill).clip(true));
        if look.with_author {
            line = line.push(
                text(r.author.clone())
                    .size(12)
                    .color(p.muted)
                    .wrapping(iced::widget::text::Wrapping::None)
                    .width(Length::Fixed(120.0)),
            );
        }
        if look.with_date {
            line = line.push(
                text(r.date.clone())
                    .size(12)
                    .color(p.muted)
                    .wrapping(iced::widget::text::Wrapping::None)
                    .width(Length::Fixed(88.0)),
            );
        }
        line = line
            .push(
                text(r.hash.clone())
                    .font(se_theme::MONO)
                    .size(11.5)
                    .color(p.muted)
                    .width(Length::Fixed(70.0)),
            )
            .push(Space::new().width(4));
        let line: Element<'a, Message> =
            if look.reorder {
                // Pressed, then let go on itself (a click) or on another row (a
                // move): the editor tells which, with Ctrl and Shift.
                let msg = |make: fn(String, String, String, String) -> PluginMsg| {
                    Message::Plugin(make(
                        key.0.clone(),
                        key.1.clone(),
                        id.to_string(),
                        r.id.clone(),
                    ))
                };
                let landing = look.over.as_deref() == Some(r.id.as_str());
                let body = container(line).padding([0, 4]).width(Length::Fill).style(
                    move |theme: &Theme| {
                        let look = (se_theme::SidebarRow {
                            dark,
                            selected: lit,
                        })
                        .style()(
                            theme, iced::widget::button::Status::Active
                        );
                        container::Style {
                            background: look.background,
                            text_color: Some(look.text_color),
                            ..container::Style::default()
                        }
                    },
                );
                // Where the row dragged would land: a line of the accent.
                let marker = container(Space::new().height(2)).width(Length::Fill).style(
                    move |_: &Theme| container::Style {
                        background: landing.then_some(iced::Background::Color(p.accent)),
                        ..container::Style::default()
                    },
                );
                iced::widget::mouse_area(column![marker, body])
                    .on_press(msg(PluginMsg::CommitPress))
                    .on_enter(msg(PluginMsg::CommitEnter))
                    .on_release(msg(PluginMsg::CommitRelease))
                    .interaction(mouse::Interaction::Grab)
                    .into()
            } else {
                button(line)
                    .padding([0, 4])
                    .width(Length::Fill)
                    .on_press(ui(key, id, Some(json!(r.id))))
                    .style(
                        (se_theme::SidebarRow {
                            dark,
                            selected: lit,
                        })
                        .style(),
                    )
                    .into()
            };
        if menu.is_empty() {
            return line;
        }
        let (k, entries, row_id) = (key.clone(), menu.to_vec(), r.id.clone());
        crate::pointer_area::context_menu(line, move || {
            use crate::menu_bar::{disabled_item, item};
            let mut list = column![].spacing(1).padding(6).width(Length::Fixed(260.0));
            for entry in &entries {
                list = list.push(if entry.enabled {
                    item(
                        entry.label.clone(),
                        entry.key.clone(),
                        dark,
                        ui(&k, &entry.action, Some(json!({"item": row_id}))),
                    )
                } else {
                    disabled_item(entry.label.clone(), dark)
                });
            }
            container(list).style(se_theme::card(dark)).into()
        })
    }))
    .width(Length::Fill)
    .into()
}
