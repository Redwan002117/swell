---
title: "Swell updates itself after a click, and only with files signed by our own key"
author: Redwan
date: 2026-12-29
branch: updates
cost: { minutes: 38, tokens: 369869 }
id: l-378e7e29
scope: repo
status: active
src: agent
touches:
  - src/main.rs
  - src/tray.rs
  - build.rs
---

## Decided
Swell follows Smooth's update process: look in the background, say it once, install only after a click, and let the old program watch the new one and return if it does not start. The code is our own, because Smooth is GPL and Swell is MIT.
Each release has a small signed file with version, size and checksum. The signature is checked with a key inside the program, separate from what Windows thinks of the certificate, so a recognised certificate can replace ours later without breaking updates.
The tray icon is Swell's logo with bars that follow the volume, because a plain speaker looked the same as EarTrumpet's.
## Tried and ruled out
Trusting only the checksum GitHub lists, as Smooth does: whoever can change the release can change that too.
Staying on top once at opening: Smooth covers the whole screen with a window that is also always on top and can come up later, so Swell looks again while it is open.
## Watch out
Losing the Bohuvuj certificate means no installed copy accepts another update. It needs a backup.
RUSTFLAGS as an environment variable switches off the build settings of the project; the release script passes its flags with --config.
A trial copy beside the running Swell needs another window class and registry folder, or it only opens the running one.
In the code: `src/update.rs`, `tools/release.ps1`, `assets/update.key`, `build.rs` (SWELL_FROM and SWELL_KEY for trials).
