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

## 2026-12-30: Windows 10, website, README

**Asked for:** a professional README and landing page in Swell's own glossy aurora look, with contributors and Bohuvuj
credited; Windows 10 support.

**Windows 10, problems found and fixed**
- Choosing an output for one app failed there: Windows 10 has the same functions under another id. `router()` now asks for both.
- There is no blurred glass behind this kind of window, so the panel is solid (`ui::theme`, `tray::windows_11`).
- With transparency effects turned off, on any Windows, the panel was 97% solid and the wallpaper showed through. Now 100%.
- The rounded glass used a part of Windows 11. It now uses one that Windows 10 has as well.
- The program needed Microsoft's C++ runtime, which a fresh Windows lacks. It is now inside the file (`.cargo/config.toml`), so
  the file grew from 454 to 555 KB.
- `--list` said "default" when Windows could not be asked. Now it says why.

**Checked:** 13 tests on Windows 11 and on a Windows 10 laptop (build 19045), one of them moves a program to an output and back.
On that laptop the mixer was opened and looked at, in the light theme. On Windows 11 the glass was looked at again.
The page: 1320 px and 375 px wide, no sideways scrolling.

**Not checked:** clicks and dragging by hand on Windows 10, its own taskbar, the dark theme there.

**Files:** `src/audio.rs`, `src/draw.rs`, `src/main.rs`, `src/tray.rs`, `src/ui.rs`, `.cargo/config.toml`, `site/`, `README.md`,
`SESSION_LOGS.md`.

## 2026-12-30: Start with Windows, remembered volumes, GitHub Pages, security

**Asked for:** start with Windows, handling of device modes, remembering the last state; the page on GitHub Pages; rules,
protections and a wiki.

**Done**
- `src/memory.rs`: one registry value per app. An app that starts gets its volume back once per new sound stream, on any output.
  Windows itself remembers the output of an app and the volume of an output, so Swell does not.
- The first start turns on Start with Windows and says so. If the program was moved, the entry is repaired. Someone who turned it
  off in Task Manager is left alone.
- Bluetooth outputs for calls are marked "for calls". Outputs with the same name also show the device they belong to.
- After signing in, Swell waits up to a minute for the sound of Windows instead of giving up.
- The page loads nothing from other sites: own fonts, pictures, style and script files, with a content security policy.
  `.github/workflows/pages.yml` publishes `site/` after a release, with the least rights and actions pinned by commit.
- Libraries load only from the system folder (`.cargo/config.toml`), `SECURITY.md`, Dependabot, secret scanning, private reports,
  rules for `main`, `preview` and version tags, and a wiki with five pages.
- The Vercel project from the day before is deleted. By mistake its first upload was public for about two minutes.

**Fixed:** pressing `M` on the page muted a row but did not tell screen readers.

**Checked:** 15 tests, clippy, formatting. In the built program with the mixer closed: a test tone came up at its remembered 40%,
and stayed at 40% on both outputs. 16 ms of processor time in 8 seconds while closed. The page at 1280 and 375 px, no errors.

**Not checked:** a real Bluetooth headset, a real sign-in to Windows, and the new parts on Windows 10.

## 2026-12-30: Release 0.1.0

**Done:** release merged into `main`, `preview` brought level with it.

**Open:** the website is not live. GitHub did not start the job "Website": "your account is locked due to a billing issue". Nothing
is wrong in the workflow as far as can be seen, but it has not run yet. Once the lock is gone: run "Website" again on `main`.

## 2026-12-30: Website on Vercel instead of GitHub Pages

**Asked for:** change back to Vercel, because GitHub locked the account over a billing issue and did not start the Pages job.

**Done:** Vercel project `swell-mixer` (team bohuvujsoft-projects), live at https://swell-mixer.vercel.app/. `site/vercel.json` sends
the content security policy and the other security headers. The Pages workflow and the Pages setting are gone. Links changed in
README, page and wiki.

**To publish again:** copy `site/` to an empty folder, `vercel link --project swell-mixer`, then `vercel deploy --prod`. It is not
connected to the repository, so a merge publishes nothing.

**Checked live:** all files answer, headers are there, nothing from other sites, no console errors.

**Files:** `site/vercel.json`, `site/index.html`, `README.md`, `.github/workflows/pages.yml` (removed), `SESSION_LOGS.md`.

## 2026-12-30: Swell 0.1.0 as a download, own domain, contact address

**Asked for:** release the app, connect the domain, use redwan@bohuvuj.com as the contact address.

**Done:** `swell.exe` as a GitHub release, a download button on the page and in the README, the address in README, `SECURITY.md`,
`Cargo.toml` and on the page. https://swell.bohuvuj.com/ points to the Vercel project `swell-mixer` (CNAME, DNS only, zone in the
main Cloudflare account). Commits here now use the new address.

**How the released file is built:** `cargo build --release --locked` with `--remap-path-prefix` for the user folder, so that no
name of this computer is inside. It is not signed, so Windows can warn about it.

**Files:** `README.md`, `SECURITY.md`, `Cargo.toml`, `site/index.html`, `site/site.css`, `SESSION_LOGS.md`.

**Download counts, same day:** the page asks its own `/api/downloads` (`site/api/downloads.mjs`, a Vercel function), which adds up
GitHub's counts for `swell.exe` and is kept for an hour. The page shows nothing at zero or without an answer. The README has
badges for version and downloads. Checked with a made-up count of 1,234 and live.

**Landing polished, same day:** Download is the button in the bar; building it has its own row; both cards beside it are equally
full; short headphone buttons on one line; even gaps; a few sentences corrected; a real footer with links, contact and a note about
Microsoft. The failed GitHub Pages deployment, its environment and its run were deleted at the owner's request. Checked in full at
1280 and 500 pixels, all footer links answer.

**Numbers and taking part, same day:** `/api/downloads` became `/api/numbers` (`site/api/numbers.mjs`) with downloads, stars and the
newest version, shown under the first buttons, also at zero. New section "Take part": star, bug report, idea. The two forms are in
`.github/ISSUE_TEMPLATE/` and work once they are on `main`; until then GitHub opens an empty report.

**Links, same day:** links to other sites open in a new tab; the download, email and jumps in the page do not.

## 2026-12-30: Swell 0.2.0, signed, with updates in the background

**Asked for:** sign the app, updates the way Smooth does them, Swell's own icon with the volume in the tray, the window above
everything else, templates for bugs, features and other issues.

**Causes found:** the icon was the same white speaker that EarTrumpet has. The window went behind Smooth, which covers the whole
screen with a window that is also always on top.

**Done:** `src/update.rs` looks for `swell.update` on GitHub, says so once, and installs after a click. The old program watches the
new one and takes its place again if that does not start. `tools/release.ps1` builds, signs and writes `swell.update`. The tray icon
is Swell's logo with bars that follow the volume. While open, the window looks five times a second whether something covers it.

**Checked:** fmt, clippy without warnings, 19 tests. With trial copies and a local server: 0.2.0 to 0.2.1 (back after 0.5 s), a version
that does not start is taken back, a changed file and a wrong signature are refused, the window comes back above another one.

**The certificate** "Bohuvuj" (until 2036) is in the certificate store of the owner's Windows account. Without it no copy accepts another
update, so it needs a backup. To release: raise the version in `Cargo.toml`, run `tools/release.ps1`, and put both files from
`target/ship` into the release `v<version>`.

## 2026-12-30: Swell 0.2.1, installs itself

**Asked for:** the page said "put it where it can stay", so what about deleting the downloaded file?

**Done:** `src/install.rs`. The first start offers to install: a copy in the user's programs, a Start menu line, an entry in "Installed
apps". Also from the menu, and `--install`, `--uninstall`, `--uninstall --quiet`. A newer download updates the installed copy, an
older one only opens it. A manifest gives message boxes the buttons of today.

**Bug found by the tests:** a newer download only opened the installed copy when that was running, because the look for a running one came
first. The install check is now before it, and asks the running copy to leave.

**Checked:** fmt, clippy, 19 tests, and 14 checks with trial copies and their own folders, from the first question to an uninstall that
leaves nothing.

**Tray label, same day:** it only said "Microlab: 100%", beside EarTrumpet's "EarTrumpet: 100% - Microlab". Now "Swell: 100% - Microlab".

## 2026-12-30: Swell 0.2.2, settings (first called 0.3.0, never released under that number)

**Asked for:** settings of its own, and the tests on Windows 10 as well.

**Done:** a settings page inside the mixer, behind the gear: start with Windows, remember volumes, updates, theme, size, colour, two
shortcuts and hidden apps. New `src/settings.rs` and `src/ui/page.rs`; `src/main.rs`, `src/ui.rs` and `src/tray.rs` follow them. The
tray menu lost its ticks and opens the page instead.

**Checked:** fmt, clippy, 23 tests on Windows 11. On a Windows 10 laptop (build 19045): all 24 tests, and 19 checks with trial copies:
settings kept, a shortcut taken in Windows, an app hidden, Escape, update after a click, a version that does not start taken back,
install, update by a newer download, uninstall that leaves nothing.

**Test fault, not Swell:** a first run on Windows 11 failed three steps. The repeated run, logging every step, passed them all. The
cause of the first run was not proven; a real key press during it is possible.

**Not checked:** shortcuts pressed by hand with Ctrl or Alt, a real Bluetooth headset, the dark theme on Windows 10.

## 2026-12-30: Changelog

**Asked for:** see how Smooth and Argus write and show their changelogs, and a changelog page on the website, in separate parts.

**Seen:** Smooth keeps one `CHANGELOG.md`; the part of a version becomes its release text, and the program shows it before an update.
Argus has one file per language, signed notes in its update window, and "What's new" once after an update.

**Done:** `CHANGELOG.md` with a part for each version, `tools/changelog.mjs` makes `site/changelog/index.html` from it (New, Better,
Fixed each in a card), linked from the bar, the version number and the footer of the front page. `tools/release.ps1` stops if the
version has no part or the page is old, and writes the release text to `target/ship/notes.md`. "What is new" in the tray menu
opens this page.

**Checked:** fmt, clippy, 23 tests; the page at 1280, 700 and 390 pixels, no dead links, nothing wider than the screen.

**To do at the release:** set the date of 0.2.2 in `CHANGELOG.md` to that day.

**Smaller steps, same day:** the owner asked not to jump versions too fast but to go point by point. The unreleased 0.3.0 became
0.2.2. README, SECURITY.md, the bug form, the pull request form and the changelog follow; the wiki pages for 0.2.2 wait in the branch
`next` of the wiki and go live with the release.

**Released 0.2.2 (2026-12-30):** pull request 24 merged into `main`, release v0.2.2 with `swell.exe` (839,400 bytes, SHA-256
7ba687aa…) and `swell.update`, website and wiki live. Checked from outside: both files are the signed ones, the pages match the
repository, the page counts version 0.2.2.

## 2026-12-30: Clicks on the icon did nothing on Windows 10 (0.2.3)

**Reported:** left and right clicks on Swell's icon in the taskbar Smooth did nothing on the Windows 10 laptop, and on another Windows 10
computer. **Cause:** Swell asks for the newer format of tray messages and Windows answers yes, but Smooth 0.7.1 on Windows 10 kept
sending the old one, which Swell ignored. Why Smooth does so there is not known. **Fix:** `tray::heard` reads both formats, and counts
one click once. **Files:** `src/tray.rs`, `src/main.rs`, `CHANGELOG.md`, the changelog page. **Checked:** fmt, clippy, 24 tests; real
clicks on the laptop: 0.2.2 ignored all, the new build opened and closed the mixer and opened the menu.

**Released 0.2.3 (2026-12-30):** release v0.2.3 is live, signed, with its update file.

## 2026-12-30: The film on the website and in the README

**Asked for:** use the product film "Meet Swell" as the promo video on GitHub and the landing page. **Done:** a film section under
the first screen of `site/index.html` with a play button, captions and the note that the voice is made by a computer; the video
(1280 by 720, 9.8 MB) loads only after a click; `media-src 'self'` in the security rules; a picture in `README.md` that links to
the film, because GitHub shows no player for a video in the repository. **Files:** `site/index.html`, `site/site.css`,
`site/site.js`, `site/vercel.json`, `site/film/`, `site/changelog/index.html` (security rules only), `docs/film.jpg`, `README.md`.
**Checked:** plays at 1280 and 375 pixels wide, 12 captions, nothing wider than the screen, fmt, clippy, 24 tests, changelog check.
**Source:** `C:\Dev\swell-video`.

## 2026-12-30: The film gets its own page, and the website answers

**Reported:** the picture on GitHub led to `#film`, which is only a place on the front page. **Asked for:** a proper fix, the film
starting by itself at a low volume, a more interactive front page, and a look at layout and formatting. **Done:** `/film` with eight
chapters to click; the film starts by itself when it is on screen, at 30% volume, and rests when it is not. Where a browser refuses
sound it starts silent with a button "Turn on the sound". Nobody who asked for less motion or to save data gets a film unasked.
The mixer on the front page can be heard (four instruments made in the browser, each through its own volume, mute and output), takes
the seven colours and the dark look, and the cards "See who is loud" and "Or leave the mouse alone" now do what they say. README: one
picture at the top instead of two, moving, linked to `/film`. **Found and fixed on the way:** the menu was too wide on phones and
wrapped on tablets; the headline jumped when outputs opened. **Files:** `site/index.html`, `site/site.css`, `site/site.js`,
`site/film.js`, `site/film/`, `tools/changelog.mjs` (makes both pages), `docs/film.webp`, `README.md`. **Checked:** 360 to 1280 pixels
wide, with the security rules of the real host, sound allowed and refused, less motion, no errors in the console, 24 tests.

## 2026-12-30: The film floats along, and three pages in detail

**Asked for:** more moving pictures at the start of the README, the film shrinking into a bubble when the page is scrolled, animation on
scroll, and pages of their own with more detail for "What it does", "Get it" and "Take part". **Done:** the film shrinks as far as you
scroll and rests in the corner with buttons for play, sound and close; a click on it leads back. The pages `/features`, `/download` and
`/contribute`, written in `tools/pages/` and made by `tools/changelog.mjs`, with short silent clips. The bar on small screens has a menu
instead of missing links. Parts settle into place while scrolling, only where the browser can do it and nobody asked for less motion.
README: three moving pictures under the film, and the settings picture sits beside its text (it left a big hole before).
**Found and fixed on the way:** on phones the film shrank before it had left the screen; the bar was 18 pixels too wide at 320; an error
in the console when play was followed at once by pause. **Files:** `site/index.html`, `site/site.css`, `site/film.js`, `site/pages.js`,
`site/clips/`, `site/features/`, `site/download/`, `site/contribute/`, `tools/changelog.mjs`, `tools/pages/`, `docs/`, `README.md`.
**Checked:** all six pages at 320 to 1280 pixels wide, the bubble with a mouse wheel at 1280 and 375, with less motion, with the security
rules of the real host, no errors in the console, fmt, clippy, 24 tests, changelog check.
**Also (download count):** the badge in the README said 37, the website 20. The badge counted `swell.update` too, the small file that
Swell reads to look for updates. It now takes the number of the website, which counts only `swell.exe`.
**Also (links):** "Download" and "Get Swell" only jumped down the front page. Now "Download" starts the file (on a phone it opens
`/download`) and "Get Swell" opens `/download`. The star count led to a page that GitHub shows only to people who are signed in; it leads
to the project now. **Checked:** every link on all six pages, on a computer and a phone.

## 2026-12-30: what changed, inside Swell (0.2.4, not released yet)

**Asked for:** "changelogs / what changed inside the app, arrow button functionality". The row "Look for updates now" had an
arrow that led nowhere.

**Made:** the row is now "Updates and what changed" and opens a page: what Swell knows about updates, with a button, and
below it what was added, changed and fixed in the three newest versions. "All versions" leads to the changelog on
the website, as the user asked. The program carries `CHANGELOG.md`; the text about a newer version comes signed
in `swell.update`. The tray menu, and the message after an update, open the same page. Rows that open something outside of Swell have
another sign than the arrow.

**Found on the way**
- Versions up to 0.2.3 read at most 4096 bytes of `swell.update`. `tools/release.ps1` cuts the notes so that it stays below.
- Development copies shared the window name and the registry with the installed Swell. They have their own now
  (`Software\Swell Dev`), so both can run at once.

- The program is 33 KB bigger, about 850 KB, so the website says 850 instead of 820. Built for size it would be 743 KB, but a
  short measurement could not show that it stays as fast, so that is not used.

**Files:** `src/notes.rs`, `src/ui.rs`, `src/ui/page.rs`, `src/draw.rs`, `src/main.rs`, `src/tray.rs`, `src/update.rs`,
`src/settings.rs`, `src/memory.rs`, `assets/test.*`, `tools/release.ps1`, `tools/changelog.mjs`, `README.md`, `SECURITY.md`, `CHANGELOG.md`, `site/`, `tools/pages/`.

**Checked** on Windows 11, dark and light: every state of the page against a test address that offered 9.8.7 (look, found, updating, failed,
back), keyboard, wheel, the end of the list, the real GitHub. On Windows 10 (22H2, the laptop): the same states, scrolling, the settings,
and the message after an update with its click. **Not checked:** `tools/release.ps1` with the real key.

## 2026-12-30 11:15: 0.2.4 released

**Asked for:** "Release 0.2.4".

**Done:** #33 merged into `main` (50c8393) with a merge commit, `swell.exe` and `swell.update` built and signed by `tools/release.ps1`, release
v0.2.4 and the website published from that commit, `preview` brought up to `main`.

**Checked:** format, lint, 27 tests and the one that is usually left out, the changelog check. The public download is byte for byte what was
built (870,632 bytes), its signature is valid for `assets/update.key`, `swell.update` has 1,502 bytes (versions before 0.2.4 read 4,096). The
pages of the website answer, the front page and the changelog are those of `main`. **Not checked:** a running 0.2.3 updating itself to 0.2.4.

## 2026-12-30 11:45: a smaller program, and the questions on the front page (0.2.5)

**Asked for:** the questions of the download page on the front page; the program at 820 KB or less.

**Done:** the questions stand after "Get Swell", the download page links to them (#35). `opt-level = "s"`: 743,424 bytes built, about 735 KB
signed, instead of 861,184 and 850 KB. The sizes on the website follow.

**Checked:** cycles of the drawing thread per picture, old and new setting in turn, with a virus scan running beside it: 6.0 to 7.1 million
before (7 runs), 5.5 to 6.3 million after (6 runs; a seventh gave no result, most likely because a click elsewhere closed the mixer). Five more
runs of the small build alone all finished, with 5.6 to 7.0 million. Format, lint and all tests, also built with the new setting. The mixer looked at on Windows 11.
On Windows 10 (the laptop) it starts and lists the apps. **Not checked:** its mixer on the screen there.

## 2026-12-30: 0.2.5 released

**Done:** #37 merged into `main` (f8d4292), release v0.2.5 and the website published together, `preview` brought up to `main`.

**Checked:** format, lint, 27 tests, changelog check. Signed file 750,824 bytes, SHA-256 d141fac7ecc4c875fed6ed0f242f8dc8b9176bfd13e41b5d501295294dbb688f.
The signature of `swell.update` is valid with the key in the program, and both public downloads are identical to the built files. All six
pages answer; the front page, changelog, download and features pages are the same as in `main`.
**Not checked:** a running 0.2.4 updating itself to 0.2.5.

## 2026-12-30 20:10: installing on the office PC failed (0.2.6)

**Asked for:** what is wrong with Swell on the office PC (Windows 10, Smooth): clicks and updates; then a picture of "Swell could not be
installed. Access is denied. (os error 5)"; and "Install on this computer" in the settings too.

**Causes**
- That PC still ran 0.2.1, which doesn't hear clicks under Smooth on Windows 10 (fixed in 0.2.3), so its update couldn't be started either.
- A newer download only opened the older running copy and ended.
- The first install worked. A click made during it opened the menu again before Swell could end. The installed copy waited for the old
  one, and the second install could not replace its file.

**Done:** Swell ignores clicks once it installs or quits. A newer download asks to replace an older running copy. The settings have
"Install on this computer" while Swell runs from a file.

**Files:** `src/main.rs`, `src/install.rs`, `src/apps.rs`, `src/settings.rs`, `src/ui.rs`, `src/ui/page.rs`, README, changelog, website.

**Checked** on Windows 11: a click that waits behind "Quit Swell" kept 0.2.5 running and no longer does. With a test copy that has its own
folders, window and registry keys: replacing an older copy with Yes and with No, and installing from the settings with more clicks and a
second install behind it. Format, lint, 28 tests. The settings looked at. **Not checked:** the same on Windows 10, and the published file.

## 2026-12-30 20:30: 0.2.6 released

**Done:** #40 merged into `main` (7863f6b) with a merge commit, release v0.2.6 and the website published together, `preview` brought up to `main`.

**Checked:** format, lint, 28 tests and the one that is usually left out, changelog check. Signed file 752,872 bytes, SHA-256
b183b50d007d88f71114fd86eb7cebeb34ff6d9f1f0ff9fd31482540f4750a07. Both public downloads are identical to the built files, all six pages
answer and are the same as in `main`. The owner's PC had updated itself from 0.2.3 to 0.2.5 that afternoon.
**Not checked:** 0.2.6 on Windows 10, and a running 0.2.5 updating itself to 0.2.6.

## 2026-12-30 21:30: the update stood at "Updating" on the office PC (0.2.7)

**Asked:** how to see the progress, and whether it does anything at all.

**Cause:** it did not any more. The new file was in place, but the old copy never ended and the update was taken back after 20 seconds.
The same end state came up here every time the menu of the icon was opened during an update; that this also happened on the office PC is
likely, not proven. 0.2.6 had the same fault.

**Done:** the row shows the download in KB with a bar, then the seconds of the check. The menu closes when Swell leaves, and a copy that
doesn't end within 4 seconds is ended. Shorter texts for a failed update, which were cut off.
Files: `src/update.rs`, `src/main.rs`, `src/ui.rs`, `src/ui/page.rs`, changelog and site.

**Checked (Windows 11, test copies, own update server):** menu open: 0.2.6 stuck, 0.2.7 updates; frozen old copy ended after 4 seconds;
slow check and broken download looked at in pictures; 28 tests, lint, format. **Not checked:** Windows 10, and the real published file.

## 2026-12-30 22:00: more tests for 0.2.7, also without Smooth

**Asked:** more tests, find and solve bugs, also on the regular Windows taskbar and in any circumstances, stay below 820 KB.

**Found by a test and fixed:** the icon stood still after the taskbar announced itself again; 4 starts at once left 3 copies; the menu by
keyboard opened at the mouse; holding the button on the icon closed and reopened the flyout; a quick click beside the flyout could leave
the button held; one unreadable entry hid all later ones among the hidden apps. The icon now also survives a failed drawing.
**Found by reading and changed, not provable here:** the sound service of Windows starting again, Enter told twice, the size of the icon after
another scale, a screen that goes away, another look for updates after 10 minutes without an answer.
Files: `src/main.rs`, `src/tray.rs`, `src/audio.rs`, `src/settings.rs`, `src/update.rs`, `src/ui.rs` (new test with 60,000 random steps).

**Checked on Windows 11:** Windows taskbar hidden and always visible: open, close, menu, middle click, Enter, Space, menu key; second screen
at negative places; swapped buttons; 160 taps and 12,688 new icons without a leak; closed 0 %, open 0.5 % of a core; damaged settings; ending in
any moment; updating plain, with the menu open, with 3 more starts, in a locked folder. 29 tests, lint, format. Program 753,152 bytes (735.5 KB) before signing.
The tests had muted the sound and moved Spotify to 50 %; both were put back, and Smooth was started again.
**Not checked:** Windows 10 (the laptop was off), another scale for real, a real restart of the sound service.

## 2026-12-30 23:40: 0.2.7 tested on Windows 10

On the laptop (Windows 10, build 19045), beside the installed 0.2.5, with a debug build of the same code. No program code changed.

**With Smooth and on the Windows taskbar, which is on the right side there:** real clicks open and close it, holding the button closes it
and it stays closed, a click elsewhere closes it, right click opens the menu at the icon. The flyout stands beside the taskbar.
**Also:** a new taskbar, 4 starts at once leave one copy, 60 taps without a leak, 0 % while closed, ending with the menu open.
**Updating** from an own test server to a newer test version, plain and with the menu open (what kept the old version running before): both work.
Test files, task and settings removed; Smooth and the taskbar setting are as before. Not checked: the real published update, another scale.

## 2026-12-30, late evening: 0.2.7 released

Release pull request 45, `main` at 7d693e8, tag v0.2.7, website published. `swell.exe` has 761,576 bytes (743.7 KB), SHA-256
fd5ccfc6a47c4d243d06979505c041107232ff841ac1078c7eca4d7184f82aaa, signed with the same certificate as 0.2.6.
**Checked:** both public files are the built ones, the six website pages are those of `main`, and a 0.2.6 finds the update at the public
address, accepts its signature and shows what changed. 30 tests, lint and format pass.
**Not checked:** pressing Update on an installed Swell with the public file. The owner's three computers still have 0.2.5.

## 2026-12-30, late evening: installing 0.2.7, every way

**Asked:** does "Install on this computer" work properly. Tested on Windows 11 with the code of v0.2.7 (and v0.2.6 as the older one), built with
its own names for window, settings and startup entry, in a user folder with spaces, "&" and "Ü" in its name.
**All fine:** new download and Yes; the same download again; No and later from the settings or from the icon's menu; over an older installed
one (settings kept); over an older one that runs from a file with its menu open; in a locked folder (a message, and Swell keeps running);
removing it (nothing left). The installed file has no mark "from the internet", and the download can be deleted. No code changed.
**Watch out:** a test click muted the microphone by mistake; it was switched on again.
**Not checked:** the signed release file itself, the Windows warning for a downloaded file, and installing on Windows 10 with 0.2.7.

## 2026-12-31: a black screen at the office, and slow computers (0.2.8, not released)

**Reported:** after the update to 0.2.7 the office PC (Windows 10, Intel HD 4400) went black at a click on "see what changed".
**Found:** `dwm.exe`, which draws the screen, had crashed (0xe0464645). The timing points to the taskbar Smooth 0.7.1 with Live glass, not to
Swell: the first such crash there came 30 minutes after Smooth first ran and two days before Swell, and the laptop had 7 of them only while
Smooth was tested, none in Swell's tests. Not proven by causing it on purpose. Smooth's glass was set to Solid on both, as the owner asked.
**Bug in Swell found on the way:** its drawing never came back after such a crash. `recover` made a new target while the old one still held the
window (0x88980800), and the queue of the thread was lost with the first failure (0x8001010E). Nobody told Swell about the restart either.
**Changed:** `src/pace.rs` (new), `src/draw.rs`, `src/main.rs`, `src/audio.rs`, `Cargo.toml`, README, changelog.
**Checked:** on Windows 11 and the Windows 10 laptop, with and without a graphics card (`SWELL_WEAK`): opens, the message about a restarted
screen three times in a row, pictures looked at, 0 % while closed. On the laptop weak mode took 7.8 % of a core instead of 13.7 %, and 38 MB
instead of 51. 30 tests, lint, format.
**Not checked:** a real restart of `dwm.exe`, a real battery saver, a computer that is slow enough by itself.

## 2026-12-31: the missing community files

**Asked for:** the open points on GitHub's page "Community standards".
**Done:** `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md` (the part "Help out" of the README moved there) and `ACCESSIBILITY.md`, which says openly
that screen readers and contrast themes don't work yet.
**Checked:** every key and setting named there against the code; format, lint and tests. GitHub counts these files only once they are on `main`.

## 2026-12-31: louder and quieter, smoother motion, Discussions

**Asked for:** shortcuts for louder and quieter, smoother animations, the program below 850 KB (before: 820 KB), and GitHub's
Discussions set up in an organized way.

**Made**
- Two more shortcuts. Pressed while Swell is closed, a small window with only the main volume shows for 1.5 seconds and never takes
  the keyboard. The one for muting shows it too. Quieter never turns the sound back on.
- Pages slide in, the list rolls out, closed parts fade out and can no longer be clicked, numbers run along with the bars.
- Discussions are on, with forms for questions, ideas and things to show. The issue page points there.

**Problem found and changed:** on the first opening after a start, "No app is playing sound" flashed. That text now comes in slowly, so
it should hardly be seen before the apps are there. The first opening was not photographed again.

**Checked:** formatting, clippy, 33 tests, release file 760,320 bytes. On screen with a test copy: each shortcut once and held,
muted and back, the small window gone after its time, the program in front kept the keyboard, page change and closing in slow steps.

**Not checked:** full-screen games, Windows 10, and the small window on the laptop and the office computer.

**Files:** `src/main.rs`, `src/ui.rs`, `src/ui/page.rs`, `src/settings.rs`, `src/draw.rs`, `.github/`, documents and website texts.

## 2026-12-31: louder and quieter for the app in front

**Asked for:** shortcuts for the app that is being used, and the main volume when nothing plays there.

**Made:** two more shortcuts. The sound thread looks which program is in front, takes its volume of that moment and changes it, or the
main volume if the program plays nothing. The small window shows the app with its name. An app that falls silent while the
keys are held keeps them, so the main volume doesn't jump.

**Problem found and fixed:** the flash of "No app is playing sound" came from every change of the main volume while Swell was
closed: that emptied the list of apps. The last list now stays until Swell looks again.

**Checked:** formatting, clippy, 34 tests. On screen with a test copy: with a silent program in front the main volume changed;
with a player in front only the player went to 80%, 86% and back to 100%; the small window disappeared after its time.

**Not checked:** apps from the Store, full-screen games, Windows 10.

**Files:** `src/audio.rs`, `src/apps.rs`, `src/main.rs`, `src/ui.rs`, `src/ui/page.rs`, `src/settings.rs`, documents and website texts.

## 2026-12-31: release of 0.2.8

**Asked for:** release 0.2.8, with everything merged since 0.2.7.

**Done:** built and signed with `tools/release.ps1` (772,840 bytes, SHA-256 `21805cbcb096680dfad149fd9cdd432796bac612380f464eaffc7ed2d56c3442`),
the size on the website corrected to 755 KB, `preview` merged into `main`, release and website published together.

**Problem at publishing, fixed:** the first upload of the website took the pages from the local `main`, which was still that of 0.2.7, so the
old pages went online again for some minutes. The second one took them from `origin/main`.

**To publish the website:** `git fetch`, then `git archive origin/main:site`, never the local `main`. Afterwards look for the new version
on https://swell.bohuvuj.com/changelog, because a finished upload doesn't say that it was the right one.

**Checked:** the published `swell.exe` is the signed one byte for byte, `swell.update` names 0.2.8, GitHub's community page is at 100%, and the
forms for issues and discussions show.

**Not checked:** updating from 0.2.7 by a click.
