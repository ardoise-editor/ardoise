//! Files exchanged with the desktop under Wayland, where the window library
//! hears nothing of a drag and drop and the clipboard only holds text: files
//! dropped on the window (with where they were dropped), and files copied as
//! a file manager takes them. It speaks on the window's own connection, from
//! a thread of its own, as the clipboard of the window does.
//!
//! Elsewhere (X11, macOS) nothing starts: the window library tells of the
//! drops, and the clipboard gets the path as text.

use std::path::PathBuf;

/// What a drag over the window does, with where the pointer is in it.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub enum Drag {
    Over(f32, f32),
    Left,
    Dropped(Vec<PathBuf>, f32, f32),
}

/// The files of a `text/uri-list`, those that are there.
#[cfg(any(target_os = "linux", test))]
fn listed_files(list: &str) -> Vec<PathBuf> {
    list.lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.trim_end().strip_prefix("file://"))
        .map(|address| PathBuf::from(decoded(address)))
        .filter(|path| path.is_absolute() && std::fs::symlink_metadata(path).is_ok())
        .collect()
}

/// An address without its `%XX`.
pub fn decoded(address: &str) -> String {
    let bytes = address.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escaped = (bytes[at] == b'%')
            .then(|| address.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The types files are offered as: GNOME's file manager's own, the list of
/// addresses of the others, and the paths as text.
#[cfg(any(target_os = "linux", test))]
const OFFERED: [&str; 4] = [
    "x-special/gnome-copied-files",
    "text/uri-list",
    "text/plain;charset=utf-8",
    "UTF8_STRING",
];

/// What copied (or `cut`) files are, asked as `mime`.
#[cfg(any(target_os = "linux", test))]
fn offered_as(mime: &str, paths: &[PathBuf], cut: bool) -> Option<Vec<u8>> {
    let addresses = || {
        paths.iter().map(|path| {
            let encoded: String = path
                .to_string_lossy()
                .bytes()
                .map(|b| {
                    if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
                        char::from(b).to_string()
                    } else {
                        format!("%{b:02X}")
                    }
                })
                .collect();
            format!("file://{encoded}")
        })
    };
    let text = match mime {
        "x-special/gnome-copied-files" => {
            let verb = if cut { "cut" } else { "copy" };
            std::iter::once(verb.to_string())
                .chain(addresses())
                .collect::<Vec<_>>()
                .join("\n")
        }
        "text/uri-list" => addresses().map(|a| format!("{a}\r\n")).collect(),
        "text/plain;charset=utf-8" | "UTF8_STRING" => paths
            .iter()
            .map(|p| p.to_string_lossy())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => return None,
    };
    Some(text.into_bytes())
}

/// The `wl_display` of a window under Wayland, else 0.
pub fn display_of(window: &dyn iced::window::Window) -> usize {
    #[cfg(target_os = "linux")]
    {
        use raw_window_handle::RawDisplayHandle;
        if let Ok(handle) = window.display_handle() {
            if let RawDisplayHandle::Wayland(wayland) = handle.as_raw() {
                return wayland.display.as_ptr() as usize;
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = window;
    0
}

#[cfg(target_os = "linux")]
#[path = "native_files/wayland.rs"]
mod wayland;

#[cfg(target_os = "linux")]
pub use wayland::{copy, drags, read, start};

#[cfg(not(target_os = "linux"))]
mod elsewhere {
    use super::*;

    pub fn start(_display: usize) {}

    pub fn drags() -> iced::futures::stream::Pending<Drag> {
        iced::futures::stream::pending()
    }

    pub fn copy(_paths: Vec<PathBuf>, _cut: bool) -> bool {
        false
    }

    pub async fn read() -> Option<String> {
        None
    }
}

#[cfg(not(target_os = "linux"))]
pub use elsewhere::{copy, drags, read, start};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_offered_as_each_file_manager_reads_them() {
        let paths = [PathBuf::from("/tmp/a b.txt"), PathBuf::from("/tmp/é")];
        let as_text =
            |mime, cut| String::from_utf8(offered_as(mime, &paths, cut).unwrap()).unwrap();
        assert_eq!(
            as_text("x-special/gnome-copied-files", false),
            "copy\nfile:///tmp/a%20b.txt\nfile:///tmp/%C3%A9"
        );
        assert!(as_text("x-special/gnome-copied-files", true).starts_with("cut\n"));
        assert_eq!(
            as_text("text/uri-list", false),
            "file:///tmp/a%20b.txt\r\nfile:///tmp/%C3%A9\r\n"
        );
        assert_eq!(as_text("UTF8_STRING", false), "/tmp/a b.txt\n/tmp/é");
        assert_eq!(offered_as("image/png", &paths, false), None);
        for mime in OFFERED {
            assert!(offered_as(mime, &paths, false).is_some(), "{mime}");
        }
    }

    #[test]
    fn a_list_of_addresses_gives_the_files_that_are_there() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a b.txt");
        std::fs::write(&file, "x").unwrap();
        let address = format!("file://{}", file.display()).replace(' ', "%20");
        let list = format!("# dropped\r\n{address}\r\nfile:///nowhere\r\nhttp://x/y\r\n");
        assert_eq!(listed_files(&list), [file]);
    }
}
