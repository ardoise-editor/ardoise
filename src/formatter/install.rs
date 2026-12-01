//! Where the program of a formatter is, and installing one into the
//! application's own folder (`<data dir>/ardoise/formatters`).

use std::path::{Path, PathBuf};

use super::catalog;

/// Where a program was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Among the project's own (`node_modules/.bin`, `.venv/bin`).
    Project,
    /// On the machine.
    Machine,
    /// Installed from the editor.
    Editor,
}

pub fn managed_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join(crate::fsutil::APP_DIR).join("formatters"))
}

pub fn managed_bin_dir() -> Option<PathBuf> {
    managed_dir().map(|d| d.join("bin"))
}

/// The program to run for a file of `dir`: the project's own (once its
/// folder is trusted), else the machine's, else the editor's.
pub fn find(program: &str, dir: Option<&Path>) -> Option<(PathBuf, Place)> {
    find_in(
        program,
        dir,
        managed_bin_dir(),
        crate::lsp::find_executable(program),
    )
}

fn find_in(
    program: &str,
    dir: Option<&Path>,
    managed: Option<PathBuf>,
    machine: Option<PathBuf>,
) -> Option<(PathBuf, Place)> {
    let own = dir
        .into_iter()
        .flat_map(Path::ancestors)
        .find_map(|folder| {
            crate::trust::LOCAL_BINS
                .iter()
                .map(|bins| folder.join(bins).join(program))
                .find(|path| path.is_file() && crate::trust::is_trusted(folder))
        });
    if let Some(path) = own {
        return Some((path, Place::Project));
    }
    if let Some(path) = machine {
        return Some((path, Place::Machine));
    }
    let path = managed?.join(program);
    path.is_file().then_some((path, Place::Editor))
}

/// Whether the editor installed this tool, and can remove it.
pub fn installed_here(tool: &str) -> bool {
    catalog::tool(tool)
        .is_some_and(|info| managed_bin_dir().is_some_and(|bin| bin.join(info.program).is_file()))
}

/// Installs a formatter; the error is what the tool said.
pub async fn install(tool: &'static str) -> Result<(), String> {
    let (info, root, bin) = folders(tool)?;
    std::fs::create_dir_all(&bin).map_err(|e| e.to_string())?;
    crate::lsp_install::run_installer(info.installer, &root, &bin).await?;
    crate::lsp::forget_usable();
    // It can succeed without leaving a program.
    match find(info.program, None) {
        Some(_) => Ok(()),
        None => Err(t!("lsp.not_found_after_install", name = info.program).to_string()),
    }
}

pub async fn uninstall(tool: &'static str) -> Result<(), String> {
    let (info, root, bin) = folders(tool)?;
    crate::lsp_install::run_uninstaller(info.installer, info.program, &root, &bin).await
}

fn folders(tool: &str) -> Result<(&'static catalog::Tool, PathBuf, PathBuf), String> {
    let missing = || t!("lsp.no_data_folder").to_string();
    let info = catalog::tool(tool).ok_or_else(missing)?;
    Ok((
        info,
        managed_dir().ok_or_else(missing)?,
        managed_bin_dir().ok_or_else(missing)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_projects_program_wins_once_trusted_then_the_machines_then_ours() {
        let dir = tempfile::tempdir().unwrap();
        let local = dir.path().join("node_modules/.bin");
        let managed = dir.path().join("managed");
        std::fs::create_dir_all(&local).unwrap();
        std::fs::create_dir_all(&managed).unwrap();
        let src = dir.path().join("src");
        std::fs::write(local.join("prettier"), "").unwrap();
        std::fs::write(managed.join("prettier"), "").unwrap();
        let machine = PathBuf::from("/usr/bin/prettier");
        let find = |machine: Option<PathBuf>| {
            find_in("prettier", Some(&src), Some(managed.clone()), machine).map(|(_, place)| place)
        };
        assert_eq!(
            find(Some(machine.clone())),
            Some(Place::Machine),
            "not trusted"
        );
        assert_eq!(find(None), Some(Place::Editor));
        crate::trust::add(dir.path());
        assert_eq!(find(Some(machine)), Some(Place::Project));
        assert_eq!(
            find_in("biome", Some(&src), Some(managed.clone()), None),
            None
        );
    }
}
