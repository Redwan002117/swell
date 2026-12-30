---
title: "Swell is built small, because the fast setting drew no faster"
author: Redwan
date: 2026-12-30
branch: smaller
cost: { minutes: 1, tokens: 3450 }
id: l-0f28f985
scope: repo
status: active
src: agent
touches:
  - Cargo.toml
  - site/index.html
  - tools/pages/download.html
  - tools/pages/features.html
---

## Decided
Swell is built for size: 735 KB signed instead of 850 KB. The owner asked for 820 KB or less. A picture takes the same processor time as before, so nothing was given up.

## Tried and ruled out
- Measuring the time per picture: too noisy with other programs running. Processor cycles of the drawing thread, builds taking turns, gave steady numbers (about 6 million cycles a picture for both).
- Optimising for speed with less inlining (about 810 KB) and the middle setting (about 835 KB): bigger than the smallest, which already cost nothing. Their speed was not measured.

## Watch out
- The website states the size in three pages. Look at the signed file, which is about 8 KB bigger than the built one.
- The film says "820 KB" aloud, and its page repeats that as a quote. That text stays with the film.
- A click anywhere closes the mixer, so a measuring run can end up without a result.

In the code: `opt-level = "s"` in `Cargo.toml`; sizes in `site/index.html`, `tools/pages/download.html`, `tools/pages/features.html`; cycles with `QueryThreadCycleTime` around `gfx.paint` in `src/main.rs`.
