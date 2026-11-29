//! Where the client keeps everything (docs/CLIENT_PLAN.md §3.3 in MISTER_PLIS):
//!
//! ```text
//! macOS:   ~/Library/Application Support/MISTER PLIS Client/
//! Windows: %LOCALAPPDATA%\MISTER PLIS Client\
//!     runtime/            Python, copied from the app on first start (and when the app brings a newer one)
//!     versions/<commit>/  one installed version: code/ (MISTER PLIS at that commit) and venv/ (its packages)
//!     shell.json          the channel, the current and previous version (state.rs)
//!     instance/           MISTER PLIS's own folder (MISTER_PLIS_HOME): config.toml, data/, secrets/, logs/
//!     downloads/          partial downloads
//! ```

use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
}

impl Paths {
    pub fn new() -> Result<Self, String> {
        let base = dirs::data_local_dir().ok_or("This computer has no folder for application data.")?;
        let root = base.join("MISTER PLIS Client");
        std::fs::create_dir_all(&root).map_err(|e| format!("Can't make {}: {e}", root.display()))?;
        Ok(Self { root })
    }

    pub fn runtime(&self) -> PathBuf {
        self.root.join("runtime")
    }
    pub fn versions(&self) -> PathBuf {
        self.root.join("versions")
    }
    pub fn version(&self, commit: &str) -> PathBuf {
        self.versions().join(commit)
    }
    pub fn instance(&self) -> PathBuf {
        self.root.join("instance")
    }
    pub fn downloads(&self) -> PathBuf {
        self.root.join("downloads")
    }
    pub fn shell_json(&self) -> PathBuf {
        self.root.join("shell.json")
    }
    pub fn logs(&self) -> PathBuf {
        self.instance().join("logs")
    }

    /// The runtime's Python (the one that makes each version's virtual environment).
    pub fn runtime_python(&self) -> PathBuf {
        if cfg!(windows) {
            self.runtime().join("python").join("python.exe")
        } else {
            self.runtime().join("python").join("bin").join("python3")
        }
    }

    /// A version's own Python (in its virtual environment).
    pub fn venv_python(&self, commit: &str) -> PathBuf {
        let venv = self.version(commit).join("venv");
        if cfg!(windows) {
            venv.join("Scripts").join("python.exe")
        } else {
            venv.join("bin").join("python")
        }
    }
}
