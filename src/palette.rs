//! The app's main actions, as search everywhere lists them on its Actions
//! tab (Ctrl/Cmd+Shift+A by default).

use crate::app::Message;
use crate::config::Config;
use crate::text_ops::{CaseOp, LineOp};

/// What a palette entry does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteCommand {
    NewFile,
    OpenFile,
    AddProject,
    GotoFile,
    FindInFiles,
    ReplaceInFiles,
    ReopenTab,
    Complete,
    ParameterInfo,
    SaveFile,
    SaveAll,
    RevertFile,
    SaveFileAs,
    CloseFile,
    CloseOtherTabs,
    CloseAllTabs,
    Find,
    FormatCode,
    GotoLine,
    SetLanguage,
    ToggleSidebar,
    LintNow,
    LintFix,
    RunSqlFile,
    LintNext,
    LintPrev,
    SplitRight,
    SplitDown,
    CloseSplit,
    ToggleTerminal,
    SendToTerminal,
    ToggleGit,
    ToggleTheme,
    Preferences,
    ToggleBookmark,
    NextBookmark,
    PrevBookmark,
    NavBack,
    NavForward,
    ToggleFold,
    FoldAll,
    UnfoldAll,
    CheckForUpdate,
    Shortcuts,
    Changelog,
    Quit,
    Line(crate::text_ops::LineOp),
    Case(crate::text_ops::CaseOp),
    /// The indentation of the file, to spaces (`true`) or to tabs.
    ConvertIndent(bool),
    SetEncoding,
    SetLineEnding,
    SetIndent,
    RenameSymbol,
    /// The names the file declares.
    FileOutline,
    GotoTypeDefinition,
    GotoImplementation,
    OrganizeImports,
    UndoRename,
    NewWindow,
    RunTask,
    Todos,
    CompareClipboard,
    CompareDisk,
    CompareFile,
    SpellFix,
    SpellLanguages,
    OpenRemote,
    HighContrast,
}

impl PaletteCommand {
    /// What the command is called in the settings (its abbreviations).
    pub fn id(self) -> String {
        format!("{self:?}")
    }

    /// Other words it is known by, for search everywhere (English and
    /// French, the languages of the app).
    pub fn synonyms(self) -> &'static [&'static str] {
        use PaletteCommand::*;
        match self {
            NewFile => &["create", "créer", "untitled"],
            OpenFile => &["load", "charger"],
            GotoFile => &["navigate", "naviguer"],
            FindInFiles => &["grep", "search text", "rechercher texte"],
            ReplaceInFiles => &["substitute", "sed", "rename text", "substituer"],
            RevertFile => &[
                "reload",
                "discard",
                "recharger",
                "annuler",
                "disque",
                "disk",
            ],
            Complete => &["autocomplete", "suggestion", "autocomplétion"],
            ParameterInfo => &["signature", "arguments", "hint"],
            FormatCode => &["reformat", "prettier", "indent", "reformater"],
            GotoLine => &["jump", "sauter"],
            ToggleSidebar => &["panel", "files", "panneau", "toggle", "basculer"],
            SplitRight | SplitDown => &["divide", "pane", "diviser", "vertical", "horizontal"],
            ToggleTerminal => &["console", "shell", "toggle", "basculer"],
            SendToTerminal => &["console", "shell", "run", "exécuter"],
            ToggleGit => &["vcs", "commit", "version control", "toggle", "basculer"],
            ToggleTheme => &[
                "dark", "light", "sombre", "clair", "mode", "toggle", "basculer",
            ],
            Preferences => &[
                "settings",
                "options",
                "réglages",
                "paramètres",
                "configuration",
            ],
            Shortcuts => &["keymap", "keys", "touches", "raccourcis"],
            Quit => &["exit", "close app", "sortir"],
            CloseFile => &["close tab", "fermer onglet"],
            RunSqlFile => &[
                "execute",
                "query",
                "database",
                "exécuter",
                "requête",
                "base",
            ],
            LintNow | LintFix => &["inspect", "problems", "errors", "erreurs", "problèmes"],
            ToggleFold | FoldAll | UnfoldAll => &["collapse", "expand", "replier", "déplier"],
            ToggleBookmark | NextBookmark | PrevBookmark => &["mark", "favorite", "signet"],
            NavBack | NavForward => &["history", "historique", "previous", "next"],
            CheckForUpdate => &["upgrade", "version", "mise à jour"],
            _ => &[],
        }
    }

    /// The configurable shortcut that runs it, if it has one.
    pub fn shortcut_target(self) -> Option<crate::config::ShortcutTarget> {
        use crate::config::ShortcutTarget as T;
        use PaletteCommand::*;
        Some(match self {
            NewFile => T::NewFile,
            OpenFile => T::OpenFile,
            GotoFile => T::GotoFile,
            FindInFiles => T::FindInFiles,
            ReplaceInFiles => T::ReplaceInFiles,
            ReopenTab => T::ReopenTab,
            Complete => T::Complete,
            ParameterInfo => T::ParameterInfo,
            SaveFile => T::SaveFile,
            SaveFileAs => T::SaveAs,
            CloseFile => T::CloseFile,
            Find => T::Find,
            FormatCode => T::FormatCode,
            GotoLine => T::GotoLine,
            ToggleSidebar => T::ToggleSidebar,
            ToggleTerminal => T::ToggleTerminal,
            ToggleGit => T::ToggleGit,
            ToggleBookmark => T::ToggleBookmark,
            NextBookmark => T::NextBookmark,
            PrevBookmark => T::PrevBookmark,
            NavBack => T::NavBack,
            NavForward => T::NavForward,
            ToggleFold => T::ToggleFold,
            Quit => T::Quit,
            RenameSymbol => T::RenameSymbol,
            RunTask => T::RunTask,
            SpellFix => T::SpellFix,
            _ => return None,
        })
    }

    /// The message that performs the command.
    pub fn message(self) -> Message {
        match self {
            PaletteCommand::NewFile => Message::NewFile,
            PaletteCommand::OpenFile => Message::OpenFile,
            PaletteCommand::AddProject => Message::AddProject,
            PaletteCommand::GotoFile => Message::OpenGotoFile,
            PaletteCommand::FindInFiles => Message::OpenFindInFiles,
            PaletteCommand::ReplaceInFiles => Message::OpenReplaceInFiles,
            PaletteCommand::ReopenTab => Message::ReopenTab,
            PaletteCommand::Complete => Message::CompletionInvoke,
            PaletteCommand::ParameterInfo => Message::HintInvoke,
            PaletteCommand::Find => Message::ToggleSearch,
            PaletteCommand::FormatCode => Message::FormatFile,
            PaletteCommand::GotoLine => Message::OpenGotoLine,
            PaletteCommand::SetLanguage => Message::OpenLanguagePicker,
            PaletteCommand::ToggleSidebar => Message::ToggleSidebar,
            PaletteCommand::LintNow => Message::LintNow,
            PaletteCommand::LintFix => Message::LintFixAll,
            PaletteCommand::RunSqlFile => Message::Plugin(crate::plugins::PluginMsg::Run(
                crate::plugins::migrate::DATABASE.to_string(),
                "database.run_file".to_string(),
            )),
            PaletteCommand::LintNext => Message::LintNext(true),
            PaletteCommand::LintPrev => Message::LintNext(false),
            PaletteCommand::SplitRight => Message::Split(true),
            PaletteCommand::SplitDown => Message::Split(false),
            PaletteCommand::CloseSplit => Message::CloseSplit,
            PaletteCommand::ToggleTerminal => Message::ToggleTerminal,
            PaletteCommand::SendToTerminal => Message::SendToTerminal,
            PaletteCommand::ToggleGit => Message::ToggleGit,
            PaletteCommand::SaveFile => Message::SaveFile,
            PaletteCommand::SaveAll => Message::SaveAll,
            PaletteCommand::RevertFile => Message::RevertFile,
            PaletteCommand::SaveFileAs => Message::SaveFileAs,
            PaletteCommand::CloseFile => Message::CloseFile,
            PaletteCommand::CloseOtherTabs => Message::CloseOtherTabs,
            PaletteCommand::CloseAllTabs => Message::CloseTabs(None),
            // The theme flips: the palette knows only the command, so the
            // app resolves the target (see `Message::ToggleTheme`).
            PaletteCommand::ToggleTheme => Message::ToggleTheme,
            PaletteCommand::Preferences => Message::TogglePreferences,
            PaletteCommand::ToggleBookmark => Message::ToggleBookmark,
            PaletteCommand::NextBookmark => Message::NextBookmark,
            PaletteCommand::PrevBookmark => Message::PrevBookmark,
            PaletteCommand::NavBack => Message::NavBack,
            PaletteCommand::NavForward => Message::NavForward,
            PaletteCommand::ToggleFold => Message::ToggleFold,
            PaletteCommand::FoldAll => Message::FoldAll,
            PaletteCommand::UnfoldAll => Message::UnfoldAll,
            PaletteCommand::CheckForUpdate => Message::CheckForUpdate,
            PaletteCommand::Shortcuts => Message::OpenShortcuts,
            PaletteCommand::Changelog => Message::OpenChangelog,
            PaletteCommand::Quit => Message::Quit,
            PaletteCommand::Line(op) => Message::LineOp(op),
            PaletteCommand::Case(op) => Message::CaseOp(op),
            PaletteCommand::ConvertIndent(spaces) => Message::ConvertIndent(spaces),
            PaletteCommand::SetEncoding => {
                Message::OpenTextOptions(crate::app::TextOption::Encoding)
            }
            PaletteCommand::SetLineEnding => {
                Message::OpenTextOptions(crate::app::TextOption::LineEnding)
            }
            PaletteCommand::SetIndent => Message::OpenTextOptions(crate::app::TextOption::Indent),
            PaletteCommand::RenameSymbol => Message::RenameSymbol,
            PaletteCommand::FileOutline => Message::OpenOutline,
            PaletteCommand::GotoTypeDefinition => Message::GotoTypeDefinition,
            PaletteCommand::OrganizeImports => Message::OrganizeImports,
            PaletteCommand::GotoImplementation => Message::GotoImplementation,
            PaletteCommand::NewWindow => Message::NewWindow,
            PaletteCommand::RunTask => Message::OpenTaskPicker,
            PaletteCommand::Todos => Message::OpenTodos,
            PaletteCommand::SpellFix => Message::SpellFix,
            PaletteCommand::OpenRemote => Message::OpenRemote,
            PaletteCommand::HighContrast => Message::ToggleHighContrast,
            PaletteCommand::SpellLanguages => Message::OpenSpellLanguages,
            PaletteCommand::CompareClipboard => Message::AskCompareClipboard,
            PaletteCommand::CompareDisk => Message::CompareDisk,
            PaletteCommand::CompareFile => Message::ComparePickFile,
            PaletteCommand::UndoRename => Message::FindUndoReplace,
        }
    }
}

/// One row of the palette.
#[derive(Debug, Clone)]
pub struct Entry {
    pub command: PaletteCommand,
    pub label: String,
    pub shortcut: Option<String>,
    /// Disabled entries are listed but do nothing (no formatter for this
    /// file type, or a language that is already detected).
    pub enabled: bool,
}

/// Every command, with its current shortcut.
pub fn entries(
    config: &Config,
    has_formatter: bool,
    language_enabled: bool,
    tools: crate::plugins::Tools,
    editor: &crate::menus::EditorState,
) -> Vec<Entry> {
    let sh = &config.shortcuts;
    let entry = |command, label: String, shortcut: Option<String>, enabled| Entry {
        command,
        label,
        shortcut,
        enabled,
    };
    let all = vec![
        entry(
            PaletteCommand::NewFile,
            t!("palette.new_file").to_string(),
            Some(sh.new_file.display()),
            true,
        ),
        entry(
            PaletteCommand::OpenFile,
            t!("palette.open_file").to_string(),
            Some(sh.open_file.display()),
            true,
        ),
        entry(
            PaletteCommand::AddProject,
            t!("menu.file_add_project").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::GotoFile,
            t!("shortcuts.goto_file").to_string(),
            Some(sh.goto_file.display()),
            true,
        ),
        entry(
            PaletteCommand::FindInFiles,
            t!("shortcuts.find_in_files").to_string(),
            Some(sh.find_in_files.display()),
            true,
        ),
        entry(
            PaletteCommand::ReplaceInFiles,
            t!("shortcuts.replace_in_files").to_string(),
            Some(sh.replace_in_files.display()),
            true,
        ),
        entry(
            PaletteCommand::ReopenTab,
            t!("shortcuts.reopen_tab").to_string(),
            Some(sh.reopen_tab.display()),
            true,
        ),
        entry(
            PaletteCommand::Find,
            t!("palette.find").to_string(),
            Some(sh.find.display()),
            true,
        ),
        entry(
            PaletteCommand::Complete,
            t!("shortcuts.complete").to_string(),
            Some(sh.complete.display()),
            true,
        ),
        entry(
            PaletteCommand::ParameterInfo,
            t!("shortcuts.parameter_info").to_string(),
            Some(sh.parameter_info.display()),
            true,
        ),
        entry(
            PaletteCommand::FormatCode,
            t!("palette.format_code").to_string(),
            Some(sh.format_code.display()),
            has_formatter,
        ),
        entry(
            PaletteCommand::GotoLine,
            t!("palette.goto_line").to_string(),
            Some(sh.goto_line.display()),
            true,
        ),
        entry(
            PaletteCommand::SetLanguage,
            t!("palette.set_language").to_string(),
            None,
            language_enabled,
        ),
        entry(
            PaletteCommand::ToggleGit,
            t!("git.title").to_string(),
            Some(sh.toggle_git.display()),
            true,
        ),
        entry(
            PaletteCommand::ToggleTerminal,
            t!("terminal.title").to_string(),
            Some(sh.toggle_terminal.display()),
            true,
        ),
        entry(
            PaletteCommand::SendToTerminal,
            t!("ctx.send_to_terminal").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::ToggleSidebar,
            t!("palette.toggle_sidebar").to_string(),
            Some(sh.toggle_sidebar.display()),
            true,
        ),
        entry(
            PaletteCommand::LintNow,
            t!("menu.lint_check").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::LintFix,
            t!("menu.lint_fix").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::RunSqlFile,
            t!("palette.run_sql_file").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::LintNext,
            t!("menu.lint_next").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::LintPrev,
            t!("menu.lint_prev").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::SplitRight,
            t!("menu.view_split_right").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::SplitDown,
            t!("menu.view_split_down").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::CloseSplit,
            t!("menu.view_split_close").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::SaveFile,
            t!("menu.file_save").to_string(),
            Some(sh.save_file.display()),
            true,
        ),
        entry(
            PaletteCommand::SaveAll,
            t!("menu.file_save_all").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::RevertFile,
            t!("palette.revert_file").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::SaveFileAs,
            t!("menu.file_save_as").to_string(),
            Some(sh.save_as.display()),
            true,
        ),
        entry(
            PaletteCommand::CloseFile,
            t!("menu.file_close").to_string(),
            Some(sh.close_file.display()),
            true,
        ),
        entry(
            PaletteCommand::CloseOtherTabs,
            t!("menu.file_close_others").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::CloseAllTabs,
            t!("menu.file_close_all").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::ToggleTheme,
            t!("palette.toggle_theme").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Preferences,
            t!("menu.file_preferences").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::ToggleBookmark,
            t!("shortcuts.toggle_bookmark").to_string(),
            Some(sh.toggle_bookmark.display()),
            true,
        ),
        entry(
            PaletteCommand::NextBookmark,
            t!("menu.bookmark_next").to_string(),
            Some(sh.next_bookmark.display()),
            true,
        ),
        entry(
            PaletteCommand::PrevBookmark,
            t!("menu.bookmark_prev").to_string(),
            Some(sh.prev_bookmark.display()),
            true,
        ),
        entry(
            PaletteCommand::NavBack,
            t!("menu.nav_back").to_string(),
            Some(sh.nav_back.display()),
            true,
        ),
        entry(
            PaletteCommand::NavForward,
            t!("menu.nav_forward").to_string(),
            Some(sh.nav_forward.display()),
            true,
        ),
        entry(
            PaletteCommand::ToggleFold,
            t!("menu.fold_toggle").to_string(),
            Some(sh.toggle_fold.display()),
            true,
        ),
        entry(
            PaletteCommand::FoldAll,
            t!("menu.fold_all").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::UnfoldAll,
            t!("menu.unfold_all").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Shortcuts,
            t!("menu.help_shortcuts").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::HighContrast,
            t!("palette.high_contrast").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::OpenRemote,
            t!("palette.open_remote").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::SpellFix,
            t!("palette.spell_fix").to_string(),
            Some(sh.spell_fix.display()),
            true,
        ),
        entry(
            PaletteCommand::SpellLanguages,
            t!("palette.spell_languages").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::CompareFile,
            t!("palette.compare_file").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::CompareClipboard,
            t!("palette.compare_clipboard").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::CompareDisk,
            t!("palette.compare_disk").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Todos,
            t!("palette.todos").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::RunTask,
            t!("palette.run_task").to_string(),
            Some(sh.run_task.display()),
            true,
        ),
        entry(
            PaletteCommand::NewWindow,
            t!("palette.new_window").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::GotoTypeDefinition,
            t!("palette.type_definition").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::OrganizeImports,
            t!("palette.organize_imports").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::GotoImplementation,
            t!("palette.implementation").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::FileOutline,
            t!("palette.outline").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::RenameSymbol,
            t!("palette.rename").to_string(),
            Some(sh.rename_symbol.display()),
            true,
        ),
        entry(
            PaletteCommand::UndoRename,
            t!("rename.undo").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::SetEncoding,
            t!("palette.set_encoding").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::SetLineEnding,
            t!("palette.set_line_ending").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::SetIndent,
            t!("palette.set_indent").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::ConvertIndent(true),
            t!("palette.indent_spaces").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::ConvertIndent(false),
            t!("palette.indent_tabs").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Line(LineOp::SortAscending),
            t!("palette.sort_asc").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Line(LineOp::SortDescending),
            t!("palette.sort_desc").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Line(LineOp::SortInsensitive),
            t!("palette.sort_insensitive").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Line(LineOp::SortNumeric),
            t!("palette.sort_numeric").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Line(LineOp::Unique),
            t!("palette.unique_lines").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Line(LineOp::Reverse),
            t!("palette.reverse_lines").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Line(LineOp::Join),
            t!("palette.join_lines").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Line(LineOp::TrimTrailing),
            t!("palette.trim_trailing").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Case(CaseOp::Upper),
            t!("palette.case_upper").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Case(CaseOp::Lower),
            t!("palette.case_lower").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Case(CaseOp::Title),
            t!("palette.case_title").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Case(CaseOp::Camel),
            t!("palette.case_camel").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Case(CaseOp::Pascal),
            t!("palette.case_pascal").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Case(CaseOp::Snake),
            t!("palette.case_snake").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Case(CaseOp::ScreamingSnake),
            t!("palette.case_screaming").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Case(CaseOp::Kebab),
            t!("palette.case_kebab").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::CheckForUpdate,
            t!("menu.help_check_updates").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Changelog,
            t!("menu.help_changelog").to_string(),
            None,
            true,
        ),
        entry(
            PaletteCommand::Quit,
            t!("menu.file_quit").to_string(),
            Some(sh.quit.display()),
            true,
        ),
    ];
    // Git and the terminal only once their plugin is installed.
    all.into_iter()
        .filter(|e| match e.command {
            PaletteCommand::ToggleGit => tools.git,
            PaletteCommand::ToggleTerminal | PaletteCommand::SendToTerminal => tools.terminal,
            PaletteCommand::RunSqlFile => tools.database,
            PaletteCommand::OpenRemote => tools.remote,
            PaletteCommand::RunTask => tools.tasks,
            PaletteCommand::SpellFix | PaletteCommand::SpellLanguages => tools.spelling,
            _ => true,
        })
        // As in the menus, what cannot do anything now is off.
        .map(|mut e| {
            e.enabled &= available(e.command, editor);
            e
        })
        .collect()
}

/// Whether a command can do something now (the ones that need nothing are
/// always on).
fn available(command: PaletteCommand, ed: &crate::menus::EditorState) -> bool {
    match command {
        PaletteCommand::SaveFile
        | PaletteCommand::SaveFileAs
        | PaletteCommand::CloseFile
        | PaletteCommand::RevertFile
        | PaletteCommand::GotoLine
        | PaletteCommand::ToggleBookmark => ed.has_file,
        PaletteCommand::SaveAll => ed.any_modified,
        PaletteCommand::SendToTerminal => ed.has_selection,
        PaletteCommand::CloseAllTabs => ed.has_tabs,
        PaletteCommand::SplitRight | PaletteCommand::SplitDown => ed.can_split,
        PaletteCommand::Line(_) | PaletteCommand::Case(_) | PaletteCommand::ConvertIndent(_) => {
            ed.can_edit
        }
        PaletteCommand::ReopenTab => ed.can_reopen,
        PaletteCommand::CloseOtherTabs => ed.several_tabs,
        PaletteCommand::NavBack => ed.can_back,
        PaletteCommand::NavForward => ed.can_forward,
        PaletteCommand::Complete => ed.can_complete,
        PaletteCommand::ParameterInfo => ed.can_hint,
        PaletteCommand::RenameSymbol
        | PaletteCommand::FileOutline
        | PaletteCommand::GotoTypeDefinition
        | PaletteCommand::GotoImplementation
        | PaletteCommand::OrganizeImports => ed.has_server,
        PaletteCommand::LintNow => ed.can_check,
        PaletteCommand::LintFix => ed.can_check && ed.has_problems,
        PaletteCommand::LintNext | PaletteCommand::LintPrev => ed.has_problems,
        PaletteCommand::ToggleFold => ed.fold.here,
        PaletteCommand::FoldAll => ed.fold.any,
        PaletteCommand::UnfoldAll => ed.fold.folded,
        _ => true,
    }
}

/// The lowercase base letter of `c`: "É" and "é" both give "e", so a query
/// typed without accents finds a label that has them, and the other way round.
pub(crate) fn fold(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' | 'ĉ' | 'ċ' => 'c',
        'ď' | 'đ' => 'd',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
        'ĺ' | 'ļ' | 'ľ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'œ' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ß' => 's',
        'ţ' | 'ť' => 't',
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'ý' | 'ÿ' | 'ŷ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        other => other,
    }
}

/// Lowercase letters with their accents removed: "Préférences" and
/// "preferences" read the same.
pub fn folded(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(fold)
        .collect()
}

/// Wraps an index into `0..len` (moving past either end wraps around).
pub fn step(selected: usize, delta: i32, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    (selected as i64 + delta as i64).rem_euclid(len as i64) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_that_cannot_do_anything_yet_is_off_in_the_palette_as_in_the_menus() {
        let tools = crate::plugins::Tools::default();
        let state_of = |ed: &crate::menus::EditorState, command| {
            entries(&Config::default(), true, true, tools, ed)
                .into_iter()
                .find(|e| e.command == command)
                .map(|e| e.enabled)
        };
        let fresh = crate::menus::EditorState::default();
        for command in [
            PaletteCommand::ReopenTab,
            PaletteCommand::NavBack,
            PaletteCommand::NavForward,
            PaletteCommand::Complete,
            PaletteCommand::LintNext,
            PaletteCommand::ToggleFold,
            PaletteCommand::FoldAll,
            PaletteCommand::UnfoldAll,
            PaletteCommand::SaveFile,
            PaletteCommand::SaveFileAs,
            PaletteCommand::SaveAll,
            PaletteCommand::CloseFile,
            PaletteCommand::CloseAllTabs,
            PaletteCommand::GotoLine,
            PaletteCommand::ToggleBookmark,
            PaletteCommand::SplitRight,
        ] {
            assert_eq!(state_of(&fresh, command), Some(false), "{command:?}");
        }
        assert_eq!(state_of(&fresh, PaletteCommand::NewFile), Some(true));
        let woken = crate::menus::EditorState {
            can_reopen: true,
            can_complete: true,
            ..fresh
        };
        assert_eq!(state_of(&woken, PaletteCommand::ReopenTab), Some(true));
        let with_file = crate::menus::EditorState {
            has_file: true,
            can_split: true,
            any_modified: true,
            ..fresh
        };
        for command in [
            PaletteCommand::SaveFile,
            PaletteCommand::CloseFile,
            PaletteCommand::GotoLine,
            PaletteCommand::SplitRight,
            PaletteCommand::SaveAll,
        ] {
            assert_eq!(state_of(&with_file, command), Some(true), "{command:?}");
        }
        assert_eq!(state_of(&woken, PaletteCommand::Complete), Some(true));
    }

    #[test]
    fn accents_are_folded() {
        assert_eq!(folded("Préférences"), "preferences");
        assert_eq!(folded("Écrire"), "ecrire");
    }

    #[test]
    fn selection_wraps_around() {
        assert_eq!(step(0, -1, 7), 6);
        assert_eq!(step(6, 1, 7), 0);
        assert_eq!(step(2, 1, 7), 3);
        assert_eq!(step(0, 1, 0), 0);
    }

    #[test]
    fn an_action_of_a_plugin_is_listed_only_once_it_is_installed() {
        use PaletteCommand::*;
        let of_plugins = [
            ToggleGit,
            ToggleTerminal,
            SendToTerminal,
            RunSqlFile,
            OpenRemote,
            RunTask,
            SpellFix,
            SpellLanguages,
        ];
        let listed = |tools| -> Vec<PaletteCommand> {
            entries(&Config::default(), true, true, tools, &Default::default())
                .iter()
                .map(|e| e.command)
                .collect()
        };
        let (none, all) = (
            listed(Default::default()),
            listed(crate::plugins::Tools::ALL),
        );
        for command in of_plugins {
            assert!(!none.contains(&command), "{command:?}");
            assert!(all.contains(&command), "{command:?}");
        }
        assert_eq!(all.len(), none.len() + of_plugins.len());
        // Each plugin brings its own only.
        let database = crate::plugins::Tools {
            database: true,
            ..Default::default()
        };
        assert_eq!(listed(database).len(), none.len() + 1);
    }

    #[test]
    fn every_command_maps_to_a_message() {
        let all = crate::plugins::Tools::ALL;
        for entry in entries(&Config::default(), true, true, all, &Default::default()) {
            let _ = entry.command.message();
        }
    }

    #[test]
    fn the_real_list_has_every_command_once() {
        let all = crate::plugins::Tools::ALL;
        let list = entries(&Config::default(), true, true, all, &Default::default());
        for (i, a) in list.iter().enumerate() {
            assert!(
                list[i + 1..].iter().all(|b| b.command != a.command),
                "{:?} is listed twice",
                a.command
            );
        }
        // Everything the menus offer is reachable from here.
        assert!(list.len() >= 18);
    }
}
