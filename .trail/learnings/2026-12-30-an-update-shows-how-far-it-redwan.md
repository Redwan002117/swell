---
title: "An update shows how far it is, and an old copy that doesn't end is ended"
author: Redwan
date: 2026-12-30
branch: update-progress
cost: { minutes: 35, tokens: 349392 }
id: l-df28ae3e
scope: repo
status: active
src: agent
touches:
  - SESSION_LOGS.md
  - CHANGELOG.md
  - Cargo.lock
  - Cargo.toml
  - README.md
  - site/changelog/index.html
  - site/download/index.html
  - src/apps.rs
  - src/install.rs
  - src/main.rs
---

## Decided
The row on the page with the changes says what the update does: connecting, how many KB have arrived, and how long the new version is being checked. The check has no known length, so its bar shows a running light and the seconds, not a made-up percentage. Updating from the menu or the message opens that page.
The program that takes over gives the old copy 4 seconds to end and then ends it. An open menu is closed when Swell leaves.
In the code: `src/update.rs` (Step, see_off), `src/main.rs` (leave, update_here), `src/ui/page.rs` (doing, bar).
## Tried and ruled out
Only ignoring clicks while leaving (0.2.6): a menu that is already open still swallows the end, and the old copy ran on. After 20 seconds the update was taken back while the page said "Updating" for good.
## Watch out
The copy that takes over is always the old version's program, so a fix here only helps from the update after it. 0.2.6 to 0.2.7 can still get stuck if the menu is opened meanwhile.
A click posted beside the flyout in a test is passed on as a real press without a release: the left button then counts as held and every flyout closes at once.
