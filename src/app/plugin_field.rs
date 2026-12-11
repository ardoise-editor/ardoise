//! The text fields of the panels of plugins that take files (a chat): what is
//! dropped on one, dragged there from the projects or pasted in it, a
//! screenshot too. And those made higher by their top edge, and the pictures
//! a panel shows.

use ardoise_plugin::protocol::methods;
use ardoise_plugin::ui::{Attached, Node};
use iced::widget::selector::{self, Candidate};

use super::*;
use crate::plugins::grid::GridKey;
use crate::plugins::{host, PluginMsg};

/// The least height of a field, and its most: this share of the window.
const LEAST: f32 = 48.0;
const MOST: f32 = 0.6;

/// Where files may be dropped: the list of projects, and the fields that take
/// them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DropPlaces {
    pub projects: Option<iced::Rectangle>,
    pub fields: Vec<(GridKey, iced::Rectangle)>,
}

impl DropPlaces {
    pub(super) fn field_at(&self, at: iced::Point) -> Option<GridKey> {
        let field = self.fields.iter().find(|(_, bounds)| bounds.contains(at))?;
        Some(field.0.clone())
    }
}

/// What the clipboard held when it was pasted in such a field.
#[derive(Debug, Clone, PartialEq)]
pub enum Pasted {
    Files(Vec<PathBuf>),
    Text(String),
    Nothing,
}

/// The files a text names, where the clipboard only holds text: pictures
/// only, as a path copied to be written is a text.
fn named_pictures(text: &str) -> Vec<PathBuf> {
    let files = file_clipboard::clipboard_paths(text);
    let picture = |path: &PathBuf| {
        let extension = path.extension().unwrap_or_default().to_string_lossy();
        ["png", "jpg", "jpeg", "gif", "webp"].contains(&extension.to_lowercase().as_str())
    };
    if files.iter().all(picture) {
        files
    } else {
        Vec::new()
    }
}

/// Keeps a picture pasted among the data of a plugin, for its user only.
fn keep_picture(plugin: &str, bytes: &[u8], extension: &str) -> Option<PathBuf> {
    let folder = crate::plugins::store::data_dir_of(plugin)?.join("pasted");
    std::fs::create_dir_all(&folder).ok()?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let path = folder.join(format!("{}.{extension}", now.ok()?.as_millis()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(&path).ok()?;
    std::io::Write::write_all(&mut file, bytes).ok()?;
    Some(path)
}

/// What the clipboard holds: files first, then a text (a picture copied with
/// its text is wanted as text), then a picture.
async fn pasted(plugin: String, text: Option<String>) -> Pasted {
    if let Some(files) = crate::native_files::read().await {
        return Pasted::Files(files.lines().map(PathBuf::from).collect());
    }
    if let Some(text) = text.filter(|t| !t.is_empty()) {
        if !crate::native_files::ready() {
            let files = named_pictures(&text);
            if !files.is_empty() {
                return Pasted::Files(files);
            }
        }
        return Pasted::Text(text);
    }
    let Some((bytes, extension)) = crate::native_files::picture().await else {
        return Pasted::Nothing;
    };
    let kept = tokio::task::spawn_blocking(move || keep_picture(&plugin, &bytes, extension));
    match kept.await.ok().flatten() {
        Some(path) => Pasted::Files(vec![path]),
        None => Pasted::Nothing,
    }
}

impl ArdoiseApp {
    /// Where files may be dropped now.
    pub(super) fn drop_places(&self) -> Task<DropPlaces> {
        let fields: Vec<(iced::widget::Id, GridKey)> = self
            .plugins
            .attach_fields()
            .into_iter()
            .map(|slot| (crate::plugins::render::field_id(&slot), slot))
            .collect();
        let projects = crate::sidebar::projects_id();
        selector::find_all(move |candidate: Candidate<'_>| {
            let id = candidate.id()?;
            let field = fields.iter().find(|(field, _)| field == id);
            let slot = field.map(|(_, slot)| slot.clone());
            if slot.is_none() && *id != projects {
                return None;
            }
            Some((slot, candidate.visible_bounds()?))
        })
        .map(|found| {
            let mut places = DropPlaces::default();
            for (slot, bounds) in found {
                match slot {
                    Some(slot) => places.fields.push((slot, bounds)),
                    None => places.projects = places.projects.or(Some(bounds)),
                }
            }
            places
        })
    }

    /// Gives files to a field.
    pub(super) fn attach(&mut self, slot: &GridKey, files: Vec<PathBuf>) -> Task<Message> {
        self.plugins.attach_over = None;
        let action = self
            .plugins
            .field(slot)
            .and_then(|node| match node {
                Node::Editor { attach, .. } => attach.clone(),
                _ => None,
            })
            .filter(|_| !files.is_empty());
        if let Some(action) = action {
            self.tell_field(slot, action, serde_json::to_value(Attached { files }).ok());
        }
        Task::none()
    }

    fn tell_field(&self, slot: &GridKey, action: String, value: Option<serde_json::Value>) {
        host::notify(
            &slot.0 .0,
            methods::UI_EVENT,
            ardoise_plugin::protocol::UiEvent {
                panel: slot.0 .1.clone(),
                action,
                value,
            },
        );
    }

    /// Ctrl/Cmd+V in a field that takes files.
    pub(super) fn paste_in_field(&mut self, slot: GridKey) -> Task<Message> {
        iced::clipboard::read().then(move |text| {
            let slot = slot.clone();
            Task::perform(pasted(slot.0 .0.clone(), text), move |pasted| {
                Message::Plugin(PluginMsg::FieldPasted(slot.clone(), pasted))
            })
        })
    }

    pub(super) fn pasted_in_field(&mut self, slot: GridKey, pasted: Pasted) -> Task<Message> {
        match pasted {
            Pasted::Files(files) => self.attach(&slot, files),
            Pasted::Text(text) => {
                let paste = text_editor::Edit::Paste(std::sync::Arc::new(text));
                let ((plugin, panel), id) = slot;
                self.handle(Message::Plugin(PluginMsg::EditorAction(
                    plugin,
                    panel,
                    id,
                    text_editor::Action::Edit(paste),
                )))
            }
            Pasted::Nothing => Task::none(),
        }
    }

    /// A file of the tree is dragged: the field under the pointer is marked.
    pub(super) fn tree_dragged(&mut self, at: iced::Point) -> Task<Message> {
        if self.tree_drag.is_none() {
            return Task::none();
        }
        let Some(places) = &self.drag_bounds else {
            return self.drop_places().map(Message::DragBounds);
        };
        self.plugins.attach_over = places.field_at(at);
        if self.plugins.attach_over.is_some() {
            self.projects.drop_target = None;
        }
        Task::none()
    }

    // ── Its height ────────────────────────────────────────────────────

    pub(super) fn field_resize_start(&mut self, slot: GridKey) {
        let drawn = match self.plugins.field(&slot) {
            Some(Node::Editor { height, .. }) => *height,
            _ => None,
        };
        let height = self.plugins.field_heights.get(&slot).copied().or(drawn);
        if let Some(height) = height {
            self.plugins.field_drag = Some((slot, height, None));
        }
    }

    pub(super) fn field_resize(&mut self, y: f32) {
        let most = (self.config.window_height * MOST).max(LEAST);
        if let Some((slot, height, anchor)) = &mut self.plugins.field_drag {
            let anchor = *anchor.get_or_insert(y);
            let height = (*height + anchor - y).clamp(LEAST, most);
            self.plugins.field_heights.insert(slot.clone(), height);
        }
    }

    /// Let go: the plugin is told, and draws it so.
    pub(super) fn field_resize_end(&mut self) {
        let Some((slot, _, Some(_))) = self.plugins.field_drag.take() else {
            return;
        };
        let height = self.plugins.field_heights.get(&slot).copied();
        self.tell_height(&slot, height);
    }

    /// Back to the height the plugin gives it.
    pub(super) fn field_resize_reset(&mut self, slot: GridKey) {
        self.plugins.field_drag = None;
        self.plugins.field_heights.remove(&slot);
        self.tell_height(&slot, None);
    }

    fn tell_height(&self, slot: &GridKey, height: Option<f32>) {
        if let Some(Node::Editor {
            resize: Some(action),
            ..
        }) = self.plugins.field(slot)
        {
            let height = height.map(|h| serde_json::json!(h.round()));
            self.tell_field(slot, action.clone(), height);
        }
    }

    // ── Pictures ──────────────────────────────────────────────────────

    /// Reads the pictures a panel shows that were not read yet, and forgets
    /// those no panel shows.
    pub(super) fn plugin_pictures(&mut self) -> Task<Message> {
        let wanted = self.plugins.pictures_shown();
        let pictures = &mut self.plugins.pictures;
        pictures.retain(|path, _| wanted.contains(path));
        let new: Vec<PathBuf> = wanted
            .into_iter()
            .filter(|path| !pictures.contains_key(path))
            .collect();
        Task::batch(new.into_iter().map(|path| {
            self.plugins.pictures.insert(path.clone(), None);
            Task::perform(
                crate::preview::images::thumbnail(path.clone()),
                move |picture| Message::Plugin(PluginMsg::PictureRead(path.clone(), picture)),
            )
        }))
    }
}

impl ArdoiseApp {
    /// Whether an editor of a panel scrolls in a frame of its own.
    pub(super) fn plugin_editor_scrolls(&self, slot: &GridKey) -> bool {
        matches!(
            self.plugins.field(slot),
            Some(Node::Editor { line, submit, .. })
                if crate::plugins::render::scrolls(*line, submit)
        )
    }

    /// Scrolls the frame of a code editor so that the line of its cursor is
    /// in view, once each time that line changes.
    pub(super) fn plugin_editor_follow(&mut self, slot: &GridKey) -> Task<Message> {
        use crate::plugins::render::{editor_scroll_id, EDITOR_LINE, EDITOR_PAD};
        if !self.plugin_editor_scrolls(slot) {
            return Task::none();
        }
        let Some((content, _)) = self.plugins.editors.get(slot) else {
            return Task::none();
        };
        let line = content.cursor().position.line;
        if self.plugins.editor_followed.insert(slot.clone(), line) == Some(line) {
            return Task::none();
        }
        // Not scrolled yet: the text has room.
        let Some(&(top, height)) = self.plugins.editor_views.get(slot) else {
            return Task::none();
        };
        let Some(y) = shown_from(top, height, line, EDITOR_LINE, EDITOR_PAD) else {
            return Task::none();
        };
        self.plugins.editor_views.insert(slot.clone(), (y, height));
        iced::widget::operation::scroll_to(
            editor_scroll_id(slot),
            iced::widget::scrollable::AbsoluteOffset { x: 0.0, y },
        )
    }

    /// The code editors of a panel drawn again: the cursor the plugin moved
    /// (a statement written at the end) comes into view.
    pub(super) fn plugin_editors_follow(
        &mut self,
        key: &crate::plugins::PanelKey,
    ) -> Task<Message> {
        let slots: Vec<GridKey> = self
            .plugins
            .editors
            .keys()
            .filter(|slot| slot.0 == *key)
            .cloned()
            .collect();
        // What the panel shows around an editor may have changed shape (the
        // rows of a query under it): its frame, made again at the top, goes
        // back where it was.
        let kept = slots.iter().filter_map(|slot| {
            let (top, _) = self.plugins.editor_views.get(slot)?;
            Some(iced::widget::operation::scroll_to(
                crate::plugins::render::editor_scroll_id(slot),
                iced::widget::scrollable::AbsoluteOffset { x: 0.0, y: *top },
            ))
        });
        let kept: Vec<_> = kept.collect();
        let follow: Vec<_> = slots
            .iter()
            .map(|slot| self.plugin_editor_follow(slot))
            .collect();
        Task::batch(kept.into_iter().chain(follow))
    }

    /// A click under the text of a code editor: it takes the keyboard, its
    /// cursor at the end.
    pub(super) fn plugin_editor_below(&mut self, slot: GridKey) -> Task<Message> {
        let Some((content, _)) = self.plugins.editors.get_mut(&slot) else {
            return Task::none();
        };
        content.perform(text_editor::Action::Move(text_editor::Motion::DocumentEnd));
        let touched = self.plugin_editor_touched(slot.clone(), None, false);
        Task::batch([
            touched,
            iced::widget::operation::focus(crate::plugins::render::editor_text_id(&slot)),
            self.plugin_editor_follow(&slot),
        ])
    }
}

/// Where the view of a text scrolled to `top`, `height` high, goes so that
/// `line` is in it (none: it is).
fn shown_from(top: f32, height: f32, line: usize, line_height: f32, pad: f32) -> Option<f32> {
    let start = pad + line as f32 * line_height;
    let end = start + line_height;
    if start < top {
        Some((start - pad).max(0.0))
    } else if end > top + height {
        Some(end + pad - height)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ardoise_plugin::ui::{column, editor, picture};

    fn slot() -> GridKey {
        (("acme.ai".into(), "chat".into()), "prompt".into())
    }

    fn app(root: Node) -> ArdoiseApp {
        let mut app = ArdoiseApp::blank(Config::default());
        app.config.window_height = 1000.0;
        app.plugins.set_view(slot().0, root);
        app
    }

    fn field() -> Node {
        editor("prompt", "", "")
            .height(90.0)
            .on_submit("send")
            .on_resize("tall")
            .on_attach("files")
            .complete_after(['/', '@'])
    }

    #[test]
    fn files_dropped_on_a_field_that_takes_them_are_not_opened() {
        let mut app = app(column([field(), editor("other", "", "")]));
        assert_eq!(app.plugins.attach_fields(), [slot()]);
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.png");
        std::fs::write(&file, "x").unwrap();
        let bounds = iced::Rectangle {
            x: 500.0,
            y: 600.0,
            width: 300.0,
            height: 90.0,
        };
        let places = DropPlaces {
            projects: None,
            fields: vec![(slot(), bounds)],
        };
        let (on, beside) = (
            iced::Point::new(520.0, 620.0),
            iced::Point::new(520.0, 300.0),
        );
        // Dragged over it, it is marked.
        let _ = app.update(Message::DragBounds(places.clone()));
        let _ = app.update(Message::FilesDrag(crate::native_files::Drag::Over(
            on.x, on.y,
        )));
        assert_eq!(app.plugins.attach_over, Some(slot()));
        let _ = app.view();
        let _ = app.update(Message::FilesDroppedAt(
            vec![file.clone()],
            on,
            places.clone(),
        ));
        assert_eq!(app.plugins.attach_over, None);
        assert_eq!(app.pending_open, None);
        let _ = app.update(Message::FilesDroppedAt(vec![file.clone()], beside, places));
        assert_eq!(app.pending_open, Some(file));
    }

    #[test]
    fn a_file_of_the_tree_let_go_on_a_field_is_not_moved() {
        let mut app = app(field());
        let bounds = iced::Rectangle {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
        };
        let _ = app.update(Message::TreePress(PathBuf::from("/p/src/a.png")));
        let _ = app.update(Message::DragBounds(DropPlaces {
            projects: None,
            fields: vec![(slot(), bounds)],
        }));
        app.tree_drag = Some((PathBuf::from("/p/src/a.png"), true));
        app.projects.drop_target = Some(PathBuf::from("/p/docs"));
        let _ = app.update(Message::TreeDragged(iced::Point::new(10.0, 10.0)));
        assert_eq!(app.plugins.attach_over, Some(slot()));
        let _ = app.update(Message::TreeRelease);
        assert_eq!(app.overlay, ActiveOverlay::None);
        assert!(app.drag_bounds.is_none() && app.plugins.attach_over.is_none());
    }

    #[test]
    fn a_field_is_made_higher_by_its_top_edge_and_the_plugin_has_the_last_word() {
        let mut app = app(field());
        let send = |app: &mut ArdoiseApp, message| {
            let _ = app.update(Message::Plugin(message));
        };
        let height = |app: &ArdoiseApp| app.plugins.field_heights.get(&slot()).copied();
        send(&mut app, PluginMsg::FieldResizeStart(slot()));
        // Pressed and let go: nothing is asked.
        send(&mut app, PluginMsg::FieldResizeEnd);
        assert_eq!(height(&app), None);
        send(&mut app, PluginMsg::FieldResizeStart(slot()));
        for (y, expected) in [
            (500.0, 90.0),
            (440.0, 150.0),
            (-900.0, 600.0),
            (900.0, 48.0),
            (400.0, 190.0),
        ] {
            send(&mut app, PluginMsg::FieldResize(y));
            assert_eq!(height(&app), Some(expected), "{y}");
        }
        // Drawn meanwhile: the drag goes on.
        app.plugins.set_view(slot().0, field());
        assert_eq!(height(&app), Some(190.0));
        send(&mut app, PluginMsg::FieldResizeEnd);
        let _ = app.view();
        assert_eq!(height(&app), Some(190.0), "until it is drawn again");
        app.plugins.set_view(slot().0, field().height(190.0));
        assert_eq!(height(&app), None);
    }

    #[test]
    fn a_field_asks_what_may_come_after_its_characters_only() {
        let mut app = app(field());
        for (text, asks) in [
            ("/", true),
            ("/mod", true),
            ("see @src/ma", true),
            ("see", false),
            ("a/b", false),
            ("/model ", false),
            ("", false),
        ] {
            let mut content = text_editor::Content::with_text(text);
            content.perform(text_editor::Action::Move(text_editor::Motion::DocumentEnd));
            app.plugins.editors.insert(slot(), (content, text.into()));
            assert_eq!(app.trigger_at_cursor(&slot()), Some(asks), "{text:?}");
        }
        // The cursor is where it is seen, letters with an accent before it.
        let text = "résumé é @sr";
        let mut content = text_editor::Content::with_text(text);
        content.perform(text_editor::Action::Move(text_editor::Motion::DocumentEnd));
        app.plugins.editors.insert(slot(), (content, text.into()));
        assert_eq!(app.trigger_at_cursor(&slot()), Some(true));
        let found = ardoise_plugin::protocol::Completions {
            items: vec![ardoise_plugin::protocol::CompletionItem {
                label: "src/é.rs".into(),
                insert: Some("@src/é.rs ".into()),
                detail: String::new(),
            }],
            from: Some(9),
        };
        app.plugin_completed(slot(), 12, Ok(found));
        let _ = app.update(Message::Plugin(PluginMsg::CompletionKey("Tab")));
        let (content, _) = &app.plugins.editors[&slot()];
        assert_eq!(content.text().trim_end(), "résumé é @src/é.rs");
        let mut end: text_editor::Content = text_editor::Content::with_text("résumé é @src/é.rs ");
        end.perform(text_editor::Action::Move(text_editor::Motion::DocumentEnd));
        assert_eq!(content.cursor().position, end.cursor().position);
        app.plugins.set_view(slot().0, editor("prompt", "", ""));
        assert_eq!(app.trigger_at_cursor(&slot()), None);
    }

    #[test]
    fn the_view_of_a_code_editor_goes_where_its_cursor_is() {
        // Lines 10 high, 4 above the first; a view 50 high.
        assert_eq!(shown_from(0.0, 50.0, 2, 10.0, 4.0), None);
        // Under the view: its bottom just under the line.
        assert_eq!(shown_from(0.0, 50.0, 6, 10.0, 4.0), Some(28.0));
        // Above it: the line at its top.
        assert_eq!(shown_from(60.0, 50.0, 3, 10.0, 4.0), Some(30.0));
        assert_eq!(shown_from(60.0, 50.0, 0, 10.0, 4.0), Some(0.0));
    }

    #[test]
    fn the_keys_of_a_field_go_to_its_list_then_send_or_paste() {
        use crate::plugins::render::EditorKeys;
        use iced::keyboard::{key, Key, Modifiers};
        use text_editor::{Binding, KeyPress, Status};
        let press = |key: Key, physical, modifiers| KeyPress {
            modified_key: key.clone(),
            key,
            physical_key: key::Physical::Code(physical),
            modifiers,
            text: None,
            status: Status::Focused { is_hovered: false },
        };
        let enter = |modifiers| press(Key::Named(key::Named::Enter), key::Code::Enter, modifiers);
        let mut keys = EditorKeys {
            slot: slot(),
            listed: true,
            submit: Some("send".into()),
            attach: true,
            line: false,
        };
        assert!(matches!(
            keys.binding(enter(Modifiers::empty())),
            Some(Binding::Custom(Message::Plugin(PluginMsg::CompletionKey(
                "Enter"
            ))))
        ));
        let escape = press(
            Key::Named(key::Named::Escape),
            key::Code::Escape,
            Modifiers::empty(),
        );
        // It keeps the keyboard.
        assert!(matches!(
            keys.binding(escape),
            Some(Binding::Sequence(none)) if none.is_empty()
        ));
        keys.listed = false;
        assert!(matches!(
            keys.binding(enter(Modifiers::empty())),
            Some(Binding::Custom(Message::Plugin(PluginMsg::EditorSubmit(
                ..
            ))))
        ));
        assert!(matches!(
            keys.binding(enter(Modifiers::SHIFT)),
            Some(Binding::Enter)
        ));
        let paste = || {
            press(
                Key::Character("v".into()),
                key::Code::KeyV,
                Modifiers::COMMAND,
            )
        };
        assert!(matches!(
            keys.binding(paste()),
            Some(Binding::Custom(Message::Plugin(PluginMsg::FieldPaste(_))))
        ));
        keys.attach = false;
        assert!(matches!(keys.binding(paste()), Some(Binding::Paste)));
        // A field of one line sends with Shift+Enter too.
        keys.line = true;
        assert!(matches!(
            keys.binding(enter(Modifiers::SHIFT)),
            Some(Binding::Custom(Message::Plugin(PluginMsg::EditorSubmit(
                ..
            ))))
        ));
        // An editor one does not send from (a console): Ctrl+Enter runs,
        // heard by the window, and is no new line; Enter alone is one.
        keys.line = false;
        keys.submit = None;
        assert!(matches!(
            keys.binding(enter(Modifiers::COMMAND)),
            Some(Binding::Sequence(none)) if none.is_empty()
        ));
        assert!(matches!(
            keys.binding(enter(Modifiers::empty())),
            Some(Binding::Enter)
        ));
    }

    #[test]
    fn a_text_pasted_is_typed_and_a_path_is_one_unless_it_is_a_picture() {
        let mut app = app(field());
        let _ = app.update(Message::Plugin(PluginMsg::FieldPasted(
            slot(),
            Pasted::Text("a\nb".into()),
        )));
        assert_eq!(app.plugins.editors[&slot()].0.text().trim_end(), "a\nb");
        let dir = tempfile::tempdir().unwrap();
        for name in ["a.PNG", "b.rs"] {
            std::fs::write(dir.path().join(name), "x").unwrap();
        }
        let path = |name: &str| dir.path().join(name).display().to_string();
        assert_eq!(named_pictures(&path("a.PNG")), [dir.path().join("a.PNG")]);
        assert!(named_pictures(&path("b.rs")).is_empty());
        assert!(named_pictures("some words").is_empty());
    }

    #[test]
    fn the_pictures_of_a_panel_are_kept_while_it_shows_them() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.png");
        ::image::RgbaImage::new(2000, 1000).save(&file).unwrap();
        let mut app = app(column([picture(&file, 60.0)]));
        let _ = app.plugin_pictures();
        assert!(matches!(app.plugins.pictures.get(&file), Some(None)));
        let read = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(crate::preview::images::thumbnail(file.clone()));
        // Small enough to be kept.
        assert_eq!(read.as_ref().map(|t| t.size), Some((512, 256)));
        let _ = app.update(Message::Plugin(PluginMsg::PictureRead(file.clone(), read)));
        assert!(matches!(app.plugins.pictures.get(&file), Some(Some(_))));
        let _ = app.view();
        app.plugins.set_view(slot().0, field());
        let _ = app.plugin_pictures();
        assert!(app.plugins.pictures.is_empty());
    }
}
