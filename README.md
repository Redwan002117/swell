# Swell

A small volume mixer for the Windows 11 tray. It does the everyday jobs of
[EarTrumpet](https://github.com/File-New-Project/EarTrumpet) with a look that fits floating bars such as Smooth.
It is written from scratch in Rust and shares no code with either of them.

![The flyout](docs/flyout.png)

## Use it

- **Click the speaker** in the tray, or start `swell.exe` again, to open it. Click anywhere else or press Esc to close it.
- **Drag or click a row** to set the volume. The wheel changes it by 2%.
- **Click an icon** to mute. Middle-click the tray speaker to mute everything.
- **Click the output** at the top to switch speakers. **Click the microphone** to mute it.
- **Click the arrow on an app** to send only that app to another output. "Default" follows the rest.
- **Right-click the speaker** for Start with Windows, the Windows accent colour and Quit.

The lighter part inside a row is how loud the app is right now.

| Key | What it does |
| --- | --- |
| Tab, Up, Down | Move between parts |
| Left, Right | Volume by 2% |
| M | Mute |
| O | Outputs of the chosen app |
| Enter, Space | Press |
| Esc | Close |

## Build it

```powershell
cargo build --release
```

The program is `target\release\swell.exe`. It needs no installer. `swell.exe --list | more` prints every sound stream
as Windows reports it, for finding problems.

## How it is made

| File | What is in it |
| --- | --- |
| `src/audio.rs` | Everything about sound, on its own thread |
| `src/apps.rs` | Names and icons of programs |
| `src/ui.rs` | Layout, motion, clicks and keys, with tests |
| `src/draw.rs` | Direct2D drawing and the blurred glass |
| `src/tray.rs` | Tray icon, menu and settings |
| `src/main.rs` | The window |

Switching the default output and moving one app use two parts of Windows that Microsoft has not documented.
A Windows update could break those two; the rest does not depend on them.

Not there yet: screen reader support, shortcuts that work everywhere, recording apps, more than one microphone.

## Licence

[MIT](LICENSE). Swell is its own program and is not connected to EarTrumpet or Smooth.
