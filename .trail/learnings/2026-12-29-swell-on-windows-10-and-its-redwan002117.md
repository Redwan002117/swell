---
title: "Swell on Windows 10, and its own aurora website"
author: Redwan002117
date: 2026-12-29
branch: landing-readme
cost: { minutes: 1, tokens: 3927 }
id: l-2ee4f135
scope: repo
status: active
src: agent
---

## Decided
Swell runs on Windows 10 (build 19045) and 11. `router()` asks for the Windows 11 id of the audio policy interface first, then the Windows 10 id 2a59116d-6c4f-45e0-a74f-707e3fef9258; the functions sit in the same places. The panel is solid when Windows is older than build 22000 or transparency effects are off. The C++ runtime is linked in, so the exe runs on a fresh Windows. The website has Swell's own light glossy aurora look, not Bohuvuj's brand look: the owner asked for that. Bohuvuj is credited as the studio.
## Tried and ruled out
RectangleClip for the rounded glass: only in Windows 11. CompositionRoundedRectangleGeometry with a geometric clip works on both.
## Watch out
Setting an output for a process without a sound stream answers "The parameter is incorrect", so a test has to open a silent stream first. The ignored test needs a sound output: `cargo test -- --include-ignored`.
