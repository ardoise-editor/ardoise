//! The app as installed, without a plugin nor a language server: nothing
//! offers what it can't do, and nothing opens out of sight.

use super::*;
use crate::palette::PaletteCommand as C;

/// A JavaScript file in front, its language server not installed.
fn app_without_server() -> (ArdoiseApp, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.js");
    std::fs::write(&file, "const unNom = 1;\n").unwrap();
    let mut app = ArdoiseApp::blank(Config::default());
    // Whatever this machine has installed.
    app.completion.installed.insert("js".into(), false);
    let _ = app.update(Message::TabRead(Ok(Loaded {
        text: "const unNom = 1;\n".into(),
        path: file,
        format: TextFormat::default(),
        stamp: None,
    })));
    app.completion.installed.insert("js".into(), false);
    (app, dir)
}

const OF_A_SERVER: [C; 7] = [
    C::RenameSymbol,
    C::FileOutline,
    C::GotoTypeDefinition,
    C::GotoImplementation,
    C::OrganizeImports,
    C::ParameterInfo,
    C::LintNow,
];

#[test]
fn what_needs_a_server_is_off_until_it_is_installed() {
    let (mut app, _dir) = app_without_server();
    let on = |app: &ArdoiseApp, wanted: C| {
        crate::palette::entries(
            &app.config,
            false,
            true,
            app.plugins.tools(),
            &app.menu_editor(),
        )
        .iter()
        .any(|e| e.command == wanted && e.enabled)
    };
    for command in OF_A_SERVER {
        assert!(!on(&app, command), "{command:?}");
    }
    app.completion.installed.insert("js".into(), true);
    for command in OF_A_SERVER {
        assert!(on(&app, command), "{command:?}");
    }
}

#[test]
fn without_a_server_their_shortcuts_say_so_and_open_nothing() {
    for command in [
        C::RenameSymbol,
        C::FileOutline,
        C::GotoTypeDefinition,
        C::GotoImplementation,
        C::OrganizeImports,
    ] {
        let (mut app, _dir) = app_without_server();
        let _ = app.update(command.message());
        assert!(app.status_is_error, "{command:?}");
        assert_eq!(app.overlay, ActiveOverlay::None, "{command:?}");
        assert!(!app.is_formatting, "{command:?}");
    }
}

#[test]
fn what_was_asked_about_the_servers_is_asked_again_after_an_install() {
    let (mut app, _dir) = app_without_server();
    for message in [
        Message::ServerInstalled("x", Ok(())),
        Message::ServerUninstalled("x", Ok(())),
        Message::ServersChecked(Default::default()),
    ] {
        // A type no file here has: nothing asks about it again by itself.
        app.completion.installed.insert("xyz".into(), true);
        let _ = app.update(message);
        assert!(!app.completion.installed.contains_key("xyz"));
    }
}

#[test]
fn nothing_opens_out_of_sight() {
    // Without a file, neither card has a text to stand on.
    let mut app = ArdoiseApp::blank(Config::default());
    let _ = app.update(Message::OpenGotoLine);
    let _ = app.update(Message::ToggleSearch);
    assert_eq!(app.overlay, ActiveOverlay::None);
    assert!(!app.show_search);
    // Nor behind the Preferences.
    let (mut app, _dir) = app_without_server();
    app.show_preferences = true;
    let _ = app.update(Message::OpenGotoLine);
    assert_eq!(app.overlay, ActiveOverlay::None);
}
