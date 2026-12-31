---
title: "Swell draws again after the screen part of Windows crashed, and goes easy on slow computers"
author: Redwan
date: 2026-12-30
branch: lighter-on-weak-pcs
id: l-243b304b
scope: repo
status: active
src: agent
touches:
  - CHANGELOG.md
  - Cargo.toml
  - README.md
  - SESSION_LOGS.md
  - src/audio.rs
  - src/draw.rs
  - src/main.rs
---

## Decided
Swell notices a slow computer by itself, without a setting: no graphics driver that works, Windows saves the battery, or pictures that keep taking longer than 28 ms. Then it draws 30 pictures a second and leaves out half the shadow; in the first two cases also the opening movement. It judges anew each time the flyout opens, because a computer can be busy for a while only.
On Windows 10 there is no layer for the blur at all, since nothing would be seen of it.
## Tried and ruled out
Making the new drawing before the old one is dropped: Windows says the window already belongs to one (0x88980800). Handing the thread's queue from one to the next: after one failure it is gone and every later try fails (0x8001010E). So the queue lives as long as the program, and the old drawing gives the window free first.
Blaming Swell for the black screen on old Intel graphics with Windows 10: the times of the crashes fit the taskbar Smooth with Live glass. Compare the Dwminit entries of the event log with what ran before searching in Swell.
## Watch out
When dwm.exe restarts, painting does not fail, it just shows nothing. Only WM_DWMCOMPOSITIONCHANGED tells.
In the code: `src/pace.rs`, `Program::recover` and `Gfx::let_go`. A debug build with SWELL_WEAK=1 draws without the graphics card; posting 0x031E to the window tests the restart. A real crash of dwm.exe was not tried.
