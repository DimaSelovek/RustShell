# RustShell Material Expressive — 0.5.0 Preview — Windows 11 x64

<p align="center"><a href="README.md">Русский</a> | <a href="README.en.md"><strong>English</strong></a></p>

**Current version: 0.5.0 Preview.** Windows 11 x64; no ARM64 package yet.

**[⬇ Download RustShell.exe for Windows 11 x64](https://github.com/DimaSelovek/RustShell/releases/download/v0.5.0/RustShell.exe)** · [Release](https://github.com/DimaSelovek/RustShell/releases/tag/v0.5.0) · [Source](https://github.com/DimaSelovek/RustShell/tree/main) · [Changelog](CHANGELOG.md) · [Build instructions](#credits-and-building)

**New in 0.5.0** — Smooth 0.7.0 integrated while retaining Classic/Islands, Liquid/Material, Mica, progressive blur, Explorer and Task Manager.

- Taskbar on any of four edges; independent island placement per monitor and mode, with an off switch for every island.
- CPU, RAM and GPU in one island (optional GPU); GPU temperature, VRAM and per-process usage.
- Virtual desktops, Win+X, laptop and Bluetooth battery levels, opt-in song lyrics, Start folders and alphabetical app list.
- More quick settings tiles, typo/layout-aware search, QR codes, OCR, hourly weather, download notices and app badges.
- Encrypted clipboard history, secret filtering and notification privacy controls. Removed the redundant third-party program chooser.
- Stability: fixed clipped volume/brightness overlays, hidden island layout and incorrect GPU process attribution. See [CHANGELOG.md](CHANGELOG.md) for the full list.

Classic Start follows its button when freely positioned; in Islands mode it expands from the apps group when floating panels are off. Classic and Islands save their placement independently. For the standard layout, enable “Start above its button” to keep islands in place. Right-click Start for quick tools or click the clock for a monthly calendar and daily agenda.

Bar settings let you adjust the screen edge gap, enable feathered live edge blur, and choose a search icon, short box, long box or no search shortcut. Search opens empty until a query is entered. Under Bar → Progressive blur, set the strength and choose whether blur increases towards the screen edge or inwards. It samples the live background without changing the reserved work area.

Appearance → Mica provides independent wallpaper colour intensity sliders for collapsed islands, expanded panels, File Explorer and Task Manager. Set a slider to 0% to keep the usual background. Reopen the tools to apply changes. Explorer uses Mica on its toolbar and sidebar and keeps the file list opaque. These effects require Windows 11 with transparency enabled and compositor support.

Volume and brightness have a separate popup that can appear over a full-screen window without revealing the bar. Enable both “Volume and brightness popup” and “Volume keys” to show only the RustShell indicator when pressing volume or mute keys. If either option is off, Windows handles those keys.

**New in 0.3.9:** click RU/EN in the status island to expand the list of available keyboard layouts and choose one. The menu preserves the active application's focus, and RustShell checks whether the input language actually changed. Win + Space remains available as a Windows shortcut.

RustShell brings together a taskbar, Start menu, window switcher, file manager and task manager in one Windows 11 application.

**Free positioning:** Settings → Panel. Drag islands along the screen with arbitrary gaps; their positions are saved. Weather and the monthly calendar expand from the status island, and CPU and RAM details expand from their corresponding island when floating panels are disabled.

**Settings → Appearance** switches between Material and Liquid while the shell is running. Material is the default in main, and Liquid remains available. Both designs live in the same main branch.

**Since 0.3.8**, Start expands from the apps island. In classic mode or with floating panels enabled, it opens from the Start button. Material supports light or medium blur in Appearance; Windows transparency effects must be enabled.

- Enable **Combine CPU and RAM** under Panel. Click the left half for CPU details and the right half for memory details. Both panels expand from the shared island.
- In Islands mode, drag blocks with the mouse. Hold Shift while dragging an app icon to move the entire apps group.
- Drag an app icon without Shift to reorder it. RustShell remembers the position even after the app closes and opens again. Pin an app from its context menu to keep the icon after closing it.

![Material Expressive bar](docs/expressive-bar.png)

**Settings → Panel → Taskbar layout** switches between Islands and Classic independently of Material/Liquid. Classic is a full-width taskbar with Start and apps centered, the tray and clock on the right, and widgets on the left. Material uses a shared background with adjustable blur; Liquid uses shared glass without shadows. Animations use Windows Composition. The former island order is preserved.

![Classic layout (dark)](docs/classic-bar.png)
![Classic layout (light)](docs/classic-bar-light.png)

Right-click the taskbar to switch back to islands. Select Never in auto-hide settings for persistent visibility; fullscreen protection remains enabled. Turn off **Reserve space for the panel** to let it float above normal windows.

Click a media cover or source icon to open the app playing the audio. The separate right-hand button pauses or resumes playback. The waveform slider supports seeking when the media app allows it. The waveform uses Windows Composition and stops when music is paused or animations are disabled.

| Start menu | Home panel |
| --- | --- |
| ![Search and pinned apps](docs/start.png) | ![Player and saved items](docs/player.png) |

Start allows searching apps, files and websites separately. The All filter is restored the next time it opens. The islands spread toward both screen edges when Start opens; on narrow screens, a separate centered popover is used. Clicking the clock opens an independent monthly calendar with events for the selected day. On startup, RustShell retries requesting background app tray icons.

**Settings → Appearance → Animation** controls animation speed and behavior. Springy mode adds a small bounce to panels and more responsive switches. Smooth removes the spring bounce. When Windows animation effects are disabled, transitions happen immediately.

![RustShell appearance options](docs/appearance.png)

Material uses opaque accent-colored surfaces and large controls. Liquid offers frosted or clear glass without shadows. Both modes show underlying windows between the outline and tint. The glass does not distort the contents of windows. Windows transparency effects are required.

Clicking the empty desktop to hide and restore windows has been moved into the separate [DesktopReveal](https://github.com/DimaSelovek/DesktopReveal) tweak. It works independently of RustShell; the Show Desktop button and Win+D retain their usual behavior.

The input-language indicator beside the clock shows the active window's language. Click it to choose a layout without opening Windows Settings. Explorer and Task Manager inherit RustShell's palette when launched from the shell unless an explicit WinRust appearance has been selected.

Both designs share one local profile, preserving the theme, accent and glass settings when switching. Only one shell instance runs at a time. WinRust's manually selected styles take precedence. The geometry of switches and button groups is based on [ExpressiveUI](https://github.com/edenkollcinaku/ExpressiveUI); UI elements are implemented in Rust for Windows.

Since 0.3.7, the RustShell island can be hidden from **Settings → General** or **Panel**. All its main functions remain accessible in Settings.

**Show Desktop:** click the separate monitor icon on the bar; click again to restore the windows it minimized. The button can be reordered. Windows' Win+D shortcut works independently. In Classic, a thin button at the right edge opens the desktop. Configure visibility under **Settings → Panel → Desktop · Win+D**.

| Shortcut | What opens |
| --- | --- |
| **Win+E** | Rust Explorer in the home folder |
| **Ctrl+Shift+Esc** | WinRust Task Manager |
| **Win** or **Ctrl+Esc** | Start menu attached to the apps panel |
| **Alt+Tab** | Window switcher |

Each replacement can be disabled independently. To try the interface first, open PowerShell in the download folder and run .\RustShell.exe --try. Windows keeps its taskbar and shortcuts in preview mode.

![RustShell settings panel](docs/panel.png)

## Running RustShell

Only **RustShell.exe** is needed. Exit the previous version using Exit RustShell, then double-click the new executable. The panel, file manager and task manager all use the same file. Each window has its own process, so multiple RustShell.exe entries may appear in Task Manager. Open the file manager separately with RustShell.exe --files, or Task Manager with RustShell.exe --tasks. This preview build is unsigned. No installer, administrator privileges or reboot are required for normal launch.

## First steps

On its first normal launch, RustShell hides the native Windows taskbar and enables its own Start and window switcher. Click the **RustShell** leaf icon on the bar to toggle each replacement separately. Your choices are retained. Launching RustShell.exe again opens its panel.

- **Greeting** restores the time-of-day greeting. The idle panel is hidden by default, appearing for music, timers and notifications when needed.
- **Win** or **Ctrl+Esc** opens Start beside the app icons. Press Win again or Esc to close it. The Start button remains available when shortcut replacement is off.
- **Alt+Tab** switches windows. Hold Alt for thumbnails, Tab or Shift+Tab to select, and release Alt to switch. Esc cancels. A quick press switches without thumbnails.
- **Hide Windows taskbar** controls the original taskbar's visibility. Turn it off or exit RustShell to restore the original taskbar. Windows Explorer continues running.
- **Default folder explorer** (General → Windows) opens ordinary filesystem folders in Rust Explorer for the current user. While the bar runs, “Show in folder” can pass it the selected file directly for Downloads, Desktop, Documents, Pictures, Videos and Music. System Explorer is retained. Keep the executable in a permanent folder and disable this setting before moving it. Turn the switch off or run `RustShell.exe --restore-explorer` to restore the previous handler; `--restore` also undoes this setting.

## Restore Windows

Choose **Exit RustShell** or run .\RustShell.exe --restore in PowerShell in the program folder. If the panel is unavailable, press Win+R and enter the full path to RustShell.exe followed by --restore. This exits the shell and restores the Windows taskbar, keeping settings. No reboot is required.

A separate guard process attempts to restore the taskbar after a crash. If the guard cannot start, RustShell stays in preview mode. Close the running instance and use .\RustShell.exe --try to launch without shortcut interception or taskbar replacement.

## Other features

- **Files** opens the home folder in Rust Explorer. Ctrl+F searches within a folder.
- **Start** opens search. Enter at least two characters to search for files. Select a folder or Show in folder to open Rust Explorer. Files open in their registered apps.
- **Processes** opens WinRust Task Manager. Some protected process information may require elevated privileges; normal view mode is sufficient to get started. Manual commands in the optimization tab can change Windows settings.
- **Auto-idle** defaults to 30 seconds without bar interaction; 10 seconds and 2 minutes are also available. Selecting a time enables the timer; the switch disables it. The selection is saved.
- Idle mode stops polling widget metrics for CPU, RAM, disks and networking, and pauses waveform analysis and periodic AI-limit refreshes. Other open Smooth panels delay idle mode. Moving the pointer over the bar resumes measurements. Waiting means the module is not currently needed, such as when no music is playing.
- **Exit RustShell** removes the bar. The fallback PowerShell command is .\RustShell.exe --quit. Open applications, music and Windows services keep running. Explorer and Task Manager can be closed separately.

## Autostart and updates

- Enable **Autostart** in the RustShell island or General settings. It adds only the current RustShell executable to the current user's startup; disabling it removes that entry. RustShell.exe --restore also disables autostart.
- **Auto-update** checks published releases, including previews, only in DimaSelovek/RustShell. After two minutes of idle time, outside fullscreen and games, it downloads the canonical RustShell.exe, checks its size and SHA-256 against GitHub and updates the app. The old executable is retained for automatic rollback if startup fails. Configuration stays in place.
- Both are off by default and excluded from CFG export. Each user enables them manually. Check for an update in **Settings → About**. Updating is unavailable in preview mode.
- Since 0.3.7, the updater is built into RustShell.exe and uses only the canonical RustShell.exe release asset. For manual migration from older versions, exit RustShell and launch the new downloaded executable. Local configuration is retained.
- For future releases, attach one Windows executable, RustShell.exe from dist, the source archive, and SHA256SUMS.txt. GitHub must report the executable's SHA-256. Tags use the vX.Y.Z format.

## Transferring settings

Download the source archive and use Export-CFG.cmd and Import-CFG.cmd in cfg-tools. Export includes portable settings, including taskbar layout. Import merges them into the local config and creates a backup. Close RustShell and all built-in app windows before importing. Drag the CFG onto Import-CFG.cmd, then launch RustShell.exe. Personal data (paths, pinned apps, accounts and calendars) is not exported.

## Preview limitations

Task Manager may ask whether it should remain in the tray on first close. Choose No to exit it when its window is closed.

Search uses WinRust's index when available, supplemented by Windows Search. If WinRust returns no matches, up to 1024 top-level entries in each of Desktop, Downloads and Documents are checked. Redirected folders may not be found. The NTFS indexing service is not bundled.

Win+V and Win+S can be enabled separately in Shortcuts; Win+Tab remains with Windows. Native shortcuts may take precedence in fullscreen games or elevated windows. Replacement works only while RustShell is running. It does not install WinRust, add autostart without explicit opt-in, or replace explorer.exe. Panel language follows the Windows language and can be changed manually under General. WinRust applications use their own appearance and Windows language.

The Saved panel has a fixed height when switching tabs or adding entries. If clipboard history is disabled, enable it from the button in the empty list; copied data stays local.

Panel configuration is stored in %LOCALAPPDATA%\RustShell\Preview. Clipboard history, code recognition, clipboard screenshot capture and auto-updates are off by default. WinRust components may share their normal configuration files with an existing WinRust installation.

## Credits and building

The shell is based on [Smooth](https://github.com/fursonek/smooth/tree/2af463db7d2f336667e2112b9eeb0d518ac9e263) (GPL-3.0-only) and [WinRust](https://github.com/HuhDept/WinRust/tree/6c141464bc0a1adb63ffa5019b7eaadcb4c51c10) (MIT OR Apache-2.0). The modified RustShell shell is distributed under GPL-3.0-only. Project licenses are included.

Building requires Git, Rust MSVC x64 (tested with 1.101.0), Visual Studio Build Tools with C++ and Windows SDK. Run .\build.ps1 in PowerShell from the repository root. The output is RustShell-0.5.0-Expressive\RustShell.exe.

Source trees are included in the repository. The [RustShell panel](sources/smooth/crates/shell/src) uses the [file manager](sources/WinRust/plugins/rust-explorer) and [task manager](sources/WinRust/plugins/rtaskmgr-win32) as local dependencies. The build script compiles sources from sources/. Patches in patches/ compare version 0.3.3 with upstream projects. Cargo downloads dependencies on the first build. Use -Offline to build from local sources and Cargo cache. Use -Test to run tests; some require an interactive Windows session.

Concept and testing: DimaSelovek. Integration and development with Astra/Codex.
