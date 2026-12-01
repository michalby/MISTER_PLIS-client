//! What the shell remembers (`shell.json`): the channel chosen at setup, the version that runs and the one before.

use serde::{Deserialize, Serialize};

use crate::paths::Paths;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ShellState {
    /// "stable" or "beta" (the branches of mister-plis); None until chosen at the first start
    pub channel: Option<String>,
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
}

pub const CHANNELS: [&str; 2] = ["stable", "beta"];

impl ShellState {
    /// The lab's server's commit, when the app should follow it (known, downloadable, no developer's branch).
    pub fn follows_server(&self) -> Option<String> {
        self.server_commit
            .clone()
            .filter(|c| crate::code::is_commit(c) && self.unavailable.as_deref() != Some(c) && !crate::code::branch_chosen())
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
