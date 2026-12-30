---
title: "What changed is a page inside Swell, and its text for a newer version travels signed with the update"
author: Redwan
date: 2026-12-30
branch: feat/whats-new
cost: { minutes: 42, tokens: 485941 }
id: l-b4da0d05
scope: repo
status: active
src: agent
touches:
  - CHANGELOG.md
  - Cargo.lock
  - Cargo.toml
  - assets/test.key
  - assets/test.update
  - src/draw.rs
  - src/main.rs
  - src/memory.rs
  - src/notes.rs
  - src/settings.rs
---

## Decided
- The program shows the three newest versions, with Added, Changed and Fixed, on a page of the settings; details and older versions are a click away on the website (the owner asked for this). One text serves the program, the website, the release and the update file, so they can't differ.
- What is new in a version that is not here yet comes in the signed file that offers it. It is read before the update, and nobody else can put words there.
- An arrow leads to a page inside Swell. Rows that open Windows or the website have the "opens elsewhere" sign.
- Development copies have their own window name and registry key, so they run beside the installed one.

## Tried and ruled out
- Fetching the changelog from the website when the page opens: one more thing asked from the internet, unsigned, and empty without a connection.
- A row that looks for updates right away and answers with a Windows message: with the arrow it looked like a page and seemed to do nothing.

## Watch out
- Versions up to 0.2.3 read at most 4096 bytes of the update file and see no update at all if it is longer. The release tool leaves out the last lines of the notes when needed.
- CHANGELOG.md must begin with the version in Cargo.toml; a test fails otherwise.
- Text over several lines gets its height from Windows before the page is laid out.

In the code: src/notes.rs, src/ui/page.rs (news_layout, measure, search_row), src/draw.rs (lines), src/update.rs (LARGEST_NOTE), tools/release.ps1, tools/changelog.mjs --signed
