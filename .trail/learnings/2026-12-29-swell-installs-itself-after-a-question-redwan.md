---
title: "Swell installs itself after a question, and one file still works on its own"
author: Redwan
date: 2026-12-29
branch: install
cost: { minutes: 5, tokens: 198405 }
id: l-afa2910f
scope: repo
status: active
src: agent
touches:
  - src/main.rs
  - src/tray.rs
---

## Decided
The first start offers to install Swell for this user, because people expect to delete what they downloaded. The program does it itself instead of a separate installer, so there is one file, no administrator and no extra tool. No is a full answer: the file then runs where it is.
Someone who already has a loose copy is not asked again at each start; the menu offers it.
## Tried and ruled out
Copying the file as it is: the copy keeps the mark "from the internet" and Windows asks again at each start. It is read and written instead.
Looking for a running copy first: a newer download then only opened the old installed one.
## Watch out
Windows does not replace the file of a running program, so the running copy must leave first.
A program can't delete its own file; a small command does it a moment after the uninstall.
In the code: `src/install.rs`. Copies built for development never ask, so test this with a release build or a trial copy.
