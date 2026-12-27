<div align="center">

# 📺 AirPlay Receiver for Linux

### Turn your Linux PC into an AirPlay receiver — mirror your iPhone, iPad, or Mac to the big screen.

A clean GTK4 app **and** a friendly command line, powered by a patched, up-to-date [UxPlay](https://github.com/FDH2/UxPlay) engine. One-command install. No cloud, no account, no dongle.

![version](https://img.shields.io/badge/version-1.15.0-blue)
![license](https://img.shields.io/badge/license-GPLv3-green)
![platform](https://img.shields.io/badge/platform-Linux-informational)
![desktop](https://img.shields.io/badge/Pop!__OS%20COSMIC-tested-success)

</div>

![AirPlay Receiver for Linux: a phone mirrored to a TV, next to the app window](docs/images/hero.png)

---

## ✨ What it does

Mirror an **iPhone, iPad, or Mac** screen (with audio) onto your Linux computer over your local Wi-Fi — the same way you'd AirPlay to an Apple TV. Great for a living-room HTPC, a conference-room display, or just showing something on a bigger screen without cables.

- 🪞 **Screen mirroring** with audio, over standard AirPlay
- 🔊 **Audio-only mode** — stream music/podcasts to your PC's speakers, no window
- 🖥️ **True fullscreen TV mode** — **double-click** the window (or press **F11** / **left-Alt+Enter**) for a borderless, black-background picture
- 🔒 **Optional password** — require a password before any device can cast
- 🏷️ **Clean device name** — shows a name you choose, not your computer's hostname
- 🖱️ **Two ways to use it** — a point-and-click app *and* a scriptable CLI
- 🚀 **Optional start at login** — flip one switch to run the receiver in the background every time you log in; flip it off to remove it
- 🧩 **Optional COSMIC panel applet** — start and stop the receiver from the top-right corner of Pop!_OS COSMIC
- 📦 **Self-contained** — bundles and builds a current, patched UxPlay engine; no hunting for the right version

> **Why not just install UxPlay from your distro?** Distro packages are often **years out of date** and fail to mirror from recent iPhones/iOS (you get an `invalid ntp_time` error and no video). This project builds a **current, patched** engine for you automatically.

---

## 🖼️ The app

A native **GTK4 / libadwaita** app that fits right into Pop!_OS COSMIC and GNOME, in your desktop's light or dark style. Settings are on the left, and the activity log is in a panel on the right:

- A **status card** at the top: whether a receiver is running (in the app or in the background), the name your devices will see, and one **Start** / **Stop** button
- **AirPlay**, always in view — the **Display name**, **Who can connect** (anyone on your network, or only with a password), **Open fullscreen** and **Low latency**
- **Advanced**, folded away with a one-line summary — **Audio only**, **Frame rate**, **Video output**, **Connection timeout** and **Connection diagnostics** (see below)
- **Start at login**, folded the same way — the optional background receiver (see below)
- The **Activity log** panel, with **Copy** and **Clear** buttons. Each line starts with the time it happened, so you can see how long a session lasted and when a device dropped. The **Log** button in the title bar shows it (▸ Log) or hides it (◂ Log), and the window widens or narrows to match. While the background receiver runs, its log shows here too.

Settings are saved as you change them.

![The app running beside the airplay-receiver command line](docs/images/gui-and-cli.png)

Prefer the terminal? `airplay-receiver open` and you're live.

![The Open, Password required and Audio only modes](docs/images/modes.png)

It follows your desktop's light or dark style:

![The app in dark and light styles](docs/images/themes.png)

<sub>App windows and terminal output are real captures, using sample names and a masked MAC address. The startup log in the app window is a replay of real `uxplay` output. The phone and TV pictures are illustrations.</sub>

---

## 💻 Supported systems

| System | Status |
|---|---|
| **Pop!_OS 24.04 (COSMIC)** | ✅ Primary target, fully tested |
| **Pop!_OS 26.04 (COSMIC)** | ✅ Expected to work (same `.deb`) |
| **Ubuntu 26.04 / 24.04 / 22.04** | ✅ Expected to work (same `.deb`) |
| **Linux Mint 22 (Cinnamon)** | ✅ Expected to work (same `.deb`) |
| **Debian 12+** | ✅ Expected to work (same `.deb`) |
| Zorin, other Ubuntu derivatives | ✅ Expected to work |
| Fedora / Arch / openSUSE | ⚙️ Not packaged yet — run from source (see below) |
| macOS / Windows | ❌ Use upstream [UxPlay](https://github.com/FDH2/UxPlay) directly |

The app and its **Start at login** switch work on every system above. On older releases (Ubuntu 22.04 and Debian 12 ship libadwaita 1.1/1.2) the app uses plain switches and text fields in place of the newer widgets.

Works on both **Wayland** (including COSMIC) and **X11** sessions. Fullscreen-by-double-click/F11 uses the X11 video window (the default output; works fine under XWayland on Wayland desktops).

**You'll need:** a GStreamer-capable GPU/driver (any normal desktop install has this) and your PC + Apple device on the **same Wi-Fi network**.

---

## 🚀 Install

### Debian / Ubuntu / Pop!_OS — the `.deb` (recommended)

Download the latest `airplay-receiver_*.deb` from the [Releases](../../releases) page, then:

```bash
sudo apt install ./airplay-receiver_1.15.0_all.deb
```

That's it. `apt` pulls the dependencies, and the package **compiles and installs the bundled UxPlay engine on first install** (a one-time ~1–2 minute build — that's why the build toolchain is listed as a dependency). When it finishes, look for **AirPlay Receiver** in your app launcher.

> The engine is installed to `/usr/local/bin/uxplay`. If you have an old distro `uxplay` (1.68.x), you can remove it with `sudo apt remove uxplay` — this package doesn't use it.

### Any Linux — from source

```bash
git clone https://github.com/crash101g/airplay-receiver.git
cd airplay-receiver
./scripts/install.sh      # installs the app to ~/.local and offers to build the engine
```

Or build the engine yourself at any time:

```bash
./scripts/build-uxplay.sh
```

### 🧩 COSMIC panel applet (optional)

On Pop!_OS COSMIC you can add a small applet to the right side of the top panel. Its icon is filled in while a receiver is running. Click it to turn the background receiver on or off, or to open the app.

It's a separate, native Rust applet that you build yourself; neither the `.deb` nor `install.sh` installs it. Install AirPlay Receiver first, get [Rust](https://rustup.rs) 1.93 or newer, then:

```bash
git clone https://github.com/crash101g/airplay-receiver.git
cd airplay-receiver
./scripts/install-applet.sh              # build it, install it to ~/.local, add it to the panel
./scripts/install-applet.sh --remove     # take it off the panel and uninstall it
```

The first build downloads and compiles COSMIC's toolkit, so it takes a while. To choose the applet's place yourself, use `--no-panel`, then add it in **Settings → Desktop → Panel → Configure panel applets**.

While the applet is running, the app window doesn't open when a device connects, even with **Show this app when a device connects** on, so the mirrored screen stays in front.

The applet starts the receiver with the settings saved in the app. If those ask for a password and none is stored for the background receiver, it tells you to start it from the app instead. Turning it off stops any running receiver, including one started from the app or a terminal. The app's updater doesn't update the applet: run `git pull` and the script again for that.

### Build the `.deb` yourself

```bash
./packaging/build-deb.sh          # → dist/airplay-receiver_<version>_all.deb
```

### 🔄 Updating

Open the main menu and choose **Check for Updates…** (or **About AirPlay Receiver**). The window shows your version and checks [Releases](../../releases) for a newer one. If there is one, press **Update**:

- **Installed from the `.deb`:** the app downloads the new `.deb` and installs it with `apt`, after asking for your password.
- **Installed from source:** the app downloads the new release and runs its `install.sh` for you. `airplay-update` still works too, and pulls the latest code into your git checkout.

When it's done, press **Restart now**. If a receiver was running in the window, it starts again on the new version. The app only contacts GitHub when you open this window.

---

## 🎮 Using it

![Start the receiver, choose it on your device, watch it on the big screen](docs/images/how-it-works.png)

1. Launch **AirPlay Receiver** (app grid) or run `airplay-receiver-gui`. Right-click the launcher for **Quick Start** (fullscreen, no password) or **Start Now** (no password), which start the receiver straight away.
2. Pick a **Mode** (Open is fine on a home network) and press **Start**.
3. On your iPhone/iPad/Mac: open **Screen Mirroring** and choose the name you set.
4. Once your screen appears, **double-click** the window (or **F11**) for fullscreen.

> 📱 A phone held in **portrait** mirrors as a tall, narrow image with black bars — that's correct. Rotate to **landscape** (or play a video) to fill the screen.

### ⏱️ Connection timeout

While you mirror, the receiver checks with your device every few seconds. If the device doesn't answer for the length of the **Connection timeout**, the receiver assumes it's gone and ends the session. That frees the receiver for the next connection.

| Setting | Good for |
|---|---|
| **1 minute** (default) | Most homes. Rides out normal Wi-Fi hiccups. |
| **15 seconds** | Shared rooms (meeting rooms, classrooms) where people take turns. A device that leaves frees the receiver quickly. |
| **3 minutes** | Weak or busy Wi-Fi, mesh networks, or carrying the phone around the house while it mirrors. |
| **10 minutes** | Very unreliable networks. A device that's really gone keeps the receiver busy for that long. |
| **Never** | Not recommended. A lost device leaves a frozen picture until you stop and start the receiver. |

A longer timeout only helps when the device goes quiet and then comes back. If your iPhone ends mirroring itself (for example when you stop it in Control Center), no timeout keeps the session. From the terminal, set it with `AIRPLAY_RESET=<seconds>`.

### 🩺 Connection diagnostics

If mirroring keeps dropping, turn on **Connection diagnostics** under **Advanced**. While you mirror, the Activity log then sums up the streaming reports your device sends, such as `Stream OK: 60 fps, 0 dropped frames/s, round trip 7 ms`. A **Stream OK** line appears every 30 seconds while all is well. A **Stream warning** line appears for every second the device drops 5 or more frames or reports packet loss. Warnings just before a disconnect point to Wi-Fi trouble. A drop with no warnings usually means the device itself ended the session, for example because it locked or switched networks. The full reports still go to the background receiver's journal (`journalctl --user -u airplay-receiver`). From the terminal, use `AIRPLAY_DIAGNOSTICS=1`.

### 🚀 Start at login (optional)

Want the receiver always ready, like an Apple TV? In the app, open the **Start at login** section and turn on **Run in the background**. From then on the receiver starts in the background every time you log in, with the settings you chose in the app. You don't need to open the app.

- **Background receiver** shows whether it's running, with a **Start now** / **Restart** button. **Stop** is in the status card, and the Activity log shows what it's doing.
- You can change settings while it runs. They're saved straight away, and the background receiver uses them once you press **Restart** (or at your next login).
- **Open fullscreen** applies to the background receiver too (good for a TV).
- **Show this app when a device connects** (on by default): when your iPhone, iPad or Mac starts mirroring to the background receiver, the app window opens, so you can see what's connected and stop it. With **Open fullscreen** on, the app opens minimized instead, so it doesn't cover the mirrored screen: click it in the taskbar to change settings or quit. Turn it off to keep the receiver completely out of sight.
- To remove it, turn **Run in the background** off. That stops the receiver and deletes the startup service. You can also turn the entry off in your desktop's own startup settings (*Startup Applications* on Ubuntu and Linux Mint, *Settings → Applications → Startup Applications* on COSMIC). The app picks up that change.
- If you press **Start** in the app while the background receiver is running, the app stops the background one first. It starts again at your next login.

From the terminal:

```bash
airplay-receiver service enable     # start in the background at every login
airplay-receiver service start      # start it now, too
airplay-receiver service status     # enabled? running?
airplay-receiver service logs       # follow its log
airplay-receiver service password   # set the password for "Password required" mode
airplay-receiver service disable    # stop it and remove the startup service
```

How it works: everything is per user and needs no `sudo`. Enabling it creates a systemd **user** service (`~/.config/systemd/user/airplay-receiver.service`) and a login entry (`~/.config/autostart/airplay-receiver-service.desktop`). At login, GNOME (Ubuntu), Cinnamon (Mint) and COSMIC (Pop!_OS) all run that entry. The entry passes your session's display to the service and starts it. systemd restarts the receiver if it crashes, and its log goes to the journal.

> The receiver needs your desktop session for its video window and your speakers, so it starts when you **log in**, not at boot. For a TV box that should come up by itself, turn on automatic login for your user.
>
> **Only with a password**: the app normally never saves your password, but the background service can't ask for one. When you enable it with a password, the password is stored in `~/.config/airplay-receiver/service-password`, readable only by you. Turning the startup service off deletes that file.

### CLI quick reference

```bash
airplay-receiver            # open mode (no password)
airplay-receiver locked PW  # require password "PW"
airplay-receiver audio      # audio only, no window
airplay-receiver tv         # reminder: double-click / F11 to go fullscreen
airplay-receiver status     # is a receiver running?
airplay-receiver stop       # stop it (including the background service)
airplay-receiver service …  # optional start at login (see above)
airplay-receiver --version
```

---

## 🔐 Security notes

AirPlay receivers are **network servers**. This one is **unauthenticated by default** (anyone on your network can cast), which is convenient at home but not for untrusted networks.

- Set **Who can connect** to **Only with a password** if others share your network.
- Keep it on a **trusted LAN**; don't expose it to the open internet.
- Discovery uses **mDNS** (UDP 5353); the control/stream ports are opened by UxPlay.

See [CREDITS.md](CREDITS.md) for the underlying engine and its own security posture.

---

## 🗑️ Uninstall

If you turned on **Start at login**, turn it off first (or run `airplay-receiver service disable`). Removing the package without that only leaves an inactive entry in your home folder, which is skipped at login.

```bash
sudo apt remove airplay-receiver          # remove the app
sudo apt purge  airplay-receiver          # also remove the built engine in /usr/local
```

If you added the COSMIC applet, remove it with `./scripts/install-applet.sh --remove`.

From a source install: delete `~/.local/bin/airplay-receiver*`, `~/.local/share/applications/airplay-receiver*.desktop`, and `/usr/local/bin/uxplay` if you built the engine.

---

## 🧯 Troubleshooting

| Symptom | Fix |
|---|---|
| Device doesn't see the receiver | Check firewall allows **mDNS (UDP 5353)**; `systemctl status avahi-daemon` |
| Connects, then `invalid ntp_time` and no video | Old UxPlay — run `sudo airplay-build-uxplay` to install the current engine |
| Mirror window won't go fullscreen | Use the **Resizable window (X11)** output; then **double-click** / **F11** |
| Picture is a narrow strip | Portrait phone — rotate to landscape |
| Mirroring drops after a while on its own | Raise **Connection timeout** to 3 minutes. Turn on **Connection diagnostics** and check the Activity log around the drop |
| Startup service doesn't start at login | `airplay-receiver service status`, then `airplay-receiver service logs`. Check that the entry is on in your desktop's Startup Applications |
| `Fontconfig error … out of memory` on launch | Harmless system warning; `fc-cache -rf` clears it |

---

## 🙌 Credits

This is a front-end and packaging layer. The actual AirPlay implementation is **[UxPlay](https://github.com/FDH2/UxPlay)** (GPLv3), derived from **[RPiPlay](https://github.com/FD-/RPiPlay)** and years of community reverse-engineering. Please star and support them. Full attribution in [CREDITS.md](CREDITS.md).

## 📄 License

**GNU GPL v3** — see [LICENSE](LICENSE). This project is GPLv3 to stay compatible with UxPlay.

## ⚖️ Trademarks

AirPlay®, iPhone®, iPad®, and Mac® are trademarks of Apple Inc. This project is independent and **not affiliated with or endorsed by Apple Inc.**; "AirPlay" is used only to describe compatibility.
