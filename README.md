<div align="center">

<img src="icons/128x128@2x.png" width="104" height="104" alt="Emploidle: a desktop window with a mouse pointer">

# Emploidle

**Emploidle** (*employee* + *idle*) is a free, open source desktop app that keeps your computer active: it moves the cursor, reads browser tabs and reviews code in the windows you already have open, and steps aside the moment you touch the keyboard or mouse.

[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/khasky/emploidle?color=blue)](https://github.com/khasky/emploidle/releases/latest) [![GitHub issues](https://img.shields.io/github/issues/khasky/emploidle)](https://github.com/khasky/emploidle/issues) [![Downloads](https://img.shields.io/github/downloads/khasky/emploidle/total)](https://github.com/khasky/emploidle/releases) [![Build](https://github.com/khasky/emploidle/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/khasky/emploidle/actions/workflows/build.yml) ![Platforms: Windows, macOS, Linux X11](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20X11-blue) [![Sponsor](https://img.shields.io/badge/sponsor-%E2%9D%A4-ea4aaa.svg?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/khasky) [![Emojery](https://api.emojery.app/badge/github/khasky/emploidle.svg)](https://emojery.app/react?t=github/khasky/emploidle)

[Features](#features) · [Install](#install) · [Quick start](#quick-start) · [Schedule](#schedule-and-startup) · [Platforms](#platform-notes) · [Build from source](#build-from-source-and-development) · [Contributing](#contributing) · [Support](#support) · [License](#license)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshots/dark-main.png">
  <source media="(prefers-color-scheme: light)" srcset="screenshots/light-main.png">
  <img src="screenshots/light-main.png" width="360" alt="Emploidle main screen with automatic activity and weekly schedule controls">
</picture>

<p><sub>Application interface with demonstration data. Screenshots follow your light or dark theme.</sub></p>

</div>

## Features

Activity that looks like real work, in apps you already use, and never in your way.

- 🔀 **Varied activity** — Emploidle starts in the window you left in front, then spends most of its time in the browser: 8–15 minutes per stop, switching tabs and scrolling. Between browser stops it works in another app for 4–10 minutes or shows the desktop for 1–2 minutes. Browser tabs rotate, and browser reading and VS Code reviews run as complete scenarios.
- 🔍 **Automatic window discovery** — open applications become available on their own: no window lists, no permissions to configure, no practice documents.
- 🧠 **Application-aware actions on Windows** — read existing browser tabs with smooth scrolling and a faster return, briefly select and clear visible text, or review VS Code Extensions, Explorer, folders and project files, restoring the editor's state afterward.
- ✋ **Steps aside for your input** — physical keyboard or mouse activity interrupts the current action. It resumes after a configurable idle delay (2 minutes by default), and a global shortcut stops it immediately.
- 🛡️ **Keeps running** — an interrupted action or a view that cannot be restored is skipped, and activity carries on. Every stop and error goes to a log file you can read later.
- 📅 **Weekly schedule** — pick days, start and finish times, including overnight shifts, and optionally launch at login.
- 🔄 **Tray controls and signed updates** — start, stop or reopen the window from the tray. Updates are verified before they install, with download progress and a restart button.
- 🌙 **Light, dark or system theme** — switch it at the bottom of the window; the choice is saved with your preferences.

<details>
<summary><b>More screenshots: schedule, paused activity and updates</b></summary>

**Weekly schedule**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshots/dark-schedule.png">
  <source media="(prefers-color-scheme: light)" srcset="screenshots/light-schedule.png">
  <img src="screenshots/light-schedule.png" width="400" alt="Monday through Friday schedule from 09:00 to 18:00, a 120-second resume delay and launch at login turned off">
</picture>

**Paused activity**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshots/dark-paused.png">
  <source media="(prefers-color-scheme: light)" srcset="screenshots/light-paused.png">
  <img src="screenshots/light-paused.png" width="360" alt="Activity paused while the main window is open, with Stop available">
</picture>

**Application update**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshots/dark-update.png">
  <source media="(prefers-color-scheme: light)" srcset="screenshots/light-update.png">
  <img src="screenshots/light-update.png" width="360" alt="An available application update with Update and restart and Later controls">
</picture>

</details>

## Install

### From GitHub Releases

Download an installer from [GitHub Releases](https://github.com/khasky/emploidle/releases/latest). Filenames begin with `Emploidle-<version>`.

| Platform | Package | Installation |
| --- | --- | --- |
| Windows x64 | `-win-x64-setup.exe` | Run the installer. |
| macOS Apple Silicon | `-mac-arm64.dmg` | Open the disk image and drag Emploidle to Applications. |
| macOS Intel | `-mac-x64.dmg` | Open the disk image and drag Emploidle to Applications. |
| Linux x64, X11 | `-linux-x64.AppImage` or `.deb` | Make the AppImage executable and launch it, or install the package. |

See [Platform notes](#platform-notes) for permissions and session requirements.

### Updates

On startup Emploidle checks GitHub Releases for a newer version. Choose **Update and restart** to download, verify and install it, or **Later** to keep working. A failed download or installation shows an error and a **Retry** button; offline checks leave the application usable.

Builds released before updater support need one manual installation of a newer version.

## Quick start

1. Open the applications you want to use, then launch Emploidle.
2. Press **Start**. The main window hides to the tray and activity begins; new windows are discovered automatically.
3. Use **Stop** in the window or tray menu to finish, or press **Ctrl + Alt + Escape** globally. On macOS, use **Control + Option + Escape**.

### Automatic activity

| Application or capability | Available actions |
| --- | --- |
| Open foreground windows | Curved cursor movement and hovering; accessible content rows are preferred. |
| Recognized document apps, supported sites and IDEs on Windows | Focus the window and scroll native accessibility controls, restoring the original scroll position after reading. |
| Existing tabs in supported Chromium browsers | Choose another tab, save its scroll position, scroll smoothly toward the bottom and return faster, or briefly select and clear visible text. Long and infinite pages use a bounded reading interval. Ambiguous tab identities are skipped. |
| VS Code and compatible editors on Windows | Review Extensions and Explorer, expand project folders, then visit several unopened text files. Scroll only inside the created editor tabs and close them afterward. Existing tabs, previews, group selections and folder states are preserved. The editor must already be running. |
| Supported mail inbox and sent-message lists | Scroll the list and return without opening messages or selecting text. Views that can mark messages read merely by activation are skipped. |
| Other communication views and unrecognized applications | Hover in an already active window; no message opening or typing. |
| The desktop on Windows | Show the desktop, move the pointer around it and click empty space, never an icon. |

Actions depend on the controls each application exposes; unsupported actions are skipped. If you change a view while Emploidle is working in it, your newer position is kept and activity moves on. Opening a temporary page can still affect the site's viewing history or activity log. Emploidle never types into external documents or forms.

### Window and tray controls

| Action | Result |
| --- | --- |
| Open the main window while running | Activity pauses; **Stop** remains available. |
| Close or minimize the main window to the tray | Running activity resumes. |
| Tray → **Show window**, **Start** or **Stop** | Control activity without leaving Emploidle open on the desktop. |
| Tray → **Quit** | Exit the application. |
| Green tray icon | Activity is enabled, including scheduled runs. |
| Orange tray icon | Paused for physical input, the open main window or a manual Stop. |
| Original blue tray icon | Not yet started or stopped automatically at the scheduled finish. |

## Schedule and startup

Choose the days and set **Start** and **Finish** under **Schedule**, then press **Apply**. The schedule follows the system's local time, and Emploidle must stay open in the tray for it to run. Selected days mark when a shift starts: a Friday overnight shift finishes on Saturday even when Saturday is unchecked.

| Setting or action | Behavior |
| --- | --- |
| `00:00`–`00:00` or no selected days | Scheduling is disabled. |
| Different start and finish times | A shift on each selected day, including shifts that cross midnight. |
| Manual **Stop** during a shift | Suppresses the rest of that shift; the next shift starts automatically. |
| Manual **Start** outside a shift | Runs until **Stop** or the next scheduled finish. |
| **Resume after inactivity (seconds)** | How long activity waits after your last keyboard or mouse input: 1–99999, 120 by default. |
| **Start with system** | Launches in the background at user login; off by default. |

### Settings and log

Preferences and the log file live in the application's config directory:

| Platform | Directory |
| --- | --- |
| Windows | `%APPDATA%\com.khasky.emploidle\` |
| macOS | `~/Library/Application Support/com.khasky.emploidle/` |
| Linux | `~/.config/com.khasky.emploidle/` |

`emploidle.log` records starts, stops, schedule events, skipped actions, restoration errors and internal failures. Past 5 MB it moves to `emploidle.log.old`.

## Platform notes

| Platform | Requirements and limits |
| --- | --- |
| **Windows** | Native controls use the built-in Windows PowerShell UI Automation provider. Restorable scrolling, Chromium tab controls and IDE trees require compatible accessibility providers. Protected windows can reject access or focus changes. |
| **macOS** | Enable **Accessibility** and **Input Monitoring** under System Settings → Privacy & Security. Window discovery requires Accessibility; **Start** requests Input Monitoring when needed. Secure Input can restrict monitoring in protected applications. |
| **Linux** | Requires an **X11** session with XInput 2 and XTEST devices. Wayland is unsupported because global window control and physical input monitoring cannot be guaranteed through XWayland. |

Restorable scrolling, browser tabs and IDE tree actions currently require Windows. macOS and Linux support automatic discovery and cursor activity.

## Build from source and development

### Tech stack

- [Rust](https://www.rust-lang.org/)
- [GPUI Kit](https://crates.io/crates/gpui-kit) for the interface
- [enigo](https://crates.io/crates/enigo) for simulated input
- [cargo-packager](https://github.com/crabnebula-dev/cargo-packager) for installers
- Node.js for development and release tooling

### Prerequisites

- The [Rust toolchain](https://rustup.rs)
- [Node.js](https://nodejs.org/) 22 or newer
- [pnpm](https://pnpm.io/installation) 9.15.4, pinned via `packageManager` in `package.json`
- cargo-packager: `cargo install cargo-packager --locked`
- On Linux, the X11, Wayland, xkbcommon, Vulkan and fontconfig development packages listed in the [build workflow](.github/workflows/build.yml)

### Clone & install

```sh
git clone https://github.com/khasky/emploidle.git
cd emploidle
pnpm install
```

### Run and build

```sh
pnpm dev:desktop      # run a debug build
pnpm build:desktop    # release binary and installers → target/packager/
```

Local builds do not need the updater signing key.

### Testing

```sh
pnpm check:versions
pnpm lint
pnpm lint:workflow
pnpm test
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Native Windows checks need an unlocked desktop without simultaneous keyboard or mouse input. After building the debug application, run:

```powershell
cargo build --locked
pnpm test:windows
node scripts/windows-vscode.mjs
```

The VS Code check needs an installed editor. It uses a separate workspace, profile and extension directory with extensions and autosave disabled, and closes the editor afterward.

### README screenshots

```sh
pnpm screenshots
```

The ignored `screenshots` test in `src/ui.rs` opens the real window for each theme and state with demonstration data, renders it at the display's scale and writes the images to `screenshots/`. It does not read your open windows, change startup settings or run activity. Capture currently runs on Windows only and briefly shows windows at the top-left corner of the screen.

### Versioning and releases

Commit messages and pull request titles follow [Conventional Commits](CONTRIBUTING.md#commit-messages). `pnpm release` derives the next version and [CHANGELOG.md](CHANGELOG.md) from commits and keeps `package.json`, `Cargo.toml` and `Cargo.lock` in sync. A pushed `v<version>` tag builds installers for Windows, Linux and macOS and prepares a draft GitHub Release. See the [release guide](docs/releasing.md) for signing, updater artifacts and publishing.

<details>
<summary><b>Implementation details: native activity and restoration</b></summary>

Windows accessibility inspection identifies visible controls, browser domains, scroll percentages and native element identities. Scrolling records the exact control and its before/after positions; restoration proceeds only while the view still matches the action's result. Tab cleanup addresses the created tab by its native runtime identity and preserves a user-selected different tab. VS Code reviews use the same identities to restore the sidebar and editor selection, avoid replacing existing preview tabs, and keep an editor that has acquired user edits.

Existing HTTP and HTTPS tabs are identified through native accessibility controls without first activating them. Browser reading preserves the original scroll position and existing text selections. Mail list routes stay available for scrolling; conversation and notification routes are excluded when activation can change read states. These checks depend on the site's route and accessibility provider, so unknown sites cannot get a universal read-state guarantee. No extension or service credentials are required.

</details>

<details>
<summary><b>Implementation details: process names and startup registration</b></summary>

Each launch generates a random 15-character process name, also used for the window title and tray tooltip. The text inside the window keeps the Emploidle name. If setting the random name fails, the application exits before starting its activity worker or window.

- **Windows:** the launcher briefly runs as `emploidle.exe`, starts a copy with a random `.exe` filename in the temporary directory's `emploidle-processes` folder, then exits. The copy omits the version resource so Task Manager shows its random filename. Arguments and the working directory are preserved. Unlocked copies from earlier runs are removed on the next launch.
- **Linux:** changes the kernel process name through `/proc/self/comm`, visible in tools such as `ps -o comm`. The executable path and command line keep their original names.
- **macOS:** changes the kernel process name through `kern.procname`, preserving the application bundle and its signature. Views based on bundle metadata or command-line arguments may still show Emploidle.

Launch at login uses HKCU Run on Windows, a LaunchAgent on macOS or XDG autostart on Linux. Windows registration points at the original installed executable, not its renamed copy.

</details>

## Contributing

Contributions are welcome — bug reports, feature requests and pull requests. See [CONTRIBUTING.md](CONTRIBUTING.md) for commit conventions and verification commands, and report bugs or request features through [GitHub Issues](https://github.com/khasky/emploidle/issues).

## Support

If **Emploidle** is useful to you, you can support development:

- [GitHub Sponsors](https://github.com/sponsors/khasky)
- [Patreon](https://www.patreon.com/khasky)
- [Ko-Fi](https://ko-fi.com/khasky)

## License

This project is licensed under MIT. See the [LICENSE](./LICENSE) file for details.
