---
title: "The sound thread, not the window, decides which app a shortcut changes"
author: Redwan
date: 2026-12-31
branch: feat/app-keys
id: l-74ef879c
scope: repo
status: active
src: agent
touches:
  - ACCESSIBILITY.md
  - CHANGELOG.md
  - README.md
  - SESSION_LOGS.md
  - site/changelog/index.html
  - site/features/index.html
  - src/apps.rs
  - src/audio.rs
  - src/main.rs
  - src/settings.rs
---

## Decided
The window only sends the process that is in front. The sound thread finds its streams, reads the volume of that moment, and falls back to the main volume when nothing plays there. It counts each step, so the window can tell a finished step from any other change. An app that falls silent while the keys are held keeps them, because otherwise the main volume would jump in the middle.

## Tried and ruled out
- Deciding in the window from its own list of apps: while Swell is hidden nobody reads the streams, so that list is old.

## Watch out
- Publishing while hidden used to empty the list of apps, and the next opening flashed "No app is playing sound". The last list has to stay.
- Apps from the Store sit in a frame of a Windows helper, so the process of the front window is the wrong one there.

In the code: `src/audio.rs` (`step`, `publish`), `src/apps.rs` (`in_front`), `src/main.rs` (`show_step`)
