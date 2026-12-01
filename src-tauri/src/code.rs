//! MISTER PLIS's code: the newest commit of the chosen branch (stable or beta) on GitHub, downloaded as an archive and
//! installed beside the versions already here (`versions/<commit>/`: `code/` and a virtual environment with the
//! packages of its `requirements.lock`, checked against their SHA-256). No git on this computer.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::process::Stdio;

use crate::paths::Paths;
use crate::proc::command;

/// The repository the code comes from; a fork can be named with MISTER_PLIS_REPO=owner/name.
pub fn repo() -> String {
    std::env::var("MISTER_PLIS_REPO").ok().filter(|r| r.contains('/')).unwrap_or_else(|| "michalby/mister-plis".into())
}

const INSTALLED: &str = ".installed";

fn http() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .user_agent(concat!("MISTER-PLIS-client/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(900))
        .build()
        .map_err(|e| e.to_string())
}

pub fn is_commit(s: &str) -> bool {
    s.len() == 40 && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// The branch a channel follows: its own name (stable, beta); a developer trying a branch of their own sets
/// MISTER_PLIS_BRANCH.
pub fn branch(channel: &str) -> String {
    std::env::var("MISTER_PLIS_BRANCH").ok().filter(|b| !b.trim().is_empty()).unwrap_or_else(|| channel.to_string())
}

/// Whether a developer chose the branch (MISTER_PLIS_BRANCH): then the app follows it, not the lab's server.
pub fn branch_chosen() -> bool {
    std::env::var("MISTER_PLIS_BRANCH").ok().is_some_and(|b| !b.trim().is_empty())
}

/// The commit the channel's branch is at now.
pub fn latest_commit(channel: &str) -> Result<String, String> {
    let url = format!("https://api.github.com/repos/{}/commits/{}", repo(), branch(channel));
    let r = http()?
        .get(url)
        .header("Accept", "application/vnd.github.sha")
        .send()
        .map_err(|e| format!("GitHub can't be reached: {e}"))?;
    if !r.status().is_success() {
        return Err(format!("GitHub answered {} for the {channel} channel.", r.status()));
    }
    let sha = r.text().map_err(|e| e.to_string())?.trim().to_lowercase();
    if is_commit(&sha) {
        Ok(sha)
    } else {
        Err("GitHub's answer wasn't a commit.".into())
    }
}

pub fn is_installed(paths: &Paths, commit: &str) -> bool {
    paths.version(commit).join(INSTALLED).is_file() && paths.venv_python(commit).is_file()
}

/// Download and install one commit; does nothing when it is installed already. A folder left half-made by an
/// interrupted install is made again.
pub fn install(paths: &Paths, commit: &str, progress: &dyn Fn(&str)) -> Result<(), String> {
    if !is_commit(commit) {
        return Err("Not a commit.".into());
    }
    if is_installed(paths, commit) {
        return Ok(());
    }
    let dir = paths.version(commit);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(paths.downloads()).map_err(|e| e.to_string())?;

    progress("Downloading MISTER PLIS…");
    let zip_path = paths.downloads().join(format!("{commit}.zip"));
    download(&format!("https://codeload.github.com/{}/zip/{commit}", repo()), &zip_path)?;
    progress("Unpacking…");
    unzip_top(&zip_path, &dir.join("code"))?;
    let _ = fs::remove_file(&zip_path);
    if !dir.join("code").join("mister_plis").join("__init__.py").is_file() {
        return Err("The download isn't MISTER PLIS's code.".into());
    }

    progress("Preparing its Python environment…");
    let log = paths.logs().join("client-install.log");
    run_logged(command(&paths.runtime_python()).args(["-m", "venv"]).arg(dir.join("venv")), &log)?;
    progress("Installing its packages (a few minutes the first time)…");
    let lock = dir.join("code").join("requirements.lock");
    run_logged(
        command(&paths.venv_python(commit))
            .args(["-m", "pip", "install", "--disable-pip-version-check", "--no-warn-script-location", "--require-hashes", "-r"])
            .arg(&lock),
        &log,
    )?;
    fs::write(dir.join(INSTALLED), commit).map_err(|e| e.to_string())?;
    Ok(())
}

/// Keep only the versions in `keep` (the current one and the one before).
pub fn prune(paths: &Paths, keep: &[&str]) {
    if let Ok(entries) = fs::read_dir(paths.versions()) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !keep.contains(&name.as_str()) {
                let _ = fs::remove_dir_all(e.path());
            }
        }
    }
}

fn download(url: &str, dest: &Path) -> Result<(), String> {
    let mut r = http()?.get(url).send().map_err(|e| format!("The download failed: {e}"))?;
    if !r.status().is_success() {
        return Err(format!("The download failed ({}).", r.status()));
    }
    let part = dest.with_extension("partial");
    let mut f = fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = r.read(&mut buf).map_err(|e| format!("The download broke off: {e}"))?;
        if n == 0 {
            break;
        }
        f.write_all(&buf[..n]).map_err(|e| e.to_string())?;
    }
    f.sync_all().map_err(|e| e.to_string())?;
    fs::rename(&part, dest).map_err(|e| e.to_string())
}

/// Unpack GitHub's archive (everything in one top folder, `<repo>-<commit>/`) into `dest`.
fn unzip_top(zip_path: &Path, dest: &Path) -> Result<(), String> {
    let file = fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("The download is damaged: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(path) = entry.enclosed_name() else { continue };
        let mut parts = path.components();
        parts.next(); // the top folder
        let rel = parts.as_path();
        if rel.as_os_str().is_empty() {
            continue;
        }
        let out = dest.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        } else {
            if let Some(p) = out.parent() {
                fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            let mut f = fs::File::create(&out).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut f).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn run_logged(cmd: &mut std::process::Command, log: &Path) -> Result<(), String> {
    if let Some(p) = log.parent() {
        let _ = fs::create_dir_all(p);
    }
    let f = fs::OpenOptions::new().create(true).append(true).open(log).map_err(|e| e.to_string())?;
    let f2 = f.try_clone().map_err(|e| e.to_string())?;
    let status = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::from(f))
        .stderr(Stdio::from(f2))
        .status()
        .map_err(|e| format!("Couldn't start {:?}: {e}", cmd.get_program()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("A step of the install failed; see {}", log.display()))
    }
}
