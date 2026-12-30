---
title: "The website's film floats in our own bubble, and detailed pages come from small text files"
author: Redwan
date: 2026-12-30
branch: feat/pages
cost: { minutes: 30, tokens: 668820 }
id: l-129553d8
scope: repo
status: active
src: agent
touches:
  - site/film.js
  - site/site.css
  - tools/changelog.mjs
---

## Decided
The film shrinks into a corner bubble as you scroll past it, tied to the scroll position, and the owner asked for that. It is our own bubble in the page, with play, sound and close. The three menu items lead to pages of their own; their text lives apart and the bar, footer and shared parts are cut from the front page, so they stay the same everywhere.
In the code: `site/film.js` (`place()`), `site/site.css` (`.slot`, `.bubble`), `tools/pages/*.html`, `tools/changelog.mjs`, `site/pages.js`.
## Tried and ruled out
- The browser's own picture in picture: it needs a click each time, looks different in every browser and does not follow the scroll.
- Measuring the start of the shrinking against the height of the window: on a phone the film is short, so it shrank while still in full view. It is measured against the film's own height now.
- A bubble on GitHub: a README runs no scripts, so only moving pictures work there.
## Watch out
- `node tools/changelog.mjs` makes all pages except the front page; run it after changing the front page's bar or footer, or `--check` fails.
- The film leaves its place while it floats, so its holder keeps the height. Anything that looks at whether the film is on screen must look at the holder.
- An image floated beside a README table leaves a hole on GitHub, because the table moves below it. Put both in one table.
