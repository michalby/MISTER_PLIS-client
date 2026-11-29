//! What the shell remembers (`shell.json`): the channel chosen at setup, the version that runs and the one before.

use serde::{Deserialize, Serialize};

use crate::paths::Paths;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ShellState {
    /// "stable" or "beta" (the branches of MISTER_PLIS); None until chosen at the first start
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
}

pub const CHANNELS: [&str; 2] = ["stable", "beta"];

impl ShellState {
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
