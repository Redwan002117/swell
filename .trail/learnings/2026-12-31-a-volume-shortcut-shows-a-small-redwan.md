---
title: A volume shortcut shows a small window that never takes the keyboard
author: Redwan
date: 2026-12-31
branch: feat/volume-keys
id: l-1a2ac685
scope: repo
status: active
src: agent
touches:
  - ".github/ISSUE_TEMPLATE/config.yml"
  - ".github/ISSUE_TEMPLATE/issue.yml"
  - ACCESSIBILITY.md
  - CHANGELOG.md
  - CONTRIBUTING.md
  - README.md
  - SESSION_LOGS.md
  - site/changelog/index.html
  - site/download/index.html
  - site/features/index.html
---

## Decided
Louder and quieter use the window of the flyout with a page that holds only the main volume, because a second window would need its own drawing. It comes without activation and closes by its own timer. Nothing counts it as the flyout, so the shortcut for opening and a click on the tray give the whole one. Quieter keeps a muted computer muted, because sound must never start by turning it down.

## Tried and ruled out
- Closing the small window on a click elsewhere, like the flyout: in a game the button is held all the time, so it would vanish at once.
- Sending the volume keys of Windows: Windows then shows its own window, and Ctrl and Alt are still held at that moment.

## Watch out
- `cargo test` does not rebuild the program. Run `cargo build` before looking at a test copy, or an old one starts and seems broken.
- A test copy opens on the screen where the mouse is, so take pictures by the place of its window, not by a fixed corner.

In the code: `src/main.rs` (`show_volume`, `pressed_keys`, `peek`), `src/ui.rs` (`Page::Peek`, `nudge`, `leave`, `Way`), `src/draw.rs` (`veil`)
