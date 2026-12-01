# What changed in the MISTER PLIS app

## 0.3.0 — 2026-12-01

- **The app runs the same version of MISTER PLIS as the lab's server.** Once paired, it installs the commit the server
  runs (MISTER PLIS 0.27.0 tells it at each sync), so updating the server updates every client. The new version is
  downloaded while MISTER PLIS keeps working, then the app asks once before restarting it. Before pairing, or when
  the server runs code GitHub doesn't have, the app follows its channel (stable or beta) as before.
- *Check for updates* installs in the background too, instead of stopping MISTER PLIS first.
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
