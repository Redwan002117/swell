---
title: "Swell draws its volume flyout natively, and asks only playing apps for their level"
author: Redwan002117
date: 2026-12-29
branch: preview
cost: { minutes: 35, tokens: 278870 }
id: l-d67d3b85
scope: repo
status: active
src: agent
touches:
  - Cargo.lock
  - Cargo.toml
  - src/apps.rs
  - src/audio.rs
  - src/draw.rs
  - src/main.rs
  - src/tray.rs
  - src/ui.rs
---

## Decided
Swell is a small volume mixer for the Windows tray, made because the owner wanted EarTrumpet's jobs with the look of their Smooth taskbar. It draws with Direct2D and lets the Windows compositor blur the glass, so no browser runs. Each app is one wide row that is itself the slider: an icon to mute, the name, the number, and the live level inside the filled part. It opens over the place that was clicked. Numbers are the ones Windows itself uses. Sound calls run on their own thread, because they can take long and must never hold up a picture.
In the code: `src/audio.rs` (sound thread), `src/ui.rs` (layout and springs, tested without Windows), `src/draw.rs`.

## Tried and ruled out
Reading every app's level 90 times a second: each reading is a call to another process. Now only apps that play are read, once per picture.
Cutting each filled row out with a rounded mask, and laying out the same text for every picture: together a large part of the drawing time. A plain rounded shape looks the same once the filled part is wider than its corners.

## Watch out
Switching the default output and moving one app use two Windows parts without public documentation; a Windows update can break them. Older players that use the oldest sound calls keep playing on the old output until they start again.
Smooth hides the Windows taskbar and keeps no space for its own bar, so the flyout leaves room itself.
An app's level is measured before its volume, so the shown level is level times volume.
Apps built on Edge's web view play from a helper program; the name must come from the program that started it.
Changes made in the registry by a copy started from the Claude app stay private to that app, so test "Start with Windows" from a copy the owner started.
