//! The panels of the window: the ones of the editor and those of the
//! plugins, at one of four places, one at a time in each. A panel has its
//! button in the bar of its place, a menu to move it or not show it, and a
//! "−" that puts it away.

use iced::widget::{button, column, container, row, scrollable, text, Space};
use iced::{Alignment, Element, Length, Task};

use super::{ArdoiseApp, Message};
use crate::config::Dock;
use crate::menus::Entry;
use crate::plugins::PanelKey;
use crate::theme as se_theme;
use ardoise_plugin::manifest::Location;

/// The key the panels that share the button of Git go by.
const GIT_GROUP: &str = "git";
/// The width a panel made to be under the editor keeps in a column (it
/// scrolls sideways when the column is narrower), and the height one made
/// for a column keeps in a strip.
const WIDE_PANEL: f32 = 560.0;
const TALL_PANEL: f32 = 420.0;
/// What the panels over and under the editor leave to it.
const EDITOR_LEAST_HEIGHT: f32 = 160.0;

/// A panel of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelId {
    Files,
    Projects,
    Scratch,
    Bookmarks,
    Results,
    Errors,
    Plugin(PanelKey),
}

/// A button of a bar: its picto, whether its panel is open, its name, and
/// what a click does.
pub(super) struct Tool<'a> {
    pub icon: Element<'a, Message>,
    pub open: bool,
    pub tip: String,
    pub message: Message,
}

impl ArdoiseApp {
    /// The name a panel is kept under in the settings.
    pub(super) fn panel_setting(&self, id: &PanelId) -> String {
        match id {
            PanelId::Files => "files".into(),
            PanelId::Projects => "projects".into(),
            PanelId::Scratch => "scratch".into(),
            PanelId::Bookmarks => "bookmarks".into(),
            PanelId::Results => "results".into(),
            PanelId::Errors => "errors".into(),
            // Those of the Git group move and hide together.
            PanelId::Plugin(key) if self.plugins.git_group().contains(key) => GIT_GROUP.into(),
            PanelId::Plugin(key) => format!("plugin:{}/{}", key.0, key.1),
        }
    }

    /// Where the manifest of a plugin puts a panel.
    fn declared_location(&self, key: &PanelKey) -> Option<Location> {
        self.plugins
            .get(&key.0)?
            .manifest
            .contributes
            .panels
            .iter()
            .find(|panel| panel.id == key.1)
            .map(|panel| panel.location)
    }

    fn default_dock(&self, id: &PanelId) -> Dock {
        match id {
            PanelId::Files | PanelId::Projects => Dock::Left,
            PanelId::Scratch | PanelId::Bookmarks | PanelId::Results | PanelId::Errors => {
                Dock::Bottom
            }
            PanelId::Plugin(key) => match self.declared_location(key) {
                Some(Location::Bottom) => Dock::Bottom,
                Some(Location::Right) => Dock::Right,
                _ => Dock::Left,
            },
        }
    }

    pub(super) fn dock_of(&self, id: &PanelId) -> Dock {
        self.config
            .panel_docks
            .get(&self.panel_setting(id))
            .copied()
            .unwrap_or_else(|| self.default_dock(id))
    }

    pub(super) fn panel_hidden(&self, id: &PanelId) -> bool {
        self.config.hidden_panels.contains(&self.panel_setting(id))
    }

    /// Whether the panel is open (the left ones may be folded away with the
    /// sidebar, see `dock_content`).
    pub(super) fn panel_open(&self, id: &PanelId) -> bool {
        match id {
            PanelId::Files => self.panels.files,
            PanelId::Projects => self.panels.projects,
            PanelId::Scratch => self.scratch.open,
            PanelId::Bookmarks => self.bookmark_panel.open,
            PanelId::Results => self.results.open && !self.results.tabs.is_empty(),
            PanelId::Errors => self.show_error_panel && self.format_error.is_some(),
            PanelId::Plugin(key) => self.plugins.dock_showing(key).is_some(),
        }
    }

    /// Whether the panel is in sight.
    pub(super) fn panel_in_sight(&self, id: &PanelId) -> bool {
        self.panel_open(id) && (self.show_sidebar || self.dock_of(id) != Dock::Left)
    }

    /// The panel open at `dock`.
    pub(super) fn open_at(&self, dock: Dock) -> Option<PanelId> {
        if let Some(key) = self.plugins.slot(dock) {
            return Some(PanelId::Plugin(key.clone()));
        }
        [
            PanelId::Files,
            PanelId::Projects,
            PanelId::Results,
            PanelId::Errors,
            PanelId::Scratch,
            PanelId::Bookmarks,
        ]
        .into_iter()
        .find(|id| self.panel_open(id) && self.dock_of(id) == dock)
    }

    /// Puts a panel away; its button stays.
    pub(super) fn close_panel(&mut self, id: &PanelId) {
        match id {
            PanelId::Files | PanelId::Projects => {
                if *id == PanelId::Files {
                    self.panels.files = false;
                } else {
                    self.panels.projects = false;
                }
                self.remember_sidebar_panels();
            }
            PanelId::Scratch => self.scratch.open = false,
            PanelId::Bookmarks => self.bookmark_panel.open = false,
            PanelId::Results => {
                self.results.open = false;
                self.results.focus = false;
            }
            PanelId::Errors => self.show_error_panel = false,
            PanelId::Plugin(key) => {
                if let Some(dock) = self.plugins.dock_showing(key) {
                    *self.plugins.slot_mut(dock) = None;
                    self.close_plugin_panel(key);
                }
                // Its screen lets the keyboard go.
                if self
                    .plugins
                    .screen_focus
                    .as_ref()
                    .is_some_and(|(of, _)| of == key)
                {
                    self.plugins.screen_focus = None;
                }
            }
        }
    }

    fn remember_sidebar_panels(&mut self) {
        if self.config.show_files_panel != self.panels.files
            || self.config.show_projects_panel != self.panels.projects
        {
            self.config.show_files_panel = self.panels.files;
            self.config.show_projects_panel = self.panels.projects;
            self.config_dirty = true;
        }
    }

    /// Closes what is open at `dock`, but `keep`: one panel in each place.
    fn make_room(&mut self, dock: Dock, keep: &PanelId) {
        // (Bounded: each turn closes one.)
        for _ in 0..8 {
            let other = [
                self.plugins
                    .slot(dock)
                    .clone()
                    .map(PanelId::Plugin)
                    .filter(|id| id != keep),
                [
                    PanelId::Files,
                    PanelId::Projects,
                    PanelId::Results,
                    PanelId::Errors,
                    PanelId::Scratch,
                    PanelId::Bookmarks,
                ]
                .into_iter()
                .find(|id| id != keep && self.panel_open(id) && self.dock_of(id) == dock),
            ]
            .into_iter()
            .flatten()
            .next();
            match other {
                Some(other) => self.close_panel(&other),
                None => return,
            }
        }
    }

    /// Opens a panel where it is, and shows it again if it was not to be.
    pub(super) fn open_panel(&mut self, id: &PanelId) -> Task<Message> {
        let setting = self.panel_setting(id);
        if self.config.hidden_panels.remove(&setting) {
            self.config_dirty = true;
        }
        let dock = self.dock_of(id);
        self.make_room(dock, id);
        // The sidebar folded away comes back with what is asked for.
        if dock == Dock::Left && !self.show_sidebar {
            self.show_sidebar = true;
            self.config.show_sidebar = true;
            self.config_dirty = true;
        }
        match id {
            PanelId::Files => {
                self.panels.files = true;
                self.remember_sidebar_panels();
            }
            PanelId::Projects => {
                self.panels.projects = true;
                self.remember_sidebar_panels();
            }
            PanelId::Scratch => {
                self.scratch.open = true;
                self.scratch.refresh();
                self.scratch.error = None;
            }
            PanelId::Bookmarks => {
                self.bookmark_panel.open = true;
                return self.refresh_bookmark_texts(true);
            }
            PanelId::Results => {
                self.results.open = !self.results.tabs.is_empty();
                self.results.focus = self.results.open;
            }
            PanelId::Errors => self.show_error_panel = self.format_error.is_some(),
            PanelId::Plugin(key) => {
                if self.plugins.slot(dock).as_ref() != Some(key) {
                    self.open_plugin_panel(key);
                    *self.plugins.slot_mut(dock) = Some(key.clone());
                }
            }
        }
        Task::none()
    }

    /// What the button of a panel does: opens it, or puts it away.
    pub(super) fn toggle_panel(&mut self, id: &PanelId) -> Task<Message> {
        if self.panel_in_sight(id) {
            self.close_panel(id);
            Task::none()
        } else {
            self.open_panel(id)
        }
    }

    /// Moves a panel, and its button, to another place. Open, it stays open
    /// there.
    pub(super) fn move_panel(&mut self, id: &PanelId, to: Dock) -> Task<Message> {
        let from = self.dock_of(id);
        if from == to {
            return Task::none();
        }
        let setting = self.panel_setting(id);
        // A plugin's panel on show only changes places: it isn't told it
        // closed.
        let shown = match id {
            PanelId::Plugin(key) => self.plugins.dock_showing(key),
            _ => None,
        };
        let open = self.panel_in_sight(id);
        if let Some(at) = shown {
            *self.plugins.slot_mut(at) = None;
        }
        if to == self.default_dock(id) {
            self.config.panel_docks.remove(&setting);
        } else {
            self.config.panel_docks.insert(setting, to);
        }
        self.config_dirty = true;
        if let (Some(_), PanelId::Plugin(key)) = (shown, id) {
            self.make_room(to, id);
            *self.plugins.slot_mut(to) = Some(key.clone());
            self.show_sidebar |= to == Dock::Left;
            return Task::none();
        }
        if open {
            return self.open_panel(id);
        }
        Task::none()
    }

    /// Shows a panel and its button, or neither of them.
    pub(super) fn set_panel_shown(&mut self, id: &PanelId, shown: bool) -> Task<Message> {
        if shown {
            return self.open_panel(id);
        }
        let setting = self.panel_setting(id);
        // With those that share its button.
        let members: Vec<PanelId> = if setting == GIT_GROUP {
            self.plugins
                .git_group()
                .into_iter()
                .map(PanelId::Plugin)
                .collect()
        } else {
            vec![id.clone()]
        };
        for member in members {
            if self.panel_open(&member) {
                self.close_panel(&member);
            }
        }
        self.config.hidden_panels.insert(setting);
        self.config_dirty = true;
        Task::none()
    }

    /// Every panel there is, with its name: the editor's, then those of the
    /// plugins (the Git group once).
    pub(super) fn all_panels(&self) -> Vec<(PanelId, String)> {
        let mut all = vec![
            (PanelId::Files, t!("sidebar.files").to_string()),
            (PanelId::Projects, t!("sidebar.projects").to_string()),
        ];
        let group = self.plugins.git_group();
        let mut group_listed = false;
        for location in [Location::Sidebar, Location::Right, Location::Bottom] {
            for (plugin, panel) in self.plugins.panels(location) {
                let key = (plugin.id().to_string(), panel.id.clone());
                if group.contains(&key) {
                    if !std::mem::replace(&mut group_listed, true) {
                        let front = self.plugins.git_group_front().unwrap_or(key);
                        all.push((PanelId::Plugin(front), "Git".to_string()));
                    }
                    continue;
                }
                let title = self.plugins.panel_title(&key);
                all.push((PanelId::Plugin(key), title));
            }
        }
        all.extend([
            (PanelId::Scratch, t!("scratch.title").to_string()),
            (PanelId::Bookmarks, t!("bookmarks.title").to_string()),
            (PanelId::Results, t!("results.panel").to_string()),
            (PanelId::Errors, t!("panel.errors_title").to_string()),
        ]);
        all
    }

    /// The panels for View › Panel: a tick on those shown, a click shows or
    /// hides.
    pub(super) fn menu_panels(&self) -> Vec<(String, Message)> {
        self.all_panels()
            .into_iter()
            .map(|(id, name)| {
                let shown = !self.panel_hidden(&id);
                (
                    crate::menus::ticked(shown, &name),
                    Message::PanelShown(id, !shown),
                )
            })
            .collect()
    }

    /// The buttons of the bar of a place.
    pub(super) fn tools_at(&self, dock: Dock, dark: bool) -> Vec<Tool<'_>> {
        let p = se_theme::palette(dark);
        let group = self.plugins.git_group();
        let grouped = group.iter().any(|k| k.0 != crate::plugins::migrate::GIT);
        self.all_panels()
            .into_iter()
            .filter(|(id, _)| self.dock_of(id) == dock && !self.panel_hidden(id))
            // The results and the errors have a button once there are some.
            .filter(|(id, _)| match id {
                PanelId::Results => !self.results.tabs.is_empty(),
                PanelId::Errors => self.format_error.is_some(),
                _ => true,
            })
            .map(|(id, name)| {
                let in_group =
                    matches!(&id, PanelId::Plugin(key) if grouped && group.contains(key));
                let open = if in_group {
                    group
                        .iter()
                        .any(|k| self.panel_in_sight(&PanelId::Plugin(k.clone())))
                } else {
                    self.panel_in_sight(&id)
                };
                let color = if open { p.accent } else { p.text };
                let glyph = |code: String| -> Element<'_, Message> {
                    text(code)
                        .font(iced_fonts::NERD_FONT)
                        .size(15)
                        .color(color)
                        .into()
                };
                let icon = match &id {
                    PanelId::Files => crate::sidebar::icons::files(color),
                    PanelId::Projects => crate::sidebar::icons::folder(color),
                    PanelId::Scratch => crate::scratch::icon(color),
                    PanelId::Bookmarks => super::bookmark_panel::ribbon(color, false),
                    PanelId::Results => glyph('\u{ea6d}'.to_string()),
                    PanelId::Errors => glyph('\u{ea6c}'.to_string()),
                    // The picto of Git, whoever is in the group.
                    PanelId::Plugin(_) if in_group => glyph("\u{e725}".to_string()),
                    PanelId::Plugin(key) => glyph(self.plugin_icon(key)),
                };
                let message = if in_group {
                    Message::Plugin(crate::plugins::PluginMsg::ToggleGitGroup)
                } else {
                    match &id {
                        PanelId::Plugin(key) => Message::Plugin(
                            crate::plugins::PluginMsg::TogglePanel(key.0.clone(), key.1.clone()),
                        ),
                        PanelId::Files => Message::TogglePanel(crate::sidebar::Panel::Files),
                        PanelId::Projects => Message::TogglePanel(crate::sidebar::Panel::Projects),
                        PanelId::Scratch => Message::ToggleScratch,
                        PanelId::Bookmarks => Message::ToggleBookmarkPanel,
                        PanelId::Results => Message::Results(super::results::ResultsMsg::Hide),
                        PanelId::Errors => Message::ToggleErrors,
                    }
                };
                Tool {
                    icon,
                    open,
                    tip: if in_group { "Git".to_string() } else { name },
                    message,
                }
            })
            .collect()
    }

    /// The narrow bar at the left (the panels of the left at its top, those
    /// under the editor at its bottom).
    pub(super) fn activity_bar(&self, dark: bool) -> Element<'_, Message> {
        let side = iced::widget::tooltip::Position::Right;
        let buttons = |dock| {
            self.tools_at(dock, dark)
                .into_iter()
                .map(move |tool| rail_button(tool, dark, side, Length::Fill))
        };
        bar(
            column(buttons(Dock::Left))
                .push(Space::new().height(Length::Fill))
                .extend(buttons(Dock::Bottom))
                .spacing(6)
                .into(),
            dark,
        )
    }

    /// The bar at the right, there once a panel is at the right.
    pub(super) fn right_bar(&self, dark: bool) -> Option<Element<'_, Message>> {
        let tools = self.tools_at(Dock::Right, dark);
        (!tools.is_empty()).then(|| {
            let side = iced::widget::tooltip::Position::Left;
            bar(
                column(
                    tools
                        .into_iter()
                        .map(|tool| rail_button(tool, dark, side, Length::Fill)),
                )
                .spacing(6)
                .into(),
                dark,
            )
        })
    }

    /// The buttons of the panels over the editor, for the title bar.
    pub(super) fn top_buttons(&self, dark: bool) -> Element<'_, Message> {
        let side = iced::widget::tooltip::Position::Bottom;
        row(self
            .tools_at(Dock::Top, dark)
            .into_iter()
            .map(|tool| rail_button(tool, dark, side, Length::Fixed(32.0))))
        .spacing(6)
        .into()
    }

    /// The menu and the "−" at the top right of every panel.
    pub(super) fn panel_controls(&self, id: &PanelId, dark: bool) -> Element<'static, Message> {
        let p = se_theme::palette(dark);
        let ghost = move || {
            (se_theme::GhostButton {
                dark,
                active: false,
            })
            .style()
        };
        let current = self.dock_of(id);
        let entries: Vec<Entry> = Dock::ALL
            .into_iter()
            .map(|dock| {
                let name = match dock {
                    Dock::Left => t!("panel.at_left"),
                    Dock::Right => t!("panel.at_right"),
                    Dock::Top => t!("panel.at_top"),
                    Dock::Bottom => t!("panel.at_bottom"),
                };
                crate::menus::choice(
                    crate::menus::ticked(dock == current, &name),
                    Message::PanelDock(id.clone(), dock),
                )
            })
            .chain([
                Entry::Separator,
                crate::menus::choice(
                    crate::menus::ticked(true, &t!("panel.shown")),
                    Message::PanelShown(id.clone(), false),
                ),
            ])
            .collect();
        let gear = button(
            crate::popin::glyph("settings", 13.0)
                .unwrap_or_else(|| text("⚙").size(13))
                .color(p.muted),
        )
        .padding([2, 6])
        .on_press(Message::ContextSub(None))
        .style(ghost());
        let gear = crate::submenu::click_menu(
            se_theme::with_tip(dark, gear, t!("panel.settings").to_string()),
            Message::ContextSub(None),
            move || crate::submenu::Menu {
                card: super::context_menus::plain(&entries.clone(), 240.0, dark),
                subs: Vec::new(),
                submenu: None,
            },
        );
        let minimize = se_theme::with_tip(
            dark,
            button(
                crate::popin::glyph("x", 13.0)
                    .unwrap_or_else(|| text("−").size(16))
                    .color(p.muted),
            )
            .padding([3, 6])
            .on_press(Message::PanelMinimize(id.clone()))
            .style(ghost()),
            t!("panel.minimize").to_string(),
        );
        let dock = current;
        let strip = matches!(dock, Dock::Top | Dock::Bottom);
        let mut controls = row![].spacing(2).align_y(Alignment::Center);
        if strip {
            let big = self.maximized(dock);
            // As the design: the strip's own picto, lit while it is tall.
            let (icon, tip) = if big {
                ("panel-bottom", t!("panel.restore"))
            } else {
                ("panel-bottom", t!("panel.maximize"))
            };
            let picto: Element<'static, Message> = crate::popin::glyph(icon, 13.0)
                .map_or_else(|| text("□").size(13).into(), |g| g.color(p.muted).into());
            controls = controls.push(se_theme::with_tip(
                dark,
                button(picto)
                    .padding([3, 6])
                    .on_press(Message::PanelMaximize(dock))
                    .style((se_theme::GhostButton { dark, active: big }).style()),
                tip.to_string(),
            ));
        }
        controls.push(gear).push(minimize).into()
    }

    /// A strip as tall as it can be, or back to the height it had.
    pub(super) fn toggle_maximized(&mut self, dock: Dock) {
        let most = (self.config.window_height * 0.85).max(super::PANEL_MIN_HEIGHT);
        let (height, restore) = match dock {
            Dock::Top => (&mut self.top_height, &mut self.strip_restore.1),
            _ => (&mut self.panel_height, &mut self.strip_restore.0),
        };
        match restore.take() {
            Some(before) => *height = before,
            None => {
                *restore = Some(*height);
                *height = most;
            }
        }
    }

    /// Whether a strip is as tall as it can be (its button says so).
    fn maximized(&self, dock: Dock) -> bool {
        match dock {
            Dock::Top => self.strip_restore.1.is_some(),
            _ => self.strip_restore.0.is_some(),
        }
    }

    /// How wide the columns and how tall the strips are: those asked for,
    /// less when both strips would leave the editor no room.
    pub(super) fn strip_heights(&self) -> (f32, f32) {
        let top = self.open_at(Dock::Top).map(|_| self.top_height);
        let bottom = self.open_at(Dock::Bottom).map(|_| self.panel_height);
        let asked = top.unwrap_or(0.0) + bottom.unwrap_or(0.0);
        let room = (self.config.window_height - 130.0 - EDITOR_LEAST_HEIGHT).max(200.0);
        let share = if top.is_some() && bottom.is_some() && asked > room {
            room / asked
        } else {
            1.0
        };
        (top.unwrap_or(0.0) * share, bottom.unwrap_or(0.0) * share)
    }

    /// What the panel open at `dock` shows, filling the room of its place.
    pub(super) fn dock_content(
        &self,
        dock: Dock,
        size: f32,
        dark: bool,
    ) -> Option<Element<'_, Message>> {
        if dock == Dock::Left && !self.show_sidebar {
            return None;
        }
        let id = self.open_at(dock)?;
        Some(match &id {
            PanelId::Files | PanelId::Projects => {
                let files = id == PanelId::Files;
                self.sidebar.view(
                    dark,
                    &self.current_file,
                    &self.dirty_files(),
                    &self.bookmarks.marked_paths(),
                    &self.projects,
                    &self.config.project_colors,
                    &self.file_marks,
                    crate::sidebar::Panels {
                        files,
                        projects: !files,
                    },
                    self.tree_view,
                    self.plugin_menus(),
                    self.context_menu_sub.clone(),
                    !self.closed_tabs.is_empty(),
                    self.git_installed(),
                    self.panel_controls(&id, dark),
                )
            }
            PanelId::Scratch => self.scratch_panel(dock, dark),
            PanelId::Bookmarks => self.bookmark_panel_view(dark),
            PanelId::Results => self.results_view(dock, dark),
            PanelId::Errors => self.errors_panel(dark),
            PanelId::Plugin(key) => self.plugin_panel(key, dock, size, dark),
        })
    }

    /// The output of what failed (the formatter).
    fn errors_panel(&self, dark: bool) -> Element<'_, Message> {
        let header = row![
            text(t!("panel.errors").to_string())
                .size(10.5)
                .font(se_theme::UI_MEDIUM)
                .color(se_theme::muted_text(dark)),
            Space::new().width(Length::Fill),
            self.panel_controls(&PanelId::Errors, dark),
        ]
        .align_y(Alignment::Center);
        let body = scrollable(
            container(
                text(self.format_error.clone().unwrap_or_default())
                    .size(12)
                    .color(se_theme::error_color(dark))
                    .font(se_theme::MONO),
            )
            .width(Length::Fill),
        )
        .style(se_theme::Scrollbar { dark }.style())
        .height(Length::Fill);
        container(column![header, body].spacing(6))
            .padding([8, 14])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(se_theme::error_panel(dark))
            .into()
    }

    /// A panel of a plugin, in the shape of its place. One made for the
    /// other shape keeps the room it needs and scrolls (a screen, such as a
    /// terminal's, takes any shape).
    fn plugin_panel<'a>(
        &'a self,
        key: &PanelKey,
        dock: Dock,
        size: f32,
        dark: bool,
    ) -> Element<'a, Message> {
        let header = self.plugin_panel_header(
            key,
            dark,
            self.panel_controls(&PanelId::Plugin(key.clone()), dark),
        );
        let body = self.plugin_panel_body(key, dark);
        let made_wide = self.declared_location(key) == Some(Location::Bottom);
        let screen = self
            .plugins
            .views
            .get(key)
            .is_some_and(super::plugins::has_screen);
        let sideways = || scrollable::Direction::Horizontal(scrollable::Scrollbar::new());
        let body: Element<'a, Message> = if screen {
            body
        } else if dock.is_vertical() && made_wide && size < WIDE_PANEL {
            scrollable(container(body).width(Length::Fixed(WIDE_PANEL)))
                .direction(sideways())
                .style(se_theme::Scrollbar { dark }.style())
                .height(Length::Fill)
                .into()
        } else if !dock.is_vertical() && !made_wide && size < TALL_PANEL {
            scrollable(container(body).height(Length::Fixed(TALL_PANEL)))
                .style(se_theme::Scrollbar { dark }.style())
                .height(Length::Fill)
                .into()
        } else {
            body
        };
        container(column![header, body].spacing(8))
            .padding([8, 12])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(se_theme::panel(dark))
            .into()
    }
}

/// The column of the buttons at a side of the window.
fn bar(buttons: Element<'_, Message>, dark: bool) -> Element<'_, Message> {
    container(buttons)
        .padding([8, 6])
        .width(Length::Fixed(super::ACTIVITY_WIDTH))
        .height(Length::Fill)
        .style(se_theme::panel(dark))
        .into()
}

fn rail_button(
    tool: Tool<'_>,
    dark: bool,
    tip_side: iced::widget::tooltip::Position,
    width: Length,
) -> Element<'_, Message> {
    let open = tool.open;
    let button = button(container(tool.icon).center_x(Length::Fill))
        .padding([7, 0])
        .width(width)
        .on_press(tool.message)
        .style(move |theme: &iced::Theme, status| {
            if open {
                (se_theme::GhostButton { dark, active: true }).style()(theme, status)
            } else {
                (se_theme::Outline { dark }).style()(theme, status)
            }
        });
    iced::widget::tooltip(
        button,
        container(text(tool.tip).size(12))
            .padding([4, 8])
            .style(se_theme::tooltip(dark)),
        tip_side,
    )
    .gap(6)
    .delay(std::time::Duration::from_millis(400))
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn app() -> ArdoiseApp {
        let mut app = ArdoiseApp::blank(Config::default());
        // Whatever the settings of this computer.
        app.config.panel_docks.clear();
        app.config.hidden_panels.clear();
        app.panels = crate::sidebar::Panels {
            files: true,
            projects: false,
        };
        app.show_sidebar = true;
        app
    }

    fn lit(app: &ArdoiseApp, dock: Dock) -> Vec<(String, bool)> {
        app.tools_at(dock, true)
            .into_iter()
            .map(|tool| (tool.tip, tool.open))
            .collect()
    }

    #[test]
    fn each_place_shows_one_panel_at_a_time() {
        let mut app = app();
        assert_eq!(app.open_at(Dock::Left), Some(PanelId::Files));
        let _ = app.update(Message::TogglePanel(crate::sidebar::Panel::Projects));
        assert_eq!(app.open_at(Dock::Left), Some(PanelId::Projects));
        assert!(!app.panels.files);
        let _ = app.update(Message::ToggleScratch);
        let _ = app.update(Message::ToggleBookmarkPanel);
        assert_eq!(app.open_at(Dock::Bottom), Some(PanelId::Bookmarks));
        assert!(!app.scratch.open);
        // The errors take that place too, and give it back.
        app.show_format_error("boom".into());
        assert_eq!(app.open_at(Dock::Bottom), Some(PanelId::Errors));
        assert!(!app.bookmark_panel.open);
        assert_eq!(
            app.open_at(Dock::Left),
            Some(PanelId::Projects),
            "left alone"
        );
    }

    #[test]
    fn a_panel_moves_with_its_button_and_stays_open() {
        let mut app = app();
        let _ = app.update(Message::ToggleScratch);
        let names = |app: &ArdoiseApp, dock| -> Vec<String> {
            lit(app, dock).into_iter().map(|(name, _)| name).collect()
        };
        let scratch = t!("scratch.title").to_string();
        assert!(names(&app, Dock::Bottom).contains(&scratch));
        assert!(app.right_bar(true).is_none(), "no bar without a button");
        for dock in [Dock::Right, Dock::Top, Dock::Left, Dock::Bottom] {
            let _ = app.update(Message::PanelDock(PanelId::Scratch, dock));
            assert_eq!(app.open_at(dock), Some(PanelId::Scratch), "{dock:?}");
            assert!(
                lit(&app, dock).contains(&(scratch.clone(), true)),
                "{dock:?}"
            );
            for other in Dock::ALL.into_iter().filter(|d| *d != dock) {
                assert!(!names(&app, other).contains(&scratch), "{dock:?} {other:?}");
            }
            assert_eq!(app.right_bar(true).is_some(), dock == Dock::Right);
            // It draws there.
            assert!(app.dock_content(dock, 300.0, true).is_some());
        }
        assert!(app.config.panel_docks.is_empty(), "back home: nothing kept");
        // On the left it took the place of the files.
        let _ = app.update(Message::PanelDock(PanelId::Scratch, Dock::Left));
        assert!(!app.panels.files);
        assert_eq!(app.config.panel_docks.get("scratch"), Some(&Dock::Left));
        // A closed one moves closed.
        let _ = app.update(Message::PanelMinimize(PanelId::Scratch));
        let _ = app.update(Message::PanelDock(PanelId::Scratch, Dock::Top));
        assert!(!app.panel_open(&PanelId::Scratch));
    }

    #[test]
    fn minimized_a_panel_keeps_its_button_and_not_shown_it_has_none() {
        let mut app = app();
        let files = t!("sidebar.files").to_string();
        let _ = app.update(Message::PanelMinimize(PanelId::Files));
        assert!(app.open_at(Dock::Left).is_none());
        assert!(lit(&app, Dock::Left).contains(&(files.clone(), false)));
        let _ = app.update(Message::PanelShown(PanelId::Files, false));
        assert!(!lit(&app, Dock::Left).iter().any(|(name, _)| *name == files));
        let hidden = app
            .menu_panels()
            .into_iter()
            .find(|(label, _)| label.ends_with(&files))
            .expect("still listed");
        assert_eq!(hidden.0, crate::menus::ticked(false, &files));
        // The menu brings it back, open.
        let _ = app.update(hidden.1);
        assert_eq!(app.open_at(Dock::Left), Some(PanelId::Files));
        assert!(app.config.hidden_panels.is_empty());
        // So does asking for it by its command.
        let _ = app.update(Message::PanelShown(PanelId::Scratch, false));
        let _ = app.update(Message::ToggleScratch);
        assert!(app.panel_open(&PanelId::Scratch) && !app.panel_hidden(&PanelId::Scratch));
    }

    #[test]
    fn the_left_panel_folds_with_the_sidebar_and_comes_back_when_asked() {
        let mut app = app();
        let _ = app.update(Message::ToggleSidebar);
        assert!(app.dock_content(Dock::Left, 240.0, true).is_none());
        assert!(!app.panel_in_sight(&PanelId::Files));
        let _ = app.update(Message::TogglePanel(crate::sidebar::Panel::Files));
        assert!(app.show_sidebar && app.panel_in_sight(&PanelId::Files));
    }

    #[test]
    fn two_strips_leave_the_editor_its_room() {
        let mut app = app();
        app.config.window_height = 700.0;
        let _ = app.update(Message::ToggleScratch);
        assert_eq!(app.strip_heights(), (0.0, app.panel_height));
        let _ = app.update(Message::PanelDock(PanelId::Bookmarks, Dock::Top));
        let _ = app.update(Message::ToggleBookmarkPanel);
        let (top, bottom) = app.strip_heights();
        assert!(top > 0.0 && bottom > 0.0);
        assert!(top + bottom <= 700.0 - 130.0 - EDITOR_LEAST_HEIGHT + 0.01);
    }

    #[test]
    fn a_strip_is_made_as_tall_as_it_can_be_and_put_back() {
        let mut app = ArdoiseApp::blank(Config::default());
        let before = app.panel_height;
        let _ = app.update(Message::PanelMaximize(Dock::Bottom));
        assert!(app.panel_height > before);
        assert!(app.maximized(Dock::Bottom) && !app.maximized(Dock::Top));
        let _ = app.update(Message::PanelMaximize(Dock::Bottom));
        assert_eq!(app.panel_height, before);
        assert!(!app.maximized(Dock::Bottom));
    }
}
