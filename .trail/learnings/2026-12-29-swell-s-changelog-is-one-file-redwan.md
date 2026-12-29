---
title: "Swell's changelog is one file that feeds the website, the release text and later the program"
author: Redwan
date: 2026-12-29
branch: changelog
cost: { minutes: 9, tokens: 109207 }
id: l-aaabe100
scope: repo
status: active
src: agent
touches:
  - Cargo.lock
  - Cargo.toml
  - README.md
  - SECURITY.md
  - SESSION_LOGS.md
  - site/index.html
  - src/main.rs
  - src/settings.rs
  - src/tray.rs
  - src/ui.rs
---

## Decided
Like Smooth, every version gets one part in one changelog, written for users. The website page and the release text on GitHub are made from it, so nobody writes the same news three times.

In the code: `CHANGELOG.md`, `tools/changelog.mjs` (writes `site/changelog/index.html`, `--check`, `--notes 0.3.0`), `tools/release.ps1` stops when the part is missing or the page is old, `page` in `src/update.rs` opens the page at that version.

## Tried and ruled out
Loading the releases from GitHub in the browser: the page would need a script, would be empty without it, and depends on GitHub's request limit. Argus's one file per language: Swell speaks only English.

## Watch out
The page takes its bar and footer from `site/index.html`, so run the script after changing those too. The website is published by hand: publish it together with the release, or it shows a version nobody can download.
