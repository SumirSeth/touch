# Touch: release app spec (v1)

A small Windows tray app that adds custom Precision Touchpad gestures and lets the user choose what each gesture does.
It works alongside Windows' own touchpad handling: pointer movement, scrolling and clicks stay Windows'. It has no
animations or overlays.

Touch started as a C# prototype (in history at commit 0e3af09, under `trackpad/gestures/`), which was the reference for
raw-input decoding, the recognisers, WMI brightness and key injection. Touch uses no third-party shell mods, hooks or
injected DLLs. Ordinary crates are fine.

Product name: **Touch** (repo `SumirSeth/touch`, versions x.y.z starting at 0.1.0; keep it in one place per file type:
the `PRODUCT_NAME` const in the app, the packager config, and the `APP_NAME` const in the engine).

## Stack and layout

Rust throughout. The settings window uses **GPUI** (Zed's GPU-accelerated UI framework; DirectX 11 on Windows), no
webview. The tray icon uses the `tray-icon` crate (or plain `Shell_NotifyIconW`) driven from GPUI's main-thread message
loop. Installers are built with `cargo-packager` (NSIS + MSI) or an equivalent script; no Tauri.

```
Cargo.toml                 workspace: crates/engine, app
crates/engine/             library crate `gestures_engine`: raw input, recognisers, actions, config. No UI.
app/                       binary crate: GPUI settings window, tray, autostart, glue to the engine, packaging config
.github/workflows/         CI (build + test) and release (tag -> installer artifacts on a draft GitHub release)
```

Target: x86_64-pc-windows-msvc, Windows 10 1809+ (tested on Windows 11). Rust stable (installed: 1.99).

## Process model

Two processes from one executable:

- **Agent** (`touch.exe`, `--background` at login): headless. The gesture engine, the tray icon and a plain Win32
  message loop; GPUI is never initialised (about 13 MB, no CPU while idle). The engine runs on its own thread with a
  hidden (not message-only) window that registers Raw Input for usage page 0x0D / usage 0x05 with
  `RIDEV_INPUTSINK`. Actions run on a separate worker thread so slow ones (WMI brightness, launching apps) never
  stall input.
- **Settings** (`touch.exe --settings`): the GPUI window, started on demand and exiting when the window closes. It
  writes the config file (debounced, off the UI thread) and signals the agent to reload it.

IPC (`app/src/ipc.rs`): named mutexes for single instance (`Local\Touch.Agent.v1`, `Local\Touch.Settings.v1`);
named auto-reset events for requests (agent: Open, Quit, Reload; settings: Focus, Reload); gesture flashes are
`WM_APP + 1` posted to the settings process's message-only window `Touch.Settings.v1.Flash`, with the trigger's
index in `triggers()`. A second launch of `touch.exe` opens settings; `touch.exe --quit` stops the agent.

Updates (`app/src/update.rs`): the agent checks `releases/latest` on GitHub once a day (first check a minute after
it starts; skipped on metered connections or when turned off) and saves the result to `%APPDATA%\Touch\update.json`
(`check`, `version`, `page`, `checked`). While a newer version is known, the tray menu starts with "Update to Touch
X.Y.Z", which opens settings. Settings shows an Updates card under General with Check now, What's new and Update and
restart. Updating downloads `touch_X.Y.Z_x64-setup.exe`, verifies it against the release's `SHA256SUMS.txt`, runs it
with `/P /R` (progress bar only; it closes Touch, installs and starts it again) and signals the agent to quit. Only an
install made by that setup program (its `HKCU` uninstall entry's `InstallLocation` is the running exe's folder) updates
itself; the MSI and builds from source get a Download link to the release page.

## Gestures (triggers)

Two kinds: **discrete** triggers fire once per touch; **continuous** triggers emit signed steps while the finger
moves (an "adjust" action turns steps into repeated increase/decrease).

| id | kind | recogniser notes |
|---|---|---|
| `swipe3_up` `swipe3_down` `swipe3_left` `swipe3_right` | discrete | 3 fingers, centroid travels >= 12 mm (configurable `swipe_distance_mm`) with the dominant axis > 1.5x the other; fires once at the threshold. Finger count change before firing cancels. |
| `swipe4_up` `swipe4_down` `swipe4_left` `swipe4_right` | discrete | same with 4 fingers |
| `tap3` `tap4` | discrete | all fingers down within 150 ms, touch < 250 ms, movement < 2 mm, then lift |
| `pinch5_in` `pinch5_out` | discrete | from `FiveFingerGestures` (mean radius change) |
| `twist5_cw` `twist5_ccw` | discrete | from `FiveFingerGestures` |
| `corner_top_left` `corner_top_right` `corner_bottom_left` `corner_bottom_right` | discrete | 1 finger held still 450 ms in a 12 mm corner (`CornerHolds`) |
| `edge_left` `edge_right` | continuous | 1 finger lands within `edge_width_mm` (6) of the edge, slides vertically; + = up |
| `edge_top` `edge_bottom` | continuous | same, horizontal; + = right |
| `twist4` | continuous | 4-finger rotation (`FourFingerKnob`); + = clockwise, one step per 12 degrees |

Rules carried over from the prototype: a second finger, moving into the pad, or pressing the pad (button usage page
0x09 in the report) cancels an edge slide; a 4-finger swipe that starts as a translation is left alone by the knob;
only one recogniser owns a touch once it fires. While an edge slide is active the cursor is frozen with `ClipCursor`
(setting `freeze_cursor`, default on) and released at the end.

`drag3` is a mode, not a trigger: 3-finger drag (left button held while 3 fingers move, `ThreeFingerDrag`). When on,
`swipe3_*` and `tap3` are disabled.

Unbound triggers cost nothing and don't claim touches. Windows still sees every touch; for 3/4-finger swipes and taps
the user must set Windows' own gesture for that finger count to "Nothing" or both will run. The engine reports
conflicts from `HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad` (values present on the dev machine:
`ThreeFingerSlideEnabled`, `ThreeFingerTapEnabled`, `FourFingerTapEnabled`; `FourFingerSlideEnabled` may be absent,
meaning default = on). The UI shows a warning with a button that opens `ms-settings:devices-touchpad`. We never write
those settings ourselves.

## Actions

Discrete actions (JSON `"type"`):

- `none`
- `preset` with `"name"`: `task_view` (Win+Tab), `show_desktop` (Win+D), `desktop_left` / `desktop_right`
  (Win+Ctrl+Left/Right), `new_desktop` (Win+Ctrl+D), `alt_tab`, `close_window` (Alt+F4), `minimize` (Win+Down),
  `maximize` (Win+Up), `snap_left` / `snap_right` (Win+Left/Right), `close_tab` (Ctrl+W), `reopen_tab`
  (Ctrl+Shift+T), `next_tab` (Ctrl+Tab), `prev_tab` (Ctrl+Shift+Tab), `back` (Alt+Left), `forward` (Alt+Right),
  `refresh` (F5), `copy`, `paste`, `undo`, `redo`, `search` (Win+S), `notifications` (Win+N), `quick_settings`
  (Win+A), `screenshot` (Win+Shift+S), `lock` (Win+L via `LockWorkStation`), `file_explorer` (Win+E), `play_pause`,
  `next_track`, `prev_track`, `mute`, `volume_up`, `volume_down`
- `keys` with `"keys"`: a chord like `"Ctrl+Shift+T"`, `"Win+Alt+R"`, `"F11"`. Modifiers Ctrl, Alt, Shift, Win;
  keys A-Z, 0-9, F1-F24, arrows, Tab, Enter, Esc, Space, Backspace, Delete, Home, End, PageUp, PageDown, media keys
  by name. Parse errors are reported, not guessed.
- `launch` with `"path"` and optional `"args"` (ShellExecute, so documents and `ms-settings:` URIs work)
- `url` with `"url"` (ShellExecute)

Continuous actions: `adjust` with `"target"`, `"step"` (mm per step for edges, degrees per step for twist4) and
`"reverse"` (bool):

- `volume` (volume up/down media keys, shows Windows' OSD), `brightness` (WMI, coalesced as in `Brightness.cs`,
  1.5 % per mm by default: one step = 1 %), `seek` (Right/Left arrows), `scroll_h` (horizontal wheel),
  `zoom` (Ctrl+= / Ctrl+-), `tabs` (next/prev tab), `desktops` (Win+Ctrl+Right/Left), `custom` with
  `"increase"` and `"decrease"` chords.

A discrete action bound to a continuous trigger isn't allowed (the UI only offers adjust actions there) and vice
versa.

## Config

`%APPDATA%\Touch\config.json`, written atomically (temp file + rename). Missing file = defaults. Unknown
fields are ignored; a file that fails to parse is renamed to `config.json.bad` and defaults are used (and reported).

```json
{
  "version": 1,
  "enabled": true,
  "freeze_cursor": true,
  "edge_width_mm": 6,
  "swipe_distance_mm": 12,
  "drag3": false,
  "bindings": {
    "edge_right":       { "type": "adjust", "target": "brightness", "step": 0.67, "reverse": false },
    "edge_top":         { "type": "adjust", "target": "volume", "step": 4, "reverse": false },
    "edge_bottom":      { "type": "adjust", "target": "seek", "step": 3, "reverse": false },
    "twist4":           { "type": "adjust", "target": "volume", "step": 12, "reverse": false },
    "corner_top_left":  { "type": "preset", "name": "play_pause" },
    "corner_top_right": { "type": "preset", "name": "mute" },
    "pinch5_in":        { "type": "preset", "name": "task_view" },
    "pinch5_out":       { "type": "preset", "name": "task_view" },
    "twist5_cw":        { "type": "preset", "name": "reopen_tab" },
    "twist5_ccw":       { "type": "preset", "name": "close_tab" }
  }
}
```

The above is exactly `default_config()` (the defaults a new install gets). Triggers missing from `bindings` are unbound.
Start-with-Windows is not in this file: it's the `HKCU\...\Run` value, owned by the app.

## Engine API (crate `gestures_engine`)

The contract between the two halves. Types are serde (de)serialisable with the JSON shapes above
(`#[serde(tag = "type", rename_all = "snake_case")]` for actions).

```rust
pub const APP_NAME: &str = "Touch";

pub struct Config { pub version: u32, pub enabled: bool, pub freeze_cursor: bool, pub edge_width_mm: f64,
                    pub swipe_distance_mm: f64, pub drag3: bool, pub bindings: BTreeMap<String, Action> }
pub enum Action { None, Preset { name: String }, Keys { keys: String }, Launch { path: String, args: Option<String> },
                  Url { url: String }, Adjust { target: AdjustTarget, step: f64, reverse: bool } }
pub enum AdjustTarget { Volume, Brightness, Seek, ScrollH, Zoom, Tabs, Desktops,
                        Custom { increase: String, decrease: String } }   // serde: "target": "custom", plus fields

impl Default for Config                       // = default_config()
pub fn config_path() -> PathBuf
pub fn load_config() -> (Config, Option<String>)   // warning text if the file was bad
pub fn save_config(c: &Config) -> io::Result<()>
pub fn validate(c: &Config) -> Vec<String>    // human-readable problems (bad chord, wrong action kind...)

// Catalogue for the UI (single source of truth for ids, labels, grouping, descriptions)
pub struct TriggerInfo { pub id: &'static str, pub label: &'static str, pub group: &'static str,
                         pub continuous: bool, pub description: &'static str, pub fingers: u8 }
pub struct PresetInfo  { pub name: &'static str, pub label: &'static str, pub group: &'static str }
pub struct AdjustInfo  { pub target: &'static str, pub label: &'static str, pub default_step: f64, pub unit: &'static str }
pub fn triggers() -> &'static [TriggerInfo]
pub fn presets() -> &'static [PresetInfo]
pub fn adjust_targets() -> &'static [AdjustInfo]

pub struct Conflict { pub trigger_prefix: &'static str, pub message: String }  // e.g. "swipe3", "Windows' 3-finger swipes are on"
pub fn windows_conflicts(c: &Config) -> Vec<Conflict>

pub enum EngineEvent { Touchpad { width_mm: f64, height_mm: f64 }, NoTouchpad,
                       Fired { trigger: String }, Adjusted { trigger: String, steps: i32 }, Error(String) }

pub struct Engine;
impl Engine {
    pub fn start(config: Config, events: Option<std::sync::mpsc::Sender<EngineEvent>>) -> io::Result<Engine>;
    pub fn set_config(&self, config: Config);  // takes effect at the next touch
    pub fn set_paused(&self, paused: bool);
    pub fn run_action(&self, action: &Action); // "Test" button in the UI (discrete actions only)
    pub fn stop(self);
}
```

Recognisers are pure (frames in, events out) and unit-tested without hardware, like `test.ps1`. All `test.ps1`
cases that apply carry over as Rust tests.

## Settings UI

One window (~900x640, resizable, follows the Windows light/dark theme, Mica if GPUI supports it):

- Left: gesture list grouped (Edges, Corners, 3 fingers, 4 fingers, 5 fingers), each row showing the trigger label
  and its current action, with a small diagram of the touchpad highlighting the zone/finger count.
- Right: editor for the selected trigger: action picker (presets grouped, Custom keys with a "press keys" recorder,
  Launch app with file picker, Open URL; or for continuous triggers the adjust target, step slider, reverse toggle),
  a Test button, and the conflict warning when relevant.
- Live indicator: when a gesture fires, its row flashes (from `EngineEvent`), which doubles as a way to learn
  gestures.
- General page: enable/disable all, 3-finger drag, freeze cursor, edge width, swipe distance, start with Windows,
  reset to defaults, open config folder, version + about.
- Changes save immediately (no Save button) and are pushed to the engine.

Tray: left-click opens settings; menu: Settings, Pause gestures (checkable), Start with Windows (checkable), Quit.

## Release

- One documented command (e.g. `cargo packager --release`) produces an NSIS `.exe` and an `.msi`.
- Version from the workspace `Cargo.toml` (start at 0.1.0).
- GitHub Actions: `ci.yml` (fmt check, clippy, tests, build on windows-latest), `release.yml` on `v*` tags tests,
  builds the installers and publishes the release with `SHA256SUMS.txt` and notes from `CHANGELOG.md`. Unsigned for
  now (SmartScreen will warn; signing is a later decision). No secrets required.
- The updater depends on the asset names `touch_X.Y.Z_x64-setup.exe` and `SHA256SUMS.txt`. Keep them stable.
- README at the repo root: what it does, install, the "set Windows' gesture to Nothing" note, build from source.
