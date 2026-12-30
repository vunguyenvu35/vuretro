//! Tauri commands of the wizard that installs Windows games, and of the settings of a game.
//! Thin glue: the rules and the work are in `vuretro-core` and `vuretro-library`.

use super::blocking;
use crate::state::Shell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};
use vuretro_core::pcprofile::{
    ArchiveIssue, ArchiveOutcome, ArchivePlan, PcEngine, PcInstallError, PcInstalled,
    PcInstallerInfo, PcOptions, PcProfile, PcProgram,
};
use vuretro_library::archive::emit::{ProgressEmitter, SystemClock};

/// The join error of a blocking task, as the issue the page can show.
fn join_issue(e: String) -> ArchiveIssue {
    ArchiveIssue::Io { detail: e }
}

/// The lists the choices of a game are made from (Windows versions, dependencies...).
#[tauri::command]
pub fn pc_options(shell: State<'_, Shell>) -> PcOptions {
    shell.app.pc_options()
}

/// What the person chose for a Windows game of the library, if they chose anything.
#[tauri::command]
pub fn get_pc_profile(shell: State<'_, Shell>, path: String) -> Option<PcProfile> {
    shell.app.pc_profile(&path)
}

/// Keep what the person chose for a Windows game; its next start puts it into effect.
#[tauri::command]
pub fn set_pc_profile(
    shell: State<'_, Shell>,
    path: String,
    profile: PcProfile,
) -> Result<(), String> {
    shell.app.set_pc_profile(&path, &profile)
}

/// The programs that can be started for a Windows game (the likeliest first).
#[tauri::command]
pub fn pc_programs(shell: State<'_, Shell>, path: String) -> Vec<PcProgram> {
    shell.app.pc_programs(&path)
}

/// The Windows path of a file of a game that the person picked as the program to start.
#[tauri::command]
pub fn pc_program_from_file(
    shell: State<'_, Shell>,
    path: String,
    file: String,
) -> Result<String, String> {
    shell.app.pc_program_from_file(&path, &file)
}

/// Where a folder of a Windows game is (`c-drive`, `game`, `data`), for a file dialog to start in.
#[tauri::command]
pub fn pc_folder_path(shell: State<'_, Shell>, path: String, which: String) -> Option<String> {
    shell
        .app
        .pc_folder(&path, &which)
        .map(|p| p.to_string_lossy().into_owned())
}

/// The Wine builds that can run a game.
#[tauri::command]
pub fn pc_engines(shell: State<'_, Shell>) -> Vec<PcEngine> {
    shell.app.pc_engines()
}

/// Add the Wine in a folder as an engine.
#[tauri::command]
pub fn add_pc_engine(shell: State<'_, Shell>, folder: String) -> Result<PcEngine, String> {
    shell.app.add_pc_engine(&folder)
}

/// Import the person's own Game Porting Toolkit (a `.dmg` or its folder) for D3DMetal. It mounts
/// and copies, so it runs off the main thread. Gives a line to show.
#[tauri::command]
pub async fn import_gptk(shell: State<'_, Shell>, source: String) -> Result<String, String> {
    let core = shell.app.clone();
    blocking(move || core.import_gptk(&source)).await?
}

/// Look for the Game Porting Toolkit where people keep it and import it (nothing to choose).
#[tauri::command]
pub async fn auto_import_gptk(shell: State<'_, Shell>) -> Result<Option<String>, String> {
    let core = shell.app.clone();
    blocking(move || core.auto_import_gptk()).await?
}

/// Take an engine that was added away (the folder it points to stays).
#[tauri::command]
pub fn remove_pc_engine(shell: State<'_, Shell>, id: String) -> Result<(), String> {
    shell.app.remove_pc_engine(&id)
}

/// The person read the risk of running an installer and agreed (asked once).
#[tauri::command]
pub fn set_pc_install_agreed(shell: State<'_, Shell>, agreed: bool) {
    shell.app.set_pc_install_agreed(agreed);
}

/// Look at an installer file before the wizard goes on (it is not run).
#[tauri::command]
pub fn inspect_pc_installer(
    shell: State<'_, Shell>,
    file: String,
) -> Result<PcInstallerInfo, String> {
    shell.app.inspect_pc_installer(&file)
}

/// Install a Windows game from its installer; every line of progress goes to the page as
/// `pc-install-log`. Gives what was installed.
#[tauri::command]
pub async fn install_pc_game(
    app: AppHandle,
    shell: State<'_, Shell>,
    file: String,
    profile: PcProfile,
) -> Result<PcInstalled, String> {
    let core = shell.app.clone();
    blocking(move || {
        core.install_pc_game(&file, profile, |line| {
            let _ = app.emit("pc-install-log", line.trim());
        })
    })
    .await?
}

/// End the installer that runs for the game `name` (the wizard's Cancel).
#[tauri::command]
pub fn cancel_pc_install(shell: State<'_, Shell>, name: String) {
    shell.app.cancel_pc_install(&name);
}

/// WIZ-ARCHIVE: read the list of an archive and say what unpacking takes (nothing is written).
#[tauri::command]
pub async fn inspect_pc_archive(
    shell: State<'_, Shell>,
    file: String,
) -> Result<ArchivePlan, ArchiveIssue> {
    let core = shell.app.clone();
    blocking(move || core.inspect_pc_archive(&file))
        .await
        .map_err(join_issue)?
}

/// WIZ-ARCHIVE: unpack an archive and decide what it holds. Reports go to the page as
/// `pc-archive-progress`, at most four a second (the emitter keeps the latest and a timer sends
/// what is pending). The question of 4b is the `ask` outcome, returned, never waited for.
#[tauri::command]
pub async fn unpack_pc_archive(
    app: AppHandle,
    shell: State<'_, Shell>,
    file: String,
    name: String,
) -> Result<ArchiveOutcome, ArchiveIssue> {
    let core = shell.app.clone();
    let emitter = Arc::new(ProgressEmitter::new(SystemClock::new(), move |p| {
        let _ = app.emit("pc-archive-progress", p);
    }));
    let over = Arc::new(AtomicBool::new(false));
    let ticker = {
        let (emitter, over) = (emitter.clone(), over.clone());
        std::thread::spawn(move || {
            while !over.load(Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(250));
                emitter.tick();
            }
        })
    };
    let done = blocking(move || {
        let outcome = core.unpack_pc_archive(&file, &name, &|p| emitter.report(p));
        emitter.flush();
        outcome
    })
    .await;
    over.store(true, Ordering::Relaxed);
    let _ = ticker.join();
    done.map_err(join_issue)?
}

/// WIZ-ARCHIVE: stop the unpack that runs (no argument: one job at a time).
#[tauri::command]
pub fn cancel_pc_archive(shell: State<'_, Shell>) {
    shell.app.cancel_pc_archive();
}

/// WIZ-ARCHIVE: answer the question of the outcome `ask` with the `rel` of one of its rows. `busy`
/// leaves the question open; every other error ends the job.
#[tauri::command]
pub async fn resolve_pc_archive(
    shell: State<'_, Shell>,
    job: String,
    choice: String,
) -> Result<ArchiveOutcome, ArchiveIssue> {
    let core = shell.app.clone();
    blocking(move || core.resolve_pc_archive(&job, &choice))
        .await
        .map_err(join_issue)?
}

/// WIZ-ARCHIVE: remove the unpacked files of a job that will not be installed (idempotent). Off the
/// main thread: it deletes many files, and it waits for an answer that is being read.
#[tauri::command]
pub async fn discard_pc_archive(shell: State<'_, Shell>, job: String) -> Result<(), String> {
    let core = shell.app.clone();
    blocking(move || core.discard_pc_archive(&job)).await
}

/// WIZ-ARCHIVE: install what the unpacked archive holds; the lines of progress go to the page
/// as `pc-install-log`, like `install_pc_game`. The unpacked files are removed at the end.
#[tauri::command]
pub async fn install_pc_archive(
    app: AppHandle,
    shell: State<'_, Shell>,
    job: String,
    pick: String,
    profile: PcProfile,
) -> Result<PcInstalled, PcInstallError> {
    let core = shell.app.clone();
    blocking(move || {
        core.install_pc_archive(&job, &pick, profile, |line| {
            let _ = app.emit("pc-install-log", line.trim());
        })
    })
    .await
    .map_err(PcInstallError::Text)?
}

/// What the app keeps on the disk, with the biggest first.
#[tauri::command]
pub async fn storage_report(
    shell: State<'_, Shell>,
) -> Result<vuretro_core::storage::StorageReport, String> {
    let app = shell.app.clone();
    blocking(move || app.storage_report()).await
}

/// Clean one of the things the report says can be cleaned; the room it gave back.
#[tauri::command]
pub async fn clean_storage(shell: State<'_, Shell>, name: String) -> Result<u64, String> {
    let app = shell.app.clone();
    blocking(move || app.clean_storage(&name)).await?
}

#[cfg(test)]
mod tests {
    /// WIZ-ARCHIVE, C9: a discard deletes many files and may wait for an answer that is being read,
    /// so it never runs on the main thread, where the window would stand still.
    #[test]
    fn a_discard_does_not_run_on_the_main_thread() {
        // only the code: the strings of this test are in the file too
        let src = include_str!("pc.rs");
        let src = &src[..src.find("#[cfg(test)]").unwrap()];
        let from = src
            .find("pub async fn discard_pc_archive(")
            .expect("the command is async");
        let body = &src[from..];
        let body = &body[..body.find("\n}").unwrap()];
        assert!(body.contains("blocking(move || "), "{body}");
        assert!(body.contains("Result<(), String>"), "{body}");
    }
}
