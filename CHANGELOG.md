# Changes

What is under a version here becomes the text of its release and its part of https://swell.bohuvuj.com/changelog. So it is written
for those who use Swell: what they will notice, in plain words. After a change run `node tools/changelog.mjs`.

## 0.2.8 - 2026-12-31

### Added

- **Louder and quieter from any program.** Choose keys for both in the settings, next to the ones for opening and muting. Each press is 2%, and holding them goes on. The new volume shows for a moment next to the tray, and what you type still goes to the program in front.
- **Louder and quieter only for the app you are using.** Two more shortcuts change the program in front, such as a game, and leave your call as it is. If that program plays nothing, they change the main volume.
- **Smoother to look at.** Pages come in from the side, the list rolls out when Swell opens, what you close fades away, and the numbers run along with the bars. If you switched off animations in Windows, all of it stays still.
- **Easier on slow computers.** Where the pictures can't keep up, without a working graphics driver, or while Windows saves the battery, Swell draws 30 pictures a second instead of 60 and leaves out what only decorates. It looks the same, and it notices all that by itself.

### Fixed

- **Swell comes back after a black screen.** When the graphics driver crashed and Windows started the screen again, Swell's window stayed empty until you started Swell again. Now it draws again right away.
- **Less work for Windows 10.** Swell no longer asks it for a layer of glass that is never seen there.

## 0.2.7 - 2026-12-30

### Added

- **See how far an update is.** The page with the changes now says what Swell is doing: how much is downloaded, and for how long it has been checking the new version. Updating from the menu or from the message opens that page too.

### Fixed

- **An update no longer gets stuck at "Updating".** Opening the menu of the icon at that moment kept the old version running, and the update was taken back. The menu now closes, and an old version that still doesn't end is ended.
- **The icon keeps showing the volume.** When the taskbar was started again, or the graphics driver had a problem, the icon could stay as it was. It also gets another try when the taskbar is too busy right after you sign in.
- **Only one Swell.** Started several times at the same moment, it could run more than once.
- **Holding the button on the icon** a little longer closed Swell and opened it again at once. Now it stays closed.
- **The menu opens at the icon** when you ask for it with the keyboard, not where the mouse is.
- **Swapped mouse buttons.** A click next to Swell now closes it for left-handed people too, and a very quick click there no longer leaves the button pressed.
- **After no internet** Swell looks for updates again in ten minutes, not in six hours.

## 0.2.6 - 2026-12-30

### Added

- **Install from the settings.** As long as Swell runs from a downloaded file, "Install on this computer" is the first line of the settings too, not only in the menu.

### Fixed

- **"Swell could not be installed. Access is denied."** Installing can take some seconds, and a click on the icon in that time kept the old copy running. Swell now waits for no more clicks once it is installing or quitting.
- **A newer download replaces an older Swell.** When an older one was running from a file, the new one only opened it and was gone. Now it asks whether to take its place.

## 0.2.5 - 2026-12-30

### Changed

- **A smaller program.** It is 735 KB now instead of 850 KB, and just as fast.

## 0.2.4 - 2026-12-30

What changed is now inside Swell, not only on the website.

![The page "What changed" in the settings of Swell](/changelog/0.2.4.png)

### Added

- **What changed.** "Updates and what changed" in the settings shows what was added, changed and fixed in the recent versions. Older ones and the pictures are one click away, on the website.
- **Read first, then update.** When a newer version is here, the same page says what is new in it, with the button beside it.

### Changed

- **Looking for updates answers on the spot.** The page says that Swell looks, and what it found.
- **An arrow leads to a page inside Swell.** What opens a window of Windows or the website has a sign of its own.

## 0.2.3 - 2026-12-30

### Fixed

- A click on Swell did nothing on Windows 10 with the taskbar Smooth. Now the left button opens the mixer and the right one the menu.

## 0.2.2 - 2026-12-30

Swell has settings of its own. The gear in the mixer opens them.

![The settings of Swell in the light theme](/changelog/0.2.2.png)

### Added

- **Your look.** Light, dark or the same as Windows, in three sizes and seven colours.
- **Shortcuts that work in every program.** One opens Swell, one mutes everything. You choose the keys, and Swell says so if another program already has them.
- **Hide apps.** What you don't want to see stays out of the list, and comes back with one click.

### Changed

- **A shorter tray menu.** Starting with Windows, remembering volumes and looking for updates are now in the settings.
- **Escape goes back** from the settings to the mixer first, then closes it.

## 0.2.1 - 2026-12-30

Swell can install itself, so you can delete the file you downloaded.

### Added

- **Install.** The first start asks. Yes puts Swell into your programs and the Start menu, and it starts with Windows. No administrator is needed.
- **Uninstall.** It is listed under "Installed apps" in the settings of Windows. Nothing of Swell stays behind.
- **Or a single file, as before.** Choose No and keep the file where it is. "Install on this computer" in the tray menu does it later.

### Changed

- **The label in the tray** starts with Swell's name.

## 0.2.0 - 2026-12-30

Swell updates itself, and has its own icon.

### Added

- **Updates.** Swell looks for a new version in the background and tells you once. Click, and it is back within a few seconds. If the new version does not start, the old one returns.
- **Its own icon in the tray.** The bars show the volume, and a line through them means muted.
- **Signed.** The file is signed by Bohuvuj. Windows does not know our certificate yet, so it may still warn you the first time.

### Fixed

- **The mixer stays on top.** It no longer goes behind programs that cover the whole screen, such as Smooth.

### Good to know

- **From 0.1.0 to here by hand.** That version can't update itself. Quit Swell, download `swell.exe` and put it in the same place. Your volumes stay.

## 0.1.0 - 2026-12-30

The first release: a small volume mixer for the tray of Windows 10 and 11.

### Added

- **A volume and an output for each app**, with a live picture of who is loud.
- **Mute with one click**, the microphone too.
- **It remembers** the volume of each app, and starts with Windows.
- **One file.** Nothing to install and no account.
