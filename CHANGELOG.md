# Changelog

All notable changes are listed here. Versions follow [Semantic Versioning](https://semver.org).

## [Unreleased]

## [0.2.0] - 2026-12-05

### Added

- Updates from inside Touch. It checks GitHub once a day, never on a metered connection, and shows a new version in
  the tray menu and under General in Settings. **Update and restart** downloads the setup program, checks it against
  the release's `SHA256SUMS.txt`, and installs it. Turn checks off under General. (#4)

### Fixed

- Multi-finger gestures on touchpads that report several fingers per HID report (hybrid/parallel mode). Only the
  first finger of each report was read, so 3-, 4- and 5-finger gestures never fired on those pads. (#1, by @SABERBIRD)

## [0.1.0] - 2026-11-02

First release.

- Gestures: edge slides on all four edges, corner holds in all four corners, 3/4-finger swipes and taps, 4-finger
  twist, 5-finger pinch and twist, optional 3-finger drag.
- Actions: presets, custom keyboard shortcuts, launch app/file, open URL, and continuous volume, brightness, seek,
  horizontal scroll, zoom, tabs, desktops or custom shortcut pairs.
- GPUI settings window following the Windows theme, with live gesture feedback and a Test button.
- Warnings when Windows' own 3/4-finger gestures would also run.
- Tray icon with pause, start with Windows and quit; per-user NSIS installer and MSI.

[0.2.0]: https://github.com/SumirSeth/touch/releases/tag/v0.2.0
[0.1.0]: https://github.com/SumirSeth/touch/releases/tag/v0.1.0
