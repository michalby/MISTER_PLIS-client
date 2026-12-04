# MISTER PLIS — the app for your own computer

[MISTER PLIS](https://github.com/michalby/mister-plis) runs on one computer in the lab, and everyone uses it from a
browser. This app puts MISTER PLIS **on your own Mac or Windows computer** as well:

- the tools run **on your computer, with or without a network** (in the lab, at home, on a train);
- whenever your computer reaches the lab's server (the lab's network, or a VPN to it), **your jobs
  are sent to it**: they are in the lab's history, backed up on its NAS, and can be kept in Time Machine; **your jobs
  from the server come to your computer**;
- tools that need the server (Blender renders) are **set up on your computer and run on the server** when it is
  reached; the results come back by themselves;
- the lab notebook, the reagents and the consumables are on your computer too; reagent edits, labels for the lab's
  printer, additions to Time Machine and feedback made offline wait in a queue and are sent at the next sync.

Without a lab server, MISTER PLIS can also run **on its own** (standalone): the tools on your computer, no sign-in,
and the reagents and consumables synced with GitHub directly (set up in MISTER PLIS's own Settings).

The app is only the shell: it holds Python, downloads MISTER PLIS's code from GitHub (**stable** or **beta**, chosen
the first time; once paired, the version the lab's server runs), runs it on your computer and shows it in its window.
The first start also asks the mode: **with a lab's server** or **on its own**. The sync itself is MISTER PLIS's own
(`docs/CLIENT.md` in mister-plis).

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
  └─ starts it: python -m mister_plis --host 127.0.0.1 --port <free> (a one-off launch secret)
        ├─ with a lab's server (role = "client"): MISTER PLIS on this computer ── syncs ──► the lab's MISTER PLIS server
        └─ on its own (role = "standalone"): MISTER PLIS on this computer ── reagents, consumables ──► GitHub
```

Everything is in one folder: `~/Library/Application Support/MISTER PLIS Client/` on a Mac,
`%LOCALAPPDATA%\MISTER PLIS Client\` on Windows:

| Folder | What |
|---|---|
| `runtime/python/` | Python, copied from the app |
| `versions/<commit>/` | an installed version of MISTER PLIS: `code/` and `venv/`. The current one and the one before are kept; when their packages are the same, they share them (clones on a Mac, hard links on Windows), so the second takes almost no room. |
| `instance/` | MISTER PLIS's own folder, with a lab's server: `config.toml` (`role = "client"`), `data/`, `secrets/`, `logs/` |
| `instance-standalone/` | the same, on its own (`role = "standalone"`) |
| `shell.json` | the channel, the mode (`connected` or `standalone`; none: connected, as before 0.6.0), the current and the previous version |

- **Updates follow the lab's server:** once the computer is paired, the app runs **the same commit as the lab's
  server** (MISTER PLIS reports it at each sync, every two minutes). When the server is updated, the new version is
  downloaded and installed beside the old one while MISTER PLIS keeps working, and the app asks whether to restart
  with it (or it runs at the next start). Before pairing, or when the server runs code GitHub doesn't have, the app
  follows its channel's branch instead (at each start and once a day); while it follows the server, the icon's
  Stable / Beta choice is greyed out. A version that doesn't start gives way to the one before, and so does one whose
  `/api/version` says it needs a newer app (`shell_api` without this app's `SHELL_API`): the person is asked to install
  the newer app.
- **Two modes, two folders:** each mode keeps its own data, so switching (the icon's menu: *Use on its own…* /
  *Use with a lab's server…*, after a question) loses nothing: MISTER PLIS stops and starts again in the other mode's
  folder. On its own the version always follows the channel, and a MISTER PLIS too old to run on its own (no
  `"standalone"` in its `/api/version` `roles`) says so instead of opening: choose Beta, wait for the next Stable, or
  use it with a lab's server.
- **Settings:** the lab's settings (tools, folders, people, updates) live on the lab's server and reach the computer at
  each sync; Settings in the window holds only the computer's own (You, Exports & printing).
- **Closing the window** keeps MISTER PLIS running in the menu bar (Mac) or the tray (Windows), so the sync goes on.
  **Quit** is in the icon's menu, with *Sync now*, *Check for updates*, the channel, the mode, *Start at login*, the
  logs and (with a lab's server) a link to the lab's server in the browser.
  The icon's line says what waits for the lab's server (jobs, labels, reagent changes), when the computer is away from
  it (nothing is lost: it is sent later), changes that need a look, and a sync that stopped for another reason. On its
  own, it says the same about GitHub.
- **Only this app's window can use it:** MISTER PLIS listens on 127.0.0.1 only and asks for the secret the app
  started it with.
- **No git, no Docker, nothing else to install.** On Windows the window uses Edge WebView2, which is part of Windows
  10 and 11 (the installer brings it if it is missing).

## Licence

GNU General Public License v3.0 or later, as MISTER PLIS ([LICENSE](LICENSE)).
