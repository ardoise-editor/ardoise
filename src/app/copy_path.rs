//! "Copy the path": the submenu that lists the ways to name a file or a
//! folder, each with what it would put in the clipboard.

use super::*;

/// One way to name it: what it is called, and the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyChoice {
    pub label: String,
    pub value: String,
}

/// The page of `remote` (the address Git fetches from) for `path`, from the
/// root of the repository, as it is in `revision`. Only for the hosts whose
/// pages are known; a user and a password in the address are never kept.
fn web_url(
    remote: &str,
    revision: &str,
    path: &str,
    is_dir: bool,
) -> Option<(&'static str, String)> {
    let remote = remote.trim();
    let (scheme, rest) = match remote.split_once("://") {
        Some((scheme @ ("http" | "https" | "ssh"), rest)) => (scheme, rest),
        Some(_) => return None,
        // `git@host:owner/repo.git`
        None => ("scp", remote),
    };
    let (authority, repository) = rest.split_once(if scheme == "scp" { ':' } else { '/' })?;
    let authority = authority.rsplit('@').next()?;
    let host = authority.split(':').next()?.to_ascii_lowercase();
    let (name, kind) = if host == "github.com" {
        ("GitHub", "")
    } else if host.contains("gitlab") && !host.contains('/') {
        ("GitLab", "-/")
    } else {
        return None;
    };
    // A port of the web pages is kept; the one of SSH is not theirs.
    let (scheme, authority) = match scheme {
        "http" | "https" => (scheme, authority),
        _ => ("https", host.as_str()),
    };
    let repository = repository.trim_matches('/');
    let repository = repository.strip_suffix(".git").unwrap_or(repository);
    let view = if is_dir { "tree" } else { "blob" };
    Some((
        name,
        format!(
            "{scheme}://{authority}/{repository}/{kind}{view}/{}/{}",
            encoded(revision),
            encoded(path)
        ),
    ))
}

/// `text` as it goes in the path of an address.
fn encoded(text: &str) -> String {
    text.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// What a Git command says in `dir`, when it says something.
fn git_says(dir: &Path, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    let said = String::from_utf8(output.stdout).ok()?.trim().to_string();
    (output.status.success() && !said.is_empty()).then_some(said)
}

/// The page of `path` on the host its repository is fetched from, on the
/// branch checked out (or the commit when none is).
pub(super) fn repository_page(path: &Path) -> Option<(&'static str, String)> {
    let repository = path.ancestors().find(|dir| dir.join(".git").exists())?;
    let relative = from_root(path, repository)?;
    let remote = git_says(repository, &["remote", "get-url", "origin"])?;
    let revision = git_says(repository, &["symbolic-ref", "--short", "-q", "HEAD"])
        .or_else(|| git_says(repository, &["rev-parse", "HEAD"]))?;
    web_url(&remote, &revision, &relative, path.is_dir())
}

/// `path` from `root`, with `/` between the names; `None` for the root.
fn from_root(path: &Path, root: &Path) -> Option<String> {
    let names: Vec<_> = path
        .strip_prefix(root)
        .ok()?
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect();
    (!names.is_empty()).then(|| names.join("/"))
}

/// The ways to name `path` that need no program; `projects` are the roots
/// of the open ones. The address of its page comes apart (`page_entry`).
fn choices(path: &Path, projects: &[PathBuf]) -> Vec<CopyChoice> {
    let mut out = Vec::new();
    let mut add = |label: String, value: String| out.push(CopyChoice { label, value });
    add(
        t!("copy_path.absolute").to_string(),
        path.to_string_lossy().into_owned(),
    );
    if let Some(name) = path.file_name() {
        add(
            t!("copy_path.name").to_string(),
            name.to_string_lossy().into_owned(),
        );
    }
    let project = projects
        .iter()
        .filter(|root| path.starts_with(root))
        .max_by_key(|root| root.components().count());
    if let Some(relative) = project.and_then(|root| from_root(path, root)) {
        add(t!("copy_path.from_project").to_string(), relative);
    }
    let Some(repository) = path.ancestors().find(|dir| dir.join(".git").exists()) else {
        return out;
    };
    let Some(relative) = from_root(path, repository) else {
        return out;
    };
    add(t!("copy_path.from_repository").to_string(), relative);
    out
}

/// Characters of a value shown in the submenu: its end tells the most.
const SHOWN: usize = 44;

fn shortened(value: &str) -> String {
    let length = value.chars().count();
    if length <= SHOWN {
        return value.to_string();
    }
    let end: String = value.chars().skip(length - SHOWN + 1).collect();
    format!("…{end}")
}

/// The submenu: each way to name `path`, its value beside it.
pub(super) fn entries(path: &Path, projects: &[PathBuf]) -> Vec<crate::menus::Entry> {
    choices(path, projects).into_iter().map(row).collect()
}

/// The row of the address of its page on a host.
pub(super) fn page_entry((host, value): (&'static str, String)) -> crate::menus::Entry {
    row(CopyChoice {
        label: t!("copy_path.url", host = host).to_string(),
        value,
    })
}

fn row(choice: CopyChoice) -> crate::menus::Entry {
    context_menus::keyed(
        true,
        choice.label,
        shortened(&choice.value),
        Message::CopyChosen(choice.value),
    )
}

impl ArdoiseApp {
    pub(super) fn copy_choice(&mut self, value: String) -> Task<Message> {
        self.context_menu_sub = None;
        self.set_status(t!("copy_path.copied", text = value.as_str()), false);
        iced::clipboard::write(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_of_a_file_is_found_from_the_address_of_the_remote() {
        let page = |remote: &str| web_url(remote, "main", "src/a b.rs", false).map(|(_, url)| url);
        let github = "https://github.com/me/app/blob/main/src/a%20b.rs";
        for remote in [
            "https://github.com/me/app.git",
            "git@github.com:me/app.git",
            "ssh://git@github.com:22/me/app",
            "https://me:secret-token@github.com/me/app.git/",
        ] {
            assert_eq!(page(remote).as_deref(), Some(github), "{remote}");
        }
        assert_eq!(
            web_url(
                "git@gitlab.example.com:group/sub/app.git",
                "feat/x#1",
                "docs",
                true
            ),
            Some((
                "GitLab",
                "https://gitlab.example.com/group/sub/app/-/tree/feat/x%231/docs".to_string()
            ))
        );
        assert_eq!(
            page("http://gitlab.local:8080/me/app.git").as_deref(),
            Some("http://gitlab.local:8080/me/app/-/blob/main/src/a%20b.rs")
        );
        for unknown in [
            "git@example.com:me/app.git",
            "/srv/git/app.git",
            "file:///srv/gitlab/app.git",
            "../app",
        ] {
            assert_eq!(page(unknown), None, "{unknown}");
        }
    }

    fn values(choices: &[CopyChoice]) -> Vec<&str> {
        choices.iter().map(|c| c.value.as_str()).collect()
    }

    #[test]
    fn a_file_is_named_from_its_project_and_from_its_repository() {
        let dir = tempfile::tempdir().unwrap();
        let repository = dir.path().join("repo");
        let project = repository.join("web");
        let file = project.join("src/page.jsx");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "").unwrap();
        let absolute = file.to_string_lossy().into_owned();
        // Outside of a project and of a repository.
        assert_eq!(values(&choices(&file, &[])), [&absolute, "page.jsx"]);
        let git = |args: &[&str]| {
            let ok = std::process::Command::new("git")
                .arg("-C")
                .arg(&repository)
                .args(args)
                .output()
                .unwrap()
                .status
                .success();
            assert!(ok, "git {args:?}");
        };
        git(&["init", "-q"]);
        git(&["symbolic-ref", "HEAD", "refs/heads/main"]);
        let projects = [project.clone()];
        let local = [
            absolute.as_str(),
            "page.jsx",
            "src/page.jsx",
            "web/src/page.jsx",
        ];
        assert_eq!(values(&choices(&file, &projects)), local);
        git(&["remote", "add", "origin", "git@github.com:me/app.git"]);
        // Its page is not asked for while the list is made: it comes after.
        assert_eq!(values(&choices(&file, &projects)), local);
        let mut app = ArdoiseApp::blank(Config::default());
        let _ = app.update(Message::ContextSub(Some((
            crate::menus::SubMenu::CopyPath,
            file.clone(),
        ))));
        assert!(app.context_sub_entries().iter().any(|e| matches!(
            e,
            crate::menus::Entry::Item { message: Message::CopyChosen(url), .. }
                if url == "https://github.com/me/app/blob/main/web/src/page.jsx"
        )));
        // The root of a project has no path from itself.
        assert_eq!(values(&choices(&project, &projects))[2], "web");
    }

    #[test]
    fn a_long_value_keeps_its_end() {
        assert_eq!(shortened("src/a.rs"), "src/a.rs");
        let long = shortened(&format!("/home/{}/main.rs", "é".repeat(80)));
        assert_eq!(long.chars().count(), SHOWN);
        assert!(long.starts_with('…') && long.ends_with("/main.rs"));
    }
}
