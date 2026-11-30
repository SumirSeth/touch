# gestures_engine

The gesture engine behind Touch. It reads the touchpad, recognises gestures and carries out the actions bound to
them. The `touch` app (`app/`) runs it in its tray agent. The contract between the two is in
[`docs/app-spec.md`](../../docs/app-spec.md).

## Layout

| File | What it does |
| --- | --- |
| `src/platform.rs` | Windows input and actions. Registers for Precision Touchpad Raw Input with `RIDEV_INPUTSINK` on its own thread, parses HID reports into frames, and runs actions on a worker thread |
| `src/gestures.rs` | Pure recognisers. Frames in, `GestureEvent`s out; it never calls Windows |
| `src/actions.rs` | Parses keyboard shortcuts such as `Ctrl+Shift+T` |
| `src/config.rs` | The config file, the triggers and action presets, defaults and validation |

## How it behaves

- Coordinates are millimetres, scaled from the HID descriptor's physical units. Edge steps are millimetres and knob
  steps are degrees.
- A touch picks its gesture once. It stays claimed until every finger lifts.
- Three-finger drag turns off three-finger taps and swipes.
- Raw input never blocks Windows' own gestures. Set Windows' matching 3- and 4-finger gestures to Nothing;
  `windows_conflicts` reports which ones clash. Touch only reads the registry to find them.
- Brightness uses WMI on built-in screens that support `WmiMonitorBrightness`. Queued steps are combined, and the
  level is read again before each write so changes made elsewhere are respected. Failures arrive as
  `EngineEvent::Error`.
- An invalid config file is backed up and replaced with the defaults.
- Pausing, disabling, device changes and shutdown release the cursor clip and the drag button.

## Testing

`cargo test -p gestures_engine` feeds synthetic frames to the recognisers. It never touches a device or sends input.

`cargo run -p gestures_engine --example run` runs the engine on your touchpad with your saved bindings and prints its
events. It **sends real keys**, so don't run it while you work.
