<h1 align="center"><img src="site/icon.png" width="72" alt=""><br>Swell</h1>

<p align="center"><b>Every app at the volume you want.</b><br>A small volume mixer for the tray of Windows 10 and 11.</p>

<p align="center">
  <a href="https://github.com/Redwan002117/swell/releases/latest"><img src="https://img.shields.io/github/v/release/Redwan002117/swell?label=version&color=2f62dd" alt="Newest version"></a>
  <a href="https://github.com/Redwan002117/swell/releases"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fswell.bohuvuj.com%2Fapi%2Fnumbers&query=%24.downloads&label=downloads&color=2f62dd" alt="Number of downloads"></a>
</p>

<p align="center">
  <a href="https://github.com/Redwan002117/swell/releases/latest/download/swell.exe"><b>Download</b></a> &nbsp;&nbsp;
  <a href="https://swell.bohuvuj.com/"><b>Try it on the website</b></a> &nbsp;&nbsp;
  <a href="CHANGELOG.md"><b>What changed</b></a> &nbsp;&nbsp;
  <a href="#build-it"><b>Build it</b></a> &nbsp;&nbsp;
  <a href="https://github.com/Redwan002117/swell/issues"><b>Report a problem</b></a>
</p>

<p align="center"><a href="https://swell.bohuvuj.com/film"><img src="docs/film.webp" width="100%" alt="Moving pictures from the film Meet Swell: one app is turned down, music goes to the speakers and the call to the headphones"></a><br>
<a href="https://swell.bohuvuj.com/film">Watch the whole film with sound, 50 seconds</a></p>

Click its icon in the tray and every app that makes sound is there: turn one down, mute it, or send it to another output.

<table>
  <tr>
    <td width="33%" valign="top"><a href="https://swell.bohuvuj.com/features#volume"><img src="docs/lift.webp" width="100%" alt="Moving picture: four columns, one for each app. The game goes down, the call goes up"></a><br><b>A volume for each app</b><br>The game down, the call up.</td>
    <td width="33%" valign="top"><a href="https://swell.bohuvuj.com/features#output"><img src="docs/balls.webp" width="100%" alt="Moving picture: a marble run that sends the blue ball to the speakers and the green one to the headphones"></a><br><b>An output for each app</b><br>Music here, the call there.</td>
    <td width="33%" valign="top"><a href="https://swell.bohuvuj.com/features#memory"><img src="docs/again.webp" width="100%" alt="Moving picture: a game controller made of clay that is too loud every morning, until Swell remembers its volume"></a><br><b>It remembers</b><br>Turn an app down once.</td>
  </tr>
</table>

<img align="right" src="docs/flyout.png" width="300" alt="The mixer of Swell on Windows 11, with a row for each app">

- **A volume for each app**, with its own icon and name.
- **An output for each app.** Music in the speakers, the call in the headphones. Windows remembers it.
- **It remembers.** An app starts again at the volume you gave it, on whichever output it plays.
- **See who is loud.** The lighter part inside a row is the sound that app makes right now.
- **The microphone too.** One click mutes it.
- **Mouse, wheel or keyboard.** Everything works with each of them.
- **Your way.** Light or dark, three sizes, seven colours, shortcuts that work everywhere, and apps you don't want to see
  stay out of the list.
- **Small.** One file written in Rust, no installer, no account, no tracking.
- **Quiet.** It uses no processor time while it is closed.

[Everything it does, in detail](https://swell.bohuvuj.com/features)

<br clear="right">

## Get it

[Download `swell.exe`](https://github.com/Redwan002117/swell/releases/latest/download/swell.exe) and start it. It offers to
install itself: a copy goes to your programs, Swell appears in the Start menu and starts with Windows, and you can delete the
download. No administrator is needed. Windows removes it again under Settings, Apps, Installed apps.
[Every step](https://swell.bohuvuj.com/download) and [answers to questions](https://swell.bohuvuj.com/#questions)

Prefer a single file? Choose No and keep the file where it is. "Install on this computer" in the settings and in the menu does the rest later.

The file is signed by Bohuvuj, but with a certificate of our own that Windows does not know, so it may still warn you the
first time. "More info", then "Run anyway" starts it. Its SHA-256 is in
the notes of [the release](https://github.com/Redwan002117/swell/releases/latest). Or build it yourself, as below.

## Use it

| Do this | To |
| --- | --- |
| Click Swell in the tray, or start `swell.exe` again | Open the mixer. Click anywhere else to close it |
| Drag or click a row, or turn the wheel over it | Set the volume |
| Click an icon | Mute that app |
| Middle-click Swell in the tray | Mute everything |
| Click the output at the top | Switch speakers for all apps |
| Click the arrow on an app | Send only that app to another output. "Default" follows the rest |
| Click the gear | Open the settings: starting with Windows, updates, look, shortcuts and hidden apps |
| Right-click Swell in the tray | Settings, the sound settings of Windows, install, update, what changed, or quit |

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> <kbd>Up</kbd> <kbd>Down</kbd> | Move between the parts |
| <kbd>Left</kbd> <kbd>Right</kbd> | Change the volume by 2% |
| <kbd>M</kbd> | Mute |
| <kbd>O</kbd> | Show the outputs of the chosen app |
| <kbd>Enter</kbd> <kbd>Space</kbd> | Press |
| <kbd>Esc</kbd> | Back, then close |

### Settings

<table>
  <tr>
    <td width="250"><img src="docs/settings.png" width="230" alt="The settings of Swell in the light theme"></td>
    <td valign="top">
      <b>General</b><br>Start with Windows, remember the volume of each app, look for updates, and read what changed.<br><br>
      <b>Look</b><br>Light, dark or the same as Windows. Three sizes, seven colours.<br><br>
      <b>Shortcuts</b><br>Six that work in every program: open the mixer, louder, quieter, louder and quieter for only the app you are using, and mute everything. If that app plays nothing, its two keys change the main volume. The new volume shows for a moment next to the tray. You choose the keys. They need <kbd>Ctrl</kbd>, <kbd>Alt</kbd> or <kbd>Win</kbd>, and Swell says so if another program already has them.<br><br>
      <b>Apps in the list</b><br>Hide an app, or bring it back.
    </td>
  </tr>
</table>

The icon is a small picture of the volume: its bars grow with it, and a line through them means muted.

### Updates

- **By itself.** Every six hours Swell asks GitHub for a newer version and tells you once if there is one. "Look for updates by
  itself" in the settings turns this off.
- **Right now.** Open "Updates and what changed" in the settings and click "Look now", or use the tray menu.
- **You decide.** Nothing is installed until you click. The same page lists what was added, changed and
  fixed in the recent versions, so you can read it first. The [website](https://swell.bohuvuj.com/changelog) has all of them.
- **Safe.** Only files signed with our key are accepted. Swell is back within a few seconds, and if the new version does not
  start, the old one returns by itself.
- **From 0.1.0:** that version could not update itself yet, so download Swell once more.

## Build it

You need [Rust](https://rustup.rs) and the Visual Studio C++ build tools.

```powershell
git clone https://github.com/Redwan002117/swell
cd swell
cargo build --release
```

The program is `target\release\swell.exe`. It runs by itself: there is nothing else to install.

## What to know

- **Windows 10** shows a solid panel. The blurred glass behind it needs Windows 11.
- **Slow computers** get 30 pictures a second instead of 60 and no movement when it opens. Swell notices by itself: no
  graphics driver that works, Windows saves the battery, or the pictures take too long.
- **Choosing outputs** uses two parts of Windows that Microsoft has not documented. A Windows update could break those
  two. The volumes don't depend on them.
- **Bluetooth headsets** can show up twice in Windows: once for music, and once for calls, which sounds poor. Swell
  marks the second one "for calls".
- **What it keeps:** the volume you gave each app and your settings, in the registry under
  `HKEY_CURRENT_USER\Software\Swell`. Nothing leaves your computer.
- **Some older players** change their output only after a restart.
- **Not there yet:** screen reader support, recording apps, more than one microphone. [ACCESSIBILITY.md](ACCESSIBILITY.md)
  says what works with the keyboard and what is missing.

## How it is made

| File | What is in it |
| --- | --- |
| `src/audio.rs` | Everything about sound, on its own thread |
| `src/apps.rs` | Names and icons of programs |
| `src/ui.rs` | Layout, motion, clicks and keys, with tests |
| `src/ui/page.rs` | The settings page |
| `src/settings.rs` | The settings, and where they are kept |
| `src/draw.rs` | Direct2D drawing and the blurred glass |
| `src/pace.rs` | Goes easy on slow computers |
| `src/tray.rs` | Tray icon, its menu and starting with Windows |
| `src/memory.rs` | The volumes it remembers |
| `src/main.rs` | The window |
| `CHANGELOG.md` | What changed in each version. `node tools/changelog.mjs` makes the page for the website from it |
| `site/` | The website. The same command makes every page except the front page |
| `tools/pages/` | The text of the pages What it does, Get it and Take part |

## Help out

Questions, ideas and pictures of your setup belong in the [discussions](https://github.com/Redwan002117/swell/discussions),
problems in the [issues](https://github.com/Redwan002117/swell/issues). Pull requests go to the `preview` branch. [CONTRIBUTING.md](CONTRIBUTING.md) says how, and the [code of conduct](CODE_OF_CONDUCT.md) how we
treat each other.

Found a hole in its security? Please read [SECURITY.md](SECURITY.md) and report it in private.

Anything else: [redwan@bohuvuj.com](mailto:redwan@bohuvuj.com).

## Contributors

<table>
  <tr>
    <td align="center"><a href="https://github.com/Redwan002117"><img src="https://avatars.githubusercontent.com/u/125684687?s=160&v=4" width="80" alt=""><br><b>Redwan Rashid Rico</b></a><br>Creator and maintainer</td>
    <td align="center"><a href="https://github.com/Bohuvuj"><img src="https://avatars.githubusercontent.com/u/275066022?s=160&v=4" width="80" alt=""><br><b>@Bohuvuj</b></a><br>The studio behind it</td>
  </tr>
</table>

Written with the help of [Claude Code](https://claude.com/claude-code).

## Licence

[MIT](LICENSE). The idea of a mixer in the tray comes from [EarTrumpet](https://github.com/File-New-Project/EarTrumpet),
the calm floating look from [Smooth](https://github.com/fursonek/smooth). Swell is written from scratch, shares no code
with them and is not connected to either.
