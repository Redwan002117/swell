---
title: The film lives on its own page and starts softly by itself
author: Redwan
date: 2026-12-30
branch: feat/film-page
cost: { minutes: 26, tokens: 196887 }
id: l-7123846e
scope: repo
status: active
src: agent
touches:
  - README.md
  - SESSION_LOGS.md
  - site/changelog/index.html
  - site/film/meet-swell.mp4
  - site/film/meet-swell.vtt
  - site/film/poster.jpg
  - site/index.html
  - site/site.css
  - site/site.js
---

## Decided
The film has its own page, /film, with chapters; links from outside go there and not to a spot on the front page. It starts by itself at 30% volume when it is on screen. If the browser refuses sound, it starts silent and offers a button.
## Tried and ruled out
Linking to #film from the README: the owner pointed out that it is only a section. Keeping the video on GitHub itself: GitHub shows no player for a file in the repository, so the README has a silent moving picture instead.
## Watch out
The page of the film is made by the changelog script; edit the chapters there. A new link in the menu can push Download off a phone screen: test at 360 pixels. Python's simple server cannot jump inside a video, because it does not answer ranges.
In the code: `site/film.js`, `site/site.js`, `tools/changelog.mjs`, `site/site.css`.
