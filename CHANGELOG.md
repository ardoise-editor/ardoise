# Changelog

## [2.27.1] - 2026-12-16

### Fixed
- The button of a plugin with a menu (Up, Down…) is now one piece: its arrow is in the same block, as high as the button and centred, no longer a small separate button.
- The marks of a state in the lists of the plugins are colored: `●` green, `‖` amber, `⬤` red.


## [2.27.0] - 2026-12-15

### Added
- A plugin hears when one of its tabs comes in front: the API plugin lights, in its list, the request of the tab shown.

## [2.26.0] - 2026-12-15

### Added
- Plugins can draw red and violet pills and notes, write the option chosen in a choice in a color, put a pill at the right of a tree row, show a column of a table in a fixed-width font and hide the margin of numbers of a table.
- The API plugin (1.6.0) uses them: the method of each request in color (DELETE red, PATCH violet), tables for the headers and cookies of an answer, the `{{variables}}` offered in the address and the body.

### Fixed
- The text fields of the plugins showed a scrollbar even when they were empty or not full: it now shows only when the text does not fit.
- The keys of a JSON (or YAML) object are colored apart from their values.

## [2.25.1] - 2026-12-14

### Changed

- Updated the libraries Ardoise is built with.

## [2.25.0] - 2026-12-11

### Added
- Updating from the app now works for the macOS app installed with Homebrew (or from the .zip): it replaces `Ardoise.app` and updates the plugins with it, with no need for `brew upgrade`.

## [2.24.1] - 2026-12-11

### Fixed
- Updating Ardoise now waits for the plugins updated with it before restarting: the restart cut their download, and they stayed at their old version.

## [2.24.0] - 2026-12-11

### Added
- Plugins: an editor of a panel can be a field of one line (plugin SDK 0.25): Enter sends it, a hint shows while it is empty, and its completions open under it, over what follows (the WHERE of a table of the Database plugin, which completes its columns).
- Plugins: a row of a tree, a tab and an editor of a plugin can be drawn on a color, faint, and the rows under that row with it (plugin SDK 0.25): everything of a data source of the Database plugin that has a color is drawn on it, as JetBrains does.

### Fixed
- Plugins: the titles of the columns of a grid are centered in their line, no longer stuck to its top.
- Plugins: a right click in the cells picked in a grid keeps them picked, for its menu: it picked the one cell clicked.
- Plugins: Ctrl+Enter in the editor of a panel (the SQL console) runs, and no longer also starts a new line.
- Plugins: what is drawn by line over the editor of a panel (the statement framed in the SQL console, the word an error is about, the completions) follows its text when it scrolls: after Format, the frame stood over other lines.
- A right-click menu keeps the arrow of the pointer as it opens: the pointer took the shape of a text until it moved.

## [2.23.0] - 2026-12-10

### Added
- Plugins: Cmd/Ctrl+Enter in the editor of a panel presses the button of that panel that names it (Run, in the SQL console of the Database plugin). The other keys stay the editor's.
- Plugins: in a window, a note just before the footer stays above it, in sight however far the form is scrolled (the result of a connection test). A note that tells of a success is green, with a check.
- Plugins: the editors of a panel have a right-click menu (cut, copy, paste, select all; copy and select all in one that is only read).
- Plugins: an editor of a panel that completes asks what may come as a name is typed (`SEL`, the start of a table), as the editor of files does, unless completing as one types is off; the list stands over the text, under the line of the cursor, and no longer takes the height of the editor.
- Plugins: in a grid, Tab in a cell being edited keeps what was typed and opens the next cell (Shift+Tab the one before), from the last column to the next row. A row added by a button of the panel is brought into sight, its first cell open, and the keyboard goes to the grid.

### Fixed
- Plugins: a file dialog of a plugin that offers some kinds of files opens: the portal of the desktop refused its filter, which had no name (the Import and Restore of the Database plugin).
- Plugins: the bar that scrolls a list of a panel stands beside its lines, not over them: the buttons at the end of a line stay whole.
- Plugins: a tab of a window is as wide as its label, which is no longer cut onto two lines.
- Plugins: the menu of a button opens under it, also in a window of a plugin, where it opened above and on its left, over the button; two buttons named alike, one per line (the usual types of the table designer), each open their own menu, not both at once.
- Plugins: a button of a panel with a text for a label shows its tooltip (the keys of Run in the SQL console, what `Σ` does): only a picto showed one.
- Plugins: a column of a grid can leave out of the menu of its cells what is not for them (plugin SDK 0.24): the date picker of the Database plugin is no longer offered on a column of texts.
- Plugins: Ctrl+A (and the other keys a text field takes) in a field of a panel no longer selects the grid of the panel too, once it was clicked.
- Plugins: the bar that scrolls the rows of a grid stands at its right edge, not after its last column; the rows are striped up to it. Ctrl+A in a grid selects it all without going to its last row.
- Plugins: an accented capital on the first line of a scrolling list (the É of "État") keeps its accent: the edge of the list cut it off.
- Plugins: the numbers of the rows of a grid go on from a page to the next (501, 502… on the second page of 500) when the plugin says how many come before; they started again at 1 (plugin SDK 0.24).
- Plugins: a dialog with a choice, a box or a button in its body has the width of a form, as one with fields: the dialogs of a plugin no longer change width from one to the next.
- Plugins: a tab of a plugin in front when the editor closed comes back in front, shown: an empty editor stood in its place until a tab was clicked.
- Plugins: a window with tabs keeps its size from one tab to the other (the table designer, the health of the Database plugin): it moved, and its tabs with it, under the mouse.
- Plugins: the right-click menu of a cell of a grid draws the lines between groups, the pictos and what deletes in red, as the menus of the trees do: a line was an empty item.

## [2.22.0] - 2026-12-08

### Added
- Plugins (SDK 0.23): a text field of a panel can take files. Drop them on it, from a file manager or from the projects, or paste them, a screenshot too (AI plugin).
- Plugins: such a field can be made higher by its top edge, and complete after a character (`/`, `@`). Panels can show pictures.

### Fixed
- Completions in the fields of plugins: the arrows, Enter, Tab and Escape go to the list while it is open, and a letter with an accent before the cursor no longer shifts what is put in.

## [2.21.1] - 2026-12-08

### Added
- Fields in the panels of plugins: a right-click menu, with cut, copy, paste and select all.

## [2.21.0] - 2026-12-07

### Added
- Diffs in the panel of a plugin: the “+” of a line pointed at, a click on its number or “Comment on this line” in its right-click menu comment it, and what is said of a line shows as a mark on its number, read when pointed at (GitHub and GitLab plugins).
- Plugins (SDK 0.22) can open a web page in the browser, and take comments on the lines of a diff.

### Fixed
- “Settings of the plugin”, in the menu of a plugin's panel (Git, GitHub, GitLab), opens the Preferences on the page of the plugin: nothing happened.
- Diffs: in a narrow panel, the buttons of the toolbar (side by side, one column, blanks, context, open) can still be clicked; the path of the file gives way.
- Diffs in the panels of plugins: the one of a panel no longer goes away when another plugin shows its own, and the choice of side by side or one column is kept from one diff to the next.
- Security: `serde_json` 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).

## [2.20.0] - 2026-12-03

### Added
- Diffs (Git, in a tab or in a panel, and Local History) show the problems the linters find in the file as it is now, on its side: the text underlined in the color of the problem, the number of the line in that color, the message when the number is pointed at. They follow the Lint settings (off, the levels shown).
- Right-click menus: the commands of a plugin that brings several go in its own submenu (Git › Compare with a branch…, History…, Annotate…).
- Plugins (SDK 0.21) can put badges, an active state and menus on buttons, boxes and status letters in trees, menus on the rows of a list, a width on a choice, splits that can be dragged, and diffs of the index with arrows to stage a block. The Git plugin 1.6 uses them for its new panel: toolbar, Changes, Log with its colored lanes, Branches, Stash, the diff in the panel, the tools in a dialog, the interactive rebase drawn, and Git on folders and on the whole project (compare with a branch, the changes, the history).

### Fixed
- Diffs: the lines that did not change keep the colors of the language (only the lines with a changed word had them).
- Plugin dialogs: the frame of a button shows on their raised card.

## [2.19.0] - 2026-12-03

### Added
- Plugins can show a diff in a panel, drawn like the editor's own, with an arrow to put each block back (plugin SDK 0.20). Local History uses it: the diff since the revision picked shows beside the list, and “Compare with now” is gone.
- Spelling: right-click on a misspelled word offers “Spelling: suggestions…” (the shortcut still works).

### Changed
- Preferences: what the editor says while the window is open (an install done, an error) shows in its footer, not behind it.

## [2.18.1] - 2026-12-02

### Fixed
- Preferences › Formatting: the card of the open file folds in two in a narrow window instead of squeezing its text.
- Preferences: the list of pages scrolls when the window is too short to show them all.

## [2.18.0] - 2026-12-02

### Added
- Preferences: nothing changes until Apply. A coral dot marks the settings changed and the pages that have some; the footer counts them and has Cancel, Apply and Close (the cross and Esc close like Close). Reset at the top of each page puts that page's defaults in the draft.
- A small “?” by each page, block and setting, with what it does and its default, in English and French.
- Formatting settings: a list of the installed formatters and, for the one chosen, its settings (115 in all: Prettier, Biome, Black, Ruff, rustfmt, shfmt, clang-format, StyLua, Taplo, xmllint, gofmt), used where a project has no configuration of its own.
- Formatting is a table: language, formatter, state (installed, not installed, manual…) and the action that fits (Install, Uninstall, How to install).
- Lint has three parts: General, Colors and Linters. Linters is a list of languages with, for the one chosen, Automatic or Manual and its tools (the Lint plugin 1.1).
- Settings panels of plugins can wait for Apply too (plugin SDK 0.19); the Terminal and Lint plugins do.
- Editor settings: interface zoom, line height, ligatures, cursor shape and blink, auto-save delay, what to do when a file changes on disk, confirmation on quit, number of recent files, size limit for big files, formatting on save per language, and “format only the selection”.
- Language servers: a Settings tab lists the installed servers; for each one, whether it is used, its program, its arguments and its own settings (rust-analyzer, TypeScript, Pyright, gopls, clangd).
- Preferences › Export… and Import…: the preferences go to a file and come back into the draft, to be applied.
- A project can carry its own settings in `.ardoise/project.json`: indentation (`indent_style`, `indent_size`), the formatter of each language (`formatters`) and, for the Lint plugin, `lint` (languages on or off and their tools). Your choice for the project, then `.editorconfig`, come first.
- Plugins: Git (sign commits, prune on fetch, auto-stash on pull), GitHub and GitLab (certificate authority and proxy for a server of a company), API (default timeout, redirects, TLS check, headers), Local History (maximum size, folders left out), Lint (arguments and a configuration file per tool), AI (model and arguments), Tasks, Remote Files, Docker and Database (timeouts and limits).

### Changed
- The Preferences window opens larger, with the window minus 12 px around it.
- The Reset buttons of each block and the Terminal's own are gone: one Reset per page.

## [2.17.1] - 2026-12-02

### Added
- `ardoise <folder>` opens the folder as a project, instead of failing with “not an ordinary file”.

## [2.17.0] - 2026-12-01

### Added
- Panels on all four sides: left, right, top and bottom. Each has a menu to move it (its button follows) or stop showing it, and a “−” to minimize it. View › Panel lists them all, ticked when shown.
- Preferences › Formatting: the formatter of each language, among all those Ardoise can use (Prettier, Biome, dprint, Black, Ruff, rustfmt, gofmt, shfmt, clang-format, StyLua, Taplo, ktlint, xmllint, the language server or none), installed from there when it can be.
- The formatter is the one chosen for the project, else the one the project is set up for, else your choice; the page says which and why. The project’s program comes before the machine’s and the one Ardoise installed.
- A missing formatter is never silently replaced: the message offers to install it or to choose another.
- Prettier settings for projects without a configuration: quotes, semicolons, trailing commas, line width.

### Changed
- Under the tabs, only the path of the folder is left: whole, smaller, in italics, in a lower bar.
- The “Dark” and “Light” buttons leave the menu bar; the theme is set in the preferences or the palette.
- The crosses and dashes of the panels are now one “−”. In Projects, “Collapse all” has its own icon: the former “−” did not minimize the panel.
- Search results and problems take their place like the other panels: one at a time.
- The macOS build is published again (2.16.0 had none).

### Fixed
- “The language server stopped”: after a folder is approved, the check waits for the servers to restart; a server that goes while it is asked is started again once, and the message now says why it stops.
- The `PATH` kept from one start to the next no longer repeats its folders at each launch.

## [2.16.0] - 2026-12-01

### Added
- For the Terminal plugin (version 1.2.0): a search field that takes the keyboard, with Shift+Enter and Escape; double and triple clicks; a right-click menu and shortcuts; selections longer than the screen; links to the web and to files under the pointer; the middle button on Linux; its own font, picked in a list of the fixed-width fonts, and text size.
- “Send to Terminal” puts the text selected in the editor on the command line of the terminal.

### Fixed
- A terminal that opens or is chosen takes the keyboard, and what is typed there no longer reaches the file; Escape, Shift twice and Alt stay with it.
- Each terminal gets the size of the panel, the touchpad scrolls it, a selection stays on its text, and Ctrl+Backspace takes a word back.

## [2.15.1] - 2026-12-01

### Fixed
- Under Wayland, text can be pasted again: since 2.15.0, no text could be pasted into the editor with GNOME.
- The `.deb` requires `ca-certificates`, which updates and plugin downloads need.

## [2.15.0] - 2026-12-01

### Added
- Cut, copy and paste files and folders in the file tree (menu, or Ctrl+X, Ctrl+C and Ctrl+V after a click in the tree); files copied in a file manager can be pasted too.
- Files and folders can be dragged from the file manager onto the window. Under Wayland, dropped on the tree they are copied into the folder under the pointer after a question, elsewhere they are opened; on macOS and X11 they go to the folder picked in the tree.
- Under Wayland, files copied or cut in the tree can be pasted in the file manager.
- Ctrl+Backspace and Ctrl+Delete (Option on macOS) delete a word.
- In the file tree, Delete removes the line picked, after a question, and F2 renames it.
- With no file open, “Add a file” offers the same kinds as File › New.
- In the menus of folders, New is a submenu: a file, a folder, or a file of a kind.
- “Open in”: the file manager, the default application, and the terminal, GitHub or GitLab when their plugin is installed.
- A closed tab can be reopened from the menu of the tabs.
- The `.editorconfig` files of a project are followed: indentation, trailing blanks, final line break, and, for new files, line endings and encoding.
- The menu bar opens at the keyboard (Alt alone, or F10) and is used with the arrows, Enter and Escape; Tab goes from field to field in the windows over the editor and in the search card (not on macOS for the menus, which are in the system bar).
- In the Markdown preview, links to the web open in the browser, links to files open them, and pictures are shown (files, and `https` addresses, which are then downloaded).
- Dockerfiles are recognized: colors, and commenting lines.

### Changed
- File › New in the project is a submenu with the same choices as New: a file without an extension, or of a kind.
- “Hide what Git ignores” is only there with the Git plugin (in the menus and the preferences), and nothing is hidden without it.
- The menu of the empty room under the open files has the same New submenu as the File menu.
- Right-click menus are grouped, and the lines between groups can now be seen, in the menu bar too.
- In the file tree, a double click opens or closes a folder (a single click on its arrow still does).
- Errors, and the offer to install a language server, show in a banner at the top of the editor, with a cross to close it.
- Go to line is a small card like the search one.
- The name and folder shown over the editor can be selected and copied.
- Home goes to the first character of the line that is not a blank, then to the start of the line.
- In Python, the line after `return`, `raise`, `pass`, `break` or `continue` goes back one level.
- The secondary text and the line numbers have more contrast.
- All the libraries are up to date; building from source now needs Rust 1.92.

### Fixed
- The search card has a cross to close it.
- The ribbon of a bookmark no longer runs over the line number.
- A scratch file opens in a tab of its own, instead of showing in the place of the file in front; closing the tab keeps the file.
- A language server that is not installed is no longer taken as there: renaming, going to a type or an implementation, organizing imports, listing the names of a file and checking the code are off until it is; one just installed counts at once.
- The errors of the language servers are translated.
- Without a file open, the search and Go to line no longer open out of sight.
- When the trash can’t take a file or a folder, deleting it for good is asked again instead of done.
- Search everywhere lists the actions of a plugin (running SQL, opening a remote folder, running a task, spelling) only once it is installed.
- Find in files: the code of the preview no longer runs over the list of results, and the lines between the parts can be seen.
- A large file opens without freezing the window: only the lines that show are laid out.
- In a small window, the side panels narrow to leave room to the editor, the status bar stays on one line, and the labels of the Preferences stay visible.
- The folders of the tree are read again in the background after a change, and “Copy the path” and “Open in” no longer wait for Git.
- In a new Makefile, Tab writes a tab.
- Sizes are written with a comma in French, a message left in English is translated, and the French texts use one apostrophe.

### Security
- The library that verifies the signatures of updates and plugins no longer has the flaw RUSTSEC-2026-0620.

## [2.14.0] - 2026-11-30

### Added
- Copy the path (file tree and tabs) is a submenu of what can be copied, each with its value: the absolute path, the name, the path from the project or the repository root, and the GitHub or GitLab address.
- File › New in the project…: a file made in an open project and opened at once. With several projects, the card lists them, the one of the file in front picked; the name may start with folders (`src/utils.py`).

## [2.13.0] - 2026-11-30

### Added
- CamelHumps, as in JetBrains editors: a double click, and the moves and selections by word at the keyboard, can stop at the changes of case and at `_`. Two settings in Preferences › Editor, both off by default.

## [2.12.0] - 2026-11-30

### Added
- File › New is a submenu: a file without an extension (Ctrl+N), or of a kind (Text, Markdown, JSON, Python, Rust…), with its coloring and its extension offered when saving.
- With no file open, a card offers to add a file, open one or add a folder to the project.

### Changed
- No “Untitled 1” file is created any more, at startup or when the last tab is closed.
- The completion settings of TypeScript / JavaScript, Rust and Python show only once their language server is installed.

### Fixed
- A word or a line selected by a double or a triple click can be cut and copied from the menus.

## [2.11.0] - 2026-11-26

### Added
- Plugins hear when the projects change, and can ask for a folder.
- A panel of a plugin can stand at the right of the editor, resized by its left edge.
- Plugins can show Markdown, have an editor send on Enter (Shift+Enter: a new line) and give a screen a fixed height (plugin-sdk 0.17.0): the AI plugin (Claude Code) uses them.

## [2.10.0] - 2026-11-26

### Added
- Plugins can put run marks (▶) in the gutter of a file and hear the clicks (`editor/setRunMarks`, plugin-sdk 0.16.0): the Docker plugin uses them in Dockerfiles and compose files.
- Plugins can complete what is typed in a file (`editor/setCompleter`): the Docker plugin completes Dockerfiles.

## [2.9.1] - 2026-11-25

### Added
- `ardoise --help` and `ardoise --version` print and leave, without opening a window.

### Fixed
- Search for actions: the actions that edit the text (sort the lines, change the case…) were greyed out.
- The bottom panels of plugins can be made taller by dragging their top edge.
- Alt+J pressed again selects the next occurrence instead of typing "j" (any Alt+letter, outside macOS).
- Panels of plugins: typing in an editor (the SQL console), a cell or a column filter keeps the keyboard, the cursor and every letter. A cell takes the keyboard as soon as it is double-clicked.
- The spelling no longer fills the minimap with marks.

## [2.9.0] - 2026-11-25

### Security
- A new signing key for the releases and the official plugins: only its signature (`SHA256SUMS.sig3`) is accepted, by the updater, the plugin installer and `install.sh`. The releases keep the earlier signatures so that installed versions can update.

## [2.8.0] - 2026-11-25

### Added
- The Git panel can hold the panels of other plugins as tabs: with the GitHub or GitLab plugin, one Git button in the activity bar and a tab each, with or without the Git plugin. A plugin joins with `"group": "git"` on a bottom panel.

## [2.7.2] - 2026-11-24

### Added
- Tab right after the exact trigger of a snippet inserts it (no need to open the list first).

### Fixed
- The list of completions (and the snippets in it) stayed invisible when the word being typed began at the very start of a line.

## [2.7.1] - 2026-11-24

### Added
- Preferences › Snippets: a page of their own that explains how they work and how to make one; each snippet can be turned on or off, or deleted; two examples come with a fresh install.
- Right click on the empty room of the Files panel (New file, Open file, Add project, Save all, Close all) and of the Projects panel (Add project, Collapse all, Refresh, Hide/Show what Git ignores).
- Preferences › Plugins: a search box, and the plugins installed apart from the ones available.
- Tooltips on the buttons that were only a sign (close, hide the panel, recent folders, browse…).

### Changed
- The text font is chosen in a list of the fixed-width fonts installed (it was a field to type in).
- The dictionaries of the speller are listed on the Spelling page as soon as it is shown, with how to install more.
- View menu: "File language…" is at the bottom, apart.
- The tooltip of the Files panel reads "Files".

## [2.7.0] - 2026-11-24

### Added
- Preferences › Editor: the text font (family), "Remove trailing whitespace on save", "End files with a line break on save", and the encoding and the line endings of new files.
- Preferences › Editor: the lists kept until now without a screen — the snippets (write one, remove one), the trusted folders (stop trusting one), the abbreviations given to actions (remove one), the side panels (files, projects) — and Clear for the recent files, the search and replace history and the recent remote machines.
- A search box at the top of the Preferences (by label or by block, accents and capitals do not matter), and "Reset" on each block of settings that has defaults (Display, Indentation, Typing, Completion, Files, Search everywhere).

### Changed
- "Hide what Git ignores" is on the Git page (in Projects when Git is not installed); High contrast is in Appearance; the Completion block is on the Language servers page; the language of the dictionary is on the Spelling page; the Projects and Scratch files blocks have their titles.

## [2.6.2] - 2026-11-24

### Changed
- The menus and the actions of Search everywhere switch their entries off when they cannot do anything yet — Undo and Redo, Back and Forward, Complete the code, Parameter info, Reopen the closed tab, Close other tabs, the Problems (check, fix, next, previous) and the folding of the block, all or none — and on again as soon as they can. The panels of every plugin installed are listed in View › Panel (not Git and the terminal only).
- Preferences › Editor is grouped by theme (Display, Indentation, Typing, Completion, Files, Search everywhere); the settings that belong to a plugin are on its page: the Plugins tab of Search everywhere on Git, spell checking on Spelling.
- Preferences › Shortcuts is grouped by theme (Files, Edit, Multiple cursors, Code, Search and navigation, Bookmarks, View), the shortcuts of each plugin installed grouped under its name, and has a search by label or by keys (accents and capitals do not matter).
- The Language page of the Preferences is gone: the language of the interface is in Editor. The Updates page is gone too: Help › Check for updates does the same.
- "Close this split" is in View › Split (it was in View › Panel, where it was taken for the closing of a side panel), under that new name, and it is off until the editor is split.

## [2.6.1] - 2026-11-23

### Changed
- The sidebar is wider by default (360 px), so the panels of the plugins show their buttons and fields whole; a sidebar still at the old width takes it.
- Search everywhere: "Open in Results" is a picto with its tooltip, and the hints of the keys wrap, the one of the right click on its own line.

## [2.6.0] - 2026-11-23

### Changed
- Every popin has the new look: a header with a picto and a line under the title, rounded corners, a darker footer, controls with soft corners and a lighter secondary text. It covers About, Update, What's new, Preferences, Search everywhere, the confirmations, renaming, Go to line, the choices of the status bar, and the dialogs of the plugins (plugin SDK 0.14: a dialog can say its picto and its subtitle).

## [2.5.0] - 2026-11-23

### Added
- A welcome popin on the very first launch: the language, the theme, the size of the text, saving and wrapping, then the official plugins to install in one click. It shows once; everything stays in the Preferences.

## [2.4.0] - 2026-11-23

### Changed
- Every popin (About, What's new, Update, Preferences, confirmations, renaming, Go to line, the choices of the status bar, the questions of the plugins…) shares one frame: a header with its title and a cross, the body, and a footer with Cancel and the main action (red when something is lost).
- The plugins can draw a button as a picto (a [Lucide](https://lucide.dev/icons/) icon) with its tooltip, and open their windows as dialogs over the editor, with tabs, tiles, a footer, fields of a given width and an eye on the secret fields (plugin SDK 0.13: see the page for plugin authors).

## [2.3.1] - 2026-11-20

### Changed
- Edit: Find / Replace, Go to file, Find in files and Replace in files are in a Find submenu.

## [2.3.0] - 2026-11-20

### Changed
- The Preferences window can be moved by its title bar and resized by its edges and its corner.
- Menus: View has the submenus Panel and Split; Edit has the submenus Line, Problems, Bookmarks and Fold / Unfold, and the searches by file name (Go to file, Find in files, Replace in files) come from File; the Dark / Light entry of View is gone (the switch is in the title bar). The panels of the plugins (Git, Terminal) are in Panel. The macOS menu bar follows.
- The shortcuts are set in the Preferences only: Help no longer has its own copy of the list. The "Configure shortcuts…" action of the command palette opens the page of the Preferences.

## [2.2.0] - 2026-11-20

### Changed
- The settings of a plugin are a page of the Preferences, named after it, as soon as it is installed (Git, API, Local history…), as Lint has: the "Settings" button of the list of the plugins is gone.

## [2.1.0] - 2026-11-20

### Changed
- SimpleEdit is now **Ardoise** (Ardoise Editor on the website and on GitHub): the command is `ardoise`, the package and the Homebrew cask (`brew install --cask ardoise-editor/tap/ardoise`) are `ardoise`, the macOS app is `Ardoise.app`, and the project lives at github.com/ardoise-editor/ardoise.
- What the app kept moves to its new folders on the first launch (`~/.config/ardoise`, `~/.local/share/ardoise`, `~/Library/Application Support/ardoise`): settings, session, language servers, and what the plugins kept.
- The technical names follow: the official plugins are `ardoise.<name>` (the old ones are removed on the first launch: install them again from Preferences › Plugins), the tasks of a project are in `.ardoise/tasks.json` (rename `.simpleedit` in your projects), and the plugin library is `ardoise-plugin`.

## [2.0.3] - 2026-11-19

### Fixed
- Git and the terminal are in the shortcuts, the View menu and Search Everywhere only once their plugin is installed.
- A program installed through nvm, Volta or Bun (npm, to install the language server of JavaScript and TypeScript) is found when SimpleEdit is started from the desktop on Linux: the PATH of the shell is read, as on macOS, and kept for the next start (it no longer delays it on macOS).
- The question before uninstalling a plugin shows its name (it showed "{name}").

## [2.0.2] - 2026-11-19

### Added
- Uninstalling a plugin asks first, with a box to delete its data too (settings, history, connections, and its passwords in the system keychain); unticked, the data is kept for a reinstall.
- The uninstall script removes everything SimpleEdit kept: settings, session, plugins and their data, language servers, and the passwords of the plugins in the system keychain (a scratch folder you chose stays). `--keep-data` keeps them.

### Changed
- "Check for updates" updates the plugins too.
- Preferences: the Lint page is there once the Lint plugin is installed, and holds all of its settings, the linters by language included; the language is set on its own page only.

### Fixed
- A plugin panel without a glyph shows the first letter of its title instead of a blank square in the activity bar.

## [2.0.0] - 2026-11-19

### Added
- Plugins: a fresh install is a simple editor, and Preferences › Plugins installs and removes what you need. The official plugins, each in its own repository of the `simple-edit-app` organization, are signed: Git, Database (PostgreSQL, MySQL / MariaDB, SQLite), API, Lint, Spelling, Local history, Tasks, Remote files (SSH) and Terminal. Anyone can write one, in any language, and install it from a GitHub repository: see "Write a plugin" on the website.
- The tools you used before install themselves as plugins on the first launch, with their settings and data.

### Changed
- Git, the databases, the API client, the linters, spelling, the local history, the tasks, the remote files and the terminal are now plugins, run as separate programs: the editor carries only what you use.
- Releases are signed with a new key (`SHA256SUMS.sig2`); `SHA256SUMS.sig`, with the previous key, stays for the versions installed before.

## [1.27.0] - 2026-11-13

### Fixed
- Data: quitting asks first when a table grid has edits waiting for Commit or a merge tab is half settled; "Get from revision" asks before it replaces a file, and keeps the file as it was (Ctrl+Z in a diff, local history); copies of remote (SSH) files go on being sent back after a restart; a file that mixes line endings keeps the ending of the lines that were not touched (the status bar says "Mixed endings" until one is chosen); conflict resolutions, the undo of a hunk, `.gitignore`, the personal dictionary and a file brought back by the local history are written whole or not at all; renaming the open file keeps its undo history.
- Menus: a build writing in the project, the auto-save, a file rewritten by another program and the output of a task no longer close an open menu; the layers of the menus keep their place in the window so the editor keeps its focus.
- Databases: "UPDATE/DELETE without WHERE" is no longer fooled by a sub-query or a `WITH`; a CSV in Windows-1252 (Excel) or UTF-16 can be imported, with an encoding choice in the window.
- API: tokens in headers, parameters and addresses stay out of the history; the keychain is asked once the environments are written, in the background, not at each key.
- Tasks: compilers speak English to the Problems panel; closing a terminal ends what its shell started; "New window" leaves no zombie process.
- Files: UTF-16 without a byte order mark opens as text; parts of a file over 64 MiB are read in their encoding and a binary one is refused; "Compare with disk" reads the file in the encoding of the tab; names that are not UTF-8 are listed by Ctrl+P; moving to another disk copies then removes; a failed "Duplicate" removes its half copy; the bookmarks panel shows the text of the tabs; a folder made just now is watched at once; the replaced preview tab is closed for the language servers; "Run collection" during a run keeps its status; the auto-save of a batch counts its files.

### Changed
- Speed: duplicating a folder, "Replace all", rename of a symbol, a revert of the local history, the reload of the tree, the dictionary, the preview of a search, the encoding change, "Revert" and the file chosen to import run off the interface thread; Ctrl+P keeps the candidates of the query it goes on from; the tree draws only the lines in view; the settings and bookmarks are written by the tick, not at each step; no more poll of 300 ms for files sent by another window; the terminal's frames do not redo the rest of the window.

## [1.26.2] - 2026-11-12

### Fixed
- The window no longer freezes for tens of seconds when a big project is opened: on Linux the watcher of the disk walked every folder, `node_modules` and `.git/objects` included, while the window waited. Only the folders that matter are watched now, and the folders made later in turn.

## [1.26.1] - 2026-11-12

### Fixed
- The menus of the menu bar no longer close by themselves while the pointer moves down them: the check for files sent by another window, or the pointer reaching the editor between two entries, closed them, and "Check for updates" could not be reached in the Help menu.
- Git: the preview of `git clean` lists the files to remove when Git speaks another language than English.

## [1.26.0] - 2026-11-11

### Added
- Files: the project tree, the Git marks and the open file follow the disk through a file watcher instead of being polled; deleted files go to the system trash; a closed untitled tab with text can be reopened (Ctrl+Shift+T); a file deleted behind an open tab is said when the tab is shown.
- Editor: Backspace takes the auto-closed pair, a closing bracket typed on its own line steps back one indentation, the other places of the word under the cursor are marked, Ctrl+Space lists the words of the file (and the user's snippets, written in the config file) without a language server, Alt+Delete leaves a match out of "Replace all" and every line has a box for it, undo brings the other cursors back.
- Language servers: names of the file (command palette), go to type and implementations, organize imports, formatting of a selection, a valid answer to `workspace/applyEdit`.
- Terminal: the mouse reaches the programs that ask for it, cursor position and terminal queries are answered, Cmd/Ctrl+click opens `file:line`, search in the history.
- Git: sign-in dialog for pushes and pulls, clone, the reflog in the log, `git clean` with a preview, submodules and worktrees, "staged only" stash, the verification of a commit's signature.
- Databases: table designer, import, backup and restore, emptying and dropping for MySQL and SQLite; query parameters (`:name`, `?`) in the console; "Filter by this value" and hidden columns in the grid; Stop while a page loads; SQLite stops a query that runs past its time limit; confirmation of the key of an unknown SSH server.
- API: multipart bodies (also in curl and Postman), cookies kept between requests, stopping a collection run, a Network page in the Preferences (certificate authorities, client certificate, proxy).
- Tasks: the errors and warnings of the output become problems of their files.

### Changed
- The SSH tunnel of a data source no longer accepts a host it does not know without asking.
- Language servers are installed with pinned versions and without install scripts.
- The database drivers are built apart from the editor (`--no-default-features` builds the editor alone); the API client trusts the system's certificate authorities.
- Many lists and views do less work: only the lines and columns in view are built, the session is written in the background, the PostgreSQL driver asks about transactions only when needed.

## [1.25.0] - 2026-11-09

### Added
- Editor: several cursors (Alt+click, Alt+J for the next occurrence, Ctrl+Alt+Shift+J for all, Ctrl+Alt+Up/Down, Esc), block selection (Alt+Shift+drag), the bracket that matches the one at the cursor, indent guides and visible whitespace (Preferences), zoom (Ctrl+wheel, Ctrl +/-/0).
- Files: encodings (UTF-8 with BOM, UTF-16, Windows-1252, ISO-8859-1/15) detected, read again and chosen for saving; line endings and indentation chosen from the status bar, the indentation of each file detected, and converted between spaces and tabs.
- Text commands: sort, remove duplicates, reverse and join lines, trim trailing whitespace, change case (camel, snake, kebab…); typing a bracket or a quote around a selection surrounds it.
- Files too large to open whole are shown in parts, read only.
- Language servers: rename a symbol (Shift+F6), hover information, formatting by the server and "format when saving".
- Command line: `simpleedit file:line:col` opens in the window that runs (`--new-window` for another); "New window" command.
- Tasks of a project (Cargo, npm, Make, Go, `.simpleedit/tasks.json`) with their output and clickable errors (Ctrl+Alt+R); the TODO / FIXME comments in the Results panel.
- Compare the text with the clipboard, the file on disk or another file; spell checking with the system's Hunspell dictionaries (Ctrl+Alt+S to fix a word); open files over SSH.
- Databases: SQLite and MySQL / MariaDB data sources, each with its own driver; export of rows as INSERT statements, Excel or Markdown; diagram of the tables of a schema (copied as Mermaid).
- API: tests on the answer, values kept in the environment for the next requests, import of OpenAPI / Swagger, "Run all the requests" of a collection with a report.
- High contrast themes (Preferences); arrows and Enter in the small lists.

### Changed
- Find in files: the preview is an editor, Enter and a double click open the match, the folder is a field with its history.
- The driver protocol is now 19: the PostgreSQL driver is downloaded again at the first use.

## [1.24.0] - 2026-11-09

### Added
- Find in files: the folder is a field with the folders already looked in and a button to pick one, as in IntelliJ.
- Find in files: Enter opens the match picked in the list, as a double click does.

### Changed
- Find in files: the preview of a match is an editor, with the colours of the language, a right-click menu (cut, copy, paste, delete, select all), and what is typed there goes into the file.
- Find in files: a double click on a match opens the file where the word is.

### Fixed
- Find in files: the options of "Where" wrap onto a second line instead of leaving the window.

## [1.23.0] - 2026-11-09

### Added
- API requests, a light version of Postman: a new panel (the two arrows in the bar) to send requests to an API. A request has its method, address, parameters, headers, a body (JSON, text, form or file) and a sign-in (Bearer, Basic, API key); the answer shows its status, time and size, the body laid out (JSON, XML, HTML) or raw, a search, the headers and the cookies, and can be copied or saved.
- Collections and folders of requests, kept as one file each; a history of what was sent; environments with `{{variables}}` (secret values stay in the keychain of the system); Cmd/Ctrl+S keeps the request in its collection.
- cURL: a command pasted becomes a request, and a request is copied as a command. Collections and environments of Postman (v2.1) are imported and exported; what cannot be kept is said.

## [1.22.0] - 2026-11-09

### Added
- Console: several consoles in tabs; a search in the history of what ran, and a way to put an entry back in the editor; a Format button for the SQL; the word the server blamed is underlined; the SQL of a file being edited runs on the data source of the console (Actions: "Run the SQL of the file").
- Completion: after `JOIN`, the tables a foreign key links come first; after `ON`, the condition of the foreign key is proposed; the functions of the schemas are proposed too.
- Tables: select a block of cells (Shift and a click or the arrows) and copy it as TSV, CSV, `INSERT` or Markdown; a search in all the columns, and a field under each column (`> 10`, `= abc`, `~ regex`, `null`), all together with the `WHERE`; a row opens as a form (F4) with a list for booleans, enumerations and foreign keys, and a check and a layout for JSON.
- Import of a CSV or JSON file into a table, with the column each field goes to, all or none.
- Copy of a table, with or without its rows, to another data source; backup and restore of a database, a schema or a table (`pg_dump`, `pg_restore`, `psql` are looked for on the machine, also through an SSH tunnel).
- Health of a database: sizes, dead rows, last vacuum and analyze, `VACUUM` and `ANALYZE` of a table, and the indexes nobody reads.
- A data source can be marked as production: every change asked for in the console is confirmed. On any source, an `UPDATE` or a `DELETE` without `WHERE` is confirmed first.

### Changed
- The rows a row is linked to are listed in a window of their own ("Linked rows"), in two groups with their meaning, and with short conditions, instead of a long list in the menu of a cell.
- The driver protocol is now 18: the driver is downloaded again at the first use.

## [1.21.0] - 2026-11-08

### Added
- The "driver not installed" message in the tree of a data source is a link: a click opens the settings of the source, where the driver is downloaded.

## [1.20.0] - 2026-11-08

### Added
- The tables and the tree are read through a session that stays open: the connection, TLS and the SSH tunnel are paid once, not for every page.
- The DDL of a table covers partitioned tables and their partitions, unlogged tables and triggers; a view or a materialized view shows its SQL from the tree menu, and a function or a procedure shows its SQL when clicked.
- Stop asks the server to cancel the statement, so it also stops on servers before PostgreSQL 14.
- The completion knows up to 100,000 columns, those of the schemas in use first, and says when it is partial.

### Fixed
- A text with several commands (the DDL of a table with its indexes, for instance) runs again in the console; it was refused in 1.19.0.

## [1.19.0] - 2026-11-08

### Added
- The console keeps its session: a transaction begun in one run, a temporary table or a `SET` is still there in the next. An open transaction is shown, with Commit and Rollback buttons, and the rows of a query are read in that same session.
- The console runs in the database of your choice (a list next to the connection), and its result tabs stay in it.
- Explain and Explain analyze (reading statements only) in the console.
- All the rows of a table or a query, with its filter and sort, can be exported as CSV or JSON from the grid, streamed by the server.

### Changed
- The pages of a table follow its primary key (its row place without one), so a row is never on two pages or on none.

### Fixed
- Sorting on a number, a date or any column that is not text sorted it as text (10 before 2).
- Changes made in the table designer are one transaction: a failure leaves the table as it was.
- A result tab that wrote (`INSERT … RETURNING`, a plan) is no longer run again by Refresh.
- A read-only data source now refuses what could write or lift the protection, in the console and in the `WHERE` field.
- With an SSH tunnel, the tree of several databases works with a fixed local port, and `verify-full` checks the certificate against the server's name.
- A statement the server cannot prepare in an open transaction says its own error.

## [1.18.0] - 2026-11-08

### Added
- Databases, as in a JetBrains IDE: a database button opens a panel of data sources. **Only PostgreSQL is supported in this first version.** Its driver is a small separate program, downloaded and checked by signature the first time.
  - A data source: URL or host, user and password (kept in the system keychain with *Forever*), TLS from disable to verify-full, SSH tunnel, `.pgpass`, read-only, time zone, startup script, query time limit, schema and object filters, driver file.
  - The tree: databases, schemas, tables and views opened to their columns, keys and indexes, functions, sequences and types, a search box, a right click to make a table or a schema.
  - A table opens in a tab, grouped and colored by data source: pages, sort, `WHERE`, editing cell by cell (NULL, date picker, add, delete, commit in one transaction), tables without a primary key too, resizable columns, a viewer for long values and JSON, copy of a cell or a row, and the rows linked by foreign keys, both ways.
  - A console: queries run (selection, current or all), a Stop button, SQL highlighting and completion, a log of what the app runs.
  - A table designer: columns, types (with a `USING` expression), defaults, keys, constraints and indexes edited in place, schema, name, comments, and the SQL it runs in one transaction; the DDL of a table with Copy; empty and drop with a confirmation. PostgreSQL cannot move a column: new ones are added at the end.
- A data source asks for a second click before it is deleted.

## [1.17.0] - 2026-11-07

### Added
- On macOS, the menus (File, Edit, View, Help) are in the system menu bar, next to the application menu with About, Preferences and Quit.
- In the Git panel, the actions of the Branches tab can be resized by dragging their left edge; the width is remembered.
- In the View menu, Dark and Light are two entries, the current one checked.

### Changed
- In the Git panel, Remotes and Repositories moved to the Branches tab, Patches to the Commit tab; Fetch is no longer repeated in the header.
- The popins of the Git tools close with a cross, and their secondary buttons are outlined like the rest of the app.
- On macOS the window no longer has a title bar of its own.

## [1.16.1] - 2026-11-06

### Fixed
- In search everywhere, the button that sends the results to the Results panel says so.

## [1.16.0] - 2026-11-06

### Added
- Local history, as in IntelliJ IDEA: what files were, kept on this machine whatever Git knows, for 5 working days by default (Preferences > Git, Off to stop it). Show History from the editor, the tree or the list of files, for a file or a folder: revisions with a search in their content, the two files side by side with arrows to put one change back, or a compact view; Revert Selected and Later Changes, Create Patch, deleted files brought back. Labels by hand (Put Label) or by themselves at a commit.
- Git, from IntelliJ IDEA:
  - Rename a branch; compare a branch with the current one, in the log, both ways.
  - Get a file from a branch or a revision; history of a selection.
  - Commit options: Signed-off-by, skip the hooks, another author, recent messages.
  - A push dialog: the commits that leave, the remote and the branch, tags; push up to a commit. A refused push offers to rebase or merge, then pushes again.
  - Remotes: add, edit, remove.
  - Log filters, all at once: author, dates, folder or file, first parent, no merges.
  - Fixup and Squash Into from a commit; take files out of a commit, or extract them to a commit of their own; apply the changes of some files of a commit without committing.
  - Blame: ignore blanks, detect moves, hide a commit.
  - Patches: copy or save local changes and commits, apply from a file or the clipboard.
  - Merge and rebase with options (`--no-commit`, `--onto`, `--update-refs` and others).
  - Repositories: the state of every project, choose the one shown, fetch, pull or push them all.

### Changed
- Ctrl+Shift+K opens the push dialog.
- Search everywhere and Find in files have a close button.

### Fixed
- In a diff, the arrows bring a lone change back into view.
- Long lines no longer run under the buttons of the log and of the remotes.

## [1.15.1] - 2026-11-06

### Added
- Right click on the label of a project in the tabs: Close all tabs of this project. Unsaved files are asked about first, and the label of the other files can close its tabs the same way.

## [1.15.0] - 2026-11-06

### Added
- Tabs by project: each project has a color, shown as a line on its tabs and as a dot in the project tree and the list of tabs. With files of several projects open, the tabs of a project sit side by side after a label in its color. A click on the label folds or opens the group, dragging it moves the whole group, and a right click changes the project's color. A tab dropped among those of another project goes back to its own group.

### Changed
- Inside a group, tabs only show the folder when two of its files have the same name.

## [1.14.0] - 2026-11-06

### Added
- Replace in files, as in IntelliJ IDEA: Ctrl+Shift+R, or the new Replace in this folder of the project tree. With a regular expression, `$1` and `${name}` give the groups, and `\l \u \L \U \E` change the case; Preserve case keeps the case of what is replaced. Each match shows its replacement before anything is written. Replace does one match, Replace all the others after a confirmation; files open in the editor are changed there (Ctrl+Z undoes it), others on disk (Undo the replacement).
- Results panel, like IntelliJ's Find tool window: Ctrl+Enter sends the matches to it, in tabs that can be pinned, by file or by folder. Delete leaves a match out, Insert takes it back, Ctrl+X removes it, Alt+L and Alt+D replace, Ctrl+F5 searches again, Ctrl+Alt+↑/↓ go through the matches, Alt+O exports them.

### Changed
- Find in files has been redone: whole words, a search on several lines, a file mask (`*.js, !test*.js`), in or except comments and string literals, a preview of the lines around each match, a pin, recent searches (Alt+↓). It looks in the project, a folder with or without its subfolders, or the open, recent, changed or current files.
- Find in files and search everywhere now find the files Git ignores one by one, such as a `.env`, but not the folders it ignores as a whole. In Find in files, Git-ignored files can be turned off.
- Search everywhere sends its results to the Results panel.

## [1.13.0] - 2026-11-05

### Added
- Search everywhere, as in IntelliJ IDEA: Shift twice opens one field that finds classes, files and folders, symbols, actions, settings and text, by tab (All, Classes, Files, Symbols, Actions, Text, and Git when turned on in Preferences) or all at once. With nothing typed it lists the recent files. Shift twice again (or Alt+N) includes non-project items: what Git ignores, the libraries. `name:line:col` opens a file at a place, `Type.name` finds a qualified name, `/` lists the settings (turned ON/OFF in place) and the pages of the Preferences, a calculation (`2^10`, `sqrt(2)`, `0xff + 1`) is worked out and copied with Enter. Actions are found by their words in any order, by synonyms and by abbreviations of one's own (right click on an action), and Alt+Enter sets an action's shortcut. Results can be filtered by file type and opened in Find in files. Tab and Shift+Tab change tabs, Ctrl+↑/↓ go to the first and last results.
- Shortcuts for the tabs: Ctrl+Shift+N (files), Ctrl+Alt+N (classes), Ctrl+Alt+Shift+N (symbols), Ctrl+Shift+A (actions).

### Changed
- Go to file and the command palette are now the Files and Actions tabs of search everywhere.

## [1.12.0] - 2026-11-05

### Added
- Code completion from the language servers (TypeScript/JavaScript, Rust, Python, Go, C/C++, Java and the others the editor knows). The list opens while typing a name or after `.`, `::`… (Ctrl+Space to ask), holds only what the server proposes, narrowed by what was typed, in the server's order, with each item's kind, type and documentation. Enter puts the item in, Tab replaces the rest of the word; imports are added with it (one undo step), and the places of a function's arguments are filled with Tab. A list the server says is incomplete is asked again while typing, and while the server is still loading the project the list says so and is asked again once it is done. Without a language server, nothing is proposed.
- Parameter info: the signature of the call being typed, the parameter at the cursor marked, opens on `(` and `,` (Ctrl+P to ask); Alt+↑/↓ go through the overloads.
- Preferences > Editor: completion on or off, while typing or on the shortcut only, and per language: imports from other modules (TypeScript/JavaScript, Rust, Python), postfix completions and call arguments (Rust).
- Language servers start when a file of their project is opened and load it in the background; only the changed part of a file is sent to them on each keystroke.

## [1.11.0] - 2026-11-05

### Changed
- A new look: the background is IntelliJ's dark grey, the panels (files, editor, bar of the panels) touch and are split by hairlines, as in Zed, and nothing is rounded any more (buttons, fields, menus, cards, highlights).
- The tabs follow Zed: a bar a little lighter than the editor, hairlines between the tabs, and the open tab in the editor's color, joined to it.

### Removed
- The "Format code" button above the editor: it is in the Edit menu, in the right click menu of the editor, in the palette and has its shortcut.

## [1.10.0] - 2026-11-05

### Added
- Colored icons before the files' names, by kind of file (Rust, TypeScript, JSON, Docker, npm, YAML, Markdown, images…), in the tree, the open files, the tabs, the Git, scratch and bookmark panels, Go to file and Find in files; folders get a thin outline. The icons come from the Seti set of the Nerd Font and from Lucide.

### Fixed
- A project reached through a symbolic link (and any project on macOS under `/var`) is colored by Git again in the tree.

## [1.9.0] - 2026-11-05

### Added
- Projects: folders added to the sidebar (File > Add a folder, or the `+` of the Projects panel) are shown as trees, read as they are opened and followed as the disk changes. From the tree: new file, new folder, rename, duplicate, delete (a folder after a question), move by dragging onto a folder, copy the path, open a terminal there, show in the file manager, find in this folder. The arrows move in the tree and Enter opens. Fold everything, hide what Git ignores, and names to leave out (`node_modules/, *.log`) in Preferences > Editor.
- A bar on the left opens the Files or the Projects panel (one at a time) and holds the buttons of the terminal, the scratch files, the bookmarks and Git; the bar under the file list is gone.
- Tabs above the editor: they scroll with the wheel, are reordered by dragging, close with the middle button, show the kind of file, and a list (`⌄`) holds them all. Ctrl+Tab goes to the tab seen before (further while Ctrl is held), Ctrl+Shift+T opens the closed tab again. A file opened from the tree takes a preview tab (in italics), kept once it is edited or clicked twice.
- Go to file (Ctrl+Shift+N): a file of the projects found by its name. Find in files (Ctrl+Shift+F): a text in every file of the projects, or of the folder picked in the tree, with case and regular expressions.
- Files are colored by how they stand in Git in the tree and on the tabs (changed, new, in conflict, ignored), and a red dot marks the files where the lint found errors.

### Fixed
- An open menu no longer closes by itself while the pointer goes down it.

## [1.8.1] - 2026-11-04

### Fixed
- The gap between the file list and the editor was twice as wide as the others; it now is one gap, and the whole gap grabs to resize the list.

## [1.8.0] - 2026-11-04

### Added
- Lint: problems found by linters and language servers are shown in the editor, with a card on hover that gives the message, the rule and the fixes. Off to begin with: you turn it on for each language in Preferences > Lint (a language can also be turned on from the right click menu of the editor).
- Tools found by themselves, never installed: the project's own (`node_modules/.bin`, `.venv`, `vendor/bin`), then the system's; a path can be chosen for each tool. ESLint, TypeScript (language server), Ruff, flake8, pycodestyle, pylint, mypy, Clippy, go vet, golangci-lint, cppcheck, ShellCheck, Stylelint, yamllint, markdownlint, RuboCop, php, luacheck, ktlint, SwiftLint, SQLFluff, HLint, xmllint, JSON, and the language servers of Rust, Go, C/C++, Java, C#, Ruby, PHP, Kotlin, Swift, Dart, Lua, Haskell and more.
- Fixes: one problem from its card, or all the problems of the same source (ESLint, TypeScript…) in the file; "Fix the problems of the file" from the Edit menu, the palette, the right click of the editor and of a file in the list. By default only errors are fixed (warnings, or everything, in the settings); fixes can also be applied when a file is saved.
- Each severity has its own marking (wavy line, plain line, highlight, or wavy line and highlight) and its own color. Problems also show in the minimap and in the status bar (`✖ 2 ⚠ 3`, a click goes to the next one); next and previous problem in the Edit menu and the palette.
- When the lint runs: as you type, when you save or only when asked, and a first look when a file is opened (an option). The status bar says when no tool was found, and what a failing tool complained about.
- The Preferences are in the File menu.

### Fixed
- The editor no longer loses its focus and its caret when a floating card opens or closes.

## [1.7.0] - 2026-11-04

### Added
- Split editor: the editor can be split as many times as you like, side by side or one above the other, and split again inside any pane. It is in the View menu, the command palette, the right click menu of the editor, and, to show a file in a new pane, the right click menu of the file list (Open to the right, Open below). Each pane has a header with its file and a cross to close it. A click in a pane gives it the focus; the wheel scrolls it without. Panes on the same file keep their own cursor and scroll while the text follows.

## [1.6.0] - 2026-11-04

### Added
- The file list can be resized by dragging its edge (its width is remembered) and shows the full path in a tooltip. Right click, Delete, removes a file for real, with a confirmation and a check box to remove it from Git as well when it is tracked.
- Changes of a versioned file are also marked in the minimap as a band, like bookmarks. In the gutter the cursor is an arrow, and a hand over the fold chevrons, the changes and the bookmarks. The blame shows an IntelliJ-style card after a short delay, and "previous version of this line" opens the file as it was before that commit.
- Keyboard shortcuts reviewed after IntelliJ (existing custom shortcuts are kept), and Ctrl+Shift+B for the list of branches.
- Git panel: Fetch (and an automatic fetch, set in the Preferences) with a notice of new commits; Pull and Merge as split buttons whose modes (pull, pull --rebase, fast-forward only, merge, squash...) are set in the Preferences; new branches and tags are named in a pop-up; tags can be pushed and deleted on origin; undo the last commit; stash a single file; add a file to .gitignore.
- Diffs: stage or unstage a block or the selected lines, changed words highlighted inside a line, a button to ignore whitespace, a button to change the context (3, 10, 30 lines, whole file), and syntax colors.
- Log: a right click menu to create a branch or a tag here, check out, reset (soft, mixed, hard) and compare; a search by message, author, added or removed text, file or date; and an interactive rebase (reorder, reword, edit, squash, fixup, drop).
- A branch switcher in the status bar, with a filter and branch creation.
- The panels at the bottom (Git, terminal, scratch files, bookmarks) can be resized by dragging their top edge. The buttons under the file list follow the width of the list, which cannot get narrower than they need.
- A scratch file made without a name is called `scratch1`, `scratch2`...

### Fixed
- A Git error is shown in the status bar when the Git panel is closed.

## [1.5.0] - 2026-11-03

### Added
- Git panel (button with the branch icon under the file list, or its shortcut) with four tabs. **Commit**: staged and unstaged files, a commit message, Amend, Commit and Push, and the diff of the open file. **Stash**: save, apply, pop and drop. **Log**: the commit graph per branch with the files and message of a commit, copy hash, cherry-pick, revert, drop, squash and reword. **Branches**: local and remote branches and tags, to create, check out, merge, rebase, push, force push (with lease) and delete.
- Diffs open side by side by default, wrapped to the window, or unified (a button with a tooltip switches). Text can be selected by character (a double click picks a word) and copied (Ctrl+C, Ctrl+A, right click). Arrows bring a block of changes back, also for staged files. A diff can open in an editor tab, be compared with the current file, and be followed with Ctrl+Z.
- A Git submenu on a file (file list and editor right click): stage, commit this file, diff, compare with a branch, a tag or a revision, and the file's history.
- Changed lines are marked in the gutter and next to the scrollbar. A click on a bar shows a single arrow that puts the change back.
- Conflicts (rebase, merge, cherry-pick, revert): a pop-up at the top announces them with a button that settles them, and goes away by itself once they are settled or the operation is given up. Each conflicted file opens in three columns with an editable result, one-click resolution of a side, automatic resolution of the simple conflicts, undo and redo.
- Blame in the gutter, and a button to show the commit of a line in the log.
- Files are saved automatically a moment after the last edit (an option in the Preferences).

### Fixed
- Rolling back a staged rename brings the old name back; a removed line that starts with `-- ` stays in the diff; the last commit can be dropped; rewording the last commit no longer adds what is staged; the history of a file is drawn as one line.

## [1.4.0] - 2026-11-03

### Added
- Bookmarks panel: a button under the file list opens a panel with every bookmarked file and, under it, its bookmarked lines (`58: some code`). A double click opens the file, or the file at the chosen line. A file is added from the right click menu of the file list, a line from the right click menu of the editor (the cursor now goes to the line that was clicked). A right click in the panel deletes a bookmark.
- Bookmarks are shown as a yellow ribbon in the gutter and a yellow mark in the minimap.

## [1.3.0] - 2026-11-03

### Added
- Scratch files: a button under the file list opens a panel to create notes and trials outside any project: a name and an extension picked from an alphabetical list (or none). They are saved as you type, never close, stay out of the file list and last until you delete them (right click, Delete, with a confirmation). Their folder can be changed in the Preferences, and the files move along with it.

## [1.2.0] - 2026-11-02

### Added
- Integrated terminal: a `>_` button under the file list opens a terminal panel at the bottom of the window, with tabs to run several shells ("+" adds one, "×" closes one, "—" hides the panel). It starts in the project of the open file, supports colors, scrolling with the wheel, selection with the mouse, copy and paste (Ctrl+Shift+C / V, Cmd+C / V on macOS) and full-screen programs. Alt+F12 (rebindable), the View menu and the command palette toggle it.

## [1.1.0] - 2026-11-02

### Added
- A small cross beside each file in the sidebar closes its tab at once, without asking, even with unsaved changes.
- "Close other tabs" and "Close all tabs" in the File menu, the command palette and the right-click menu of a file in the sidebar (there, "others" keeps the file you clicked). One confirmation covers all the tabs that have unsaved changes.

### Fixed
- A click anywhere outside an open menu closes it, including on empty parts of the sidebar, the toolbar and the status bar.

## [1.0.1] - 2026-11-02

### Fixed
- Syntax highlighting no longer turns the rest of the file green after a template literal with `${…}` in JavaScript, TypeScript, JSX and TSX, and a JSX tag name that ends its line (`<button` followed by its attributes) is colored like its closing tag.
- JSX, TypeScript, TSX, Kotlin, Swift, SCSS, Less and TOML now have their own grammar instead of a close relative's, and JSX files no longer end inside a phantom regular expression.

## [1.0.0] - 2026-11-02

### Added
- First release of SimpleEdit: a fast, stable, cross-platform text editor for macOS (Apple Silicon) and Linux (x86_64), built in Rust.
- Editing: syntax highlighting for 30+ languages, search and replace with regular expressions, line operations, code folding, bookmarks, Markdown preview, code formatting through external tools, dark and light themes, English and French, and a session that keeps unsaved text between launches.
- Go to definition: Ctrl+click (Cmd+click on macOS) on a function, variable, class, interface… jumps to where it is defined, and on a definition it lists where it is used. It only answers when it is sure; it never takes you somewhere wrong.
- Back / Forward (Alt+Left / Alt+Right, the mouse buttons, the menu and the command palette) walk the places you jumped from, across tabs.
- Language servers, optional: Preferences > Language servers installs and removes the one of a language (Rust, Python, TypeScript / JavaScript including React and Next.js, Go, Shell, PHP, C#) without administrator rights, and the status bar offers it when a file opens. Without a server, definitions are found by pattern search.
