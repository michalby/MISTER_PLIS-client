# MISTER PLIS — the app for your own computer

[MISTER PLIS](https://github.com/michalby/MISTER_PLIS) runs on one computer in the lab, and everyone uses it from a
browser. This app puts MISTER PLIS **on your own Mac or Windows computer** as well:

- the tools run **on your computer, with or without a network** (in the lab, at home, on a train);
- whenever your computer reaches the lab's server (the lab's Wi-Fi, the university's VPN, Tailscale…), **your jobs
  are sent to it**: they are in the lab's history, backed up on its NAS, and can be kept in Time Machine; **your jobs
  from the server come to your computer**;
- tools that need the server (Blender renders) are **set up on your computer and run on the server** when it is
  reached; the results come back by themselves;
- the lab notebook and the reagents list are on your computer too.

The app is only the shell: it holds Python, downloads MISTER PLIS's code from GitHub (**stable** or **beta**, chosen
the first time), runs it on your computer and shows it in its window. The sync itself is MISTER PLIS's own
(`docs/CLIENT_PLAN.md` in MISTER_PLIS).

![MISTER PLIS in its own window: the lab's tools, synced from the server, and a job that ran on the server](docs/images/window.png)

| | |
|---|---|
| **Installing it** (for everyone in the lab) | [docs/INSTALLING.md](docs/INSTALLING.md) |
| **Building it** (for whoever makes the installers) | [docs/BUILDING.md](docs/BUILDING.md) |
| **How it works** | below |

## How it works

```
the app (this repository, Tauri 2)
  ├─ Python (python-build-standalone, inside the app; copied to the computer once)
  ├─ MISTER PLIS's code, a commit of the stable or beta branch, with its packages (requirements.lock, checked)
  └─ starts it: python -m mister_plis --host 127.0.0.1 --port <free> (role = "client", a one-off launch secret)
        └─ MISTER PLIS on this computer ── syncs ──► the lab's MISTER PLIS server
```

Everything is in one folder: `~/Library/Application Support/MISTER PLIS Client/` on a Mac,
`%LOCALAPPDATA%\MISTER PLIS Client\` on Windows:

| Folder | What |
|---|---|
| `runtime/python/` | Python, copied from the app |
| `versions/<commit>/` | an installed version of MISTER PLIS: `code/` and `venv/`. The current one and the one before are kept. |
| `instance/` | MISTER PLIS's own folder: `config.toml` (`role = "client"`), `data/`, `secrets/`, `logs/` |
| `shell.json` | the channel, the current and the previous version |

- **Updates:** at each start, and once a day while it runs, the app asks GitHub which commit the channel's branch is
  at. A new one is downloaded and installed beside the old one; MISTER PLIS is switched over only when it isn't
  running a job (at the next start, or after you say yes). A version that doesn't start gives way to the one before.
- **Closing the window** keeps MISTER PLIS running in the menu bar (Mac) or the tray (Windows), so the sync goes on.
  **Quit** is in the icon's menu, with *Sync now*, *Check for updates*, the channel, *Start at login* and the logs.
- **Only this app's window can use it:** MISTER PLIS listens on 127.0.0.1 only and asks for the secret the app
  started it with.
- **No git, no Docker, nothing else to install.** On Windows the window uses Edge WebView2, which is part of Windows
  10 and 11 (the installer brings it if it is missing).

## Licence

GNU General Public License v3.0 or later, as MISTER PLIS ([LICENSE](LICENSE)).
