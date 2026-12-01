# What changed in the MISTER PLIS app

## 0.3.3 — 2026-12-01

Windows does what the Mac app does:

- **No MISTER PLIS left running unseen on Windows.** There a version's `python.exe` is a launcher that runs the real
  Python as a child of its own; when MISTER PLIS had to be stopped at once (it didn't answer in time when it started,
  or didn't stop within 10 seconds) only the launcher was stopped, and the real one went on, on the same folder, beside
  the next one the app started. The app now stops the whole tree, as it already did on a Mac.
- **A click on the tray icon opens the window on Windows;** a right click opens the menu. (A Mac's menu bar icon still
  opens its menu on a click; the Dock icon opens the window.)
- **A smaller Windows app:** its Python leaves out what MISTER PLIS never uses, as on a Mac (Tk/IDLE, 2to3, its own
  pip): 41 MB instead of 70 MB.
- The setup page leaves room for the window buttons only on a Mac, where the window has no title bar.
- An old version that can't be deleted completely (Windows keeps a file in use) is never taken for an installed one.

## 0.3.2 — 2026-12-01

- The app's log (`instance/logs/client-app-shell.log`) says how long MISTER PLIS took to start and to stop.

## 0.3.1 — 2026-12-01

- **"Restart now" no longer starts MISTER PLIS twice.** The page shown while it restarts started a second copy on the
  same folder; the two then got in each other's way at sync ("HTTP 500").

## 0.3.0 — 2026-12-01

- **The app runs the same version of MISTER PLIS as the lab's server.** Once paired, it installs the commit the server
  runs (MISTER PLIS 0.27.0 tells it at each sync), so updating the server updates every client. The new version is
  downloaded while MISTER PLIS keeps working, then the app asks once before restarting it. Before pairing, or when
  the server runs code GitHub doesn't have, the app follows its channel (stable or beta) as before.
- *Check for updates* installs in the background too, instead of stopping MISTER PLIS first.
- **Updates in seconds, without a second copy of the packages.** When a new version of MISTER PLIS has the same
  `requirements.lock` as one already installed (most updates), its Python environment is taken over from that one
  instead of installed again: on a Mac as copy-on-write clones (about 35 MB on disk instead of 360 MB), elsewhere as
  hard links. A taken-over environment that doesn't start is installed as before.
- What the app does while preparing MISTER PLIS (and why an update didn't install) is kept in
  `logs/client-app-shell.log`; it was shown only in the window before.
- **Called "MISTER PLIS" everywhere,** not by the repository's name: the program inside the app (Activity Monitor,
  Windows' task bar and Task Manager) was `mister-plis-client`. *Start at login* follows the new name by itself.
- **The lab's server is found by itself** on the lab's network (MISTER PLIS 0.28.0, Lab server page).
- **A smaller app: about 70 MB instead of 210 MB on a Mac.** The Python inside it leaves out what MISTER PLIS never
  uses (three copies of the interpreter where one does, libpython, Tk/IDLE, 2to3, its own pip).
- MISTER PLIS stops when the app is gone (crashed, killed, or `tauri dev` stopped), instead of running on unseen beside
  the next one (with MISTER PLIS 0.27.0).

## 0.2.0 — 2026-11-30

- A notification when jobs that ran on the lab's server have come back; the icon's status every 15 seconds.
- "Client" and "server" throughout the docs; no made-up names in them.

## 0.1.0 — 2026-11-29

- The first version: Python inside the app; MISTER PLIS's code from GitHub (stable or beta, chosen at the first
  start), installed beside the version before it and switched back when a new one doesn't start; MISTER PLIS run on
  this computer only (role = "client", a launch secret); the window, and the menu bar / tray icon with *Sync now*,
  *Check for updates*, the channel, *Start at login*, the logs and *Quit*. macOS (universal) and Windows x64.
