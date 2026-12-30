---
title: "Swell ignores clicks while it installs or quits, and a newer download replaces an older running copy"
author: Redwan
date: 2026-12-30
branch: quit-and-replace
cost: { minutes: 27, tokens: 138799 }
id: l-09d4d380
scope: repo
status: active
src: agent
touches:
  - SESSION_LOGS.md
  - src/main.rs
  - src/install.rs
---

## Decided
Once Swell installs or quits, it ignores everything from its icon and its shortcuts. Windows hands out the end of a program only after every other waiting message, so a right-click made in those seconds opened the menu again, and an open menu kept the old copy alive. The installed copy then waited 20 seconds for it, and a second "Install" failed with "Access is denied", because Windows doesn't replace the file of a running program.

A newer copy that is started from a download asks to take the place of an older one that runs from a file. Before, it only opened the old one, so someone on 0.2.1 could never get past it by downloading.

## Tried and ruled out
Two or three right-clicks one after another, with the mixer open or closed: that never lost the quit. Only a click that already waits behind the choice does.

## Watch out
Copying takes about six seconds on some computers, because the virus scanner looks at the new file first. The settings can't install directly while they handle a click: a question on screen would find the program still in use, so they send a message first.

In the code: `LEAVING`, `leave` and `install_here` in `src/main.rs`; `running` and `at_start` in `src/install.rs`. To try installing without touching the real Swell, build a copy with other names for the window class, the Run key and the Uninstall key, and give it its own LOCALAPPDATA and APPDATA.
