//! Where the client keeps everything:
//!
//! ```text
//! macOS:   ~/Library/Application Support/MISTER PLIS Client/
//! Windows: %LOCALAPPDATA%\MISTER PLIS Client\
//!     runtime/            Python, copied from the app on first start (and when the app brings a newer one)
//!     versions/<commit>/  one installed version: code/ (MISTER PLIS at that commit) and venv/ (its packages)
//!     shell.json          the channel, the mode, the current and previous version (state.rs)
//!     instance/           MISTER PLIS's own folder (MISTER_PLIS_HOME) when connected to a lab's server:
//!                         config.toml (role = "client"), data/, secrets/, logs/
//!     instance-standalone/  the same, for MISTER PLIS on its own (role = "standalone"): each mode keeps its own data
//!     downloads/          partial downloads
//! ```

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
    /// MISTER PLIS on its own (no lab server): its instance folder is `instance-standalone/`. Shared by every copy,
    /// set from shell.json at the start and when the mode is switched (only while MISTER PLIS isn't running).
    standalone: Arc<AtomicBool>,
}

impl Paths {
    pub fn new() -> Result<Self, String> {
        let base = dirs::data_local_dir().ok_or("This computer has no folder for application data.")?;
        let root = base.join("MISTER PLIS Client");
        std::fs::create_dir_all(&root).map_err(|e| format!("Can't make {}: {e}", root.display()))?;
        Ok(Self { root, standalone: Arc::default() })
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
    pub fn standalone(&self) -> bool {
        self.standalone.load(Ordering::SeqCst)
    }
    pub fn set_standalone(&self, on: bool) {
        self.standalone.store(on, Ordering::SeqCst);
    }
    /// MISTER PLIS's role on this computer (MISTER_PLIS_ROLE, and `role` in its config.toml).
    pub fn role(&self) -> &'static str {
        if self.standalone() { "standalone" } else { "client" }
    }
    /// MISTER PLIS's own folder for the mode in use; the other mode's is never touched.
    pub fn instance(&self) -> PathBuf {
        self.root.join(if self.standalone() { "instance-standalone" } else { "instance" })
    }
    pub fn downloads(&self) -> PathBuf {
        self.root.join("downloads")
    }
    pub fn shell_json(&self) -> PathBuf {
        self.root.join("shell.json")
    }
    /// The logs of the mode in use (MISTER PLIS's and the app's own, beside each other).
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
