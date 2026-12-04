//! What the shell remembers (`shell.json`): the channel and the mode chosen at setup, the version that runs and the
//! one before.

use serde::{Deserialize, Serialize};

use crate::paths::Paths;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ShellState {
    /// "stable" or "beta" (the branches of mister-plis); None until chosen at the first start
    pub channel: Option<String>,
    /// "connected" (synced with the lab's server: `instance/`) or "standalone" (on its own, no lab server:
    /// `instance-standalone/`); None for an install from before 0.6.0, which is connected
    #[serde(default)]
    pub mode: Option<String>,
    /// the commit of MISTER PLIS that runs (a folder in versions/)
    pub current: Option<String>,
    /// the one before, for "Go back"
    pub previous: Option<String>,
    /// the newest commit seen on the channel, and when it was checked (seconds since 1970)
    #[serde(default)]
    pub latest: Option<String>,
    #[serde(default)]
    pub checked_at: u64,
    /// the commit the lab's server runs, as MISTER PLIS last heard at a sync (/api/client/status): while it is known,
    /// the app installs that commit instead of the channel's newest, so the client runs the same code as its server
    #[serde(default)]
    pub server_commit: Option<String>,
    /// a server commit that couldn't be downloaded (not on GitHub): the channel is followed instead until it changes
    #[serde(default)]
    pub unavailable: Option<String>,
    /// a commit whose MISTER PLIS doesn't support this app's SHELL_API (its /api/version `shell_api`), and the app
    /// version that found it: not installed again until the app is updated
    #[serde(default)]
    pub too_new: Option<String>,
    #[serde(default)]
    pub too_new_for: Option<String>,
}

pub const CHANNELS: [&str; 2] = ["stable", "beta"];
pub const MODES: [&str; 2] = ["connected", "standalone"];

impl ShellState {
    /// MISTER PLIS on its own, without a lab server.
    pub fn standalone(&self) -> bool {
        self.mode.as_deref() == Some("standalone")
    }

    /// The lab's server's commit, when the app should follow it (connected, known, downloadable, no developer's
    /// branch). On its own there is no server: the version follows the channel.
    pub fn follows_server(&self) -> Option<String> {
        if self.standalone() {
            return None;
        }
        self.server_commit
            .clone()
            .filter(|c| crate::code::is_commit(c) && self.unavailable.as_deref() != Some(c) && !crate::code::branch_chosen())
    }

    /// Whether `commit` was found to need a newer version of this app.
    pub fn needs_newer_app(&self, commit: &str) -> bool {
        self.too_new.as_deref() == Some(commit) && self.too_new_for.as_deref() == Some(env!("CARGO_PKG_VERSION"))
    }

    pub fn load(paths: &Paths) -> Self {
        std::fs::read_to_string(paths.shell_json())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, paths: &Paths) -> Result<(), String> {
        let tmp = paths.shell_json().with_extension("json.tmp");
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, paths.shell_json()).map_err(|e| e.to_string())
    }
}
