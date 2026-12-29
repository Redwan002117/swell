---
title: "Swell's settings are a page inside the mixer, and its shortcuts need a modifier key"
author: Redwan
date: 2026-12-29
branch: settings
cost: { minutes: 1, tokens: 4011 }
id: l-70b94c3f
scope: repo
status: active
src: agent
touches:
  - src/main.rs
  - src/tray.rs
---

## Decided
Settings are a second page of the mixer window behind the gear, not a window of their own: one look, one drawing code, and the keyboard works the same. The tray menu only opens it. Shortcuts that work everywhere are registered with Windows and need Ctrl, Alt or Win, or a key from F13 on.

In the code: `src/settings.rs` keeps them in HKCU\Software\Swell (`usable` decides which keys are allowed), `src/ui/page.rs` draws the page (`settings_layout`), `src/main.rs` registers the keys (`arm`, `listen`).

## Tried and ruled out
Ticks in the tray menu for every choice, in `src/tray.rs`: it grew with each setting and could not show colours, sizes or shortcuts.

## Watch out
While new keys are being chosen, the old shortcuts are given back to Windows, otherwise pressing them opens the mixer instead. Tests that post key messages cannot hold Ctrl or Alt, so they use F15 and F16; try real combinations by hand.
