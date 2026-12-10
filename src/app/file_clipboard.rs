//! Cut, copy and paste of files and folders, and what is dropped on the
//! window from outside. What is copied goes to the system's clipboard as
//! paths, one per line, so that what a file manager copied is pasted too.

use super::*;

/// The paths a clipboard holds: absolute ones or `file://` addresses of
/// things that are there, one per line. Nothing, when a line is not one: a
/// text that mentions a path is not a copy of a file.
pub(super) fn clipboard_paths(text: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for line in text.lines().map(str::trim_end) {
        // What GNOME's file manager writes before the addresses.
        if matches!(line, "" | "x-special/nautilus-clipboard" | "copy" | "cut") {
            continue;
        }
        let path = match line.strip_prefix("file://") {
            Some(address) => PathBuf::from(crate::native_files::decoded(address)),
            None => PathBuf::from(line),
        };
        if !path.is_absolute() || std::fs::symlink_metadata(&path).is_err() {
            return Vec::new();
        }
        paths.push(path);
    }
    paths
}

/// The name `source` takes in `folder`: its own, else `name copy`, `name
/// copy 2`… where nothing is.
fn free_target(folder: &Path, source: &Path, taken: &[PathBuf]) -> Option<PathBuf> {
    let name = source.file_name()?;
    let free = |p: &PathBuf| std::fs::symlink_metadata(p).is_err() && !taken.contains(p);
    let own = folder.join(name);
    if free(&own) {
        return Some(own);
    }
    let name = name.to_string_lossy();
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() && !source.is_dir() => {
            (stem, format!(".{extension}"))
        }
        _ => (name.as_ref(), String::new()),
    };
    (1..1000)
        .map(|n| {
            let number = if n == 1 {
                String::new()
            } else {
                format!(" {n}")
            };
            folder.join(format!("{stem} copy{number}{extension}"))
        })
        .find(free)
}

impl ArdoiseApp {
    /// Puts `path` in the clipboard; `cut` for it to move when pasted.
    pub(super) fn take_file(&mut self, path: PathBuf, cut: bool) -> Task<Message> {
        let text = path.to_string_lossy().into_owned();
        let name = file_label(&path);
        self.file_cut = cut.then_some(path);
        let status = if cut {
            t!("files.cut", name = name.as_str())
        } else {
            t!("files.copied", name = name.as_str())
        };
        self.set_status(status.to_string(), false);
        // As a file manager takes it, where that can be (Wayland).
        if crate::native_files::copy(vec![PathBuf::from(&text)], cut) {
            Task::none()
        } else {
            iced::clipboard::write(text)
        }
    }

    /// What the clipboard holds goes into `folder`.
    pub(super) fn paste_files(&mut self, folder: PathBuf, text: Option<String>) -> Task<Message> {
        let paths = clipboard_paths(&text.unwrap_or_default());
        if paths.is_empty() {
            self.set_status(t!("files.nothing"), true);
            return Task::none();
        }
        let cut = paths.len() == 1 && self.file_cut.as_ref() == paths.first();
        if cut {
            let source = paths[0].clone();
            // Where it is already: nothing to move.
            if source.parent() == Some(folder.as_path()) {
                return Task::none();
            }
            let Some(name) = source.file_name() else {
                return Task::none();
            };
            let target = folder.join(name);
            if folder.starts_with(&source) {
                self.set_status(t!("files.into_itself"), true);
                return Task::none();
            }
            if std::fs::symlink_metadata(&target).is_ok() {
                let name = name.to_string_lossy().into_owned();
                self.set_status(t!("projects.exists", name = name.as_str()), true);
                return Task::none();
            }
            self.projects.open(&folder);
            let moved = self.move_entry(source.clone(), target);
            // Refused (unsaved changes, no right): it is still cut.
            if std::fs::symlink_metadata(&source).is_err() {
                self.file_cut = None;
            }
            return moved;
        }
        self.copy_into(folder, paths)
    }

    /// Copies files and folders into `folder`, under names that are free.
    pub(super) fn copy_into(&mut self, folder: PathBuf, paths: Vec<PathBuf>) -> Task<Message> {
        let mut copies: Vec<(PathBuf, PathBuf)> = Vec::new();
        for source in paths {
            if folder.starts_with(&source) {
                self.set_status(t!("files.into_itself"), true);
                return Task::none();
            }
            let taken: Vec<PathBuf> = copies.iter().map(|(_, to)| to.clone()).collect();
            if let Some(target) = free_target(&folder, &source, &taken) {
                copies.push((source, target));
            }
        }
        self.projects.open(&folder);
        self.save_projects();
        // A big folder takes a while: the window goes on meanwhile.
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    copies
                        .iter()
                        .try_for_each(|(from, to)| project_ops::copy_cleanly(from, to))
                })
                .await
                .map_err(|e| e.to_string())?
            },
            Message::FilesPasted,
        )
    }

    pub(super) fn files_pasted(&mut self, result: Result<(), String>) {
        self.projects.invalidate();
        if let Err(e) = result {
            self.set_status(format!("{}: {e}", t!("status.error")), true);
        }
    }

    /// Ctrl/Cmd+C, X or V that no field took, after a click in the tree.
    pub(super) fn tree_shortcut(&mut self, key: &str) -> Task<Message> {
        let Some(path) = self.projects.selected.clone() else {
            return Task::none();
        };
        match key {
            "c" => self.take_file(path, false),
            "x" if !self.projects.roots.contains(&path) => self.take_file(path, true),
            "v" => {
                let folder = if path.is_dir() {
                    path
                } else {
                    path.parent().map_or(path.clone(), Path::to_path_buf)
                };
                self.handle(Message::FilePaste(folder))
            }
            _ => Task::none(),
        }
    }

    /// Delete removes the line picked in the tree (after a question), F2
    /// renames it; a project's root is neither.
    pub(super) fn tree_key(&mut self, key: &str) -> Option<Task<Message>> {
        let path = self.projects.selected.clone()?;
        if self.projects.roots.contains(&path) {
            return None;
        }
        let message = match key {
            "Delete" if path.is_dir() => Message::AskDeleteFolder(path),
            "Delete" => Message::AskDeleteFile(path),
            "F2" => Message::RenameProjectEntry(path),
            _ => return None,
        };
        Some(self.handle(message))
    }

    /// Whether the keys of the clipboard are the tree's.
    pub(super) fn tree_takes_clipboard(&self) -> bool {
        self.tree_focus
            && self.panel_in_sight(&super::docks::PanelId::Projects)
            && !self.show_preferences
            && matches!(self.overlay, ActiveOverlay::None)
    }

    /// Files dragged over the window, with where: the folder under them in
    /// the tree is marked, and a drop there copies them into it.
    pub(super) fn files_dragged(&mut self, drag: crate::native_files::Drag) -> Task<Message> {
        use crate::native_files::Drag;
        match drag {
            Drag::Over(x, y) => {
                let at = iced::Point::new(x, y);
                match &self.drag_bounds {
                    Some(places) => {
                        let field = places.field_at(at);
                        let list = places.projects;
                        self.projects.drop_target = list.and_then(|l| self.folder_at(at, l));
                        self.plugins.attach_over = field;
                        Task::none()
                    }
                    None => self.drop_places().map(Message::DragBounds),
                }
            }
            Drag::Left => {
                self.drag_bounds = None;
                self.projects.drop_target = None;
                self.plugins.attach_over = None;
                Task::none()
            }
            Drag::Dropped(paths, x, y) => {
                let at = iced::Point::new(x, y);
                self.drop_places()
                    .map(move |places| Message::FilesDroppedAt(paths.clone(), at, places))
            }
        }
    }

    /// The folder the list of projects shows at `at`: that of the line there
    /// (of a file, its own), else the one drops go to; `None` out of it.
    fn folder_at(&self, at: iced::Point, list: iced::Rectangle) -> Option<PathBuf> {
        if !list.contains(at) {
            return None;
        }
        let stride = crate::sidebar::TREE_ROW + 1.0;
        let row = ((at.y - list.y + self.tree_view.0) / stride) as usize;
        let line = (row < self.projects.row_count())
            .then(|| self.projects.rows_between(row, row + 1).into_iter().next())
            .flatten();
        match line {
            Some(line) if line.entry.is_dir => Some(line.entry.path),
            Some(line) => line.entry.path.parent().map(Path::to_path_buf),
            None => self.drop_folder(),
        }
    }

    /// Dropped on the list of projects, files are copied into the folder
    /// there, after a question; on a field that takes them, they are given to
    /// it; anywhere else they are opened (a folder joins
    /// the projects).
    pub(super) fn files_dropped_at(
        &mut self,
        paths: Vec<PathBuf>,
        at: iced::Point,
        places: plugin_field::DropPlaces,
    ) -> Task<Message> {
        self.drag_bounds = None;
        self.projects.drop_target = None;
        self.plugins.attach_over = None;
        if !matches!(self.overlay, ActiveOverlay::None) || self.show_preferences {
            return Task::none();
        }
        if let Some(field) = places.field_at(at) {
            return self.attach(&field, paths);
        }
        match places.projects.and_then(|list| self.folder_at(at, list)) {
            Some(folder) => {
                self.overlay = ActiveOverlay::ConfirmDrop(paths, folder);
                Task::none()
            }
            None => Task::batch(paths.into_iter().map(|path| {
                if path.is_dir() {
                    self.handle(Message::ProjectPicked(Some(path)))
                } else {
                    self.activate(path)
                }
            })),
        }
    }

    /// Something was dropped on the window, where isn't known. The field of a
    /// panel typed in last takes it, if it takes files. Else, with a project in sight it is
    /// copied into the folder picked in the tree, after a question; else it
    /// is opened.
    pub(super) fn dropped_from_outside(&mut self, path: PathBuf) -> Task<Message> {
        if let ActiveOverlay::ConfirmDrop(paths, _) = &mut self.overlay {
            paths.push(path);
            return Task::none();
        }
        if !matches!(self.overlay, ActiveOverlay::None) || self.show_preferences {
            return Task::none();
        }
        let typed = self.plugins.editor_focus.clone();
        let takes = |slot: &crate::plugins::grid::GridKey| {
            let panel = super::docks::PanelId::Plugin(slot.0.clone());
            self.panel_in_sight(&panel) && self.plugins.attach_fields().contains(slot)
        };
        if let Some(field) = typed.filter(takes) {
            return self.attach(&field, vec![path]);
        }
        match self.drop_folder() {
            Some(folder) => {
                self.overlay = ActiveOverlay::ConfirmDrop(vec![path], folder);
                Task::none()
            }
            None if path.is_dir() => self.handle(Message::ProjectPicked(Some(path))),
            None => self.activate(path),
        }
    }

    /// The folder picked in the tree (of a file, its own), else the first
    /// project.
    fn drop_folder(&self) -> Option<PathBuf> {
        if !self.panel_in_sight(&super::docks::PanelId::Projects) {
            return None;
        }
        let picked = self.projects.selected.as_ref().and_then(|p| {
            if p.is_dir() {
                Some(p.clone())
            } else {
                p.parent().map(Path::to_path_buf)
            }
        });
        picked
            .filter(|f| self.projects.roots.iter().any(|r| f.starts_with(r)))
            .or_else(|| self.projects.roots.first().cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clipboard_holds_files_only_when_every_line_is_one() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a b.txt");
        std::fs::write(&a, "x").unwrap();
        let path = a.to_string_lossy().into_owned();
        let address = format!("file://{}", path.replace(' ', "%20"));
        for text in [
            path.clone(),
            address.clone(),
            format!("x-special/nautilus-clipboard\ncopy\n{address}\n"),
        ] {
            assert_eq!(clipboard_paths(&text), vec![a.clone()], "{text}");
        }
        for text in [
            "hello".to_string(),
            format!("{path}\nsome prose"),
            "a b.txt".to_string(),
            "/nowhere/at/all".to_string(),
        ] {
            assert!(clipboard_paths(&text).is_empty(), "{text}");
        }
    }

    #[test]
    fn a_copy_takes_a_name_that_is_free() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("a.txt");
        std::fs::write(&source, "x").unwrap();
        let next = |taken: &[PathBuf]| free_target(dir.path(), &source, taken).unwrap();
        assert_eq!(next(&[]), dir.path().join("a copy.txt"));
        std::fs::write(dir.path().join("a copy.txt"), "").unwrap();
        assert_eq!(next(&[]), dir.path().join("a copy 2.txt"));
        assert_eq!(
            next(&[dir.path().join("a copy 2.txt")]),
            dir.path().join("a copy 3.txt")
        );
    }

    fn app_with_project() -> (ArdoiseApp, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::create_dir_all(dir.path().join("docs")).unwrap();
        std::fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();
        let mut app = ArdoiseApp::blank(Config::default());
        let _ = app.update(Message::ProjectPicked(Some(dir.path().to_path_buf())));
        (app, dir)
    }

    #[test]
    fn what_is_cut_moves_when_pasted_and_what_is_copied_does_not() {
        let (mut app, dir) = app_with_project();
        let file = dir.path().join("src/main.rs");
        let docs = dir.path().join("docs");
        let text = Some(file.to_string_lossy().into_owned());
        let _ = app.update(Message::FileCut(file.clone()));
        let _ = app.update(Message::FilePasteText(docs.clone(), text.clone()));
        assert!(docs.join("main.rs").is_file() && !file.exists());
        assert_eq!(app.file_cut, None);
        // A copy is made in the background: the original stays.
        let moved = docs.join("main.rs");
        let _ = app.update(Message::FileCopy(moved.clone()));
        assert_eq!(app.file_cut, None);
        // Nothing goes into itself.
        let inside = Some(docs.to_string_lossy().into_owned());
        let _ = app.update(Message::FilePasteText(docs.clone(), inside));
        assert!(app.status_is_error);
        let _ = app.update(Message::FilePasteText(docs, Some("words".into())));
        assert!(app.status_is_error && moved.is_file());
    }

    #[test]
    fn a_cut_that_is_refused_is_still_a_cut() {
        let (mut app, dir) = app_with_project();
        let file = dir.path().join("src/main.rs");
        let docs = dir.path().join("docs");
        let _ = app.update(Message::TabRead(Ok(Loaded {
            text: "fn main() {}\n".into(),
            path: file.clone(),
            format: TextFormat::default(),
            stamp: None,
        })));
        app.is_dirty = true;
        let text = Some(file.to_string_lossy().into_owned());
        let _ = app.update(Message::FileCut(file.clone()));
        let _ = app.update(Message::FilePasteText(docs.clone(), text.clone()));
        assert!(app.status_is_error && file.is_file());
        assert_eq!(app.file_cut.as_ref(), Some(&file));
        app.is_dirty = false;
        let _ = app.update(Message::FilePasteText(docs.clone(), text));
        assert!(docs.join("main.rs").is_file() && !file.exists(), "moved");
    }

    #[test]
    fn the_keys_are_the_trees_only_after_a_click_there() {
        let (mut app, dir) = app_with_project();
        app.panels.projects = true;
        assert!(!app.tree_takes_clipboard());
        let file = dir.path().join("src/main.rs");
        let _ = app.update(Message::TreePress(file.clone()));
        assert!(app.tree_takes_clipboard());
        let _ = app.update(Message::TreeShortcut("x"));
        assert_eq!(app.file_cut, Some(file));
    }

    #[test]
    fn delete_and_f2_are_about_the_line_picked_until_a_click_elsewhere() {
        let (mut app, dir) = app_with_project();
        app.panels.projects = true;
        app.show_sidebar = true;
        let file = dir.path().join("src/main.rs");
        let press = |app: &mut ArdoiseApp, key: &str| {
            let _ = app.update(Message::KeyPressed {
                key: key.into(),
                ctrl: false,
                shift: false,
                alt: false,
                captured: false,
            });
        };
        let _ = app.update(Message::TreePress(file.clone()));
        press(&mut app, "F2");
        assert!(matches!(&app.overlay, ActiveOverlay::ProjectName(d) if d.input == "main.rs"));
        app.overlay = ActiveOverlay::None;
        press(&mut app, "Delete");
        assert!(matches!(&app.overlay, ActiveOverlay::ConfirmFileDelete(p, _) if *p == file));
        assert!(file.is_file(), "nothing before the answer");
        app.overlay = ActiveOverlay::None;
        // A press elsewhere: the keys are the tree's no more.
        let _ = app.update(Message::TreeBlur);
        press(&mut app, "Delete");
        assert_eq!(app.overlay, ActiveOverlay::None);
        assert!(!app.tree_takes_clipboard());
        // A project's root is neither renamed nor deleted by a key.
        let root = app.projects.roots[0].clone();
        let _ = app.update(Message::TreePress(root));
        press(&mut app, "Delete");
        assert_eq!(app.overlay, ActiveOverlay::None);
    }

    #[test]
    fn what_is_dropped_from_outside_goes_to_the_folder_picked_after_a_question() {
        let (mut app, dir) = app_with_project();
        app.panels.projects = true;
        app.show_sidebar = true;
        let docs = dir.path().join("docs");
        app.projects.selected = Some(docs.clone());
        let outside = tempfile::tempdir().unwrap();
        for name in ["one", "two"] {
            std::fs::write(outside.path().join(name), "x").unwrap();
            let _ = app.update(Message::DroppedFromOutside(outside.path().join(name)));
        }
        assert!(matches!(
            &app.overlay,
            ActiveOverlay::ConfirmDrop(paths, folder) if paths.len() == 2 && *folder == docs
        ));
        let _ = app.view();
        assert!(!docs.join("one").exists(), "nothing before the answer");
    }

    #[test]
    fn files_dropped_on_a_line_of_the_tree_go_to_its_folder_and_elsewhere_open() {
        let (mut app, dir) = app_with_project();
        // The list is only asked for where it shows.
        app.panels.projects = true;
        app.show_sidebar = true;
        let root = app.projects.roots[0].clone();
        let list = iced::Rectangle {
            x: 40.0,
            y: 100.0,
            width: 200.0,
            height: 400.0,
        };
        let rows = app.projects.rows();
        let row = rows.iter().position(|r| r.entry.name == "docs").unwrap();
        let on_docs = iced::Point::new(60.0, 100.0 + row as f32 * 27.0 + 5.0);
        let outside = tempfile::tempdir().unwrap();
        let file = outside.path().join("new.txt");
        std::fs::write(&file, "x").unwrap();
        let drop = |app: &mut ArdoiseApp, at, projects| {
            let places = plugin_field::DropPlaces {
                projects,
                ..Default::default()
            };
            let _ = app.update(Message::FilesDroppedAt(vec![file.clone()], at, places));
        };
        drop(&mut app, on_docs, Some(list));
        assert!(matches!(
            &app.overlay,
            ActiveOverlay::ConfirmDrop(_, folder) if *folder == dir.path().join("docs")
        ));
        assert!(!dir.path().join("docs/new.txt").exists());
        // Under the last line: the folder drops go to.
        app.overlay = ActiveOverlay::None;
        app.projects.selected = None;
        drop(&mut app, iced::Point::new(60.0, 480.0), Some(list));
        assert!(matches!(
            &app.overlay,
            ActiveOverlay::ConfirmDrop(_, folder) if *folder == root
        ));
        // Over the editor, or with no list in sight: opened.
        app.overlay = ActiveOverlay::None;
        drop(&mut app, iced::Point::new(600.0, 200.0), Some(list));
        assert_eq!(app.overlay, ActiveOverlay::None);
        assert_eq!(app.pending_open.as_ref(), Some(&file));
    }

    #[test]
    fn a_second_click_in_a_row_opens_a_folder() {
        let (mut app, dir) = app_with_project();
        let src = dir.path().join("src");
        let _ = app.update(Message::TreeFolderClicked(src.clone()));
        assert!(!app.projects.expanded.contains(&src), "one click picks");
        assert_eq!(app.projects.selected, Some(src.clone()));
        let _ = app.update(Message::TreeFolderClicked(src.clone()));
        assert!(app.projects.expanded.contains(&src));
        // The next click starts over: it does not close it again.
        let _ = app.update(Message::TreeFolderClicked(src.clone()));
        assert!(app.projects.expanded.contains(&src));
    }

    #[test]
    fn a_new_file_of_a_kind_gets_its_extension() {
        let (mut app, dir) = app_with_project();
        for (typed, made) in [("tool", "tool.py"), ("other.py", "other.py")] {
            let _ = app.update(Message::NewProjectFile(dir.path().join("src"), "py"));
            let _ = app.update(Message::ProjectNameChanged(typed.into()));
            let _ = app.update(Message::ProjectNameSubmit);
            assert!(dir.path().join("src").join(made).is_file(), "{made}");
        }
        let _ = app.update(Message::NewProjectFile(dir.path().join("src"), "py"));
        let _ = app.update(Message::ProjectNameSubmit);
        assert!(!dir.path().join("src/.py").exists(), "a name is needed");
    }
}
