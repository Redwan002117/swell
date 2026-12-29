---
title: "Swell remembers app volumes itself, but leaves outputs to Windows"
author: Redwan002117
date: 2026-12-29
branch: landing-readme
cost: { minutes: 75, tokens: 649558 }
id: l-2f66ab48
scope: repo
status: active
src: agent
touches:
  - ".cargo/config.toml"
  - README.md
  - SESSION_LOGS.md
  - site/icon.png
  - site/index.html
  - site/og.png
  - src/audio.rs
  - src/draw.rs
  - src/main.rs
---

## Decided
Swell keeps only the volume of each app. Windows already remembers which output an app plays through and how loud each output is, so a second copy would only disagree with it. The volume is given back once per new sound stream, so a change the app or Windows makes afterwards wins.
The website is on Vercel (project swell-mixer, https://swell.bohuvuj.com/, published by hand from `site/`) and loads nothing from other sites. The content security policy rules out inline styles and scripts.
In the code: src/memory.rs, src/audio.rs (`listen`), src/tray.rs (`first_start`), site/vercel.json.
## Tried and ruled out
GitHub Pages: its job never started, because GitHub had locked the account over a billing issue. On Vercel the first upload of a new project is public at once, even when a preview is asked for.
A file for the volumes: the registry changes one value at a time, with nothing to write as a whole.
## Watch out
The repository only allows actions of GitHub pinned by commit.
The wiki's git repository exists only after a first page was saved in the browser.
Test with a copy whose class name and registry key are patched, or it opens the running Swell and changes its settings.
A released swell.exe is built with --remap-path-prefix for the user folder, or the name of that folder ends up in the file.
