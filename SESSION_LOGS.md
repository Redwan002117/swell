# Session log

## 2026-12-30 00:40: first version

**Asked for:** the EarTrumpet tray redesigned with the look of Smooth/Argus, as our own version.

**Made:** a Rust program that opens a volume flyout from the tray: main volume, microphone mute, output list, one row
per app with its level inside, sending an app to another output, mouse wheel, keyboard, light and dark, any screen.

**Problems found and fixed**
- An app with several streams showed the output of an old, silent stream. Now the playing one counts, or else the one
  the app will use next.
- Open, it used 31% of one core. Cause: every app was asked for its level 90 times a second, each row used two
  rounded masks, and all text was laid out again for every picture. Now 19.5% and 27% in two runs, and 0% while hidden.
- The light theme looked murky over dark pictures: the glass is now more solid.

**Checked on this computer** (Windows 11, 1920x1080 at 60 Hz, built-in Radeon, processor about 60% busy with other work)
- 61 pictures a second, usually at most 18 ms apart (up to 26 ms in later runs).
- With a quiet test tone: dragging, wheel, mute, moving to another output and back while it plays, Esc, clicking outside,
  second screen, tray click and menu through Smooth.
- Tests in `src/ui.rs`, `src/audio.rs` and `src/apps.rs`.

**Not checked:** switching the default output for real, "Start with Windows", screens with another scale,
the normal Windows taskbar, a graphics driver restart, unplugging a device while the flyout is open.

**Files:** all new.

## 2026-12-30: open source

**Asked for:** make Swell open source on its own.

**Done:** MIT licence, licence and repository in `Cargo.toml`, a line in the README, repository set to public. Before that, all
files and the whole history were searched for keys, passwords and addresses of the home network: none found.

**Files:** `LICENSE`, `Cargo.toml`, `README.md`, `SESSION_LOGS.md`.
