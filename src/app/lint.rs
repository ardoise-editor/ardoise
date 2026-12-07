//! Lint in the app: when the linters run, what they found, the card that
//! opens on a problem and the fixes.

use super::*;
use crate::lint::{self, Diagnostic, Fix};
use ardoise_plugin::lint::{FixParams, FixResult, LintParams, LintResult};
use ardoise_plugin::protocol::methods;

/// How long a linter may take to answer.
const LINT_WAIT: std::time::Duration = std::time::Duration::from_secs(120);
use iced::widget::{column, mouse_area};

/// What a run is for: the file, and the text it read (the content's id and
/// revision).
pub type Key = (PathBuf, u64, u64);

/// What a run found: the problems, what failed, and the tools that were
/// left out (they read the disk and the file has unsaved changes).
pub type Outcome = (Vec<Diagnostic>, Vec<String>, Vec<String>, Vec<String>);

/// How many of the problems are errors.
fn found_errors(diagnostics: &[Diagnostic]) -> usize {
    diagnostics
        .iter()
        .filter(|d| d.severity == lint::Severity::Error)
        .count()
}

/// How long the text must rest before it is looked at again.
const QUIET: std::time::Duration = std::time::Duration::from_millis(600);

/// The card stays this long when the pointer leaves, to let it reach it.
const GRACE: std::time::Duration = std::time::Duration::from_millis(350);

#[derive(Default)]
pub struct LintState {
    /// The file the problems are of.
    pub file: Option<PathBuf>,
    pub diagnostics: Vec<Diagnostic>,
    /// The text they were found in.
    key: Option<Key>,
    /// What the last run was started on.
    launched: Option<Key>,
    generation: u64,
    /// The tools that failed in the last run.
    pub failed: Vec<String>,
    /// Those that ran (language server included).
    pub ran: Vec<String>,
    /// Look again at once (after a save, or when asked).
    pub force: bool,
    /// The problem whose card is open, and where it goes.
    pub hover: Option<(usize, iced::Point)>,
    card_hovered: bool,
    /// Problems whose fixes were asked of the language server.
    fetched: HashSet<usize>,
    close_token: u64,
    /// Fix this file once it is the one in the editor.
    fix_after_open: Option<PathBuf>,
}

/// The problems of the files the diffs show (as on the disk), each with
/// when the file was written when it was looked at.
#[derive(Default)]
pub struct DiffLint {
    found: HashMap<
        PathBuf,
        (
            Option<std::time::SystemTime>,
            std::sync::Arc<Vec<crate::diff_view::Problem>>,
        ),
    >,
    /// Those being looked at now.
    running: HashSet<PathBuf>,
}

fn ext_of(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

impl ArdoiseApp {
    /// The text the problems are about: a real file, as it is now.
    /// A file kept on disk is in front: it can be checked.
    pub(super) fn lint_can_check(&self) -> bool {
        // Something has to look at it: a linter, or its language server.
        self.lint_key().is_some_and(|(path, ..)| {
            !self.linters_for(&path).is_empty() || self.has_language_server()
        })
    }

    fn lint_key(&self) -> Option<Key> {
        let path = self
            .current_file
            .clone()
            .filter(|p| !is_virtual(p) && !is_untitled(p))?;
        Some((
            path,
            self.editor.content.id(),
            self.editor.content.revision(),
        ))
    }

    /// The plugins whose linter looks at this file.
    fn linters_for(&self, path: &Path) -> Vec<String> {
        let ext = ext_of(path);
        self.plugins
            .installed
            .iter()
            .filter(|p| {
                p.manifest
                    .contributes
                    .linter
                    .as_ref()
                    .is_some_and(|l| l.covers(&ext))
            })
            .map(|p| p.id().to_string())
            .collect()
    }

    /// Whether anything can look at a file: a linter of a plugin, or a
    /// language server.
    pub(super) fn lint_on_for(&self, path: &Path) -> bool {
        !self.linters_for(path).is_empty()
            || lint::server_ready(&ext_of(path))
            || self.plugins.published.contains_key(path)
    }

    fn clear_lint(&mut self) {
        if self.lint.file.is_some() || !self.lint.diagnostics.is_empty() {
            let fix_after_open = self.lint.fix_after_open.take();
            self.lint = LintState {
                generation: self.lint.generation + 1,
                fix_after_open,
                ..LintState::default()
            };
        }
    }

    /// Starts a run when one is due: at once for a file just opened, a
    /// moment after the last key typed, after a save.
    pub(super) fn lint_tick(&mut self) -> Task<Message> {
        if let Some(path) = self.lint.fix_after_open.clone() {
            if self.current_file.as_ref() == Some(&path) {
                self.lint.fix_after_open = None;
                return self.start_fix_all();
            }
        }
        let Some(key) = self
            .lint_key()
            .filter(|k| self.config.lint_enabled && self.lint_on_for(&k.0))
        else {
            self.clear_lint();
            return Task::none();
        };
        let trigger = self.config.lint_trigger;
        let opened = self.lint.file.as_ref() != Some(&key.0);
        if !opened && self.lint.launched.as_ref() == Some(&key) && !self.lint.force {
            return Task::none();
        }
        let due = self.lint.force
            || if opened {
                self.config.lint_on_open
            } else {
                trigger == lint::Trigger::OnType && self.last_edit.elapsed() >= QUIET
            };
        if !due {
            return Task::none();
        }
        if opened {
            // Its own programs wait for a yes (the system's run meanwhile).
            if let Some(root) = crate::trust::untrusted_root(&key.0) {
                if matches!(self.overlay, ActiveOverlay::None)
                    && self.trust_asked.insert(root.clone())
                {
                    self.overlay = ActiveOverlay::ConfirmTrust(root);
                }
            }
            self.lint.diagnostics.clear();
            self.lint.key = None;
            self.lint.hover = None;
            self.lint.file = Some(key.0.clone());
        }
        self.launch_lint(key)
    }

    fn launch_lint(&mut self, key: Key) -> Task<Message> {
        self.lint.force = false;
        self.lint.launched = Some(key.clone());
        self.lint.generation += 1;
        let generation = self.lint.generation;
        let ext = ext_of(&key.0);
        let mut linters: Vec<(String, String)> = Vec::new();
        for id in self.linters_for(&key.0) {
            if self.plugin_ensure(&id) {
                let name = self.plugins.get(&id).map_or(id.clone(), |p| p.name());
                linters.push((id, name));
            }
        }
        let server = lint::server_ready(&ext);
        let params = LintParams {
            path: key.0.clone(),
            text: crate::editor::buffer_text(&self.editor.content),
            dirty: self.is_dirty,
            trusted: crate::trust::is_trusted(&key.0),
        };
        Task::perform(run_linters(linters, server, ext, params), move |outcome| {
            Message::LintDone(generation, key.clone(), outcome)
        })
    }

    /// The linters of a file that can run now (their plugins started).
    fn ready_linters(&mut self, path: &Path) -> Vec<(String, String)> {
        let mut linters = Vec::new();
        for id in self.linters_for(path) {
            if self.plugin_ensure(&id) {
                let name = self.plugins.get(&id).map_or(id.clone(), |p| p.name());
                linters.push((id, name));
            }
        }
        linters
    }

    /// The files the diffs on screen show on their right side as they are on
    /// the disk now: the diff tab in front, and the diff of a plugin's panel.
    fn diff_files_shown(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();
        if let Some(tab) = self
            .current_file
            .as_ref()
            .and_then(|p| self.diff_tabs.get(p))
        {
            files.extend(tab_file_now(tab));
        }
        files.extend(
            self.plugins
                .diffs
                .values()
                .filter_map(|d| d.node.file.clone()),
        );
        files
    }

    /// Looks at the files the diffs show (once per state of the file on the
    /// disk), and gives each diff the problems of its file.
    pub(super) fn diff_lint_tick(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        if self.config.lint_enabled {
            for path in self.diff_files_shown() {
                if !self.lint_on_for(&path) || self.diff_lint.running.contains(&path) {
                    continue;
                }
                let stamp = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
                if self
                    .diff_lint
                    .found
                    .get(&path)
                    .is_some_and(|(s, _)| *s == stamp)
                {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                self.diff_lint.running.insert(path.clone());
                let linters = self.ready_linters(&path);
                let ext = ext_of(&path);
                let params = LintParams {
                    trusted: crate::trust::is_trusted(&path),
                    path: path.clone(),
                    text,
                    dirty: false,
                };
                // Open with unsaved changes: its language server keeps the
                // text being edited (it is not told the disk's).
                let server = lint::server_ready(&ext) && !self.dirty_files().contains(&path);
                tasks.push(Task::perform(
                    run_linters(linters, server, ext, params),
                    move |outcome| Message::DiffLintDone(path.clone(), stamp, outcome.0),
                ));
            }
        }
        self.give_diff_problems();
        Task::batch(tasks)
    }

    /// What the linters found in a file a diff shows.
    pub(super) fn diff_lint_done(
        &mut self,
        path: PathBuf,
        stamp: Option<std::time::SystemTime>,
        found: Vec<Diagnostic>,
    ) {
        self.diff_lint.running.remove(&path);
        let mut shown: Vec<&Diagnostic> = found
            .iter()
            .filter(|d| self.config.lint_level.shows(d.severity))
            .collect();
        // The worst first: a line's number takes its color.
        shown.sort_by_key(|d| std::cmp::Reverse(d.severity));
        let problems = shown
            .into_iter()
            .map(|d| crate::diff_view::Problem {
                line: d.line,
                col: d.col,
                end_col: (d.end_line == d.line).then_some(d.end_col),
                color: lint::color(&self.config, d.severity),
                message: match &d.code {
                    Some(code) => format!("{} ({}): {}", d.source, code, d.message),
                    None => format!("{}: {}", d.source, d.message),
                },
            })
            .collect();
        self.diff_lint
            .found
            .insert(path, (stamp, std::sync::Arc::new(problems)));
        self.give_diff_problems();
    }

    /// Each diff on screen gets the problems of the file its right side is.
    fn give_diff_problems(&mut self) {
        let on = self.config.lint_enabled;
        let found = &self.diff_lint.found;
        let of = |file: Option<PathBuf>| {
            file.filter(|_| on)
                .and_then(|f| found.get(&f).map(|(_, p)| p.clone()))
                .unwrap_or_default()
        };
        if let Some(tab) = self
            .current_file
            .as_ref()
            .and_then(|p| self.diff_tabs.get_mut(p))
        {
            let problems = of(tab_file_now(tab));
            if tab.viewer.problems != problems {
                tab.viewer.problems = problems;
            }
        }
        for d in self.plugins.diffs.values_mut() {
            let problems = of(d.node.file.clone());
            if d.viewer.problems != problems {
                d.viewer.problems = problems;
            }
        }
    }
}

/// The file a diff tab shows on its right side as on the disk now: that of
/// its entry in view, when it is put against the working tree.
fn tab_file_now(tab: &super::DiffTabState) -> Option<PathBuf> {
    let index = tab.viewer.index?;
    let entry = tab.viewer.entries.get(index)?;
    let now = matches!(
        entry.source,
        crate::diff::Source::Unstaged | crate::diff::Source::Tree(_)
    );
    let (_, _, files) = tab.owner.as_ref()?;
    files.get(index).cloned().flatten().filter(|_| now)
}

/// Runs the linters of a file and its language server on a text.
async fn run_linters(
    linters: Vec<(String, String)>,
    server: bool,
    ext: String,
    params: LintParams,
) -> Outcome {
    let (mut found, mut failed, mut skipped, mut ran) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // Without a linter for it, the language server alone.
    let mut lsp = linters.is_empty();
    for (id, name) in &linters {
        let answer = crate::plugins::host::request(id, methods::LINT_RUN, &params, LINT_WAIT)
            .await
            .and_then(|v| serde_json::from_value::<LintResult>(v).map_err(|e| e.to_string()));
        match answer {
            Ok(r) => {
                found.extend(r.diagnostics.into_iter().map(Diagnostic::from));
                failed.extend(r.failed);
                skipped.extend(r.skipped);
                ran.extend(r.ran);
                lsp |= r.language_server;
            }
            Err(e) => failed.push(format!("{name}: {e}")),
        }
    }
    if lsp && server {
        ran.push(t!("lint.language_server").to_string());
        match crate::lsp::diagnostics(&ext, &params.path, &params.text).await {
            Ok(mut list) => found.append(&mut list),
            Err(e) => failed.push(format!("{ext}: {e}")),
        }
    }
    found.sort_by_key(|d| (d.line, d.col));
    (found, failed, skipped, ran)
}

impl ArdoiseApp {
    pub(super) fn lint_done(&mut self, generation: u64, key: Key, outcome: Outcome) {
        if generation != self.lint.generation || self.lint_key().map(|k| k.0) != Some(key.0.clone())
        {
            return;
        }
        let (mut found, failed, skipped, ran) = outcome;
        // What the tools left out keeps showing until they run again.
        // Their fixes were made for an older text: only the marks stay.
        found.extend(
            self.lint
                .diagnostics
                .iter()
                .filter(|d| skipped.contains(&d.source))
                .cloned()
                .map(|mut d| {
                    d.fixes.clear();
                    d.raw = None;
                    d
                }),
        );
        // What the plugins said about this file too (the output of a task),
        // unless a tool already says it on that line.
        if let Some(file) = &self.lint.file {
            let published = self.plugins.published_for(file);
            for p in &published {
                if !found
                    .iter()
                    .any(|d| d.line == p.line && d.severity == p.severity)
                {
                    found.push(p.clone());
                }
            }
        }
        found.sort_by_key(|d| (d.line, d.col));
        self.lint.diagnostics = found;
        self.lint.key = Some(key);
        // A tool that fails is told once, not at every run.
        if !failed.is_empty() && failed != self.lint.failed {
            self.set_status(format!("{}: {}", t!("lint.failed"), failed[0]), true);
        }
        self.lint.ran = ran;
        // The tree and the tabs show which files have errors.
        let errors = found_errors(&self.lint.diagnostics);
        if let Some(path) = &self.lint.file {
            self.file_marks.set_errors(path, errors);
        }
        self.lint.failed = failed;
        self.lint.fetched.clear();
        self.lint.hover = None;
    }

    /// Moves the problems below an edit that added or removed lines, so that
    /// they keep to their text until the next look.
    pub(super) fn shift_problems(&mut self, top: usize, delta: isize) {
        if self.lint.diagnostics.is_empty() || self.lint.file != self.current_file {
            return;
        }
        let removed = delta.unsigned_abs();
        let moved = |line: usize| line.saturating_add_signed(delta);
        self.lint
            .diagnostics
            .retain(|d| delta >= 0 || d.line <= top || d.line > top + removed);
        for d in &mut self.lint.diagnostics {
            if d.line > top {
                d.line = moved(d.line);
            }
            if d.end_line > top {
                d.end_line = moved(d.end_line);
            }
        }
        self.lint.hover = None;
    }

    /// Whether the problems were found in the text as it is now.
    fn lint_fresh(&self) -> bool {
        self.lint.key.is_some() && self.lint.key == self.lint_key()
    }

    /// The problems to show, by their number.
    pub(super) fn visible_problems(&self) -> Vec<usize> {
        self.lint
            .diagnostics
            .iter()
            .enumerate()
            .filter(|(_, d)| self.config.lint_level.shows(d.severity))
            .map(|(i, _)| i)
            .collect()
    }

    /// The problems as the editor draws them.
    pub(super) fn problem_paint(&self, dark: bool) -> Option<crate::code_editor::DiagPaint> {
        let spelling = self.spell_marks(dark);
        if !self.config.lint_enabled
            || !self.config.lint_highlight
            || self.lint.diagnostics.is_empty()
            || self.lint.file != self.current_file
        {
            return (!spelling.is_empty())
                .then_some(crate::code_editor::DiagPaint { marks: spelling });
        }
        use lint::Marking;
        let mut marks: Vec<crate::code_editor::DiagMark> = self
            .visible_problems()
            .into_iter()
            .map(|i| {
                let d = &self.lint.diagnostics[i];
                let marking = lint::marking(&self.config, d.severity);
                crate::code_editor::DiagMark {
                    id: i,
                    line: d.line,
                    col: d.col,
                    end_line: d.end_line,
                    end_col: d.end_col,
                    color: lint::color(&self.config, d.severity),
                    minimap: true,
                    wavy: matches!(marking, Marking::Wavy | Marking::WavyHighlight),
                    straight: marking == Marking::Straight,
                    wash: match marking {
                        Marking::Highlight => Some(0.28),
                        Marking::WavyHighlight => Some(0.13),
                        _ => None,
                    },
                }
            })
            .collect();
        marks.extend(spelling);
        Some(crate::code_editor::DiagPaint { marks })
    }

    /// What the status bar says: how many problems the file has, once it was
    /// looked at.
    pub(super) fn problem_counts(&self) -> Option<lint::Counts> {
        if !self.config.lint_enabled || self.lint.key.is_none() || self.lint.ran.is_empty() {
            return None;
        }
        Some(lint::counts_of(
            self.visible_problems()
                .into_iter()
                .map(|i| &self.lint.diagnostics[i]),
        ))
    }

    /// Said in the status bar when the language is on but no tool could
    /// look at the file.
    pub(super) fn lint_hint(&self) -> Option<String> {
        (self.config.lint_enabled
            && self.lint.key.is_some()
            && self.lint.file == self.current_file
            && self.lint.ran.is_empty()
            && self.lint.failed.is_empty())
        .then(|| t!("lint.no_tool").to_string())
    }

    pub(super) fn lint_hover(&mut self, over: Option<(usize, iced::Point)>) -> Task<Message> {
        self.lint.close_token += 1;
        let Some((id, at)) = over else {
            return self.close_card_later();
        };
        if id >= self.lint.diagnostics.len() {
            return Task::none();
        }
        self.lint.hover = Some((id, at));
        // The fixes of a language server come when its card opens.
        let d = &self.lint.diagnostics[id];
        let key = self.lint_key();
        if d.fixes.is_empty()
            && d.raw.is_some()
            && self.lint.fetched.insert(id)
            && self.lint_fresh()
        {
            if let Some(key) = key {
                let (d, text, ext) = (
                    d.clone(),
                    crate::editor::buffer_text(&self.editor.content),
                    ext_of(&key.0),
                );
                let path = key.0.clone();
                return Task::perform(
                    async move { crate::lsp::code_actions(&ext, &path, &text, &d).await },
                    move |r| Message::LintFixesLoaded(key.clone(), id, r),
                );
            }
        }
        Task::none()
    }

    fn close_card_later(&mut self) -> Task<Message> {
        let token = self.lint.close_token;
        Task::perform(
            async move {
                tokio::time::sleep(GRACE).await;
                token
            },
            Message::LintCloseCheck,
        )
    }

    pub(super) fn lint_card_hovered(&mut self, over: bool) -> Task<Message> {
        self.lint.card_hovered = over;
        self.lint.close_token += 1;
        if over {
            Task::none()
        } else {
            self.close_card_later()
        }
    }

    pub(super) fn lint_close_check(&mut self, token: u64) {
        if token == self.lint.close_token && !self.lint.card_hovered {
            self.lint.hover = None;
        }
    }

    pub(super) fn lint_fixes_loaded(
        &mut self,
        key: Key,
        id: usize,
        result: Result<Vec<Fix>, String>,
    ) {
        if self.lint.key.as_ref() != Some(&key) {
            return;
        }
        if let (Ok(fixes), Some(d)) = (result, self.lint.diagnostics.get_mut(id)) {
            d.fixes = fixes;
        }
    }

    /// Puts one fix of a problem in the text.
    pub(super) fn lint_apply(&mut self, id: usize, fix: usize) -> Task<Message> {
        self.lint.hover = None;
        if !self.lint_fresh() {
            self.lint.force = true;
            self.set_status(t!("lint.stale"), true);
            return Task::none();
        }
        let Some(fix) = self
            .lint
            .diagnostics
            .get(id)
            .and_then(|d| d.fixes.get(fix))
            .cloned()
        else {
            return Task::none();
        };
        let old = crate::editor::buffer_text(&self.editor.content);
        let (new, _) = lint::apply(&old, &[&fix]);
        let (line, col) = self.editor.content.cursor_position();
        self.lint.force = true;
        self.apply_text_edit(new, line, col, None)
    }

    /// Looks again at the file at once.
    pub(super) fn lint_now(&mut self) -> Task<Message> {
        self.lint.force = true;
        self.lint.launched = None;
        if self.lint_key().is_none() {
            return Task::none();
        }
        self.lint.file = None;
        self.lint_tick()
    }

    /// Fixes every problem the tools and the language server can fix.
    pub(super) fn start_fix_all(&mut self) -> Task<Message> {
        self.start_fix(None)
    }

    /// Fixes the problems of one source (a linter, the language server) and
    /// leaves the others alone.
    pub(super) fn start_fix_source(&mut self, source: String) -> Task<Message> {
        self.start_fix(Some(source))
    }

    /// Fixes the problems the settings say (the errors, to begin with): the
    /// linters first, each on what the one before left, then the language
    /// server.
    fn start_fix(&mut self, source: Option<String>) -> Task<Message> {
        self.lint.hover = None;
        let Some(key) = self
            .lint_key()
            .filter(|k| self.config.lint_enabled && self.lint_on_for(&k.0))
        else {
            return Task::none();
        };
        let ext = ext_of(&key.0);
        let linters: Vec<String> = self
            .linters_for(&key.0)
            .into_iter()
            .filter(|id| self.plugin_ensure(id))
            .collect();
        let server = lint::server_ready(&ext);
        let mut params = FixParams {
            path: key.0.clone(),
            text: crate::editor::buffer_text(&self.editor.content),
            dirty: self.is_dirty,
            trusted: crate::trust::is_trusted(&key.0),
            level: self.config.lint_fix_level.into(),
            source,
        };
        let level = self.config.lint_fix_level;
        self.set_status(t!("lint.fixing"), false);
        Task::perform(
            async move {
                let mut lsp = linters.is_empty();
                for id in &linters {
                    let answer =
                        crate::plugins::host::request(id, methods::LINT_FIX, &params, LINT_WAIT)
                            .await
                            .and_then(|v| {
                                serde_json::from_value::<FixResult>(v).map_err(|e| e.to_string())
                            });
                    if let Ok(r) = answer {
                        if let Some(text) = r.text {
                            params.text = text;
                        }
                        lsp |= r.language_server;
                    }
                }
                if lsp && server {
                    params.text = lint::lsp_fix(
                        &ext,
                        &params.path,
                        params.text,
                        level,
                        params.source.as_deref(),
                    )
                    .await;
                }
                params.text
            },
            move |fixed| Message::LintFixedAll(key.clone(), fixed),
        )
    }

    pub(super) fn lint_fixed_all(&mut self, key: Key, fixed: String) -> Task<Message> {
        if self.lint_key().as_ref() != Some(&key) {
            self.set_status(t!("lint.stale"), true);
            return Task::none();
        }
        let old = crate::editor::buffer_text(&self.editor.content);
        if fixed == old {
            self.set_status(t!("lint.nothing_to_fix"), false);
            return Task::none();
        }
        let (line, col) = self.editor.content.cursor_position();
        self.lint.force = true;
        let task = self.apply_text_edit(fixed, line, col, None);
        self.set_status(t!("lint.fixed"), false);
        task
    }

    /// Fixes a file of the list: it is opened first if it is not the one in
    /// the editor.
    pub(super) fn lint_fix_file(&mut self, path: PathBuf) -> Task<Message> {
        if self.current_file.as_ref() == Some(&path) {
            return self.start_fix_all();
        }
        self.lint.fix_after_open = Some(path.clone());
        self.activate(path)
    }

    /// The cursor goes to the next problem (or the previous one).
    pub(super) fn lint_next(&mut self, forward: bool) {
        let shown = self.visible_problems();
        if shown.is_empty() {
            return;
        }
        let at = self.editor.content.cursor_position();
        let places: Vec<(usize, usize)> = shown
            .iter()
            .map(|i| {
                (
                    self.lint.diagnostics[*i].line,
                    self.lint.diagnostics[*i].col,
                )
            })
            .collect();
        let target = if forward {
            places.iter().find(|p| **p > at).or(places.first())
        } else {
            places.iter().rev().find(|p| **p < at).or(places.last())
        };
        if let Some(&(line, col)) = target {
            self.editor.content.select_bytes(line, col, 0);
        }
    }

    /// Fixes known before a save, when the settings ask for it.
    pub(super) fn fix_before_save(&mut self) {
        if !self.config.lint_enabled || !self.config.lint_fix_on_save || !self.lint_fresh() {
            return;
        }
        let old = crate::editor::buffer_text(&self.editor.content);
        let fixes = lint::fixes_at(&self.lint.diagnostics, self.config.lint_fix_level);
        let (new, applied) = lint::apply(&old, &fixes);
        if applied > 0 {
            let (line, col) = self.editor.content.cursor_position();
            let _ = self.apply_text_edit(new, line, col, None);
        }
    }

    /// The card of the problem under the pointer, and where it goes.
    pub(super) fn lint_card(&self, dark: bool) -> Option<(iced::Point, Element<'_, Message>)> {
        let (id, at) = self.lint.hover?;
        let d = self.lint.diagnostics.get(id)?;
        let p = se_theme::palette(dark);
        let link = move || {
            (se_theme::GhostButton {
                dark,
                active: false,
            })
            .style()
        };
        let mut card = column![row![
            text("●")
                .size(11)
                .color(lint::color(&self.config, d.severity)),
            text(d.message.clone())
                .size(13)
                .shaping(iced::widget::text::Shaping::Advanced),
        ]
        .spacing(8)]
        .spacing(6);
        let origin = match &d.code {
            Some(code) => format!("{}: {code}", d.source),
            None => d.source.clone(),
        };
        card = card.push(text(origin).size(11.5).color(p.muted));
        for (i, fix) in d.fixes.iter().take(3).enumerate() {
            card = card.push(
                button(
                    text(fix.title.clone())
                        .size(12.5)
                        .color(p.accent)
                        .shaping(iced::widget::text::Shaping::Advanced),
                )
                .padding([3, 6])
                .on_press(Message::LintApply(id, i))
                .style(link()),
            );
        }
        // Fixing them all is for the problems of the same source as this one.
        if self
            .lint
            .diagnostics
            .iter()
            .any(|o| o.source == d.source && (!o.fixes.is_empty() || o.raw.is_some()))
        {
            card = card.push(
                button(
                    text(t!("lint.fix_source", name = d.source.as_str()).to_string())
                        .size(12.5)
                        .color(p.accent),
                )
                .padding([3, 6])
                .on_press(Message::LintFixSource(d.source.clone()))
                .style(link()),
            );
        }
        let x = at.x.min(self.config.window_width - 560.0).max(4.0);
        Some((
            iced::Point::new(x, at.y),
            mouse_area(
                container(card)
                    .padding(10)
                    .max_width(540)
                    .style(se_theme::card(dark)),
            )
            .on_enter(Message::LintCardHover(true))
            .on_exit(Message::LintCardHover(false))
            .into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lint::{Edit, Severity};

    pub fn fix(line: usize, col: usize, end_col: usize, text: &str) -> Fix {
        Fix {
            title: "Fix".into(),
            safe: true,
            edits: vec![Edit {
                line,
                col,
                end_line: line,
                end_col,
                text: text.into(),
            }],
        }
    }

    pub fn problem(line: usize, col: usize, end_col: usize, severity: Severity) -> Diagnostic {
        Diagnostic {
            line,
            col,
            end_line: line,
            end_col,
            severity,
            message: "m".into(),
            code: Some("rule".into()),
            source: "Test".into(),
            fixes: Vec::new(),
            raw: None,
        }
    }

    fn open_json(app: &mut ArdoiseApp, text: &str) -> PathBuf {
        let path = PathBuf::from("/s/data.json");
        let _ = app.update(Message::TabRead(Ok(Loaded {
            path: path.clone(),
            text: text.into(),
            format: TextFormat::default(),
            stamp: None,
        })));
        path
    }

    /// A plugin whose linter looks at JSON (it is not started: its answers
    /// are given by hand).
    pub fn with_json_linter(app: &mut ArdoiseApp) {
        let manifest = ardoise_plugin::manifest::Manifest::parse(
            r#"{"id": "test.linter", "name": "Test", "version": "1.0.0", "api": 1,
                "command": ["bin/none"], "contributes": {"linter": {"extensions": ["json"]}}}"#,
        )
        .unwrap();
        app.plugins.installed.push(crate::plugins::Installed {
            manifest,
            dir: PathBuf::from("/nowhere"),
            origin: Default::default(),
        });
    }

    fn blank() -> ArdoiseApp {
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        with_json_linter(&mut app);
        app
    }

    #[test]
    fn a_file_opened_is_looked_at_and_the_answer_is_shown_if_still_current() {
        let mut app = blank();
        let path = open_json(&mut app, "{\"a\": }\n");
        // `update` started a run for the file.
        let key = app.lint.launched.clone().expect("a run");
        assert_eq!(key.0, path);
        let generation = app.lint.generation;
        let mut with_fix = problem(0, 6, 7, Severity::Error);
        with_fix.fixes.push(fix(0, 6, 6, "1"));
        app.lint_done(
            generation,
            key.clone(),
            (
                vec![with_fix, problem(0, 0, 1, Severity::Warning)],
                vec![],
                vec![],
                vec!["Test".to_string()],
            ),
        );
        assert_eq!(app.lint.diagnostics.len(), 2);
        let paint = app.problem_paint(true).expect("something to draw");
        assert_eq!(paint.marks.len(), 2);
        let counts = app.problem_counts().unwrap();
        assert_eq!((counts.errors, counts.warnings), (1, 1));
        // An answer of an older run is dropped.
        app.lint_done(
            generation - 1,
            key.clone(),
            (vec![], vec![], vec![], vec!["Test".to_string()]),
        );
        assert_eq!(app.lint.diagnostics.len(), 2);
        // The level hides what is below it.
        app.config.lint_level = lint::Level::Errors;
        assert_eq!(app.problem_paint(true).unwrap().marks.len(), 1);
        app.config.lint_highlight = false;
        assert!(app.problem_paint(true).is_none());
        // The fix goes into the text, as one step that can be undone.
        app.config.lint_highlight = true;
        // Sorted by position: the warning is first, the error with its fix second.
        let before = app.lint.generation;
        let _ = app.update(Message::LintApply(1, 0));
        assert_eq!(
            crate::editor::buffer_text(&app.editor.content),
            "{\"a\": 1}\n"
        );
        assert!(app.lint.generation > before, "it is looked at again");
        let _ = app.update(Message::Undo);
        assert_eq!(
            crate::editor::buffer_text(&app.editor.content),
            "{\"a\": }\n"
        );
    }

    #[test]
    fn nothing_is_looked_at_without_a_linter_or_a_language_server() {
        let mut app = ArdoiseApp::blank(Config::default());
        app.start_untitled();
        open_json(&mut app, "{\"a\": }\n");
        assert!(app.lint.launched.is_none() && app.problem_counts().is_none());
        // A linter for it is installed: it is looked at.
        with_json_linter(&mut app);
        let _ = app.update(Message::LintNow);
        assert!(app.lint.launched.is_some(), "looked at at once");
        // A file of a language no linter knows is never looked at.
        let text = PathBuf::from("/s/notes.txt");
        let _ = app.update(Message::TabRead(Ok(Loaded {
            path: text,
            text: "x\n".into(),
            format: TextFormat::default(),
            stamp: None,
        })));
        assert!(app.lint.file.is_none());
    }

    #[test]
    fn fixing_from_a_card_leaves_the_other_sources_alone() {
        let mut app = blank();
        open_json(&mut app, "ab ,cd ;ef\n");
        let key = app.lint.launched.clone().unwrap();
        let mut one = problem(0, 2, 3, Severity::Error);
        one.source = "ESLint".into();
        one.fixes.push(fix(0, 2, 3, ""));
        let mut two = problem(0, 6, 7, Severity::Error);
        two.source = "TypeScript".into();
        two.fixes.push(fix(0, 6, 7, ""));
        app.lint_done(
            app.lint.generation,
            key,
            (vec![one, two], vec![], vec![], vec!["Test".to_string()]),
        );
        // The card of an ESLint problem offers to fix ESLint's.
        let _ = app.update(Message::LintHover(Some((0, iced::Point::ORIGIN))));
        assert!(app.lint_card(true).is_some());
        // What the task would apply: the fixes of that source alone.
        let _ = app.update(Message::LintFixSource("ESLint".into()));
        let ours: Vec<&Fix> = app
            .lint
            .diagnostics
            .iter()
            .filter(|d| d.source == "ESLint")
            .filter_map(|d| d.fixes.first())
            .collect();
        assert_eq!(lint::apply("ab ,cd ;ef\n", &ours).0, "ab,cd ;ef\n");
    }

    #[test]
    fn each_severity_is_marked_the_way_it_was_chosen() {
        let mut app = blank();
        open_json(&mut app, "aaaa\nbbbb\n");
        let key = app.lint.launched.clone().unwrap();
        app.lint_done(
            app.lint.generation,
            key,
            (
                vec![
                    problem(0, 0, 2, Severity::Error),
                    problem(1, 0, 2, Severity::Warning),
                ],
                vec![],
                vec![],
                vec!["Test".to_string()],
            ),
        );
        let _ = app.update(Message::Lint(lint::Setting::Marking(
            Severity::Error,
            lint::Marking::Highlight,
        )));
        let _ = app.update(Message::Lint(lint::Setting::Marking(
            Severity::Warning,
            lint::Marking::Straight,
        )));
        let _ = app.update(Message::Lint(lint::Setting::Color(
            Severity::Warning,
            "#0000ff".into(),
        )));
        let marks = app.problem_paint(true).unwrap().marks;
        let (error, warning) = (&marks[0], &marks[1]);
        assert!(error.wash.is_some() && !error.wavy && !error.straight);
        assert!(warning.straight && warning.wash.is_none() && !warning.wavy);
        assert_eq!(warning.color, iced::Color::from_rgb8(0, 0, 255));
    }

    #[test]
    fn a_file_with_errors_is_marked_for_the_tree_and_the_tabs() {
        let mut app = blank();
        let path = open_json(&mut app, "{\"a\": }\n");
        let key = app.lint.launched.clone().unwrap();
        let generation = app.lint.generation;
        app.lint_done(
            generation,
            key.clone(),
            (
                vec![
                    problem(0, 6, 7, Severity::Error),
                    problem(0, 0, 1, Severity::Warning),
                ],
                vec![],
                vec![],
                vec!["Test".to_string()],
            ),
        );
        assert!(app.file_marks.has_errors(&path, false));
        assert!(app.file_marks.has_errors(Path::new("/s"), true));
        // Warnings alone are no errors.
        app.lint_done(
            generation,
            key,
            (
                vec![problem(0, 0, 1, Severity::Warning)],
                vec![],
                vec![],
                vec!["Test".to_string()],
            ),
        );
        assert!(!app.file_marks.has_errors(&path, false));
        // What the Git plugin says comes in as well.
        app.file_marks.set_git(vec![(
            path.clone(),
            crate::diff::FileState::Modified,
            false,
        )]);
        assert_eq!(
            app.file_marks.git(&path, false),
            Some(crate::diff::FileState::Modified)
        );
    }

    #[test]
    fn a_fix_is_refused_once_the_text_has_moved_on() {
        let mut app = blank();
        open_json(&mut app, "{\"a\": }\n");
        let key = app.lint.launched.clone().unwrap();
        let mut d = problem(0, 6, 7, Severity::Error);
        d.fixes.push(fix(0, 6, 6, "1"));
        app.lint_done(
            app.lint.generation,
            key,
            (vec![d], vec![], vec![], vec!["Test".to_string()]),
        );
        let _ = app.update(Message::EditorAction(text_editor::Action::Edit(
            text_editor::Edit::Insert('x'),
        )));
        let before = crate::editor::buffer_text(&app.editor.content);
        app.status_is_error = false;
        let _ = app.update(Message::LintApply(0, 0));
        assert_eq!(crate::editor::buffer_text(&app.editor.content), before);
        assert!(app.status_is_error);
    }

    #[test]
    fn the_settings_decide_when_it_runs() {
        let mut app = blank();
        app.config.lint_trigger = lint::Trigger::Manual;
        app.config.lint_on_open = false;
        let path = open_json(&mut app, "[1]\n");
        assert!(app.lint.launched.is_none(), "manual: nothing by itself");
        let _ = app.update(Message::LintNow);
        assert_eq!(app.lint.launched.as_ref().map(|k| &k.0), Some(&path));
        // A first look when a file is opened is its own choice.
        app.config.lint_on_open = true;
        let other = PathBuf::from("/s/other.json");
        let _ = app.update(Message::TabRead(Ok(Loaded {
            path: other.clone(),
            text: "[2]\n".into(),
            format: TextFormat::default(),
            stamp: None,
        })));
        assert_eq!(app.lint.launched.as_ref().map(|k| &k.0), Some(&other));
        // Off: nothing is kept.
        app.config.lint_enabled = false;
        let _ = app.update(Message::AutoSave);
        assert!(app.lint.file.is_none() && app.problem_counts().is_none());
        // On type: not before the text has rested.
        app.config.lint_enabled = true;
        app.config.lint_trigger = lint::Trigger::OnType;
        let _ = app.update(Message::AutoSave);
        let first = app.lint.generation;
        let _ = app.update(Message::EditorAction(text_editor::Action::Edit(
            text_editor::Edit::Insert(' '),
        )));
        let _ = app.update(Message::AutoSave);
        assert_eq!(app.lint.generation, first, "still typing");
        app.last_edit = std::time::Instant::now() - std::time::Duration::from_secs(2);
        let _ = app.update(Message::AutoSave);
        assert_eq!(app.lint.generation, first + 1);
    }

    #[test]
    fn problems_below_an_edit_move_with_their_lines() {
        let mut app = blank();
        open_json(&mut app, "a\nb\nc\nd\n");
        let key = app.lint.launched.clone().unwrap();
        app.lint_done(
            app.lint.generation,
            key,
            (
                vec![
                    problem(0, 0, 1, Severity::Error),
                    problem(2, 0, 1, Severity::Error),
                    problem(3, 0, 1, Severity::Error),
                ],
                vec![],
                vec![],
                vec!["Test".to_string()],
            ),
        );
        // A line added under the first one.
        app.shift_problems(0, 1);
        let lines: Vec<usize> = app.lint.diagnostics.iter().map(|d| d.line).collect();
        assert_eq!(lines, vec![0, 3, 4]);
        // Two lines removed under the first: the rest moves up, and what
        // was on the removed lines goes.
        app.shift_problems(0, -2);
        let lines: Vec<usize> = app.lint.diagnostics.iter().map(|d| d.line).collect();
        assert_eq!(lines, vec![0, 1, 2]);
        app.shift_problems(0, -1);
        let lines: Vec<usize> = app.lint.diagnostics.iter().map(|d| d.line).collect();
        assert_eq!(lines, vec![0, 1], "the one on the removed line is gone");
    }

    #[test]
    fn the_cursor_goes_from_problem_to_problem() {
        let mut app = blank();
        open_json(&mut app, "aaaa\nbbbb\ncccc\n");
        let key = app.lint.launched.clone().unwrap();
        app.lint_done(
            app.lint.generation,
            key,
            (
                vec![
                    problem(0, 1, 2, Severity::Error),
                    problem(2, 2, 3, Severity::Error),
                ],
                vec![],
                vec![],
                vec!["Test".to_string()],
            ),
        );
        let _ = app.update(Message::LintNext(true));
        assert_eq!(app.editor.content.cursor_position(), (0, 1));
        let _ = app.update(Message::LintNext(true));
        assert_eq!(app.editor.content.cursor_position(), (2, 2));
        let _ = app.update(Message::LintNext(true));
        assert_eq!(app.editor.content.cursor_position(), (0, 1), "round again");
        let _ = app.update(Message::LintNext(false));
        assert_eq!(app.editor.content.cursor_position(), (2, 2));
    }

    #[test]
    fn the_card_follows_the_pointer_and_waits_for_it_to_come() {
        let mut app = blank();
        open_json(&mut app, "aaaa\n");
        let key = app.lint.launched.clone().unwrap();
        app.lint_done(
            app.lint.generation,
            key,
            (
                vec![problem(0, 1, 2, Severity::Error)],
                vec![],
                vec![],
                vec!["Test".to_string()],
            ),
        );
        let _ = app.update(Message::LintHover(Some((0, iced::Point::new(10.0, 20.0)))));
        assert!(app.lint_card(true).is_some());
        // The pointer leaves: the card stays until the check says so...
        let _ = app.update(Message::LintHover(None));
        let token = app.lint.close_token;
        // ...unless the pointer is on it.
        let _ = app.update(Message::LintCardHover(true));
        app.lint_close_check(token);
        assert!(app.lint.hover.is_some());
        let _ = app.update(Message::LintCardHover(false));
        app.lint_close_check(app.lint.close_token);
        assert!(app.lint.hover.is_none());
    }

    #[test]
    fn fixes_before_saving_are_those_known_when_it_is_asked_for() {
        let mut app = blank();
        open_json(&mut app, "{\"a\": }\n");
        let key = app.lint.launched.clone().unwrap();
        let mut d = problem(0, 6, 7, Severity::Error);
        d.fixes.push(fix(0, 6, 6, "1"));
        app.lint_done(
            app.lint.generation,
            key,
            (vec![d], vec![], vec![], vec!["Test".to_string()]),
        );
        app.fix_before_save();
        assert_eq!(
            crate::editor::buffer_text(&app.editor.content),
            "{\"a\": }\n",
            "off"
        );
        app.config.lint_fix_on_save = true;
        app.fix_before_save();
        assert_eq!(
            crate::editor::buffer_text(&app.editor.content),
            "{\"a\": 1}\n"
        );
    }
}

#[cfg(test)]
mod stale_fix_tests {
    use super::*;
    use crate::lint::{Fix, Severity};

    #[test]
    fn the_fixes_of_a_kept_problem_do_not_survive_a_new_look() {
        let mut app = ArdoiseApp::blank(crate::config::Config::default());
        app.start_untitled();
        tests::with_json_linter(&mut app);
        let path = std::env::temp_dir().join("se-lint-stale.json");
        std::fs::write(&path, "{}\n").unwrap();
        let _ = app.update(Message::TabRead(Ok(Loaded {
            path,
            text: "{}\n".into(),
            format: TextFormat::default(),
            stamp: None,
        })));
        let key = app.lint_key().unwrap();
        app.lint.generation += 1;
        let mut d = tests::problem(0, 0, 1, Severity::Error);
        d.source = "kept".into();
        d.fixes.push(Fix {
            title: "Fix".into(),
            safe: true,
            edits: vec![],
        });
        app.lint.diagnostics = vec![d];
        let g = app.lint.generation;
        app.lint_done(g, key, (vec![], vec![], vec!["kept".into()], vec![]));
        assert_eq!(app.lint.diagnostics.len(), 1);
        assert!(app.lint.diagnostics[0].fixes.is_empty());
    }

    #[test]
    fn a_diff_against_the_file_now_shows_the_problems_found_in_it() {
        let mut app = ArdoiseApp::blank(Config::default());
        let file = PathBuf::from("/repo/a.ts");
        let tab_path = PathBuf::from("diff://1/Changes");
        let entry = |source| crate::diff_view::Entry {
            source,
            change: crate::diff::Change {
                path: "a.ts".into(),
                from: None,
            },
            staged: false,
        };
        let mut viewer = crate::diff_view::Viewer::default();
        viewer.entries = vec![
            entry(crate::diff::Source::Unstaged),
            entry(crate::diff::Source::Commit("HEAD".into())),
        ];
        viewer.index = Some(0);
        app.diff_tabs.insert(
            tab_path.clone(),
            DiffTabState {
                viewer,
                owner: Some((
                    "ardoise.git".into(),
                    "diff".into(),
                    vec![Some(file.clone()), Some(file.clone())],
                )),
            },
        );
        app.current_file = Some(tab_path.clone());
        assert_eq!(app.diff_files_shown(), std::slice::from_ref(&file));
        app.diff_lint_done(
            file.clone(),
            None,
            vec![
                crate::app::lint::tests::problem(0, 0, 3, Severity::Warning),
                crate::app::lint::tests::problem(0, 4, 5, Severity::Error),
            ],
        );
        let problems = app.diff_tabs[&tab_path].viewer.problems.clone();
        assert_eq!(problems.len(), 2);
        // The worst first, as the number of its line is colored after it.
        assert_eq!(problems[0].col, 4);
        assert_eq!(problems[0].message, "Test (rule): m");
        // A commit's own diff: its right side is not the file now.
        app.diff_tabs.get_mut(&tab_path).unwrap().viewer.index = Some(1);
        assert!(app.diff_files_shown().is_empty());
        app.give_diff_problems();
        assert!(app.diff_tabs[&tab_path].viewer.problems.is_empty());
    }

    #[test]
    fn an_old_position_in_the_middle_of_a_letter_does_not_cut_it() {
        assert_eq!(crate::lint::offset_of("é\n", 0, 1), 0);
    }
}
