//! Plugins: programs of their own that add commands, panels and items of
//! the status bar to the editor. They are installed from the releases of a
//! GitHub repository ([`remote`]), kept on disk ([`store`]), run as
//! processes that speak JSON-RPC ([`host`]); what their panels show is
//! drawn by [`render`].

mod anchored;
mod commit_graph;
pub mod field;
pub mod grid;
pub mod host;
pub mod migrate;
pub mod remote;
pub mod render;
pub mod screen;
pub mod store;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

pub use ardoise_plugin::manifest::Menu;
use ardoise_plugin::manifest::{Group, Location, Manifest};
use ardoise_plugin::protocol::{Settings, StatusParams};
use ardoise_plugin::ui::Node;
use serde_json::Value;

use crate::config::Dock;

pub use host::Incoming;
pub use remote::Listed;
pub use store::Installed;

/// A panel of a plugin: the plugin's id, the panel's id.
pub type PanelKey = (String, String);

/// The completions a plugin gave for the cursor of one of its editors.
#[derive(Debug, Clone)]
pub struct NodeCompletion {
    pub editor: grid::GridKey,
    pub items: Vec<ardoise_plugin::protocol::CompletionItem>,
    /// Where the replaced word starts, in characters.
    pub from: usize,
    /// The cursor when it was asked, in characters.
    pub at: usize,
    pub picked: usize,
}

/// What a file is compared with to mark its changed lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Base {
    /// This text (none: the file is new, every line added).
    Text(Option<String>),
    /// No marks at all.
    None,
}

/// A tab of a plugin among the files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginTab {
    pub plugin: String,
    pub tab: String,
    /// It holds changes not kept.
    pub dirty: bool,
    /// The plugin was asked what it shows (or showed it already).
    pub asked: bool,
    /// The color it is drawn on (a table of a data source of that color).
    pub tint: Option<[u8; 3]>,
}

/// The path a tab of a plugin goes by: `plugin://<plugin>/<tab>/<title>`.
pub fn tab_path(plugin: &str, tab: &str, title: &str) -> PathBuf {
    let title = title.replace('/', "∕");
    PathBuf::from(format!("plugin://{plugin}/{tab}/{title}"))
}

/// The title of a tab of a plugin, from its path.
pub fn tab_title(path: &std::path::Path) -> Option<String> {
    let rest = path.to_str()?.strip_prefix("plugin://")?;
    let mut parts = rest.splitn(3, '/');
    let (_, _, title) = (parts.next()?, parts.next()?, parts.next()?);
    Some(title.replace('∕', "/"))
}

/// The plugin and the tab of a path of a tab of a plugin.
pub fn tab_of(path: &std::path::Path) -> Option<(String, String)> {
    let rest = path.to_str()?.strip_prefix("plugin://")?;
    let mut parts = rest.splitn(3, '/');
    Some((parts.next()?.to_string(), parts.next()?.to_string()))
}

/// A command of a plugin in a context menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub menu: ardoise_plugin::manifest::Menu,
    pub plugin: String,
    /// The name of the plugin, its submenu's when it brings several.
    pub name: String,
    pub command: String,
    pub label: String,
}

impl MenuItem {
    /// What its button sends, for the file or folder the menu is on.
    pub fn message(&self, path: &std::path::Path) -> crate::app::Message {
        crate::app::Message::Plugin(PluginMsg::RunAt(
            self.plugin.clone(),
            self.command.clone(),
            path.to_path_buf(),
        ))
    }
}

/// What the plugins and the Plugins page send.
#[derive(Debug, Clone)]
pub enum PluginMsg {
    /// A plugin said something, or stopped.
    Incoming(Incoming),
    /// The boxes the plugins add to the question before a file is deleted:
    /// (plugin, box).
    DeleteOptions(
        PathBuf,
        Vec<(String, ardoise_plugin::protocol::DeleteOption)>,
    ),
    /// A box of that question ticked or not.
    DeleteOptionToggled(usize, bool),
    /// The button of a panel in the activity bar.
    TogglePanel(String, String),
    /// The button of the Git group: opens its tab seen last, or closes it.
    ToggleGitGroup,
    /// A tab of the Git group clicked.
    GroupTab(String, String),
    /// Something done in a panel: the plugin, the panel, the action and
    /// what the control holds.
    Ui(String, String, String, Option<Value>),
    /// The line of a split of a panel pressed: the plugin, the panel, the
    /// split, its length along the drag, its share, whether it is vertical.
    SplitStart(String, String, String, f32, f32, bool),
    /// A row of a history that can be reordered: pressed, the pointer over
    /// it, let go on it (the plugin, the panel, the list, the row).
    CommitPress(String, String, String, String),
    CommitEnter(String, String, String, String),
    CommitRelease(String, String, String, String),
    /// The pointer moved (x, y), or the button was let go.
    SplitMove(f32, f32),
    SplitEnd,
    /// The menu of a button opened or closed: the plugin, the panel, the
    /// button (none: whichever is open closes).
    Dropdown(Option<(String, String, String)>),
    /// A field of a panel typed in: the plugin, the panel, the field, the text.
    Input(String, String, String, String),
    /// Enter in an editor of a panel that sends: the plugin, the panel, the
    /// editor, what Enter sends.
    EditorSubmit(String, String, String, String),
    /// Ctrl/Cmd+V in a field that takes files, and what there was to paste.
    FieldPaste(grid::GridKey),
    FieldPasted(grid::GridKey, crate::app::plugin_field::Pasted),
    /// The top edge of a field is pressed, dragged (to this y), let go, or
    /// clicked twice.
    FieldResizeStart(grid::GridKey),
    FieldResize(f32),
    FieldResizeEnd,
    FieldResizeReset(grid::GridKey),
    /// A picture a panel shows, read (none: it can't be).
    PictureRead(PathBuf, Option<crate::preview::images::Thumbnail>),
    /// A key of the list of completions open for an editor of a panel.
    CompletionKey(&'static str),
    /// The edge of the panel at the right is dragged (to this x) or let go.
    RightResizeStart,
    RightResize(f32),
    RightResizeEnd,
    /// A secret field shown in clear or hidden again: the plugin, the
    /// panel, the field.
    Reveal(String, String, String),
    /// A dialog of a plugin closed by the user (the cross, Escape, the
    /// backdrop): the plugin, the panel.
    CloseDialog(String, String),
    /// Something done in an editor of a panel: the plugin, the panel, the
    /// editor, the action.
    EditorAction(String, String, String, iced::widget::text_editor::Action),
    /// The text of an editor of a panel was scrolled: where its top is, and
    /// how high its view.
    EditorScrolled(grid::GridKey, f32, f32),
    /// A click under the text of an editor: the cursor goes to its end.
    EditorBelow(grid::GridKey),
    /// A command of a plugin, run from the search for actions.
    Run(String, String),
    /// A command of a plugin, run from the context menu of a file or folder.
    RunAt(String, String, PathBuf),
    /// The answer to a plugin's question: the plugin, the request, yes / no.
    Answer(String, i64, bool),
    /// The answer to a request of a plugin, worked out in the background.
    Respond(
        String,
        i64,
        Result<Value, ardoise_plugin::protocol::RpcError>,
    ),
    /// Starts a plugin that stopped, and opens again its panels.
    Restart(String),
    /// Shows or hides the settings of a plugin in Preferences › Plugins.
    ToggleSettings(String),
    /// A screen of a panel takes the keyboard, or gives it back: the
    /// plugin, the panel, the screen.
    ScreenFocus(String, String, String, bool),
    /// The text selected on a screen, for the clipboard.
    ScreenCopy(String),
    /// What was just picked on a screen.
    ScreenSelected(Box<screen::Picked>),
    /// The middle button: paste what was selected last, anywhere.
    ScreenPastePrimary(String, String, String, bool),
    /// An entry of the menu of a screen, chosen or typed.
    ScreenAction(String, String, String, String),
    /// A field that had to take the keyboard has it.
    FieldFocused(String, String, String),
    /// The right-click menu of a field opened (whether some of its text is
    /// selected), asks something of the field, which did it.
    FieldMenu(String, String, String, bool),
    FieldAct(String, String, String, field::Act),
    FieldActed,
    /// An entry of the right-click menu of an editor of a panel.
    EditorAct(String, String, String, field::Act),
    /// Escape in a field that closes: what to send.
    FieldCancel(String, String, String),
    /// A paste on a screen (wrapped as a bracketed paste or not).
    ScreenPaste(String, String, String, bool),
    ScreenPasted(String, String, String, bool, Option<String>),
    /// A click on `file:line` on a screen, and the folder it is from.
    ScreenOpen(String, PathBuf),
    /// A grid of a panel: the plugin, the panel, the grid.
    Grid(String, String, String, grid::GridMsg),
    /// The pointer dragging the edge of a column (x), and let go.
    GridResize(f32),
    GridResizeEnd,
    /// The text of the clipboard for a paste in the grid that has the keyboard.
    GridPasted(Option<String>),
    /// A completion clicked under an editor of a panel.
    CompletionPick(usize),
    /// What may come at the cursor of an editor of a panel, as the plugin
    /// answered.
    Completed(
        grid::GridKey,
        usize,
        Result<ardoise_plugin::protocol::Completions, String>,
    ),

    // ── The Plugins page ───────────────────────────────────────────────
    LoadRegistry,
    RegistryLoaded(Result<Vec<Listed>, String>),
    /// Installs (or updates) an official plugin of the list, by id.
    InstallOfficial(String),
    /// Updates a plugin that is not official, by id.
    Update(String),
    /// The end of an install: what it was for (an id or a repository).
    Installed(String, Box<Result<Installed, String>>),
    Uninstall(String),
    /// The question before a plugin is removed: whether its data goes too.
    AskUninstall(String),
    UninstallDataToggled(bool),
    /// Removes the plugin and its data: it is asked first to take its
    /// passwords out of the keychain.
    UninstallWithData(String),
    /// Its answer (an error: the keychain may still hold some).
    DataForgotten(String, Result<(), String>),
    CheckUpdates,
    /// The newest version of each plugin that has a repository.
    UpdatesChecked(Vec<(String, Result<String, String>)>),
    /// The repository of a plugin of someone else, being typed.
    RepoTyped(String),
    /// Downloads that plugin to show what it is before it is installed.
    FetchRepo,
    Fetched(Box<Result<Review, String>>),
    /// Installs the plugin shown.
    AcceptReview,
    CancelReview,
    /// Links a folder (a plugin being written) as a plugin.
    LinkFolder,
    LinkPicked(Option<PathBuf>),
    OpenGuide,
}

/// A plugin of someone else, downloaded and checked, shown to the user
/// before it is installed.
#[derive(Debug, Clone)]
pub struct Review {
    pub manifest: Manifest,
    pub repository: String,
    pub bytes: Arc<Vec<u8>>,
}

/// Where the list of the official plugins is.
#[derive(Debug, Clone, Default)]
pub enum Registry {
    #[default]
    Unknown,
    Loading,
    Loaded(Vec<Listed>),
    Failed(String),
}

/// The plugins whose page of the preferences also holds settings the editor
/// keeps for them (Git: its tab in Search everywhere; spelling: whether it
/// checks), with or without a panel of settings of their own.
pub fn has_host_settings(id: &str) -> bool {
    matches!(id, migrate::GIT | migrate::SPELL)
}

/// Which official plugins with entries of their own in the menus are there.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tools {
    pub git: bool,
    pub terminal: bool,
    pub database: bool,
    pub remote: bool,
    pub tasks: bool,
    /// A plugin that checks the spelling, whichever it is.
    pub spelling: bool,
}

impl Tools {
    /// Every one of them: to name an action whether its plugin is there or not.
    pub const ALL: Tools = Tools {
        git: true,
        terminal: true,
        database: true,
        remote: true,
        tasks: true,
        spelling: true,
    };
}

/// The line of a split being dragged: which one, how long the split is
/// along the drag, its share when the drag began, where the pointer was.
#[derive(Debug, Clone, PartialEq)]
pub struct SplitDrag {
    pub key: PanelKey,
    pub id: String,
    pub length: f32,
    pub ratio: f32,
    pub vertical: bool,
    pub anchor: Option<f32>,
}

impl Plugins {
    /// For a window of this size.
    pub fn sized(width: f32, height: f32) -> Self {
        Self {
            window: Some(iced::Size::new(width, height)),
            ..Default::default()
        }
    }

    /// The share of a split: the one dragged to, else the plugin's.
    pub fn split_ratio(&self, key: &PanelKey, id: Option<&str>, asked: f32) -> f32 {
        id.and_then(|id| self.split_ratios.get(&(key.clone(), id.to_string())))
            .copied()
            .unwrap_or(asked)
            .clamp(0.1, 0.9)
    }

    /// The pointer moved while a split is dragged (its x, or its y for a
    /// split one above the other).
    pub fn split_moved(&mut self, x: f32, y: f32) {
        let Some(drag) = &mut self.split_drag else {
            return;
        };
        let at = if drag.vertical { y } else { x };
        let anchor = *drag.anchor.get_or_insert(at);
        let ratio = (drag.ratio + (at - anchor) / drag.length.max(1.0)).clamp(0.1, 0.9);
        self.split_ratios
            .insert((drag.key.clone(), drag.id.clone()), ratio);
    }
}

/// A diff drawn for a plugin (see [`Node::Diff`]).
pub struct PluginDiff {
    pub node: DiffNode,
    pub viewer: crate::diff_view::Viewer,
    /// The line it was last scrolled to (see [`Plugins::diff_line_shown`]).
    landed: Option<ardoise_plugin::ui::DiffLine>,
}

#[derive(Default)]
pub struct Plugins {
    pub installed: Vec<Installed>,
    /// Folders that hold no valid plugin, and why.
    pub broken: Vec<(String, String)>,
    pub registry: Registry,
    /// What is being installed, updated or removed (ids, or repositories).
    pub busy: HashSet<String>,
    /// What went wrong, by id or repository.
    pub errors: HashMap<String, String>,
    /// The newer version of a plugin, by id.
    pub updates: HashMap<String, String>,
    pub checking_updates: bool,
    /// The check of the plugins was asked with the app's: the newer ones
    /// install as soon as they are known.
    pub update_all: bool,
    /// The app's update is installed: it restarts once the plugins updated
    /// with it are, as a restart would cut their download.
    pub restart_wanted: bool,
    pub repo_input: String,
    pub review: Option<Review>,
    /// What each panel shows, as the plugin last sent it.
    pub views: HashMap<PanelKey, Node>,
    /// The text of the fields of the panels as typed, which the plugin need
    /// not send back at each key.
    pub inputs: HashMap<(PanelKey, String), String>,
    /// What was typed in a field or an editor and told to its plugin, not
    /// drawn back yet.
    typed: HashMap<(PanelKey, String), std::collections::VecDeque<String>>,
    /// The values the fields had in the last render of each panel.
    rendered_inputs: HashMap<PanelKey, HashMap<String, String>>,
    /// The panel of a plugin shown in the sidebar, and the one under the editor.
    pub sidebar: Option<PanelKey>,
    pub bottom: Option<PanelKey>,
    /// The panels at the right of the editor, and over it.
    pub right: Option<PanelKey>,
    pub top: Option<PanelKey>,
    /// The tab of the Git group seen last.
    pub git_tab: Option<PanelKey>,
    /// The settings panel open in Preferences › Plugins.
    pub settings_open: Option<PanelKey>,
    /// The screen that has the keyboard: its panel and its id.
    pub screen_focus: Option<(PanelKey, String)>,
    /// What is selected on the screen of a panel, for the menu, when its
    /// plugin doesn't keep it: (screen, text).
    pub screen_selections: HashMap<PanelKey, (String, String)>,
    /// The last request of each panel's screen for the keyboard that was
    /// granted.
    pub screen_grants: HashMap<PanelKey, u64>,
    /// The selection a plugin showed last, offered to the middle button.
    pub screen_primary: HashMap<PanelKey, String>,
    /// The fields that took the keyboard when they appeared, not to take it
    /// again.
    pub autofocused: std::collections::HashSet<(PanelKey, String)>,
    /// Some of the text of the field whose menu opened last is selected.
    pub field_selected: bool,
    /// What the menu of a field asks of it.
    pub field_act: Option<((PanelKey, String), field::Act)>,
    /// What is only seen of the grids of the panels, and the one that has
    /// the keyboard.
    pub grids: HashMap<grid::GridKey, grid::GridView>,
    pub grid_focus: Option<grid::GridKey>,
    /// The editor of a panel last typed or clicked in, and the list of
    /// completions open under it.
    pub editor_focus: Option<grid::GridKey>,
    pub completion: Option<NodeCompletion>,
    /// The heights the user drags the fields to, until their plugin draws
    /// them again; the one being dragged, with its height and where the
    /// pointer was at first.
    pub field_heights: HashMap<grid::GridKey, f32>,
    pub field_drag: Option<(grid::GridKey, f32, Option<f32>)>,
    /// The field files are dragged over, which takes them.
    pub attach_over: Option<grid::GridKey>,
    /// The pictures the panels show (none: not read yet, or it can't be).
    pub pictures: HashMap<PathBuf, Option<crate::preview::images::Thumbnail>>,
    /// How files stand, as each plugin said it.
    pub decorations: BTreeMap<String, Vec<ardoise_plugin::protocol::FileDecoration>>,
    /// The texts files are compared with to mark their changed lines: the
    /// text (none: new), or no marks at all.
    pub bases: HashMap<PathBuf, Base>,
    /// Where files come from, shown in place of their folder (a copy of a
    /// remote file: `host:/path`).
    pub origins: HashMap<PathBuf, String>,
    /// The panel the user clicked in last (its buttons' keys work), until
    /// the keyboard goes elsewhere.
    pub panel_focus: Option<PanelKey>,
    /// The size of the window: the menu of a button opens above it only
    /// when it would go past its bottom.
    pub window: Option<iced::Size>,
    /// The selection each editor of a panel was last given by its plugin.
    editor_selections: HashMap<(PanelKey, String), ardoise_plugin::ui::EditorSelection>,
    /// What each plugin offers in Search Everywhere.
    pub search_items: BTreeMap<String, Vec<ardoise_plugin::protocol::SearchItem>>,
    /// A line pointed at in the gutter (right click): the next answer to
    /// `editor/activeFile` gives it as the lines of the cursor.
    pub pointed_line: Option<usize>,
    /// The files a plugin completes: (plugin, its trigger characters).
    pub completers: HashMap<PathBuf, (String, Vec<String>)>,
    /// The lines with a run mark, by (plugin, file).
    pub run_marks: HashMap<(String, PathBuf), Vec<usize>>,
    /// The plugin whose annotations are the column of the file in front.
    pub annotations_of: Option<String>,
    /// The tabs of the plugins among the files, by path.
    pub tabs: BTreeMap<PathBuf, PluginTab>,
    /// The dialogs of the plugins open over the editor, the last one in
    /// front: (panel, title).
    pub dialogs: Vec<(PanelKey, String)>,
    /// The picto and the line under the title of each dialog, as it said.
    pub dialog_heads: HashMap<PanelKey, (Option<String>, Option<String>)>,
    /// The secret fields shown in clear, until their panel changes.
    pub revealed: HashSet<(PanelKey, String)>,
    /// The text of the editors of the panels, and the value each had in the
    /// last render.
    pub editors: HashMap<(PanelKey, String), (iced::widget::text_editor::Content, String)>,
    /// Where the text of each editor that scrolls in a frame of its own is
    /// scrolled to, and how high its view (see `render::scrolls`).
    pub editor_views: HashMap<(PanelKey, String), (f32, f32)>,
    /// The line of the cursor each of them last showed.
    pub editor_followed: HashMap<(PanelKey, String), usize>,
    /// The diff each panel of a plugin shows (a panel out of sight may be
    /// rendered too: it has its own).
    pub diffs: HashMap<PanelKey, PluginDiff>,
    /// The panels whose diffs are read in one column, as chosen there.
    pub diffs_unified: HashSet<PanelKey>,
    /// The menu of a button that is open: (panel, button).
    pub dropdown: Option<(PanelKey, String)>,
    /// The shares the user dragged the splits of the panels to.
    pub split_ratios: HashMap<(PanelKey, String), f32>,
    /// A split being dragged.
    pub split_drag: Option<SplitDrag>,
    /// A row of a history being dragged: (panel, list, row), and the row
    /// the pointer is over.
    pub commit_drag: Option<(PanelKey, String, String, Option<String>)>,
    /// The items of the status bar: (plugin, item).
    pub status: BTreeMap<(String, String), StatusParams>,
    /// The plugins that stopped by themselves, and why.
    pub crashed: HashMap<String, String>,
    /// The files the plugins were told are open.
    pub told_open: HashSet<PathBuf>,
    /// The projects as the plugins were last told.
    pub sent_workspace: Option<Vec<PathBuf>>,
    /// The settings the plugins were last told.
    pub sent_settings: Option<Settings>,
    /// The tab of a plugin in front that its plugin was told of.
    pub shown_tab: Option<PathBuf>,
    /// The changes that wait in the settings panel of a plugin, by id: the
    /// plugins that tell it keep their changes until Apply.
    pub settings_pending: HashMap<String, usize>,
    /// The file in front the plugins were last told of.
    pub sent_active: Option<Option<PathBuf>>,
    /// The problems the plugins published, by file and plugin.
    pub published: BTreeMap<PathBuf, BTreeMap<String, Vec<crate::lint::Diagnostic>>>,
}

impl Plugins {
    /// Reads what is installed.
    pub fn load() -> Self {
        let mut plugins = Plugins::default();
        plugins.reload();
        plugins
    }

    pub fn reload(&mut self) {
        let (installed, broken) = store::installed();
        self.installed = installed;
        self.broken = broken;
    }

    pub fn get(&self, id: &str) -> Option<&Installed> {
        self.installed.iter().find(|p| p.id() == id)
    }

    /// The panels of every plugin at `location`: (plugin, panel).
    pub fn panels(
        &self,
        location: Location,
    ) -> Vec<(&Installed, &ardoise_plugin::manifest::Panel)> {
        self.installed
            .iter()
            .flat_map(|p| {
                p.manifest
                    .contributes
                    .panels
                    .iter()
                    .filter(move |panel| panel.location == location)
                    .map(move |panel| (p, panel))
            })
            .collect()
    }

    /// The panels of the Git group, in the order of their tabs: the Git
    /// plugin's first, then, by title, those that say they go with it.
    pub fn git_group(&self) -> Vec<PanelKey> {
        let mut members: Vec<(bool, String, PanelKey)> = self
            .panels(Location::Bottom)
            .into_iter()
            .filter(|(plugin, panel)| {
                // The Git plugin does not say it: it stays one an older
                // editor can install.
                plugin.id() == migrate::GIT || panel.group == Some(Group::Git)
            })
            .map(|(plugin, panel)| {
                let key = (plugin.id().to_string(), panel.id.clone());
                (plugin.id() != migrate::GIT, self.panel_title(&key), key)
            })
            .collect();
        members.sort();
        members.into_iter().map(|(_, _, key)| key).collect()
    }

    /// The tabs the panel `key` shows over itself: those of the Git group,
    /// unless Git is alone in it.
    pub fn group_tabs(&self, key: &PanelKey) -> Option<Vec<PanelKey>> {
        let members = self.git_group();
        let grouped = members.contains(key) && members.iter().any(|k| k.0 != migrate::GIT);
        grouped.then_some(members)
    }

    /// The panel the button of the Git group opens: the tab seen last, else
    /// the first.
    pub fn git_group_front(&self) -> Option<PanelKey> {
        let members = self.git_group();
        self.git_tab
            .clone()
            .filter(|k| members.contains(k))
            .or_else(|| members.first().cloned())
    }

    /// The title of a panel, in the language of the interface.
    /// The picto a panel declares (a Nerd Fonts glyph or a Lucide name).
    pub fn panel_icon(&self, key: &PanelKey) -> Option<String> {
        self.get(&key.0)
            .and_then(|p| p.manifest.contributes.panels.iter().find(|x| x.id == key.1))
            .and_then(|panel| panel.icon.clone())
            .filter(|icon| !icon.is_empty())
    }

    pub fn panel_title(&self, key: &PanelKey) -> String {
        self.get(&key.0)
            .and_then(|p| p.manifest.contributes.panels.iter().find(|x| x.id == key.1))
            .map(|panel| panel.title.get(&rust_i18n::locale()).to_string())
            .unwrap_or_default()
    }

    /// Keeps what a panel shows; the fields the plugin changed take its
    /// text, the others keep what was typed.
    pub fn set_view(&mut self, key: PanelKey, root: Node) {
        self.follow_diff(&key, &root);
        let mut now = HashMap::new();
        collect_inputs(&root, &mut now);
        let before = self.rendered_inputs.remove(&key).unwrap_or_default();
        for (id, value) in &now {
            let echo = self.is_echo(&(key.clone(), id.clone()), value);
            if !echo && before.get(id) != Some(value) {
                self.inputs.insert((key.clone(), id.clone()), value.clone());
            }
        }
        // A field that went takes the keyboard again when it comes back.
        self.autofocused
            .retain(|(panel, id)| *panel != key || now.contains_key(id));
        self.rendered_inputs.insert(key.clone(), now);
        // The editors: their text follows the plugin's when it changes it.
        let mut editors = Vec::new();
        collect_editors(&root, &mut editors);
        for (id, value, selection) in editors {
            let slot = (key.clone(), id);
            let moved = selection.filter(|s| self.editor_selections.get(&slot) != Some(s));
            let echo = self.is_echo(&slot, &value);
            match self.editors.get_mut(&slot) {
                // Nothing new: the editor stays, with its cursor.
                Some((_, last)) if echo || *last == value => *last = value,
                Some((content, last)) => {
                    *content = iced::widget::text_editor::Content::with_text(&value);
                    *last = value;
                }
                None => {
                    let content = iced::widget::text_editor::Content::with_text(&value);
                    self.editors.insert(slot.clone(), (content, value));
                }
            }
            match (moved, self.editors.get_mut(&slot)) {
                (Some(selection), Some((content, _))) => {
                    content.move_to(editor_cursor(&content.text(), selection));
                    self.editor_selections.insert(slot, selection);
                }
                _ if selection.is_none() => {
                    self.editor_selections.remove(&slot);
                }
                _ => {}
            }
        }
        let dragged = self.field_drag.as_ref().map(|(slot, ..)| slot.clone());
        self.field_heights
            .retain(|slot, _| slot.0 != key || Some(slot) == dragged.as_ref());
        self.views.insert(key, root);
    }

    /// The editor of a panel.
    pub fn field(&self, slot: &grid::GridKey) -> Option<&Node> {
        let mut found = None;
        each_node(self.views.get(&slot.0)?, &mut |node| {
            if matches!(node, Node::Editor { id, .. } if *id == slot.1) {
                found = Some(node);
            }
        });
        found
    }

    /// The editors of the panels that take files.
    pub fn attach_fields(&self) -> Vec<grid::GridKey> {
        let mut fields = Vec::new();
        for (key, root) in &self.views {
            each_node(root, &mut |node| {
                if let Node::Editor {
                    id,
                    attach: Some(_),
                    ..
                } = node
                {
                    fields.push((key.clone(), id.clone()));
                }
            });
        }
        fields
    }

    /// The pictures the panels show.
    pub fn pictures_shown(&self) -> HashSet<PathBuf> {
        let mut shown = HashSet::new();
        for root in self.views.values() {
            each_node(root, &mut |node| {
                if let Node::Picture { path, .. } = node {
                    shown.insert(path.clone());
                }
            });
        }
        shown
    }

    /// Forgets what a plugin showed (it stopped or was removed).
    pub fn forget(&mut self, id: &str) {
        self.settings_pending.remove(id);
        self.views.retain(|k, _| k.0 != id);
        self.diffs.retain(|k, _| k.0 != id);
        self.screen_selections.retain(|k, _| k.0 != id);
        self.screen_grants.retain(|k, _| k.0 != id);
        self.screen_primary.retain(|k, _| k.0 != id);
        self.autofocused.retain(|(k, _)| k.0 != id);
        self.dialogs.retain(|(k, _)| k.0 != id);
        self.dialog_heads.retain(|k, _| k.0 != id);
        self.revealed.retain(|(k, _)| k.0 != id);
        self.inputs.retain(|k, _| k.0 .0 != id);
        self.editors.retain(|k, _| k.0 .0 != id);
        self.field_heights.retain(|k, _| k.0 .0 != id);
        if self.field_drag.as_ref().is_some_and(|(k, ..)| k.0 .0 == id) {
            self.field_drag = None;
        }
        if self.attach_over.as_ref().is_some_and(|k| k.0 .0 == id) {
            self.attach_over = None;
        }
        self.editor_selections.retain(|k, _| k.0 .0 != id);
        if self.panel_focus.as_ref().is_some_and(|k| k.0 == id) {
            self.panel_focus = None;
        }
        self.rendered_inputs.retain(|k, _| k.0 != id);
        self.typed.retain(|k, _| k.0 .0 != id);
        self.status.retain(|k, _| k.0 != id);
        self.run_marks.retain(|k, _| k.0 != id);
        self.completers.retain(|_, (plugin, _)| plugin != id);
        for by_plugin in self.published.values_mut() {
            by_plugin.remove(id);
        }
        self.published.retain(|_, by_plugin| !by_plugin.is_empty());
    }

    /// The problems the plugins published for a file.
    pub fn published_for(&self, path: &std::path::Path) -> Vec<crate::lint::Diagnostic> {
        self.published
            .get(path)
            .into_iter()
            .flat_map(|by_plugin| by_plugin.values().flatten().cloned())
            .collect()
    }

    /// Keeps what was typed in a field or an editor, as told to its plugin.
    pub fn has_typed(&mut self, slot: (PanelKey, String), text: String) {
        let sent = self.typed.entry(slot).or_default();
        sent.push_back(text);
        // A plugin that does not draw it back: the oldest are forgotten.
        if sent.len() > 64 {
            sent.pop_front();
        }
    }

    /// Whether `value` is what was typed, drawn back, maybe late (more was
    /// typed since): it must not replace what is shown.
    pub(crate) fn is_echo(&mut self, slot: &(PanelKey, String), value: &str) -> bool {
        let Some(sent) = self.typed.get_mut(slot) else {
            return false;
        };
        let Some(at) = sent.iter().position(|t| t == value) else {
            return false;
        };
        sent.drain(..=at);
        true
    }

    /// The text of a field as shown.
    pub fn input_text<'a>(&'a self, key: &PanelKey, id: &str, rendered: &'a str) -> &'a str {
        self.inputs
            .get(&(key.clone(), id.to_string()))
            .map_or(rendered, String::as_str)
    }

    /// The panel of a plugin at `dock`.
    pub fn slot(&self, dock: Dock) -> &Option<PanelKey> {
        match dock {
            Dock::Left => &self.sidebar,
            Dock::Right => &self.right,
            Dock::Top => &self.top,
            Dock::Bottom => &self.bottom,
        }
    }

    pub fn slot_mut(&mut self, dock: Dock) -> &mut Option<PanelKey> {
        match dock {
            Dock::Left => &mut self.sidebar,
            Dock::Right => &mut self.right,
            Dock::Top => &mut self.top,
            Dock::Bottom => &mut self.bottom,
        }
    }

    /// Where the panel `key` is on show, if it is.
    pub fn dock_showing(&self, key: &PanelKey) -> Option<Dock> {
        Dock::ALL
            .into_iter()
            .find(|dock| self.slot(*dock).as_ref() == Some(key))
    }

    /// Every place a panel may be open in, the settings included.
    pub fn open_slots_mut(&mut self) -> [&mut Option<PanelKey>; 5] {
        [
            &mut self.sidebar,
            &mut self.right,
            &mut self.top,
            &mut self.bottom,
            &mut self.settings_open,
        ]
    }

    /// Whether a panel of this plugin is open.
    pub fn has_open_panel(&self, id: &str) -> bool {
        [
            &self.sidebar,
            &self.bottom,
            &self.right,
            &self.top,
            &self.settings_open,
        ]
        .into_iter()
        .any(|k| k.as_ref().is_some_and(|k| k.0 == id))
    }

    /// The tools of the official plugins that the menus, the shortcuts and
    /// Search Everywhere offer: there only once their plugin is installed.
    pub fn tools(&self) -> Tools {
        Tools {
            git: self.get(migrate::GIT).is_some(),
            terminal: self.get(migrate::TERMINAL).is_some(),
            database: self.get(migrate::DATABASE).is_some(),
            remote: self.get(migrate::REMOTE).is_some(),
            tasks: self.get(migrate::TASKS).is_some(),
            spelling: self
                .installed
                .iter()
                .any(|p| p.manifest.contributes.speller.is_some()),
        }
    }

    /// The plugins that have a page of settings in the preferences, by name:
    /// (id, name). The linter has the Lint page instead.
    pub fn settings_pages(&self) -> Vec<(String, String)> {
        let mut pages: Vec<(String, String)> = self
            .installed
            .iter()
            .filter(|p| p.manifest.contributes.linter.is_none())
            .filter(|p| self.settings_panel(p.id()).is_some() || has_host_settings(p.id()))
            .map(|p| (p.id().to_string(), p.name()))
            .collect();
        pages.sort_by_key(|(_, name)| name.to_lowercase());
        pages
    }

    /// How many changes wait in the settings panels of the plugins.
    pub fn pending_settings(&self) -> usize {
        self.settings_pending.values().sum()
    }

    /// Whether the plugin keeps its settings waiting for Apply (it has said
    /// how many wait).
    pub fn keeps_settings_waiting(&self, id: &str) -> bool {
        self.settings_pending.contains_key(id)
    }

    /// The plugin installed that finds problems in files (Lint): it has a
    /// page of its own in the preferences.
    pub fn linter(&self) -> Option<&Installed> {
        self.installed
            .iter()
            .find(|p| p.manifest.contributes.linter.is_some())
    }

    /// The panel of a plugin's settings, if it has one.
    pub fn settings_panel(&self, id: &str) -> Option<&ardoise_plugin::manifest::Panel> {
        self.get(id)?
            .manifest
            .contributes
            .panels
            .iter()
            .find(|p| p.location == Location::Settings)
    }
}

/// The cursor of an editor for a selection given in characters (the
/// editor counts bytes).
fn editor_cursor(
    text: &str,
    selection: ardoise_plugin::ui::EditorSelection,
) -> iced::widget::text_editor::Cursor {
    use iced::widget::text_editor::Position;
    let lines: Vec<&str> = text.split('\n').collect();
    let at = |p: ardoise_plugin::ui::EditorPos| {
        let line = p.line.min(lines.len().saturating_sub(1));
        let s = lines.get(line).copied().unwrap_or_default();
        let column = s.char_indices().nth(p.column).map_or(s.len(), |(i, _)| i);
        Position { line, column }
    };
    let (anchor, cursor) = (at(selection.anchor), at(selection.cursor));
    iced::widget::text_editor::Cursor {
        position: cursor,
        selection: (anchor != cursor).then_some(anchor),
    }
}

/// The button of a panel that a key presses, as its `key` names it
/// (`"Ctrl+Shift+C"`, `"F4"`): its action.
pub fn keyed_button(node: &Node, key: &str, ctrl: bool, alt: bool, shift: bool) -> Option<String> {
    match node {
        Node::Button {
            action,
            enabled: true,
            key: Some(spec),
            ..
        } if key_matches(spec, key, ctrl, alt, shift) => Some(action.clone()),
        Node::Column { children, .. } | Node::Row { children, .. } => children
            .iter()
            .find_map(|c| keyed_button(c, key, ctrl, alt, shift)),
        Node::Scroll { child, .. } => keyed_button(child, key, ctrl, alt, shift),
        Node::Split { first, second, .. } => keyed_button(first, key, ctrl, alt, shift)
            .or_else(|| keyed_button(second, key, ctrl, alt, shift)),
        Node::Footer { start, end } => start
            .iter()
            .chain(end)
            .find_map(|c| keyed_button(c, key, ctrl, alt, shift)),
        _ => None,
    }
}

/// Whether a key pressed is the one a plugin named: its modifiers, then the
/// key (letters in either case). `Ctrl` is Cmd on macOS.
pub fn key_matches(spec: &str, key: &str, ctrl: bool, alt: bool, shift: bool) -> bool {
    let mut parts: Vec<&str> = spec.split('+').map(str::trim).collect();
    let Some(name) = parts.pop() else {
        return false;
    };
    let has = |m: &str| parts.iter().any(|p| p.eq_ignore_ascii_case(m));
    let wants_ctrl = has("ctrl") || has("cmd");
    // The key the editor calls Return, a plugin may call Enter.
    let same =
        name.eq_ignore_ascii_case(key) || (name.eq_ignore_ascii_case("enter") && key == "Return");
    !name.is_empty() && same && wants_ctrl == ctrl && has("alt") == alt && has("shift") == shift
}

/// What a `Diff` node asks (see [`Node::Diff`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiffNode {
    pub id: String,
    pub patch: String,
    pub rollback: Option<String>,
    pub mode: ardoise_plugin::protocol::DiffMode,
    pub stage: Option<String>,
    pub files: Option<(usize, usize)>,
    pub navigate: Option<String>,
    pub ignore_blanks: bool,
    pub context: Option<u32>,
    pub options: Option<String>,
    /// What the diff is of: a pill on its line of arrows.
    pub badge: Option<ardoise_plugin::ui::Badge>,
    /// The file its right side is, as on the disk now.
    pub file: Option<std::path::PathBuf>,
    /// What is said of its lines, and what a click on a number sends.
    pub notes: std::sync::Arc<Vec<ardoise_plugin::ui::DiffNote>>,
    pub comment: Option<String>,
    /// The line looked at.
    pub line: Option<ardoise_plugin::ui::DiffLine>,
}

/// The first diff of a tree of nodes.
fn find_diff(node: &Node) -> Option<DiffNode> {
    match node {
        Node::Diff {
            id,
            patch,
            rollback,
            mode,
            stage,
            files,
            navigate,
            ignore_blanks,
            context,
            options,
            badge,
            file,
            notes,
            comment,
            line,
        } => Some(DiffNode {
            id: id.clone(),
            patch: patch.clone(),
            rollback: rollback.clone(),
            mode: *mode,
            stage: stage.clone(),
            files: *files,
            navigate: navigate.clone(),
            ignore_blanks: *ignore_blanks,
            context: *context,
            options: options.clone(),
            badge: badge.clone(),
            file: file.clone(),
            notes: std::sync::Arc::new(notes.clone()),
            comment: comment.clone(),
            line: *line,
        }),
        Node::Column { children, .. } | Node::Row { children, .. } => {
            children.iter().find_map(find_diff)
        }
        Node::Scroll { child, .. } => find_diff(child),
        Node::Split { first, second, .. } => find_diff(first).or_else(|| find_diff(second)),
        Node::Card { children, .. } => children.iter().find_map(find_diff),
        _ => None,
    }
}

impl Plugins {
    /// The diff of a panel follows what the plugin renders: new when what it
    /// shows changes, gone when the panel no longer has one.
    fn follow_diff(&mut self, key: &PanelKey, root: &Node) {
        use ardoise_plugin::protocol::DiffMode;
        let Some(node) = find_diff(root) else {
            self.diffs.remove(key);
            return;
        };
        let before = self.diffs.get_mut(key);
        let same_view = before.as_ref().is_some_and(|d| {
            d.node.id == node.id
                && d.node.patch == node.patch
                && d.node.mode == node.mode
                && d.node.files == node.files
        });
        if same_view {
            if let Some(d) = before {
                d.viewer.ignore_blanks = node.ignore_blanks;
                d.viewer.context = node.context.unwrap_or(d.viewer.context);
                d.node = node;
            }
            return;
        }
        let parsed = crate::diff::parse::parse_diff(&node.patch)
            .into_iter()
            .next()
            .unwrap_or_default();
        // The block the arrows are on (for the same file) stays.
        let change = before
            .filter(|d| d.node.files == node.files)
            .map_or(0, |d| d.viewer.change);
        let source = match node.mode {
            DiffMode::Unstaged => crate::diff::Source::Unstaged,
            DiffMode::Staged => crate::diff::Source::Staged,
            DiffMode::Commit => crate::diff::Source::Commit(String::new()),
            DiffMode::Against => crate::diff::Source::Tree("HEAD".into()),
            // A plain diff whose arrows put a block back.
            DiffMode::Plain if node.rollback.is_some() => crate::diff::Source::Tree("HEAD".into()),
            DiffMode::Plain => crate::diff::Source::Plain,
        };
        let entry = crate::diff_view::Entry {
            source,
            change: crate::diff::Change {
                path: parsed.path.clone(),
                from: None,
            },
            staged: node.mode == DiffMode::Staged,
        };
        let mut viewer = crate::diff_view::Viewer::default();
        viewer.side_by_side = !self.diffs_unified.contains(key);
        viewer.ignore_blanks = node.ignore_blanks;
        if let Some(context) = node.context {
            viewer.context = context;
        }
        viewer.show(entry.clone(), parsed);
        // The plugin's list of files: the arrows of the toolbar walk it.
        if let Some((at, count)) = node.files.filter(|(at, count)| at < count) {
            viewer.entries = vec![entry; count];
            viewer.index = Some(at);
        }
        viewer.change = change.min(viewer.changes().saturating_sub(1));
        let diff = PluginDiff {
            node,
            viewer,
            landed: None,
        };
        self.diffs.insert(key.clone(), diff);
    }

    /// Scrolls the diff of a panel to the line its plugin looks at, when it
    /// is another one than before and out of sight.
    pub fn diff_line_shown(&mut self, key: &PanelKey) -> iced::Task<crate::app::Message> {
        let Some(d) = self.diffs.get_mut(key) else {
            return iced::Task::none();
        };
        if d.landed == d.node.line {
            return iced::Task::none();
        }
        d.landed = d.node.line;
        match d.node.line {
            Some(at) => d.viewer.scroll_to_line(at.line, at.old),
            None => iced::Task::none(),
        }
    }
}

fn collect_editors(
    node: &Node,
    out: &mut Vec<(String, String, Option<ardoise_plugin::ui::EditorSelection>)>,
) {
    match node {
        Node::Editor {
            id,
            value,
            selection,
            ..
        } => out.push((id.clone(), value.clone(), *selection)),
        Node::Column { children, .. } | Node::Row { children, .. } => {
            for child in children {
                collect_editors(child, out);
            }
        }
        Node::Scroll { child, .. } => collect_editors(child, out),
        Node::Split { first, second, .. } => {
            collect_editors(first, out);
            collect_editors(second, out);
        }
        Node::Card { children, .. } => {
            for child in children {
                collect_editors(child, out);
            }
        }
        _ => {}
    }
}

/// Goes through a panel.
fn each_node<'a>(node: &'a Node, seen: &mut impl FnMut(&'a Node)) {
    seen(node);
    match node {
        Node::Column { children, .. }
        | Node::Row { children, .. }
        | Node::Card { children, .. } => {
            for child in children {
                each_node(child, seen);
            }
        }
        Node::Scroll { child, .. } => each_node(child, seen),
        Node::Split { first, second, .. } => {
            each_node(first, seen);
            each_node(second, seen);
        }
        _ => {}
    }
}

fn collect_inputs(node: &Node, out: &mut HashMap<String, String>) {
    match node {
        Node::Input { id, value, .. } => {
            out.insert(id.clone(), value.clone());
        }
        Node::Column { children, .. } | Node::Row { children, .. } => {
            for child in children {
                collect_inputs(child, out);
            }
        }
        Node::Scroll { child, .. } => collect_inputs(child, out),
        Node::Split { first, second, .. } => {
            collect_inputs(first, out);
            collect_inputs(second, out);
        }
        Node::Card { children, .. } => {
            for child in children {
                collect_inputs(child, out);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ardoise_plugin::ui::{column, input};

    #[test]
    fn a_field_typed_in_is_emptied_by_a_reset_the_plugin_draws() {
        let mut plugins = Plugins::default();
        let key: PanelKey = ("acme.a".into(), "settings".into());
        let slot = (key.clone(), "shell".to_string());
        let page = |value: &str| input("shell", value, "");
        let shown =
            |plugins: &Plugins, value: &str| plugins.input_text(&key, "shell", value).to_string();
        plugins.set_view(key.clone(), page(""));
        // Typed, each letter drawn back by the plugin, the first one late.
        for text in ["/", "/b"] {
            plugins.has_typed(slot.clone(), text.into());
            plugins.inputs.insert(slot.clone(), text.into());
        }
        plugins.set_view(key.clone(), page("/"));
        assert_eq!(shown(&plugins, "/"), "/b", "a late echo changes nothing");
        plugins.set_view(key.clone(), page("/b"));
        // Reset: the plugin draws the field empty, and it is.
        plugins.set_view(key.clone(), page(""));
        assert_eq!(shown(&plugins, ""), "");
    }

    #[test]
    fn what_was_typed_drawn_back_late_leaves_the_editor_and_its_cursor() {
        let mut plugins = Plugins::default();
        let key: PanelKey = ("acme.a".into(), "p".into());
        let editor = |value: &str| -> Node {
            serde_json::from_value(
                serde_json::json!({"type": "editor", "id": "sql", "value": value}),
            )
            .unwrap()
        };
        let slot = (key.clone(), "sql".to_string());
        plugins.set_view(key.clone(), editor(""));
        // "se" is typed, and the plugin draws "s" back only then.
        for (c, text) in [('s', "s"), ('e', "se")] {
            let content = &mut plugins.editors.get_mut(&slot).unwrap().0;
            content.perform(iced::widget::text_editor::Action::Edit(
                iced::widget::text_editor::Edit::Insert(c),
            ));
            plugins.has_typed(slot.clone(), text.into());
        }
        for drawn in ["s", "s", "se"] {
            plugins.set_view(key.clone(), editor(drawn));
            let content = &plugins.editors[&slot].0;
            assert_eq!(content.text().trim_end(), "se", "after {drawn:?}");
            assert_eq!(content.cursor().position.column, 2);
        }
        // A text of the plugin's own replaces it.
        plugins.set_view(key.clone(), editor("select 1"));
        assert_eq!(plugins.editors[&slot].0.text().trim_end(), "select 1");
    }

    #[test]
    fn typed_text_stays_until_the_plugin_changes_the_field() {
        let mut plugins = Plugins::default();
        let key: PanelKey = ("acme.a".into(), "p".into());
        plugins.set_view(key.clone(), column([input("name", "", "")]));
        assert_eq!(plugins.input_text(&key, "name", ""), "");
        plugins
            .inputs
            .insert((key.clone(), "name".into()), "Ada".into());
        // A render that does not touch the field keeps what was typed.
        plugins.set_view(key.clone(), column([input("name", "", "")]));
        assert_eq!(plugins.input_text(&key, "name", ""), "Ada");
        // A render that sets it wins.
        plugins.set_view(key.clone(), column([input("name", "Bob", "")]));
        assert_eq!(plugins.input_text(&key, "name", "Bob"), "Bob");
        plugins.forget("acme.a");
        assert!(plugins.views.is_empty() && plugins.inputs.is_empty());
    }

    #[test]
    fn a_selection_sent_by_the_plugin_moves_the_cursor_once() {
        use ardoise_plugin::ui::{editor, EditorPos, EditorSelection};
        let mut plugins = Plugins::default();
        let key: PanelKey = ("acme.a".into(), "p".into());
        let found = EditorSelection {
            anchor: EditorPos { line: 1, column: 1 },
            cursor: EditorPos { line: 1, column: 3 },
        };
        let text = "abc\néty";
        plugins.set_view(
            key.clone(),
            column([editor("e", text, "").selection(found)]),
        );
        let slot = (key.clone(), "e".to_string());
        let cursor = plugins.editors[&slot].0.cursor();
        // In bytes for the editor: "é" is two.
        assert_eq!((cursor.position.line, cursor.position.column), (1, 4));
        assert_eq!(cursor.selection.map(|p| p.column), Some(2));
        // The user moves; the same selection sent again leaves the cursor.
        plugins
            .editors
            .get_mut(&slot)
            .unwrap()
            .0
            .move_to(iced::widget::text_editor::Cursor {
                position: iced::widget::text_editor::Position { line: 0, column: 0 },
                selection: None,
            });
        plugins.set_view(
            key.clone(),
            column([editor("e", text, "").selection(found)]),
        );
        assert_eq!(plugins.editors[&slot].0.cursor().position.line, 0);
    }

    #[test]
    fn a_key_presses_the_button_that_names_it() {
        use ardoise_plugin::ui::button;
        let root = column([
            button("Copy", "copy").key("Ctrl+C"),
            button("Off", "off").key("F4").enabled(false),
            button("Form", "form").key("shift+f4"),
        ]);
        assert_eq!(
            keyed_button(&root, "c", true, false, false).as_deref(),
            Some("copy")
        );
        assert_eq!(
            keyed_button(&root, "C", true, false, false).as_deref(),
            Some("copy")
        );
        assert_eq!(keyed_button(&root, "c", false, false, false), None);
        assert_eq!(keyed_button(&root, "c", true, false, true), None);
        assert_eq!(
            keyed_button(&root, "F4", false, false, false),
            None,
            "disabled"
        );
        assert_eq!(
            keyed_button(&root, "F4", false, false, true).as_deref(),
            Some("form")
        );
        assert!(key_matches("Cmd+S", "s", true, false, false));
        assert!(!key_matches("", "", false, false, false));
    }

    #[test]
    fn the_diff_of_a_panel_follows_what_the_plugin_renders() {
        use ardoise_plugin::ui::{column, diff, text};
        let key = ("a.history".to_string(), "history".to_string());
        let patch =
            "diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -1,3 +1,3 @@\n one\n-two\n+2\n three\n";
        let mut plugins = Plugins::default();
        plugins.set_view(key.clone(), column([diff("d", patch).on_rollback("back")]));
        let d = plugins.diffs.get(&key).expect("a diff");
        assert_eq!(d.viewer.changes(), 1);
        assert_eq!(d.node.rollback.as_deref(), Some("back"));
        // The side chosen stays when the patch changes.
        plugins.diffs_unified.insert(key.clone());
        let more = patch.replace("-two\n+2\n", "-two\n+2\n+2b\n");
        plugins.set_view(key.clone(), column([diff("d", more)]));
        let d = plugins.diffs.get(&key).unwrap();
        assert!(!d.viewer.side_by_side);
        assert_eq!(d.node.rollback, None);
        // What is said of its lines follows, the place in it stays.
        plugins.diffs[&key].viewer.view_top.set(40.0);
        let note = ardoise_plugin::ui::DiffNote {
            line: 2,
            text: "ada: why?".into(),
            ..Default::default()
        };
        let patch = plugins.diffs.get(&key).unwrap().node.patch.clone();
        plugins.set_view(
            key.clone(),
            column([diff("d", patch.clone()).diff_notes([note], "say")]),
        );
        let d = plugins.diffs.get(&key).unwrap();
        assert_eq!(d.node.notes.len(), 1);
        assert_eq!(d.node.comment.as_deref(), Some("say"));
        assert_eq!(d.viewer.view_top.get(), 40.0);
        // A line looked at is scrolled to once, when it is out of sight.
        let long: String = (1..200).map(|n| format!("+{n}\n")).collect();
        let long = format!("diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -0,0 +1,199 @@\n{long}");
        let at = |line| Some(ardoise_plugin::ui::DiffLine { line, old: false });
        for (line, top) in [(150, true), (151, false), (3, true)] {
            plugins.set_view(key.clone(), diff("d", long.clone()).diff_line(at(line)));
            let d = plugins.diffs.get(&key).unwrap();
            d.viewer.view_height.set(300.0);
            let before = d.viewer.view_top.get();
            let _ = plugins.diff_line_shown(&key);
            let now = plugins.diffs.get(&key).unwrap().viewer.view_top.get();
            assert_eq!(now != before, top, "{line}: {before} → {now}");
        }
        // Another panel's render leaves it, with a diff of its own or not; its
        // own render without one drops it, not the side chosen.
        let other = ("b".to_string(), "p".to_string());
        plugins.set_view(other.clone(), text("x"));
        assert!(plugins.diffs.contains_key(&key));
        plugins.set_view(other.clone(), diff("d", patch.clone()));
        assert!(plugins.diffs[&other].viewer.side_by_side);
        assert!(plugins.diffs[&key].node.patch == long);
        plugins.set_view(key.clone(), text("nothing"));
        assert!(!plugins.diffs.contains_key(&key));
        plugins.set_view(key.clone(), diff("d", patch));
        assert!(!plugins.diffs[&key].viewer.side_by_side);
        plugins.forget(&key.0);
        assert!(!plugins.diffs.contains_key(&key) && plugins.diffs.contains_key(&other));
    }

    #[test]
    fn a_diff_of_the_index_walks_the_plugins_files_and_keeps_its_options() {
        use ardoise_plugin::protocol::DiffMode;
        use ardoise_plugin::ui::diff;
        let key = ("a.git".to_string(), "git".to_string());
        let patch =
            "diff --git a/a b/a\n--- a/a\n+++ b/a\n@@ -1,3 +1,3 @@\n one\n-two\n+2\n three\n";
        let mut plugins = Plugins::default();
        plugins.set_view(
            key.clone(),
            diff("d", patch)
                .diff_mode(DiffMode::Staged, Some("unstage".into()))
                .diff_files(3, 26, "file")
                .diff_options(true, 5, "opts"),
        );
        let d = plugins.diffs.get(&key).unwrap();
        assert_eq!(d.viewer.entries.len(), 26);
        assert_eq!(d.viewer.index, Some(3));
        assert!(d.viewer.ignore_blanks);
        assert_eq!(d.viewer.context, 5);
        assert!(matches!(
            d.viewer.entries[3].source,
            crate::diff::Source::Staged
        ));
        assert_eq!(d.node.stage.as_deref(), Some("unstage"));
    }

    #[test]
    fn the_nodes_of_the_git_panel_draw() {
        use ardoise_plugin::ui::*;
        let key = ("a.git".to_string(), "git".to_string());
        let mut plugins = Plugins::default();
        let page = column([
            row([
                button("Push", "push")
                    .icon("upload")
                    .count("↑65", Tone::Accent)
                    .dropdown([MenuItem::new("Force", "force")]),
                button("Log", "view:log")
                    .icon("history")
                    .with_label()
                    .active(true),
                button("More", "")
                    .icon("ellipsis")
                    .dropdown([MenuItem::new("Remotes", "remotes")]),
            ]),
            split(
                tree(
                    "files",
                    [tree_item("a", "a.rs")
                        .check(Check::Mixed)
                        .status("M", Tone::Warn)
                        .selected(true)],
                ),
                list(
                    "log",
                    [item("c", "fix").menu([MenuItem::new("Copy", "copy")])],
                ),
                0.3,
            ),
        ]);
        plugins.set_view(key.clone(), page.clone());
        plugins.dropdown = Some((key.clone(), "More||remotes".into()));
        for dark in [true, false] {
            let _ = crate::plugins::render::view(&plugins, &key, &page, dark);
        }
    }

    #[test]
    fn a_split_dragged_keeps_its_share_within_bounds() {
        let key = ("a.git".to_string(), "git".to_string());
        let mut plugins = Plugins::default();
        assert_eq!(plugins.split_ratio(&key, Some("log"), 0.4), 0.4);
        plugins.split_drag = Some(SplitDrag {
            key: key.clone(),
            id: "log".into(),
            length: 1000.0,
            ratio: 0.4,
            vertical: false,
            anchor: None,
        });
        // The first move is where the drag starts from.
        plugins.split_moved(500.0, 0.0);
        plugins.split_moved(700.0, 0.0);
        assert!((plugins.split_ratio(&key, Some("log"), 0.4) - 0.6).abs() < 1e-4);
        plugins.split_moved(5000.0, 0.0);
        assert_eq!(plugins.split_ratio(&key, Some("log"), 0.4), 0.9);
        // A split with no id is the plugin's.
        assert_eq!(plugins.split_ratio(&key, None, 0.3), 0.3);
    }
}
