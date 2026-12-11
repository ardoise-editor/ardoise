//! The grids of the panels of plugins, and the completions of their
//! editors: what the editor does with them before telling the plugin.

use super::*;
use crate::plugins::grid::{self, GridKey, GridMsg};
use crate::plugins::{host, NodeCompletion, PluginMsg};
use ardoise_plugin::protocol::{methods, CompletionParams, Completions, UiEvent};
use ardoise_plugin::ui::{GridEvent, Node};

/// How long a plugin has to answer for completions.
const COMPLETION_WAIT: std::time::Duration = std::time::Duration::from_secs(3);

/// The cursor of a text, in characters from its start.
fn offset_of(text: &str, line: usize, column: usize) -> usize {
    let mut offset = 0;
    for (i, l) in text.split('\n').enumerate() {
        if i == line {
            // The column of a cursor is in bytes.
            return offset + l.char_indices().take_while(|(at, _)| *at < column).count();
        }
        offset += l.chars().count() + 1;
    }
    offset
}

/// Where a character of a text is: line, column (in bytes, as a cursor says
/// it).
fn position_of(text: &str, offset: usize) -> (usize, usize) {
    let mut left = offset;
    for (i, l) in text.split('\n').enumerate() {
        let n = l.chars().count();
        if left <= n {
            return (i, l.char_indices().nth(left).map_or(l.len(), |(at, _)| at));
        }
        left -= n + 1;
    }
    let lines: Vec<&str> = text.split('\n').collect();
    (
        lines.len().saturating_sub(1),
        lines.last().map_or(0, |l| l.len()),
    )
}

/// The start of the word (letters, digits, `_`) that ends at `offset`.
fn word_start(text: &str, offset: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut start = offset.min(chars.len());
    while start > 0 && (chars[start - 1].is_alphanumeric() || chars[start - 1] == '_') {
        start -= 1;
    }
    start
}

/// Where what is typed in the cell of a grid is kept apart from the fields
/// of the panel (no field has a `:` before its name).
fn edit_slot(key: &GridKey) -> (crate::plugins::PanelKey, String) {
    (key.0.clone(), format!(":cell:{}", key.1))
}

/// The same for the filter of a column.
fn filter_slot(key: &GridKey, col: usize) -> (crate::plugins::PanelKey, String) {
    (key.0.clone(), format!(":filter:{}:{col}", key.1))
}

/// An editor of a panel in a tree of nodes, and whether it asks for
/// completions.
fn editor_completes(node: &Node, id: &str) -> bool {
    match node {
        Node::Editor {
            id: this,
            completion,
            ..
        } => this == id && *completion,
        Node::Column { children, .. }
        | Node::Row { children, .. }
        | Node::Card { children, .. } => children.iter().any(|c| editor_completes(c, id)),
        Node::Scroll { child, .. } => editor_completes(child, id),
        Node::Split { first, second, .. } => {
            editor_completes(first, id) || editor_completes(second, id)
        }
        _ => false,
    }
}

impl ArdoiseApp {
    fn grid_node(&self, key: &GridKey) -> Option<&ardoise_plugin::ui::Grid> {
        let root = self.plugins.views.get(&key.0)?;
        grid::find(root, &key.1)
    }

    fn grid_tell(&self, key: &GridKey, event: GridEvent) {
        host::notify(
            &key.0 .0,
            methods::UI_EVENT,
            UiEvent {
                panel: key.0 .1.clone(),
                action: key.1.clone(),
                value: serde_json::to_value(event).ok(),
            },
        );
    }

    pub(super) fn plugin_grid(
        &mut self,
        plugin: String,
        panel: String,
        id: String,
        m: GridMsg,
    ) -> Task<Message> {
        let key: GridKey = ((plugin, panel), id);
        let rows = self.grid_node(&key).map_or(0, |g| g.rows.len());
        match m {
            GridMsg::Scrolled(offset, height) => {
                let view = self.plugins.grids.entry(key.clone()).or_default();
                view.scroll = (offset, height);
                let focus = std::mem::take(&mut view.focus_after_scroll) && view.editing.is_some();
                // The last rows are in view: the plugin may give more.
                let end = rows as f32 * grid::ROW_HEIGHT;
                if rows > 0
                    && offset + height >= end - 2.0 * grid::ROW_HEIGHT
                    && view.end_sent != rows
                {
                    view.end_sent = rows;
                    self.grid_tell(&key, GridEvent::End);
                }
                if focus {
                    return iced::widget::operation::focus(grid::edit_id());
                }
                Task::none()
            }
            GridMsg::ScrolledAcross(offset, width) => {
                self.plugins.grids.entry(key).or_default().across = (offset, width);
                Task::none()
            }
            GridMsg::Press(row, col) | GridMsg::RightPress(row, col) => {
                self.plugins.grid_focus = Some(key.clone());
                self.plugins.editor_focus = None;
                let right = matches!(m, GridMsg::RightPress(..));
                let selection = self.grid_node(&key).and_then(|g| g.selection);
                if let Some(picked) = grid::pressed(selection, (row, col), self.mod_shift, right) {
                    self.grid_tell(
                        &key,
                        GridEvent::Select {
                            anchor: picked.anchor,
                            cursor: picked.cursor,
                        },
                    );
                }
                Task::none()
            }
            GridMsg::Open(row, col) => {
                self.plugins.grid_focus = Some(key.clone());
                self.grid_tell(&key, GridEvent::Open { row, col });
                Task::none()
            }
            GridMsg::Sort(col) => {
                self.grid_tell(&key, GridEvent::Sort { col });
                Task::none()
            }
            GridMsg::ResizeStart(col) => {
                let width = self
                    .grid_node(&key)
                    .and_then(|g| g.columns.get(col).and_then(|c| c.width))
                    .unwrap_or(160.0);
                let view = self.plugins.grids.entry(key).or_default();
                let width = view.widths.get(&col).copied().unwrap_or(width);
                view.resizing = Some((col, width, None));
                Task::none()
            }
            GridMsg::EditInput(value) => {
                self.plugins.has_typed(edit_slot(&key), value.clone());
                self.plugins.grids.entry(key.clone()).or_default().typed = Some(value.clone());
                self.grid_tell(&key, GridEvent::Edit { value });
                Task::none()
            }
            GridMsg::EditCommit => {
                self.grid_tell(&key, GridEvent::Commit);
                Task::none()
            }
            GridMsg::Filter(col, value) => {
                self.plugins
                    .has_typed(filter_slot(&key, col), value.clone());
                let view = self.plugins.grids.entry(key.clone()).or_default();
                view.filters.insert(col, value.clone());
                self.grid_tell(
                    &key,
                    GridEvent::Filter {
                        col,
                        value,
                        submit: false,
                    },
                );
                Task::none()
            }
            GridMsg::FilterSubmit(col) => {
                let typed = self
                    .plugins
                    .grids
                    .get(&key)
                    .and_then(|v| v.filters.get(&col).cloned());
                let value = typed.unwrap_or_else(|| {
                    self.grid_node(&key)
                        .and_then(|g| g.columns.get(col).map(|c| c.filter.clone()))
                        .unwrap_or_default()
                });
                self.grid_tell(
                    &key,
                    GridEvent::Filter {
                        col,
                        value,
                        submit: true,
                    },
                );
                Task::none()
            }
            GridMsg::Menu(action, row, col) => {
                host::notify(
                    &key.0 .0,
                    methods::UI_EVENT,
                    UiEvent {
                        panel: key.0 .1.clone(),
                        action,
                        value: Some(serde_json::json!({"row": row, "col": col})),
                    },
                );
                Task::none()
            }
        }
    }

    /// A panel was drawn again: a grid whose cursor moved out of view
    /// scrolls to it.
    pub(super) fn plugin_grids_follow(&mut self, key: &crate::plugins::PanelKey) -> Task<Message> {
        let Some(root) = self.plugins.views.get(key) else {
            return Task::none();
        };
        let drawn: Vec<_> = grid::all(root)
            .into_iter()
            .map(|g| {
                let editing = g
                    .editing
                    .as_ref()
                    .map(|e| ((e.row, e.col), e.value.clone()));
                let filters: Vec<String> = g.columns.iter().map(|c| c.filter.clone()).collect();
                (
                    g.id.clone(),
                    g.selection.map(|s| s.cursor),
                    editing,
                    filters,
                    g.rows.len(),
                )
            })
            .collect();
        let mut tasks = Vec::new();
        for (id, cursor, editing, filters, rows) in drawn {
            let grid_key = (key.clone(), id.clone());
            for (col, filter) in filters.iter().enumerate() {
                let echo = self.plugins.is_echo(&filter_slot(&grid_key, col), filter);
                let view = self.plugins.grids.entry(grid_key.clone()).or_default();
                if !echo && view.drawn_filters.get(col) != Some(filter) {
                    view.filters.remove(&col);
                }
            }
            self.plugins
                .grids
                .entry(grid_key)
                .or_default()
                .drawn_filters = filters;
            let (editing, value) = editing.unzip();
            let value = value.unwrap_or_default();
            let echo = self
                .plugins
                .is_echo(&edit_slot(&(key.clone(), id.clone())), &value);
            let view = self
                .plugins
                .grids
                .entry((key.clone(), id.clone()))
                .or_default();
            // Another cell, or a value of the plugin's own: its word counts.
            if view.editing != editing || (!echo && view.drawn != value) {
                view.typed = None;
            }
            view.drawn = value;
            // A cell starts being typed in: it is scrolled to even when the
            // cursor was already on it (a row added again after Cancel).
            let started = editing.is_some() && view.editing != editing;
            if view.editing != editing {
                view.editing = editing;
                // The plugin draws the field after the double click: only
                // now is there something to focus. The grid has the
                // keyboard then, even when a button started it (a row
                // added): Tab goes on to the next cell.
                if editing.is_some() {
                    tasks.push(iced::widget::operation::focus(grid::edit_id()));
                    self.plugins.grid_focus = Some((key.clone(), id.clone()));
                    self.plugins.editor_focus = None;
                }
            }
            if view.cursor == cursor && !started {
                continue;
            }
            view.cursor = cursor;
            let Some((row, _)) = cursor else {
                continue;
            };
            if let Some(y) = grid::follow(row, view.scroll.0, view.scroll.1) {
                let last = row + 1 == rows && y > view.scroll.0;
                view.scroll.0 = y;
                view.focus_after_scroll = view.editing.is_some();
                tasks.push(if last {
                    // To the last row (one just added): the very end, as
                    // the grid may have lost height in the same drawing
                    // (the line of what waits for Commit, above it).
                    iced::widget::operation::snap_to(
                        grid::scroll_id(key, &id),
                        iced::widget::scrollable::RelativeOffset { x: 0.0, y: 1.0 },
                    )
                } else {
                    iced::widget::operation::scroll_to(
                        grid::scroll_id(key, &id),
                        iced::widget::scrollable::AbsoluteOffset { x: 0.0, y },
                    )
                });
            }
        }
        Task::batch(tasks)
    }

    /// The pointer drags the edge of a column.
    pub(super) fn plugin_grid_resize(&mut self, x: f32) {
        for view in self.plugins.grids.values_mut() {
            if let Some((col, width, start)) = view.resizing {
                match start {
                    None => view.resizing = Some((col, width, Some(x))),
                    Some(start) => {
                        view.widths.insert(col, grid::dragged(width, x - start));
                    }
                }
            }
        }
    }

    /// The edge of a column let go: the plugin hears its new width.
    pub(super) fn plugin_grid_resize_end(&mut self) {
        let done: Vec<(GridKey, usize, f32)> = self
            .plugins
            .grids
            .iter_mut()
            .filter_map(|(key, view)| {
                let (col, _, _) = view.resizing.take()?;
                Some((key.clone(), col, *view.widths.get(&col)?))
            })
            .collect();
        for (key, col, width) in done {
            self.grid_tell(&key, GridEvent::Resize { col, width });
        }
    }

    /// Whether a column of a grid is being dragged wider.
    pub(super) fn plugin_grid_resizing(&self) -> bool {
        self.plugins.grids.values().any(|v| v.resizing.is_some())
    }

    /// A key, for the grid that has the keyboard (none: not for it). Not a
    /// key a text field took already: Ctrl+A in the field of a WHERE
    /// selects its text, not the grid too.
    pub(super) fn plugin_grid_key(
        &mut self,
        key: &str,
        ctrl: bool,
        alt: bool,
        shift: bool,
        captured: bool,
    ) -> Option<Task<Message>> {
        let focus = self.plugins.grid_focus.clone()?;
        let grid = self.grid_node(&focus)?;
        // Tab in the cell typed in: what was typed is kept, and the next
        // cell is typed in (Shift+Tab: the one before), as in a sheet.
        if let Some(edit) = grid
            .editing
            .as_ref()
            .filter(|_| key == "Tab" && !ctrl && !alt)
        {
            let (row, col) = grid::tab_to(grid, (edit.row, edit.col), shift);
            self.grid_tell(&focus, GridEvent::Commit);
            self.grid_tell(
                &focus,
                GridEvent::Select {
                    anchor: (row, col),
                    cursor: (row, col),
                },
            );
            self.grid_tell(&focus, GridEvent::Open { row, col });
            return Some(Task::none());
        }
        if captured {
            return None;
        }
        // An item of its menu named by the key, on the cell of the cursor.
        if let Some((action, row, col)) = grid::menu_key(grid, key, ctrl, alt, shift) {
            let ((plugin, panel), id) = focus;
            return Some(self.plugin_grid(plugin, panel, id, GridMsg::Menu(action, row, col)));
        }
        if ctrl && key.eq_ignore_ascii_case("v") && grid.editing.is_none() {
            return Some(
                iced::clipboard::read().map(|t| Message::Plugin(PluginMsg::GridPasted(t))),
            );
        }
        let event = grid::key(grid, key, ctrl, shift)?;
        self.grid_tell(&focus, event);
        Some(Task::none())
    }

    /// A key named by a button of the panel the user clicked in last.
    pub(super) fn plugin_panel_key(
        &mut self,
        key: &str,
        ctrl: bool,
        alt: bool,
        shift: bool,
    ) -> Option<Task<Message>> {
        // Typing in an editor of a panel, the keys are the editor's, but
        // Ctrl+Enter: a button of that panel named so (Run, in a console).
        let focus = match (&self.plugins.editor_focus, &self.plugins.grid_focus) {
            (Some((panel, _)), _) if ctrl && key == "Return" => panel.clone(),
            (None, None) => self.plugins.panel_focus.clone()?,
            _ => return None,
        };
        let root = self.plugins.views.get(&focus)?;
        let action = crate::plugins::keyed_button(root, key, ctrl, alt, shift)?;
        host::notify(
            &focus.0,
            methods::UI_EVENT,
            UiEvent {
                panel: focus.1,
                action,
                value: None,
            },
        );
        Some(Task::none())
    }

    pub(super) fn plugin_grid_pasted(&mut self, text: Option<String>) {
        if let (Some(focus), Some(text)) = (self.plugins.grid_focus.clone(), text) {
            self.grid_tell(&focus, GridEvent::Paste { text });
        }
    }

    /// An editor of a panel was typed or clicked in: it has the keyboard, and
    /// a letter typed asks again what may come.
    pub(super) fn plugin_editor_touched(
        &mut self,
        slot: GridKey,
        typed: Option<char>,
        edited: bool,
    ) -> Task<Message> {
        self.plugins.grid_focus = None;
        self.plugins.panel_focus = None;
        self.plugins.editor_focus = Some(slot.clone());
        let open = self
            .plugins
            .completion
            .as_ref()
            .is_some_and(|c| c.editor == slot);
        if let Some(asks) = self.trigger_at_cursor(&slot) {
            if asks && edited {
                return self.plugin_complete(slot);
            }
            if open {
                self.plugins.completion = None;
            }
            return Task::none();
        }
        match typed {
            Some(c) if c.is_alphanumeric() || c == '_' || c == '.' => {
                // As in the editor of files: a name typed asks what may come
                // (`SEL`, the start of a table), a number does not.
                let named = self.config.completion_auto && !self.number_at_cursor(&slot);
                if open || c == '.' || named {
                    return self.plugin_complete(slot);
                }
                Task::none()
            }
            _ => {
                if open {
                    self.plugins.completion = None;
                }
                Task::none()
            }
        }
    }

    /// Whether the word at the cursor of an editor is a number.
    fn number_at_cursor(&self, slot: &GridKey) -> bool {
        let Some((content, _)) = self.plugins.editors.get(slot) else {
            return false;
        };
        let cursor = content.cursor().position;
        let Some(line) = content.line(cursor.line) else {
            return false;
        };
        let before: String = line.text.chars().take(cursor.column).collect();
        let word = before
            .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or_default();
        word.chars().next().is_some_and(|c| c.is_ascii_digit())
    }

    /// Whether the word at the cursor of an editor begins with one of the
    /// characters its plugin completes after; `None` when it names none.
    pub(super) fn trigger_at_cursor(&self, slot: &GridKey) -> Option<bool> {
        let triggers = match self.plugins.field(slot) {
            Some(Node::Editor { triggers, .. }) if !triggers.is_empty() => triggers,
            _ => return None,
        };
        let (content, _) = self.plugins.editors.get(slot)?;
        let cursor = content.cursor().position;
        let line = content.line(cursor.line)?.text.into_owned();
        let before = line.get(..cursor.column).unwrap_or(&line);
        let word = before.rsplit(char::is_whitespace).next();
        let first = word.and_then(|w| w.chars().next());
        Some(first.is_some_and(|c| triggers.contains(&c)))
    }

    /// Asks the plugin what may come at the cursor of one of its editors.
    pub(super) fn plugin_complete(&mut self, slot: GridKey) -> Task<Message> {
        let completes = self
            .plugins
            .views
            .get(&slot.0)
            .is_some_and(|root| editor_completes(root, &slot.1));
        let Some((content, _)) = self.plugins.editors.get(&slot).filter(|_| completes) else {
            return Task::none();
        };
        let text = content.text();
        let cursor = content.cursor().position;
        let offset = offset_of(&text, cursor.line, cursor.column);
        let params = CompletionParams {
            panel: slot.0 .1.clone(),
            editor: slot.1.clone(),
            text,
            offset,
        };
        let plugin = slot.0 .0.clone();
        Task::perform(
            async move {
                let answer =
                    host::request(&plugin, methods::COMPLETION, params, COMPLETION_WAIT).await?;
                serde_json::from_value::<Completions>(answer).map_err(|e| e.to_string())
            },
            move |result| Message::Plugin(PluginMsg::Completed(slot.clone(), offset, result)),
        )
    }

    pub(super) fn plugin_completed(
        &mut self,
        slot: GridKey,
        at: usize,
        result: Result<Completions, String>,
    ) {
        let Some((content, _)) = self.plugins.editors.get(&slot) else {
            return;
        };
        let text = content.text();
        let cursor = content.cursor().position;
        // The cursor moved on since: the answer is old.
        if offset_of(&text, cursor.line, cursor.column) != at {
            return;
        }
        self.plugins.completion = match result {
            Ok(found) if !found.items.is_empty() => Some(NodeCompletion {
                from: found.from.unwrap_or_else(|| word_start(&text, at)),
                editor: slot,
                items: found.items,
                at,
                picked: 0,
            }),
            _ => None,
        };
    }

    /// The keys of the list of completions of an editor of a panel.
    pub(super) fn plugin_completion_key(&mut self, key: &str) -> Option<Task<Message>> {
        let open = self.plugins.completion.as_mut()?;
        let n = open.items.len();
        match key {
            "ArrowDown" => open.picked = (open.picked + 1) % n,
            "ArrowUp" => open.picked = (open.picked + n - 1) % n,
            "Escape" => self.plugins.completion = None,
            "Enter" | "Tab" => {
                let picked = open.picked;
                return Some(self.plugin_completion_accept(picked));
            }
            _ => return None,
        }
        Some(Task::none())
    }

    /// Puts a completion in place of the word at the cursor.
    pub(super) fn plugin_completion_accept(&mut self, index: usize) -> Task<Message> {
        let Some(open) = self.plugins.completion.take() else {
            return Task::none();
        };
        let Some(item) = open.items.get(index) else {
            return Task::none();
        };
        let Some((content, _)) = self.plugins.editors.get_mut(&open.editor) else {
            return Task::none();
        };
        let text = content.text();
        let chars: Vec<char> = text.chars().collect();
        let insert = item.insert.clone().unwrap_or_else(|| item.label.clone());
        let from = open.from.min(chars.len());
        let to = open.at.clamp(from, chars.len());
        let new: String = chars[..from]
            .iter()
            .chain(insert.chars().collect::<Vec<_>>().iter())
            .chain(chars[to..].iter())
            .collect();
        *content = iced::widget::text_editor::Content::with_text(&new);
        self.plugins.has_typed(open.editor.clone(), new.clone());
        let Some((content, _)) = self.plugins.editors.get_mut(&open.editor) else {
            return Task::none();
        };
        let (line, column) = position_of(&new, from + insert.chars().count());
        content.move_to(iced::advanced::text::editor::Cursor {
            position: iced::advanced::text::editor::Position { line, column },
            selection: None,
        });
        host::notify(
            &open.editor.0 .0,
            methods::UI_EVENT,
            UiEvent {
                panel: open.editor.0 .1.clone(),
                action: open.editor.1.clone(),
                value: Some(serde_json::Value::String(new)),
            },
        );
        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::host::Incoming;
    use ardoise_plugin::protocol::Message as Rpc;

    fn app_with_panel(root: serde_json::Value) -> ArdoiseApp {
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        let manifest = ardoise_plugin::manifest::Manifest::parse(
            r#"{"id": "test.grid", "name": "Grid", "version": "1.0.0", "api": 1, "command": ["bin/none"],
                "contributes": {"panels": [{"id": "p", "title": "P", "location": "bottom"}]}}"#,
        )
        .unwrap();
        app.plugins.installed.push(crate::plugins::Installed {
            manifest,
            dir: PathBuf::from("/nowhere"),
            origin: Default::default(),
        });
        let _ = app.update(Message::Plugin(PluginMsg::Incoming(Incoming::Rpc(
            "test.grid".into(),
            Rpc::notification(
                methods::RENDER,
                serde_json::json!({"panel": "p", "root": root}),
            ),
        ))));
        app
    }

    fn key() -> GridKey {
        (
            ("test.grid".to_string(), "p".to_string()),
            "rows".to_string(),
        )
    }

    #[test]
    fn a_grid_of_a_panel_takes_the_keyboard_once_clicked_and_its_columns_are_dragged_wider() {
        let mut app = app_with_panel(serde_json::json!({
            "type": "grid", "id": "rows",
            "columns": [{"name": "id"}, {"name": "name", "width": 100.0}],
            "rows": [{"cells": [{"text": "1"}, {"text": "a"}]}, {"cells": [{"text": "2"}, {"null": true, "text": ""}]}],
            "selection": {"anchor": [0, 0], "cursor": [0, 0]}
        }));
        assert!(
            app.plugin_grid_key("ArrowDown", false, false, false, false)
                .is_none(),
            "not focused yet"
        );
        let _ = app.update(Message::Plugin(PluginMsg::Grid(
            "test.grid".into(),
            "p".into(),
            "rows".into(),
            GridMsg::Press(1, 1),
        )));
        assert_eq!(app.plugins.grid_focus, Some(key()));
        assert!(app
            .plugin_grid_key("ArrowDown", false, false, false, false)
            .is_some());
        assert!(app
            .plugin_grid_key("q", false, false, false, false)
            .is_none());
        // A key a text field of the panel took (Ctrl+A in its WHERE): not
        // the grid's too.
        assert!(app.plugin_grid_key("a", true, false, false, true).is_none());
        assert!(app
            .plugin_grid_key("a", true, false, false, false)
            .is_some());
        // The edge of "name" dragged 40 pixels to the right.
        let _ = app.update(Message::Plugin(PluginMsg::Grid(
            "test.grid".into(),
            "p".into(),
            "rows".into(),
            GridMsg::ResizeStart(1),
        )));
        assert!(app.plugin_grid_resizing());
        let _ = app.update(Message::Plugin(PluginMsg::GridResize(300.0)));
        let _ = app.update(Message::Plugin(PluginMsg::GridResize(340.0)));
        let _ = app.update(Message::Plugin(PluginMsg::GridResizeEnd));
        assert!(!app.plugin_grid_resizing());
        assert_eq!(app.plugins.grids[&key()].widths.get(&1), Some(&140.0));
        // Back in the editor: the keyboard is its own.
        let _ = app.update(Message::EditorAction(
            iced::widget::text_editor::Action::Click(iced::Point::ORIGIN),
        ));
        assert!(app.plugins.grid_focus.is_none());
    }

    #[test]
    fn the_field_of_a_cell_takes_the_keyboard_once_the_plugin_draws_it() {
        let mut app = app_with_panel(serde_json::json!({
            "type": "grid", "id": "rows", "columns": [{"name": "id"}],
            "rows": [{"cells": [{"text": "1"}]}]
        }));
        let panel = key().0;
        assert_eq!(app.plugin_grids_follow(&panel).units(), 0);
        // Nothing in the grid was clicked (a button of the panel added a
        // row): the grid has the keyboard once a cell is typed in.
        assert!(app.plugins.grid_focus.is_none());
        let editing: ardoise_plugin::ui::Node = serde_json::from_value(serde_json::json!({
            "type": "grid", "id": "rows", "columns": [{"name": "id"}],
            "rows": [{"cells": [{"text": "1"}]}],
            "editing": {"row": 0, "col": 0, "value": "1"}
        }))
        .unwrap();
        app.plugins.set_view(panel.clone(), editing);
        assert_eq!(app.plugin_grids_follow(&panel).units(), 1);
        assert_eq!(app.plugins.grid_focus, Some(key()));
        // Drawn again while typing: the focus is left where it is.
        assert_eq!(app.plugin_grids_follow(&panel).units(), 0);
    }

    #[test]
    fn what_is_typed_in_a_cell_stays_while_the_plugin_answers_late() {
        let drawn = |value: &str| -> ardoise_plugin::ui::Node {
            serde_json::from_value(serde_json::json!({
                "type": "grid", "id": "rows", "columns": [{"name": "id"}],
                "rows": [{"cells": [{"text": "1"}]}],
                "editing": {"row": 0, "col": 0, "value": value}
            }))
            .unwrap()
        };
        let mut app = app_with_panel(serde_json::json!({
            "type": "grid", "id": "rows", "columns": [{"name": "id"}],
            "rows": [{"cells": [{"text": "1"}]}]
        }));
        let panel = key().0;
        let draw = |app: &mut ArdoiseApp, value: &str| {
            app.plugins.set_view(panel.clone(), drawn(value));
            let _ = app.plugin_grids_follow(&panel);
            app.plugins.grids[&key()].typed.clone()
        };
        draw(&mut app, "1");
        for typed in ["G", "Gr"] {
            let _ = app.update(Message::Plugin(PluginMsg::Grid(
                "test.grid".into(),
                "p".into(),
                "rows".into(),
                GridMsg::EditInput(typed.into()),
            )));
        }
        assert_eq!(draw(&mut app, "G").as_deref(), Some("Gr"));
        assert_eq!(draw(&mut app, "Gr").as_deref(), Some("Gr"));
        // The plugin puts a value of its own: it is the one shown.
        assert_eq!(draw(&mut app, "NULL"), None);
    }

    #[test]
    fn what_is_typed_in_a_filter_stays_while_the_plugin_answers_late() {
        let drawn = |filter: &str| {
            serde_json::json!({
                "type": "grid", "id": "rows",
                "columns": [{"name": "id", "filter": filter}], "rows": []
            })
        };
        let mut app = app_with_panel(drawn(""));
        let panel = key().0;
        let draw = |app: &mut ArdoiseApp, filter: &str| {
            let node = serde_json::from_value(drawn(filter)).unwrap();
            app.plugins.set_view(panel.clone(), node);
            let _ = app.plugin_grids_follow(&panel);
            app.plugins.grids[&key()].filters.get(&0).cloned()
        };
        draw(&mut app, "");
        for typed in ["a", "ab"] {
            let _ = app.update(Message::Plugin(PluginMsg::Grid(
                "test.grid".into(),
                "p".into(),
                "rows".into(),
                GridMsg::Filter(0, typed.into()),
            )));
        }
        assert_eq!(draw(&mut app, "a").as_deref(), Some("ab"));
        assert_eq!(draw(&mut app, "ab").as_deref(), Some("ab"));
        // Cleared by the plugin.
        assert_eq!(draw(&mut app, ""), None);
    }

    #[test]
    fn a_key_of_the_menu_of_a_grid_does_its_item_and_a_key_of_a_button_presses_it() {
        let mut app = app_with_panel(serde_json::json!({
            "type": "column", "children": [
                {"type": "button", "label": "Copy SQL", "action": "copy_sql", "key": "Ctrl+C"},
                {"type": "input", "id": "filter", "value": ""},
                {"type": "grid", "id": "rows",
                 "columns": [{"name": "id"}],
                 "rows": [{"cells": [{"text": "1"}]}, {"cells": [{"text": "2"}]}],
                 "selection": {"anchor": [1, 0], "cursor": [1, 0]},
                 "menu": [{"label": "Form", "action": "form", "key": "F4"}]}
            ]
        }));
        // Nothing clicked in the panel: its keys are not for it.
        assert!(app.plugin_panel_key("c", true, false, false).is_none());
        let _ = app.update(Message::Plugin(PluginMsg::Ui(
            "test.grid".into(),
            "p".into(),
            "other".into(),
            None,
        )));
        assert!(app.plugin_panel_key("c", true, false, false).is_some());
        assert!(app.plugin_panel_key("c", false, false, false).is_none());
        // Typing in a field: Ctrl+C is the field's.
        let _ = app.update(Message::Plugin(PluginMsg::Input(
            "test.grid".into(),
            "p".into(),
            "filter".into(),
            "x".into(),
        )));
        assert!(app.plugin_panel_key("c", true, false, false).is_none());
        // F4 on the grid: the item of its menu, on the cell of the cursor.
        let _ = app.update(Message::Plugin(PluginMsg::Grid(
            "test.grid".into(),
            "p".into(),
            "rows".into(),
            GridMsg::Press(1, 0),
        )));
        let grid = app.grid_node(&key()).unwrap();
        assert_eq!(
            grid::menu_key(grid, "F4", false, false, false),
            Some(("form".to_string(), 1, 0))
        );
        assert_eq!(grid::menu_key(grid, "F4", true, false, false), None);
        assert!(app
            .plugin_grid_key("F4", false, false, false, false)
            .is_some());
        // Typing in a cell: Tab is for the grid, though the field of the cell
        // has the keyboard (it goes on to the next cell); Ctrl+Tab is not.
        let editing: Node = serde_json::from_value(serde_json::json!({
            "type": "column", "children": [
                {"type": "grid", "id": "rows",
                 "columns": [{"name": "id"}, {"name": "name"}],
                 "rows": [{"cells": [{"text": "1"}, {"text": "a"}]}],
                 "editing": {"row": 0, "col": 0, "value": "1"}}
            ]
        }))
        .unwrap();
        app.plugins
            .set_view(("test.grid".into(), "p".into()), editing);
        assert!(app
            .plugin_grid_key("Tab", false, false, false, true)
            .is_some());
        assert!(app
            .plugin_grid_key("Tab", true, false, false, true)
            .is_none());
        // The editor again: no panel has the keyboard.
        let _ = app.update(Message::Plugin(PluginMsg::Ui(
            "test.grid".into(),
            "p".into(),
            "other".into(),
            None,
        )));
        let _ = app.update(Message::EditorAction(
            iced::widget::text_editor::Action::Click(iced::Point::ORIGIN),
        ));
        assert!(app.plugins.panel_focus.is_none());
    }

    #[test]
    fn ctrl_enter_in_an_editor_of_a_panel_presses_the_button_named_so() {
        let mut app = app_with_panel(serde_json::json!({
            "type": "column", "children": [
                {"type": "editor", "id": "sql", "value": "SELECT 1", "language": "sql"},
                {"type": "row", "children": [
                    {"type": "button", "label": "Run", "action": "run", "key": "Ctrl+Enter"},
                    {"type": "button", "label": "Run all", "action": "all", "key": "Ctrl+Shift+Enter"},
                    {"type": "button", "label": "Copy", "action": "copy", "key": "Ctrl+C"}
                ]}
            ]
        }));
        // Typing in the editor of the panel.
        let _ = app.plugin_editor_touched((key().0, "sql".into()), None, false);
        assert!(app.plugins.editor_focus.is_some());
        assert!(app.plugin_panel_key("Return", true, false, false).is_some());
        assert!(app.plugin_panel_key("Return", true, false, true).is_some());
        // Its other keys stay the editor's: Ctrl+C copies its text.
        assert!(app.plugin_panel_key("c", true, false, false).is_none());
        // Enter alone makes a new line.
        assert!(app
            .plugin_panel_key("Return", false, false, false)
            .is_none());
        // The name the editor gives the key and the one a plugin writes.
        assert!(crate::plugins::key_matches(
            "Ctrl+Enter",
            "Return",
            true,
            false,
            false
        ));
        assert!(!crate::plugins::key_matches(
            "Ctrl+Enter",
            "Return",
            false,
            false,
            false
        ));
    }

    #[test]
    fn a_file_a_plugin_brought_says_where_it_comes_from() {
        let mut app = app_with_panel(serde_json::json!({"type": "column", "children": []}));
        let path = PathBuf::from("/tmp/remote/web/index.html");
        let _ = app.update(Message::Plugin(PluginMsg::Incoming(Incoming::Rpc(
            "test.grid".into(),
            Rpc::notification(
                methods::SET_ORIGIN,
                serde_json::json!({"path": path, "origin": "web:/srv/index.html"}),
            ),
        ))));
        assert_eq!(
            app.plugins.origins.get(&path).map(String::as_str),
            Some("web:/srv/index.html")
        );
        let _ = app.update(Message::Plugin(PluginMsg::Incoming(Incoming::Rpc(
            "test.grid".into(),
            Rpc::notification(methods::SET_ORIGIN, serde_json::json!({"path": path})),
        ))));
        assert!(app.plugins.origins.is_empty());
    }

    #[test]
    fn the_lint_page_is_there_with_the_lint_plugin_and_shows_its_settings() {
        use crate::preferences::{PreferencesMessage, PrefsPage};
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        assert!(!PrefsPage::Lint.shown(&app.plugins), "no plugin, no page");
        // Without it, "Lint settings" lead to the plugins.
        let _ = app.update(Message::OpenLintSettings);
        assert_eq!(app.preferences.page, PrefsPage::Plugins);
        let manifest = ardoise_plugin::manifest::Manifest::parse(
            r#"{"id": "test.lint", "name": "Lint", "version": "1.0.0", "api": 1, "command": ["bin/none"],
                "contributes": {"linter": {"extensions": ["js"]},
                "panels": [{"id": "settings", "title": "Linters", "location": "settings"}]}}"#,
        )
        .unwrap();
        app.plugins.installed.push(crate::plugins::Installed {
            manifest,
            dir: PathBuf::from("/nowhere"),
            origin: Default::default(),
        });
        assert!(PrefsPage::Lint.shown(&app.plugins));
        assert!(PrefsPage::Editor.shown(&app.plugins));
        // The Lint page opens the settings of the plugin, not the list.
        let _ = app.update(Message::Preferences(PreferencesMessage::PageSelected(
            PrefsPage::Lint,
        )));
        assert_eq!(app.preferences.page, PrefsPage::Lint);
        assert_eq!(
            app.plugins.settings_open,
            Some(("test.lint".to_string(), "settings".to_string()))
        );
        // Again: they stay open (not toggled shut).
        let _ = app.update(Message::OpenLintSettings);
        assert!(app.plugins.settings_open.is_some());
    }

    #[test]
    fn checking_for_an_update_of_the_app_updates_the_plugins_too() {
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        let manifest = ardoise_plugin::manifest::Manifest::parse(
            r#"{"id": "test.old", "name": "Old", "version": "1.0.0", "api": 1, "command": ["bin/none"]}"#,
        )
        .unwrap();
        app.plugins.installed.push(crate::plugins::Installed {
            manifest,
            dir: PathBuf::from("/nowhere"),
            origin: crate::plugins::store::Origin {
                repository: Some("someone/plugin-old".into()),
                official: false,
                linked: None,
            },
        });
        let newer = || {
            Message::Plugin(PluginMsg::UpdatesChecked(vec![(
                "test.old".to_string(),
                Ok("1.1.0".to_string()),
            )]))
        };
        // Checked from the list of the plugins: the update is offered only.
        let _ = app.update(newer());
        assert!(app.plugins.updates.contains_key("test.old"));
        assert!(!app.plugins.busy.contains("test.old"));
        // Checked with the app: it installs.
        let _ = app.update(Message::CheckForUpdate);
        assert!(app.plugins.update_all && app.plugins.checking_updates);
        let _ = app.update(newer());
        assert!(app.plugins.busy.contains("test.old"), "being updated");
        assert!(!app.plugins.update_all);
        // The app installed meanwhile: it waits for the plugin to restart.
        let _ = app.update(Message::UpdateInstalled(Ok(())));
        assert!(app.plugins.restart_wanted && !app.restart_due());
        // Done, failed here: nothing is left to wait for. (Sent past
        // `update`, which would restart the tests.)
        let done = PluginMsg::Installed("test.old".into(), Box::new(Err("offline".into())));
        let _ = app.plugin_update(done);
        assert!(app.restart_due());
        // Nor before the check has said which plugins are newer.
        app.plugins.update_all = true;
        app.plugins.checking_updates = true;
        assert!(!app.restart_due());
    }

    #[test]
    fn a_plugin_is_uninstalled_with_its_data_only_when_asked() {
        use crate::app::ActiveOverlay;
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        let add = |app: &mut ArdoiseApp, id: &str| {
            let manifest = ardoise_plugin::manifest::Manifest::parse(&format!(
                r#"{{"id": "{id}", "name": "Kept", "version": "1.0.0", "api": 1, "command": ["bin/none"]}}"#
            ))
            .unwrap();
            app.plugins.installed.push(crate::plugins::Installed {
                manifest,
                dir: PathBuf::from("/nowhere"),
                origin: Default::default(),
            });
            let data = crate::plugins::store::data_dir_of(id).unwrap();
            std::fs::write(data.join("settings.json"), "{}").unwrap();
            data
        };
        // The question comes first, the data unticked.
        let data = add(&mut app, "test.keeps");
        let _ = app.update(Message::Plugin(PluginMsg::AskUninstall(
            "test.keeps".into(),
        )));
        assert_eq!(
            app.overlay,
            ActiveOverlay::ConfirmPluginUninstall("test.keeps".into(), false)
        );
        let _ = app.update(Message::Plugin(PluginMsg::Uninstall("test.keeps".into())));
        assert!(app.plugins.get("test.keeps").is_none());
        assert!(
            data.join("settings.json").is_file(),
            "kept for a later install"
        );
        // With its data: the folder goes too.
        let data = add(&mut app, "test.forgets");
        let _ = app.update(Message::Plugin(PluginMsg::AskUninstall(
            "test.forgets".into(),
        )));
        let _ = app.update(Message::Plugin(PluginMsg::UninstallDataToggled(true)));
        assert_eq!(
            app.overlay,
            ActiveOverlay::ConfirmPluginUninstall("test.forgets".into(), true)
        );
        // It cannot start here: nothing outside of its folder to forget.
        let _ = app.update(Message::Plugin(PluginMsg::UninstallWithData(
            "test.forgets".into(),
        )));
        assert!(app.plugins.get("test.forgets").is_none());
        assert!(!data.exists(), "its data deleted");
        assert!(!app.plugins.busy.contains("test.forgets"));
    }

    #[test]
    fn git_and_the_terminal_are_offered_only_once_their_plugin_is_installed() {
        use crate::config::ShortcutTarget;
        use crate::palette::PaletteCommand;
        use crate::preferences::shortcut_shown;
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        let offered = |app: &ArdoiseApp| {
            let tools = app.plugins.tools();
            let palette: Vec<PaletteCommand> =
                crate::palette::entries(&app.config, true, true, tools, &Default::default())
                    .into_iter()
                    .map(|e| e.command)
                    .collect();
            (
                shortcut_shown(ShortcutTarget::GitCommit, &app.plugins),
                shortcut_shown(ShortcutTarget::ToggleTerminal, &app.plugins),
                palette.contains(&PaletteCommand::ToggleGit),
                palette.contains(&PaletteCommand::ToggleTerminal),
            )
        };
        assert_eq!(offered(&app), (false, false, false, false));
        assert!(shortcut_shown(ShortcutTarget::Undo, &app.plugins));
        let manifest = ardoise_plugin::manifest::Manifest::parse(
            r#"{"id": "ardoise.git", "name": "Git", "version": "1.0.0", "api": 1, "command": ["bin/none"]}"#,
        )
        .unwrap();
        app.plugins.installed.push(crate::plugins::Installed {
            manifest,
            dir: PathBuf::from("/nowhere"),
            origin: Default::default(),
        });
        assert_eq!(offered(&app), (true, false, true, false));
    }

    #[test]
    fn a_plugin_with_settings_has_a_page_of_its_own_in_the_preferences() {
        use crate::preferences::{PreferencesMessage, PrefsPage};
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        let add = |app: &mut ArdoiseApp, json: &str| {
            let manifest = ardoise_plugin::manifest::Manifest::parse(json).unwrap();
            app.plugins.installed.push(crate::plugins::Installed {
                manifest,
                dir: PathBuf::from("/nowhere"),
                origin: Default::default(),
            });
        };
        assert!(app.plugins.settings_pages().is_empty());
        add(
            &mut app,
            r#"{"id": "acme.zebra", "name": "Zebra", "version": "1.0.0", "api": 1, "command": ["bin/none"],
                "contributes": {"panels": [{"id": "settings", "title": "Zebra", "location": "settings"}]}}"#,
        );
        add(
            &mut app,
            r#"{"id": "acme.alpha", "name": "alpha", "version": "1.0.0", "api": 1, "command": ["bin/none"],
                "contributes": {"panels": [{"id": "settings", "title": "Alpha", "location": "settings"}]}}"#,
        );
        // No settings, no page; the linter has the Lint page instead.
        add(
            &mut app,
            r#"{"id": "acme.plain", "name": "Plain", "version": "1.0.0", "api": 1, "command": ["bin/none"]}"#,
        );
        add(
            &mut app,
            r#"{"id": "acme.lint", "name": "Lint", "version": "1.0.0", "api": 1, "command": ["bin/none"],
                "contributes": {"linter": {"extensions": ["js"]},
                "panels": [{"id": "settings", "title": "Linters", "location": "settings"}]}}"#,
        );
        let names: Vec<String> = app
            .plugins
            .settings_pages()
            .into_iter()
            .map(|(_, name)| name)
            .collect();
        assert_eq!(names, vec!["alpha", "Zebra"], "by name, whatever the case");
        // Its page opens its settings (and closes the ones that were open).
        let _ = app.update(Message::Preferences(
            PreferencesMessage::PluginPageSelected("acme.zebra".into()),
        ));
        assert_eq!(app.preferences.page, PrefsPage::PluginSettings);
        assert_eq!(app.preferences.plugin_page.as_deref(), Some("acme.zebra"));
        assert_eq!(
            app.plugins.settings_open,
            Some(("acme.zebra".to_string(), "settings".to_string()))
        );
        let _ = app.update(Message::Preferences(
            PreferencesMessage::PluginPageSelected("acme.alpha".into()),
        ));
        assert_eq!(
            app.plugins.settings_open,
            Some(("acme.alpha".to_string(), "settings".to_string()))
        );
        // Asked for by the plugin (the menu of its panel), they open the
        // preferences on that page; asked for again, they stay.
        let ask = |app: &mut ArdoiseApp, id: &str| {
            let _ = app.update(Message::Plugin(PluginMsg::Incoming(Incoming::Rpc(
                id.into(),
                Rpc::notification(
                    methods::SHOW_PANEL,
                    serde_json::json!({"panel": "settings"}),
                ),
            ))));
        };
        assert!(!app.show_preferences);
        for _ in 0..2 {
            ask(&mut app, "acme.zebra");
            assert!(app.show_preferences);
            assert_eq!(app.preferences.page, PrefsPage::PluginSettings);
            assert_eq!(app.preferences.plugin_page.as_deref(), Some("acme.zebra"));
            assert_eq!(
                app.plugins.settings_open,
                Some(("acme.zebra".to_string(), "settings".to_string()))
            );
        }
        ask(&mut app, "acme.lint");
        assert_eq!(app.preferences.page, PrefsPage::Lint);
        // Removed, it has no page any more.
        app.plugins.installed.retain(|p| p.id() != "acme.alpha");
        let ids: Vec<String> = app
            .plugins
            .settings_pages()
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        assert_eq!(ids, vec!["acme.zebra"]);
    }

    #[test]
    fn the_rows_scroll_to_a_cursor_moved_out_of_view() {
        let rows: Vec<_> = (0..50)
            .map(|i| serde_json::json!({"cells": [{"text": i.to_string()}]}))
            .collect();
        let grid = |row: usize| {
            serde_json::json!({
                "type": "grid", "id": "rows", "columns": [{"name": "n"}], "rows": rows,
                "selection": {"anchor": [row, 0], "cursor": [row, 0]}
            })
        };
        let mut app = app_with_panel(grid(0));
        app.plugins.grids.entry(key()).or_default().scroll = (0.0, 10.0 * grid::ROW_HEIGHT);
        let _ = app.update(Message::Plugin(PluginMsg::Incoming(Incoming::Rpc(
            "test.grid".into(),
            Rpc::notification(
                methods::RENDER,
                serde_json::json!({"panel": "p", "root": grid(30)}),
            ),
        ))));
        let view = &app.plugins.grids[&key()];
        assert_eq!(view.cursor, Some((30, 0)));
        assert_eq!(view.scroll.0, 21.0 * grid::ROW_HEIGHT);
    }

    #[test]
    fn a_name_typed_in_an_editor_that_completes_asks_what_may_come() {
        let mut app = app_with_panel(serde_json::json!({
            "type": "editor", "id": "sql", "value": "", "language": "sql", "completion": true
        }));
        let slot = (
            ("test.grid".to_string(), "p".to_string()),
            "sql".to_string(),
        );
        let typed = |app: &mut ArdoiseApp, text: &str| {
            let mut content = iced::widget::text_editor::Content::with_text(text);
            content.perform(iced::widget::text_editor::Action::Move(
                iced::widget::text_editor::Motion::DocumentEnd,
            ));
            app.plugins
                .editors
                .insert(slot.clone(), (content, text.into()));
            let last = text.chars().last();
            app.plugin_editor_touched(slot.clone(), last, true).units()
        };
        // `SEL`: the plugin is asked (for SELECT), without Ctrl+Space.
        assert_eq!(typed(&mut app, "SEL"), 1);
        assert_eq!(typed(&mut app, "SELECT * FROM cu"), 1);
        // A number, a space: not.
        assert_eq!(typed(&mut app, "LIMIT 10"), 0);
        assert_eq!(typed(&mut app, "SELECT "), 0);
        // Not when completing as one types is off.
        app.config.completion_auto = false;
        assert_eq!(typed(&mut app, "SEL"), 0);
    }

    #[test]
    fn a_completion_of_the_plugin_takes_the_place_of_the_word_at_the_cursor() {
        let mut app = app_with_panel(serde_json::json!({
            "type": "editor", "id": "sql", "value": "select na", "language": "sql", "completion": true
        }));
        let slot = (
            ("test.grid".to_string(), "p".to_string()),
            "sql".to_string(),
        );
        {
            let (content, _) = app.plugins.editors.get_mut(&slot).expect("its editor");
            content.perform(iced::widget::text_editor::Action::Move(
                iced::widget::text_editor::Motion::DocumentEnd,
            ));
        }
        app.plugin_completed(
            slot.clone(),
            9,
            Ok(Completions {
                items: vec![
                    ardoise_plugin::protocol::CompletionItem {
                        label: "name".into(),
                        ..Default::default()
                    },
                    ardoise_plugin::protocol::CompletionItem {
                        label: "nature".into(),
                        insert: Some("nature AS n".into()),
                        detail: "column".into(),
                    },
                ],
                from: None,
            }),
        );
        let open = app.plugins.completion.as_ref().expect("a list");
        assert_eq!(open.from, 7);
        assert!(app.plugin_completion_key("ArrowDown").is_some());
        assert!(app.plugin_completion_key("Enter").is_some());
        assert!(app.plugins.completion.is_none());
        let (content, _) = &app.plugins.editors[&slot];
        assert_eq!(content.text(), "select nature AS n");
        assert_eq!(content.cursor().position.column, 18);
        // An old answer (the cursor moved on) is dropped.
        app.plugin_completed(slot, 3, Ok(Completions::default()));
        assert!(app.plugins.completion.is_none());
    }

    #[test]
    fn a_cursor_is_counted_in_characters_and_found_back() {
        let text = "select é\nfrom t";
        assert_eq!(offset_of(text, 1, 4), 13);
        assert_eq!(position_of(text, 13), (1, 4));
        assert_eq!(position_of(text, 8), (0, 9));
        assert_eq!(offset_of(text, 0, 9), 8);
        assert_eq!(offset_of(text, 0, 99), 8);
        assert_eq!(word_start("from us", 7), 5);
        assert_eq!(word_start("a.b_c", 5), 2);
    }
}
