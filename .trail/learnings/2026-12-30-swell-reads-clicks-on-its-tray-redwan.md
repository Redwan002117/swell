---
title: Swell reads clicks on its tray icon in both the old and the new format
author: Redwan
date: 2026-12-30
branch: tray-clicks-windows-10
cost: { minutes: 64, tokens: 664525 }
id: l-856c9846
scope: repo
status: active
src: agent
touches:
  - SESSION_LOGS.md
  - ".github/ISSUE_TEMPLATE/bug.yml"
  - ".github/pull_request_template.md"
  - CHANGELOG.md
  - Cargo.lock
  - Cargo.toml
  - README.md
  - SECURITY.md
  - site/changelog/0.2.2.png
---

## Decided
A taskbar can answer yes to the newer format of tray messages and still send the old one. Swell therefore looks at each message to see which format it has, instead of trusting the answer. In the old format it acts only on the release of a mouse button, so that one click counts once.

In the code: `tray::heard` in `src/tray.rs`, used by `WM_TRAY` in `src/main.rs`. New format: high word of lParam is the icon's number. Old format: it is 0 and wParam is the number.

## Tried and ruled out
Registering the icon again when the taskbar starts: a freshly added icon got the old format too, although NIM_SETVERSION returned true. Different rights of the two programs: both ran at the same level.

## Watch out
Seen with Smooth 0.7.1 on Windows 10 build 19045; the same version on Windows 11 sends the new format. Posting a message to Swell's window as a test hides this, because the test then chooses the format. Test with real clicks, and find the icon first, since the bar can be rearranged.
