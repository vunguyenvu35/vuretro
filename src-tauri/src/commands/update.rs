//! Updates of the app itself: ask GitHub whether a newer version is out, and install it.
//!
//! The release carries a `latest.json` and each package is signed; the updater refuses a package
//! whose signature does not match the public key in `tauri.conf.json`, so only a build made with
//! the project's private key can ever be installed.

use crate::state::Shell;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_updater::UpdaterExt;

/// Why an update is not installed now. The words are proposed in tech-design 11f; the Designer
/// has to confirm them.
const UNPACKING: &str = "An archive is still being unpacked. Install the update when it is done.";

#[derive(Serialize)]
pub struct UpdateInfo {
    pub version: String,
    pub current: String,
    pub notes: Option<String>,
}

#[derive(Serialize, Clone)]
struct Progress {
    done: u64,
    total: Option<u64>,
}

/// The newer version, or `None` when this one is the latest.
#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?;
    Ok(update.map(|u| UpdateInfo {
        version: u.version,
        current: u.current_version,
        notes: u.body,
    }))
}

/// Download and install the newer version (progress goes out as `update-progress`), then
/// restart into it.
#[tauri::command]
pub async fn install_update(app: AppHandle, shell: State<'_, Shell>) -> Result<(), String> {
    refuse_while_unpacking(shell.app.archive_job_running())?;
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or("already on the latest version")?;
    let mut done = 0u64;
    let sink = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                done += chunk as u64;
                let _ = sink.emit("update-progress", Progress { done, total });
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    // here too: when tauri cannot send its events, the restart passes no other place that saves
    let last = app.clone();
    let _ = super::blocking(move || last.state::<Shell>().save_before_closing()).await;
    app.restart()
}

/// The update restarts the app, so it is refused while an archive is being unpacked.
fn refuse_while_unpacking(unpacking: bool) -> Result<(), String> {
    if unpacking {
        Err(UNPACKING.into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q7_an_update_is_refused_while_an_archive_is_being_unpacked() {
        assert_eq!(
            refuse_while_unpacking(true),
            Err(UNPACKING.to_string()),
            "the text of the design, tech-design 11f"
        );
        assert_eq!(refuse_while_unpacking(false), Ok(()));
        let design = include_str!("../../../docs/03-design/WIZ-ARCHIVE/tech-design.md");
        assert!(design.contains(&format!("\"{UNPACKING}\"")));
        // before anything is asked for or downloaded
        let src = include_str!("update.rs");
        let install = src.split("pub async fn install_update").nth(1).unwrap();
        let install = install.split("#[cfg(test)]").next().unwrap();
        let refusal = install.find("refuse_while_unpacking(").unwrap();
        assert!(refusal < install.find(".updater()").expect("asks for the update"));
    }
}
