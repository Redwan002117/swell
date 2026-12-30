---
title: "The icon is deleted and added again when a taskbar refuses it, and starting is guarded against twins"
author: Redwan
date: 2026-12-30
branch: more-tests
cost: { minutes: 17, tokens: 153967 }
id: l-61da78b9
scope: repo
status: active
src: agent
touches:
  - CHANGELOG.md
  - Cargo.lock
  - Cargo.toml
  - SESSION_LOGS.md
  - site/changelog/index.html
  - site/download/index.html
  - src/main.rs
  - src/ui.rs
  - src/ui/page.rs
  - src/update.rs
---

## Decided
When the taskbar refuses the icon, Swell deletes it and adds it again, and tries once more after 2 seconds. A taskbar can announce itself although it still has the old icon (Smooth starting and ending does that), and then it takes no second one.
Starting is guarded by a named mutex until the window exists. The place where the button was pressed decides whether a click on the icon belongs to the press that closed the flyout.
In the code: `src/tray.rs` (send, set, AGAIN), `src/main.rs` (STARTING, pressed, press, recover in icon), `src/audio.rs` (Cmd::Show).
## Tried and ruled out
Only a longer pause after closing: someone who closes it elsewhere and clicks the icon at once would get no answer.
## Watch out
Tests with real clicks: with the flyout open, the icons behind the arrow of the Windows taskbar lie under it, so a click there changes an app's volume. WM_SETTINGCHANGE can only be sent, not posted. A new version that is stopped within 4 seconds counts as broken and is taken back.
