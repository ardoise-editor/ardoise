//! The right-click menus of files and folders: what they hold, as the data
//! the menu bar is made of, in groups that a hairline splits; how they are
//! drawn; and the submenu one of them has open.

use iced::widget::{column, container, mouse_area};
use iced::{Element, Length};

use super::*;
use crate::menus::{Entry, SubMenu};

/// The width of a context menu, and of its submenus.
const WIDTH: f32 = 264.0;
const SUB_WIDTH: f32 = 240.0;
const COPY_WIDTH: f32 = 540.0;

/// The submenu open in a context menu: of which file or folder, which one,
/// and what it holds, worked out when it opened.
#[derive(Debug)]
pub struct OpenSub {
    owner: PathBuf,
    id: SubMenu,
    entries: Vec<Entry>,
}

pub fn item(label: impl Into<String>, message: Message) -> Entry {
    Entry::Item {
        label: label.into(),
        shortcut: None,
        enabled: true,
        message,
    }
}

/// An item that is off while it cannot act.
pub fn item_if(on: bool, label: impl Into<String>, message: Message) -> Entry {
    Entry::Item {
        label: label.into(),
        shortcut: None,
        enabled: on,
        message,
    }
}

pub fn keyed(on: bool, label: impl Into<String>, shortcut: String, message: Message) -> Entry {
    Entry::Item {
        label: label.into(),
        shortcut: Some(shortcut),
        enabled: on,
        message,
    }
}

/// A submenu, whose entries come when it opens.
pub fn submenu_of(on: bool, id: SubMenu, label: impl Into<String>) -> Entry {
    Entry::Sub {
        id,
        label: label.into(),
        enabled: on,
        entries: Vec::new(),
    }
}

/// The commands of the plugins in a menu, as (plugin, label, message): those
/// of a plugin that brings several go in a submenu of its name ("Git ›"),
/// without the name before each of them ("Git : historique" → "Historique").
pub fn plugin_groups(commands: Vec<(String, String, Message)>) -> Vec<Entry> {
    let mut names: Vec<String> = Vec::new();
    for (name, _, _) in &commands {
        if !names.contains(name) {
            names.push(name.clone());
        }
    }
    let mut entries = Vec::new();
    let mut subs = 0u8;
    for name in names {
        let ours: Vec<_> = commands.iter().filter(|(n, _, _)| *n == name).collect();
        if ours.len() < 2 {
            entries.extend(
                ours.iter()
                    .map(|(_, label, m)| item(label.clone(), m.clone())),
            );
            continue;
        }
        entries.push(Entry::Sub {
            id: SubMenu::Plugin(subs),
            label: name.clone(),
            enabled: true,
            entries: ours
                .iter()
                .map(|(_, label, m)| item(without_name(label, &name), m.clone()))
                .collect(),
        });
        subs = subs.saturating_add(1);
    }
    entries
}

/// "Git : voir les modifications" in the submenu "Git": "Voir les
/// modifications".
fn without_name(label: &str, name: &str) -> String {
    let rest = label
        .strip_prefix(name)
        .map(str::trim_start)
        .and_then(|r| r.strip_prefix(':'))
        .map(str::trim_start);
    match rest {
        Some(rest) if !rest.is_empty() => {
            let mut chars = rest.chars();
            chars
                .next()
                .map(|c| c.to_uppercase().chain(chars).collect())
                .unwrap_or_default()
        }
        _ => label.to_string(),
    }
}

/// The groups one after the other, a separator between two; an empty one
/// leaves no trace.
pub fn grouped(groups: Vec<Vec<Entry>>) -> Vec<Entry> {
    let mut entries = Vec::new();
    for group in groups.into_iter().filter(|g| !g.is_empty()) {
        if !entries.is_empty() {
            entries.push(Entry::Separator);
        }
        entries.extend(group);
    }
    entries
}

/// The system's own key for cutting, copying and pasting.
pub fn platform_key(letter: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("⌘{letter}")
    } else {
        format!("Ctrl+{letter}")
    }
}

/// A menu of `entries`, for the file or folder `owner`.
pub fn view(
    entries: &[Entry],
    owner: &Path,
    open: Option<&OpenSub>,
    dark: bool,
) -> crate::submenu::Menu<'static> {
    let open = open.filter(|sub| sub.owner == owner);
    let mut subs = Vec::new();
    let mut shown = None;
    let rows: Vec<Element<'static, Message>> = entries
        .iter()
        .enumerate()
        .map(|(row, entry)| match entry {
            Entry::Sub {
                id,
                label,
                enabled: true,
                entries: own,
            } => {
                subs.push(row);
                if let Some(sub) = open.filter(|sub| sub.id == *id) {
                    // A plugin's submenu brings its entries; the others are
                    // worked out when they open.
                    let card = if own.is_empty() {
                        submenu_card(sub, dark)
                    } else {
                        plain(own, SUB_WIDTH, dark)
                    };
                    shown = Some((row, card));
                }
                let message = Message::ContextSub(Some((*id, owner.to_path_buf())));
                mouse_area(crate::menu_bar::item(
                    label.clone(),
                    Some("›".to_string()),
                    dark,
                    message.clone(),
                ))
                .on_enter(message)
                .into()
            }
            // Pointing at any other entry folds the submenu away.
            other => mouse_area(crate::menu_bar::drawn(other, dark))
                .on_enter(Message::ContextSub(None))
                .into(),
        })
        .collect();
    crate::submenu::Menu {
        card: container(column(rows).spacing(1).padding(6))
            .width(Length::Fixed(WIDTH))
            .style(se_theme::card(dark))
            .into(),
        subs,
        submenu: shown,
    }
}

fn submenu_card(sub: &OpenSub, dark: bool) -> Element<'static, Message> {
    let width = if sub.id == SubMenu::CopyPath {
        COPY_WIDTH
    } else {
        SUB_WIDTH
    };
    container(
        column(
            sub.entries
                .iter()
                .map(|entry| crate::menu_bar::drawn(entry, dark)),
        )
        .spacing(1)
        .padding(6),
    )
    .width(Length::Fixed(width))
    .style(se_theme::card(dark))
    .into()
}

/// A plain menu, without a submenu: entries and separators.
pub fn plain(entries: &[Entry], width: f32, dark: bool) -> Element<'static, Message> {
    container(
        column(
            entries
                .iter()
                .map(|entry| crate::menu_bar::drawn(entry, dark)),
        )
        .spacing(1)
        .padding(6),
    )
    .width(Length::Fixed(width))
    .style(se_theme::card(dark))
    .into()
}

/// `base` with the menu `entries` of `owner` on its right click; `entries`
/// is built when the menu opens.
pub fn on_right_click<'a>(
    base: impl Into<Element<'a, Message>>,
    owner: PathBuf,
    open: Option<std::sync::Arc<OpenSub>>,
    dark: bool,
    entries: impl Fn() -> Vec<Entry> + 'a,
) -> Element<'a, Message> {
    crate::submenu::context_menu(base, Message::ContextSub(None), move || {
        view(&entries(), &owner, open.as_deref(), dark)
    })
}

/// The switch of what Git ignores, which the Git plugin brings.
pub fn hide_ignored_entry(hidden: bool) -> Entry {
    item(
        if hidden {
            t!("sidebar.show_ignored")
        } else {
            t!("sidebar.hide_ignored")
        },
        Message::ToggleHideIgnored,
    )
}

/// What the menu of the empty room under the open files is "of": it has no
/// path of its own.
pub const FILES_PANEL: &str = "panel://files";

/// That menu.
pub fn files_panel_entries(unsaved: bool, any: bool) -> Vec<Entry> {
    grouped(vec![
        vec![
            submenu_of(true, SubMenu::FileNew, t!("menu.file_new_sub")),
            item(t!("menu.file_open"), Message::OpenFile),
            item(t!("menu.file_add_project"), Message::AddProject),
        ],
        vec![item_if(unsaved, t!("menu.file_save_all"), Message::SaveAll)],
        vec![item_if(
            any,
            t!("menu.file_close_all"),
            Message::CloseTabs(None),
        )],
    ])
}

/// What the entries of the menu of a line of the tree need to know.
pub struct TreeLine<'a> {
    pub path: &'a Path,
    pub is_dir: bool,
    pub root: bool,
    pub bookmarked: bool,
    /// With the Git plugin: whether what Git ignores is hidden.
    pub hide_ignored: Option<bool>,
}

/// The menu of a file or a folder of a project.
pub fn tree_entries(line: &TreeLine, plugins: Vec<Entry>) -> Vec<Entry> {
    let path = line.path.to_path_buf();
    let folder = if line.is_dir {
        path.clone()
    } else {
        path.parent()
            .map_or_else(|| path.clone(), Path::to_path_buf)
    };
    let mut first = Vec::new();
    if line.is_dir {
        first.push(submenu_of(
            true,
            SubMenu::ContextNew,
            t!("menu.file_new_sub"),
        ));
    } else {
        first.push(item(
            t!("sidebar.split_right"),
            Message::SplitWith(path.clone(), true),
        ));
        first.push(item(
            t!("sidebar.split_down"),
            Message::SplitWith(path.clone(), false),
        ));
    }
    let clipboard = vec![
        keyed(
            !line.root,
            t!("ctx.cut"),
            platform_key("X"),
            Message::FileCut(path.clone()),
        ),
        keyed(
            true,
            t!("ctx.copy"),
            platform_key("C"),
            Message::FileCopy(path.clone()),
        ),
        submenu_of(true, SubMenu::CopyPath, t!("sidebar.copy_path")),
        keyed(
            true,
            t!("ctx.paste"),
            platform_key("V"),
            Message::FilePaste(folder),
        ),
    ];
    let search = if line.is_dir {
        vec![
            item(t!("sidebar.find_here"), Message::FindInFolder(path.clone())),
            item(
                t!("sidebar.replace_here"),
                Message::ReplaceInFolder(path.clone()),
            ),
        ]
    } else {
        vec![item(
            if line.bookmarked {
                t!("sidebar.bookmark_remove")
            } else {
                t!("sidebar.bookmark_add")
            },
            Message::ToggleFileBookmark(path.clone()),
        )]
    };
    let mut change = Vec::new();
    if !line.root {
        change.push(keyed(
            true,
            t!("sidebar.rename"),
            "F2".to_string(),
            Message::RenameProjectEntry(path.clone()),
        ));
        change.push(item(
            t!("sidebar.duplicate"),
            Message::DuplicateEntry(path.clone()),
        ));
        change.push(keyed(
            true,
            t!("sidebar.delete"),
            t!("key.delete").to_string(),
            if line.is_dir {
                Message::AskDeleteFolder(path.clone())
            } else {
                Message::AskDeleteFile(path.clone())
            },
        ));
    }
    let mut open = vec![submenu_of(true, SubMenu::OpenIn, t!("sidebar.open_in"))];
    if line.is_dir {
        open.push(item(t!("sidebar.refresh"), Message::RefreshProjects));
    }
    let mut project = Vec::new();
    if line.root {
        if let Some(hidden) = line.hide_ignored {
            project.push(hide_ignored_entry(hidden));
        }
        project.push(item(
            t!("sidebar.remove_project"),
            Message::RemoveProject(path),
        ));
    }
    grouped(vec![
        first, clipboard, search, change, open, plugins, project,
    ])
}

/// The menu of a tab.
pub fn tab_entries(path: &Path, in_project: bool, preview: bool, reopen: bool) -> Vec<Entry> {
    let untitled = is_untitled(path);
    let path = path.to_path_buf();
    grouped(vec![
        vec![
            item(
                t!("sidebar.close"),
                Message::Sidebar(SidebarMessage::RemoveFile(path.clone())),
            ),
            item(
                t!("menu.file_close_others"),
                Message::CloseTabs(Some(path.clone())),
            ),
            item(t!("menu.file_close_all"), Message::CloseTabs(None)),
            item_if(reopen, t!("shortcuts.reopen_tab"), Message::ReopenTab),
        ],
        vec![submenu_of(
            !untitled,
            SubMenu::CopyPath,
            t!("sidebar.copy_path"),
        )],
        vec![
            item_if(
                in_project,
                t!("sidebar.show_in_tree"),
                Message::ShowInProjects(path),
            ),
            submenu_of(!untitled, SubMenu::OpenIn, t!("sidebar.open_in")),
        ],
        vec![item_if(preview, t!("tabs.keep"), Message::KeepTab)],
    ])
}

/// What the entries of the menu of an open file need to know.
pub struct OpenFileLine<'a> {
    pub path: &'a Path,
    pub active: bool,
    pub in_project: bool,
    pub bookmarked: bool,
    pub reopen: bool,
}

/// The menu of a line of the open files.
pub fn open_file_entries(line: &OpenFileLine, plugins: Vec<Entry>) -> Vec<Entry> {
    let path = line.path.to_path_buf();
    let on_disk = !is_untitled(&path);
    let split = splittable(&path);
    grouped(vec![
        vec![
            item(
                t!("sidebar.close"),
                Message::Sidebar(SidebarMessage::RemoveFile(path.clone())),
            ),
            item(
                t!("menu.file_close_others"),
                Message::CloseTabs(Some(path.clone())),
            ),
            item(t!("menu.file_close_all"), Message::CloseTabs(None)),
            item_if(line.reopen, t!("shortcuts.reopen_tab"), Message::ReopenTab),
        ],
        vec![
            item_if(
                line.active,
                t!("sidebar.save"),
                Message::Sidebar(SidebarMessage::RequestSave),
            ),
            item_if(
                line.active,
                t!("sidebar.save_as"),
                Message::Sidebar(SidebarMessage::RequestSaveAs),
            ),
        ],
        vec![
            submenu_of(on_disk, SubMenu::CopyPath, t!("sidebar.copy_path")),
            item_if(
                line.in_project,
                t!("sidebar.show_in_tree"),
                Message::ShowInProjects(path.clone()),
            ),
            submenu_of(on_disk, SubMenu::OpenIn, t!("sidebar.open_in")),
        ],
        vec![
            item_if(
                split,
                t!("sidebar.split_right"),
                Message::SplitWith(path.clone(), true),
            ),
            item_if(
                split,
                t!("sidebar.split_down"),
                Message::SplitWith(path.clone(), false),
            ),
        ],
        vec![
            item_if(
                on_disk,
                if line.bookmarked {
                    t!("sidebar.bookmark_remove")
                } else {
                    t!("sidebar.bookmark_add")
                },
                Message::ToggleFileBookmark(path.clone()),
            ),
            item_if(
                split,
                t!("menu.lint_fix"),
                Message::LintFixFile(path.clone()),
            ),
        ],
        vec![item_if(
            on_disk,
            t!("sidebar.delete"),
            Message::AskDeleteFile(path),
        )],
        plugins,
    ])
}

/// The menu of the name and folder shown over the editor.
pub fn path_entries() -> Vec<Entry> {
    vec![
        submenu_of(true, SubMenu::CopyPath, t!("sidebar.copy_path")),
        submenu_of(true, SubMenu::OpenIn, t!("sidebar.open_in")),
    ]
}

/// What a submenu opened in the menu of `owner` needs from the app.
pub struct OpenInContext {
    pub terminal: bool,
    /// The page of `owner` on a host whose plugin is installed.
    pub page: Option<(&'static str, String)>,
}

/// "Open in": the system's programs, then what the plugins installed bring.
pub fn open_in_entries(owner: &Path, context: &OpenInContext) -> Vec<Entry> {
    let path = owner.to_path_buf();
    let is_dir = owner.is_dir();
    let mut system = vec![item(
        t!("sidebar.file_manager"),
        Message::RevealInFileManager(path.clone()),
    )];
    if !is_dir {
        system.push(item(
            t!("sidebar.default_app"),
            Message::OpenWithSystem(path.clone()),
        ));
    }
    let mut plugins = Vec::new();
    if context.terminal {
        let folder = if is_dir {
            path.clone()
        } else {
            path.parent().map_or(path.clone(), Path::to_path_buf)
        };
        plugins.push(item(
            t!("sidebar.terminal"),
            Message::OpenTerminalAt(folder),
        ));
    }
    if let Some((host, url)) = &context.page {
        plugins.push(item(*host, Message::OpenWeb(url.clone())));
    }
    grouped(vec![system, plugins])
}

/// "New" in a folder of a project: a file, of a kind or not, or a folder.
pub fn new_in_folder_entries(folder: &Path) -> Vec<Entry> {
    let folder = folder.to_path_buf();
    let mut kinds = Vec::new();
    for (extension, name) in crate::menus::new_file_kinds() {
        kinds.push(item(
            format!("{name} (.{extension})"),
            Message::NewProjectFile(folder.clone(), extension),
        ));
    }
    grouped(vec![
        vec![
            item(
                t!("menu.file_new_blank"),
                Message::NewProjectEntry(folder.clone(), false),
            ),
            item(
                t!("sidebar.new_folder"),
                Message::NewProjectEntry(folder.clone(), true),
            ),
        ],
        kinds,
    ])
}

impl ArdoiseApp {
    /// Opens a submenu of the menu of a file or folder, or folds it away.
    /// What it holds is worked out here, once; the address of its page,
    /// which Git is asked for, comes in when it has answered.
    pub(super) fn context_sub(&mut self, open: Option<(SubMenu, PathBuf)>) -> Task<Message> {
        let shown = self
            .context_menu_sub
            .as_ref()
            .map(|sub| (sub.id, &sub.owner));
        if shown == open.as_ref().map(|(id, owner)| (*id, owner)) {
            return Task::none();
        }
        self.context_menu_sub = open.clone().map(|(id, owner)| {
            let entries = match id {
                SubMenu::CopyPath => copy_path::entries(&owner, &self.projects.roots),
                SubMenu::ContextNew => new_in_folder_entries(&owner),
                SubMenu::FileNew => crate::menus::new_entries(
                    Some(&self.config.shortcuts.new_file),
                    Message::NewFile,
                    Message::NewFileOfKind,
                ),
                SubMenu::OpenIn => open_in_entries(&owner, &self.open_in_context(None)),
                _ => Vec::new(),
            };
            std::sync::Arc::new(OpenSub { owner, id, entries })
        });
        let Some((id, owner)) = open else {
            return Task::none();
        };
        let asked = match id {
            SubMenu::CopyPath => true,
            SubMenu::OpenIn => ["ardoise.github", "ardoise.gitlab"]
                .iter()
                .any(|id| self.plugins.get(id).is_some()),
            _ => false,
        };
        if !asked {
            return Task::none();
        }
        // The tests have no runtime to run a task: it is done on the spot.
        if cfg!(test) {
            let page = copy_path::repository_page(&owner);
            self.repository_page_found(owner, id, page);
            return Task::none();
        }
        let path = owner.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || copy_path::repository_page(&path))
                    .await
                    .unwrap_or_default()
            },
            move |page| Message::RepositoryPage(owner.clone(), id, page),
        )
    }

    /// Adds the page of a path to the submenu, if it is still the one open.
    pub(super) fn repository_page_found(
        &mut self,
        owner: PathBuf,
        id: SubMenu,
        page: Option<(&'static str, String)>,
    ) {
        let Some(page) = page else {
            return;
        };
        let Some(open) = self
            .context_menu_sub
            .as_ref()
            .filter(|sub| sub.id == id && sub.owner == owner)
        else {
            return;
        };
        let mut entries = open.entries.clone();
        match id {
            SubMenu::CopyPath => entries.push(copy_path::page_entry(page)),
            SubMenu::OpenIn => {
                entries = open_in_entries(&owner, &self.open_in_context(Some(page)));
            }
            _ => return,
        }
        self.context_menu_sub = Some(std::sync::Arc::new(OpenSub { owner, id, entries }));
    }

    fn open_in_context(&self, page: Option<(&'static str, String)>) -> OpenInContext {
        let installed = |id: &str| self.plugins.get(id).is_some();
        let github = installed("ardoise.github");
        let gitlab = installed("ardoise.gitlab");
        OpenInContext {
            terminal: installed(crate::plugins::migrate::TERMINAL),
            page: page.filter(|(host, _)| match *host {
                "GitHub" => github,
                _ => gitlab,
            }),
        }
    }

    /// What the submenu open holds.
    #[cfg(test)]
    pub(super) fn context_sub_entries(&self) -> &[Entry] {
        self.context_menu_sub
            .as_ref()
            .map_or(&[], |sub| &sub.entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The labels, `---` for a separator, `>` before a submenu.
    fn labels(entries: &[Entry]) -> Vec<String> {
        entries
            .iter()
            .map(|e| match e {
                Entry::Item { label, .. } => label.clone(),
                Entry::Separator => "---".to_string(),
                Entry::Sub { label, .. } => format!(">{label}"),
            })
            .collect()
    }

    #[test]
    fn a_plugin_with_several_commands_has_its_own_submenu() {
        let c =
            |plugin: &str, label: &str| (plugin.to_string(), label.to_string(), Message::KeepTab);
        let entries = plugin_groups(vec![
            c("Claude", "Envoyer le fichier à Claude"),
            c("Git", "Git : voir les modifications du fichier"),
            c("Git", "Git: History of the File"),
            c("Historique local", "Historique local : afficher"),
        ]);
        assert_eq!(
            labels(&entries),
            [
                "Envoyer le fichier à Claude",
                ">Git",
                "Historique local : afficher"
            ]
        );
        let Entry::Sub { entries, id, .. } = &entries[1] else {
            panic!("no submenu");
        };
        assert_eq!(*id, SubMenu::Plugin(0));
        assert_eq!(
            labels(entries),
            ["Voir les modifications du fichier", "History of the File"]
        );
    }

    #[test]
    fn groups_are_split_by_one_separator_and_empty_ones_leave_none() {
        let a = || item("a", Message::KeepTab);
        assert_eq!(
            labels(&grouped(vec![vec![], vec![a()], vec![], vec![a()], vec![]])),
            ["a", "---", "a"]
        );
    }

    #[test]
    fn the_menu_of_a_folder_and_of_a_file_hold_their_groups() {
        let line = |path, is_dir, root| TreeLine {
            path,
            is_dir,
            root,
            bookmarked: false,
            hide_ignored: None,
        };
        for (is_dir, root) in [(true, false), (false, false), (true, true)] {
            let entries = tree_entries(&line(Path::new("/p/x"), is_dir, root), Vec::new());
            let labels = labels(&entries);
            assert!(!labels.first().unwrap().starts_with("---"));
            assert!(!labels.last().unwrap().starts_with("---"));
            for wanted in ["ctx.cut", "ctx.copy", "ctx.paste"] {
                assert!(labels.contains(&t!(wanted).to_string()), "{wanted}");
            }
            let new = format!(">{}", t!("menu.file_new_sub"));
            assert_eq!(labels.contains(&new), is_dir);
            // A project's root is neither cut, renamed nor deleted.
            assert_eq!(labels.contains(&t!("sidebar.delete").to_string()), !root);
            let cut_on = entries.iter().any(|e| {
                matches!(
                    e,
                    Entry::Item {
                        message: Message::FileCut(_),
                        enabled: true,
                        ..
                    }
                )
            });
            assert_eq!(cut_on, !root);
        }
    }

    #[test]
    fn the_menu_of_the_open_files_has_the_new_submenu_of_the_file_menu() {
        let entries = files_panel_entries(false, false);
        assert!(matches!(
            entries.first(),
            Some(Entry::Sub {
                id: SubMenu::FileNew,
                enabled: true,
                ..
            })
        ));
        let mut app = ArdoiseApp::blank(Config::default());
        let owner = PathBuf::from(FILES_PANEL);
        let _ = app.update(Message::ContextSub(Some((SubMenu::FileNew, owner))));
        let inside = app.context_sub_entries();
        for wanted in ["py", "md"] {
            assert!(inside.iter().any(|e| matches!(
                e,
                Entry::Item { message: Message::NewFileOfKind(kind), .. } if *kind == wanted
            )));
        }
        assert!(inside.iter().any(|e| matches!(
            e,
            Entry::Item {
                message: Message::NewFile,
                ..
            }
        )));
    }

    #[test]
    fn what_git_ignores_is_offered_only_with_the_git_plugin() {
        let switches = |hide_ignored| {
            let line = TreeLine {
                path: Path::new("/p"),
                is_dir: true,
                root: true,
                bookmarked: false,
                hide_ignored,
            };
            tree_entries(&line, Vec::new())
                .iter()
                .filter(|e| {
                    matches!(
                        e,
                        Entry::Item {
                            message: Message::ToggleHideIgnored,
                            ..
                        }
                    )
                })
                .count()
        };
        assert_eq!(switches(None), 0);
        assert_eq!(switches(Some(false)), 1);
        assert_eq!(switches(Some(true)), 1);
    }

    #[test]
    fn a_tab_offers_to_reopen_one_only_when_one_was_closed() {
        for reopen in [false, true] {
            let entries = tab_entries(Path::new("/p/x"), true, false, reopen);
            assert!(entries.iter().any(|e| matches!(
                e,
                Entry::Item { message: Message::ReopenTab, enabled, .. } if *enabled == reopen
            )));
        }
    }

    #[test]
    fn open_in_only_names_the_plugins_that_are_there() {
        let file = Path::new("/p/x.rs");
        let none = OpenInContext {
            terminal: false,
            page: None,
        };
        assert_eq!(
            labels(&open_in_entries(file, &none)),
            [t!("sidebar.file_manager"), t!("sidebar.default_app")]
        );
        let all = OpenInContext {
            terminal: true,
            page: Some(("GitLab", "https://gitlab.com/a/b".into())),
        };
        assert_eq!(
            labels(&open_in_entries(file, &all))[2..],
            [
                "---".to_string(),
                t!("sidebar.terminal").to_string(),
                "GitLab".to_string()
            ]
        );
    }

    #[test]
    fn a_submenu_is_worked_out_once_and_drawn_for_its_owner_only() {
        let mut app = ArdoiseApp::blank(Config::default());
        let path = PathBuf::from("/tmp/notes.md");
        let open = Some((SubMenu::CopyPath, path.clone()));
        let _ = app.update(Message::ContextSub(open.clone()));
        let first = app.context_menu_sub.clone().unwrap();
        assert!(!app.context_sub_entries().is_empty());
        let entries = tab_entries(&path, false, false, false);
        assert!(view(&entries, &path, Some(&first), true).submenu.is_some());
        assert!(view(&entries, Path::new("/other"), Some(&first), true)
            .submenu
            .is_none());
        let _ = app.update(Message::ContextSub(open));
        assert!(std::sync::Arc::ptr_eq(
            &first,
            app.context_menu_sub.as_ref().unwrap()
        ));
        let _ = app.update(Message::ContextSub(None));
        assert!(app.context_menu_sub.is_none());
    }

    #[test]
    fn new_in_a_folder_lists_the_kinds_of_the_file_menu() {
        let entries = new_in_folder_entries(Path::new("/p"));
        assert!(entries.iter().any(|e| matches!(
            e,
            Entry::Item {
                message: Message::NewProjectFile(_, "py"),
                ..
            }
        )));
    }
}
