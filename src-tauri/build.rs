// The shell's own commands, each with a permission (allow-<command>): the setup page (capabilities/default.json) may
// call all of them, the MISTER PLIS pages from 127.0.0.1 (capabilities/pages.json) only the two about updates.
const COMMANDS: &[&str] = &["shell_info", "choose_channel", "boot", "open_folder", "updates_info", "check_for_updates"];

fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)))
        .expect("tauri build");
}
