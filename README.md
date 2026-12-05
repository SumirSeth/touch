<p align="center">
  <img src="app/assets/icon.png" width="96" height="96" alt="Touch logo">
</p>

<h1 align="center">Touch</h1>

<p align="center">
  <b>Custom touchpad gestures for Windows.</b>
</p>

<p align="center">
  <a href="https://github.com/SumirSeth/touch/releases/latest"><img src="https://img.shields.io/github/v/release/SumirSeth/touch?style=flat-square&color=0891b2" alt="Latest release"></a>
  <a href="https://github.com/SumirSeth/touch/releases"><img src="https://img.shields.io/github/downloads/SumirSeth/touch/total?style=flat-square&color=059669" alt="Downloads"></a>
  <a href="https://github.com/SumirSeth/touch/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/SumirSeth/touch/ci.yml?branch=main&style=flat-square" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/SumirSeth/touch?style=flat-square" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078d4?style=flat-square" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/made%20with-Rust-b7410e?style=flat-square" alt="Made with Rust">
</p>

<p align="center">
  <a href="https://github.com/SumirSeth/touch/releases/latest"><b>Download</b></a> ·
  <a href="#features">Features</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

<p align="center">
  <img src="docs/screenshots/edge-dark.png" width="720" alt="Touch settings window, dark theme">
</p>

Slide along an edge to change the volume, hold a corner to pause music, swipe with three fingers to switch tabs, and
choose what every gesture does.

Windows gives Precision Touchpads a handful of fixed 3- and 4-finger gestures. Touch adds edges, corners, pinches and
twists, and each of them can do whatever you like. Pointer movement, scrolling and clicks stay exactly as Windows
does them.

Touch is one native Rust executable. It runs headless in the tray at about 13 MB and uses no CPU while idle. It has no
telemetry. Its only network access is a daily check for a new release on GitHub, which you can turn off.

## Features

### Gestures

| Gesture | Default |
| --- | --- |
| Slide one finger along the **right / top / bottom / left edge** | Brightness / volume / seek video / none |
| **Hold** one finger still in a **corner** | Top-left: play/pause. Top-right: mute |
| **3- and 4-finger swipes** up, down, left, right | None |
| **3- and 4-finger taps** | None |
| **4-finger twist**, like turning a knob | Volume |
| **5-finger pinch** in / out | Task View |
| **5-finger twist** clockwise / anticlockwise | Reopen tab / close tab |

### Actions

- **Presets**: Task View, show desktop, switch or create virtual desktops, snap and minimise windows, Alt+Tab,
  close/reopen/next/previous tab, back/forward, copy/paste/undo/redo, search, notifications, quick settings,
  screenshot, lock, File Explorer and media keys.
- **Any keyboard shortcut**: record it by pressing the keys.
- **Launch an app or file**, or **open a URL**.
- **Continuous controls** for edges and twists: volume, brightness, seek, horizontal scroll, zoom, tabs, virtual
  desktops, or your own pair of shortcuts. Sensitivity and direction are adjustable.

### Also

- A native settings window drawn on the GPU with [GPUI](https://www.gpui.rs/). It follows your light or dark theme
  and accent colour, and opens only when you ask for it.
- A **Test** button for every action. A gesture's row lights up when you perform it, which helps when you're
  learning the gestures.
- **Updates**: a daily check, and **Update and restart** in Settings when a new version is out.
- Optional **3-finger drag**. From the tray you can pause gestures and turn on start with Windows.
- Settings are a readable JSON file.

<p align="center">
  <img src="docs/screenshots/corner-light.png" width="420" alt="Choosing an action, light theme">
  <img src="docs/screenshots/general-dark.png" width="420" alt="General settings, dark theme">
</p>

## Install

1. Download **`touch_X.Y.Z_x64-setup.exe`** from the [latest release](https://github.com/SumirSeth/touch/releases/latest)
   and run it. It installs for your user only and doesn't need administrator rights. An `.msi` is available for
   managed installs.
2. Touch opens its settings and puts an icon in the tray. Click the icon to open settings again. Right-click it for
   **Pause gestures**, **Start with Windows** and **Quit**.

> [!NOTE]
> Touch is not code-signed yet, so SmartScreen may say "Windows protected your PC". Select **More info → Run
> anyway**. Each release lists `SHA256SUMS.txt`, and every installer is built by GitHub Actions from the tagged
> commit.

**Requirements:** Windows 10 1809 or later, and a Precision Touchpad. Most laptops from the last several years have
one. To check, open *Settings → Bluetooth & devices → Touchpad*. If it says "Your PC has a precision touchpad",
you're set.

> [!IMPORTANT]
> Windows has its own 3- and 4-finger swipes and taps. If you give one of those to Touch, set the matching Windows
> gesture to **Nothing** under *Settings → Bluetooth & devices → Touchpad → Three-finger / Four-finger gestures*.
> Otherwise both run. Touch warns you when this applies, and the warning has a button that opens that page.

## FAQ

<details>
<summary><b>Does Touch replace the touchpad driver or hook into Explorer?</b></summary>

No. Touch only *listens* to the touchpad through the standard Raw Input API, alongside Windows. It acts by sending
ordinary keystrokes (`SendInput`), opening things with `ShellExecute`, and setting brightness through WMI. It installs
no drivers, hooks or injected DLLs, and needs no administrator rights.
</details>

<details>
<summary><b>A gesture does two things at once.</b></summary>

Windows is handling it too. Set the Windows gesture for that finger count to **Nothing** (see above).
</details>

<details>
<summary><b>Edge slides don't trigger.</b></summary>

Land your finger inside the edge strip, then slide along the edge. The strip is 6 mm wide by default; you can change
it under General. Landing in the middle and moving to the edge counts as normal pointer movement on purpose.
</details>

<details>
<summary><b>3-, 4- or 5-finger gestures don't fire, but edges and corners do.</b></summary>

Some touchpads send every finger in one report, and 0.1.0 read only the first finger. Update to 0.2.0 or later. If
gestures still don't fire, please [open an issue](https://github.com/SumirSeth/touch/issues/new/choose) with your
laptop and touchpad model.
</details>

<details>
<summary><b>How do I update?</b></summary>

When a new version is out, Touch adds **Update to Touch X.Y.Z** to its tray menu, and Settings shows it under
General. **Update and restart** downloads the new setup, checks it against the release's checksums, and installs it.
Touch checks once a day and never on a metered connection; turn that off under General. Installed with the `.msi`?
Download the new version from the [releases](https://github.com/SumirSeth/touch/releases) page.
</details>

<details>
<summary><b>Brightness doesn't change.</b></summary>

Brightness works on built-in laptop screens that support WMI brightness. External monitors usually don't.
</details>

<details>
<summary><b>Seek doesn't work in my video player.</b></summary>

Seek presses the Left and Right arrow keys, so the player must have focus. YouTube, Netflix, VLC and most other
players skip with those keys. For a player that uses other keys, choose **Custom keys**.
</details>

<details>
<summary><b>Where are my settings? How do I uninstall?</b></summary>

Settings live in `%APPDATA%\Touch\config.json`. Uninstall from *Settings → Apps → Installed apps*, then delete that
folder too if you want a clean slate.
</details>

## Build from source

You need Windows 10 or 11 x64, [Rust](https://rustup.rs) (stable, MSVC) and the
[Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the *Desktop development
with C++* workload, including a Windows SDK.

```powershell
git clone https://github.com/SumirSeth/touch
cd touch
cargo run -p touch          # debug builds keep a console for logs
cargo test --workspace      # recognisers are tested on synthetic frames; no touchpad needed
```

Quit an installed Touch from the tray first. Only one copy runs at a time, and a second launch only opens the first
one's settings.

To build the installers (NSIS `.exe` and `.msi`, written to `target/installers/`):

```powershell
powershell -ExecutionPolicy Bypass -File app/scripts/package.ps1
```

### How it works

`touch.exe` is a headless agent that holds the gesture engine and the tray icon. The settings window is the same
executable started with `--settings`, and it exits when you close it. The engine registers for Precision Touchpad
reports with `RIDEV_INPUTSINK` on its own thread. It turns each scan of the pad into a frame of contacts in
millimetres and feeds it to pure recognisers. Their events go to an action worker, which carries them out.

```
crates/engine/    gestures_engine: touchpad input, gesture recognisers, actions, config
app/              touch.exe: the tray agent, and the GPUI settings window (--settings)
app/vendor/gpui/  GPUI 0.2.2 with small Windows patches (see PATCH.md)
docs/             design notes and screenshots
```

The full design is in [`docs/app-spec.md`](docs/app-spec.md).

## Roadmap

Ideas, not promises. Upvote or comment on an issue if you want one:

- Per-app gesture profiles
- Code-signed installers and a winget package
- More gestures, such as 2-finger edge swipes and double taps in corners

## Contributing

Bug reports, gesture ideas and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first. Questions go
in [Discussions](https://github.com/SumirSeth/touch/discussions). Touchpads differ, so bug reports need your laptop and
touchpad model.

## License

[MIT](LICENSE) © Sumir Seth. GPUI is used under the Apache-2.0 license (`app/vendor/gpui/LICENSE-APACHE`).
