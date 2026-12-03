# Installing MISTER PLIS on your computer

*For everyone in the lab. Ask whoever runs the lab's MISTER PLIS server for the installer, the server's address, and
your account (your name and password on the server).*

## 1. Install

**Mac** (Apple Silicon or Intel, macOS 11 or newer)

1. Open `MISTER PLIS_<version>_universal.dmg` and drag **MISTER PLIS** into **Applications**.
2. The first time, macOS says it *can't check the app for malicious software* (the app isn't signed with an Apple
   developer certificate). Open it anyway:
   - **macOS 15 and newer:** open the app once (it is refused), then **System Settings → Privacy & Security**, scroll
     down to *"MISTER PLIS" was blocked…* and click **Open Anyway**, then confirm with your password.
   - **macOS 14 and older:** in Applications, **right-click** (or Control-click) MISTER PLIS → **Open** → **Open**.

   This is needed only once.

**Windows** (Windows 10 or 11, 64-bit)

1. Run `MISTER PLIS_<version>_x64-setup.exe`.
2. Windows SmartScreen says *Windows protected your PC* (the installer isn't signed). Click **More info → Run anyway**.
3. The installer puts MISTER PLIS in your user account (no administrator needed) and adds it to the Start menu.

## 2. The first start

1. Choose **Stable** (recommended) or **Beta** (newer, for those who help test).
2. The app downloads MISTER PLIS and its packages (about 150 MB, a few minutes). This needs the internet once; after
   that MISTER PLIS starts without any network.
3. MISTER PLIS opens on its **Lab server** page (until it is connected, nothing else is there). On the lab's network
   the lab's server is found by itself and its address filled in; elsewhere (over a VPN, say) type the address you
   were given (e.g. `192.168.1.20:8000`). Type your name and password, check the name for this computer (your
   computer's own, filled in), then **Connect**.

That's all: your jobs from the server come to your computer, and what you run here goes to the server whenever your
computer reaches it.

## 3. Using it

- **Everything works as on the server's pages.** The tools run on your computer, offline too.
- **Tools that need the server** (e.g. Blender render) show *Waiting for the lab's server* until your computer reaches
  it; then they run there, and the results come back here by themselves.
- **Lab server** (sidebar): whether everything is sent, *Sync now*, the queue of what waits for the server (jobs,
  labels to print, reagent changes, additions to Time Machine; one can be taken out before it is sent), how many jobs
  this computer keeps (the newest 100 by default; older ones stay on the server and its backup — *Bring here* gets one
  back), your jobs on the lab's server while it is reachable, and *Stop syncing*.
- **Feedback** (the glowing button in the top bar) goes to the lab's server's Feedback list, at once or with the next
  sync.
- **Settings** here holds only this computer's own (You, Exports & printing); the lab's settings are on its server.
- **Closing the window** keeps MISTER PLIS running (and syncing) in the menu bar / tray. Its icon's menu: *Open
  MISTER PLIS*, *Open the lab's server in the browser*, *Sync now*, *Check for updates*, *Stable / Beta* (greyed out once connected: the computer then runs the lab
  server's version), *Start at login*, *Quit*. Its line says what still waits to be sent.

## 4. When something is wrong

- **"Away from the lab's server"** (older versions: *"The lab's server can't be reached"*): your computer isn't on a network that reaches the server (the lab's network,
  or the VPN your lab uses). Nothing is lost: everything waits and is sent later.
- **"This version of MISTER PLIS needs a newer MISTER PLIS app"**: the lab's server was updated past what your app
  can run. Ask for the newest installer and install it over the old app; nothing is lost, and meanwhile the computer
  keeps the version it had.
- **MISTER PLIS doesn't start**: the icon's menu → **Show the log files**, and send `client-app.log`,
  `client-app-shell.log` and `client-install.log` to whoever runs the server.
- **A new computer, or a lost one:** on the server's pages, **Settings → People → Devices** lists your computers;
  remove the lost one there. On a new computer, install and connect as above: your jobs come back from the server.
- **Removing the app:** delete it (Mac: from Applications; Windows: *Settings → Apps*), then the folder
  `~/Library/Application Support/MISTER PLIS Client` (Mac) or `%LOCALAPPDATA%\MISTER PLIS Client` (Windows). Jobs not
  yet sent to the server are in that folder: sync first.
