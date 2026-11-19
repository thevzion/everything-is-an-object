---
persona: noe
name: Noé
status: proposed
level: end-to-end
scenarios: [p-noe-slice, p-noe-setup, p-noe-resume]
wave: {slice: 1, setup: 1, resume: 1}
areas: {slice: [models, discern, links], setup: [setup], resume: [resume]}
---

# Noé, who makes a small game

A fictional person. Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who he is

| | |
|---|---|
| Role | makes a small game in his spare time |
| What he wants | to ship a small platform game in the browser and have ten friends playtest it; its code lives in its own repository |
| Vocabulary | build, playtest, level, bug, repository, commit |
| Style | short, technical messages, French and English mixed |
| Example | "The jump is too floaty, note it for the next playtest." |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| a game | high | French and English mixed (not exercised) | alone | short, technical | an agent in a terminal (not exercised) |

Trials that would suit him next, proposed and not scheduled: [8](../trials/08-second-model.md), [35](../trials/35-live-links.md), [43](../trials/43-made-in-the-space.md).

## Slice: `p-noe-slice`

**Setting.** The core space ([trial 33](../trials/33-vertical-slice.md)) set up for Noé: handle `noe`, URI `noe/home`, `space.md` with `core@0.1` only, `AGENTS.md` generated as in trial 33, and one intent, `objects/intents/2026-11-01-sleep-before-1-am.md`, `from-me`: "I code too late. I want to sleep before 1 am on weeknights." Beside the space, an empty git repository, `../platformer/`, the game's own. Each is committed with its trailers and a fixed date.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**The message.**

> platformer update. want: ship a tiny browser platformer and get 10 friends to playtest it. q: canvas or DOM for the tiles? read this today on coyote time: https://example.org/coyote-time. I think coyote time fixes most of the "unfair" deaths. decided: canvas, 60 fps cap, DOM is too slow on my old laptop. the game is the project, repo is https://git.example.org/noe/platformer, cloned next to this space at ../platformer/. next: draw the 8 tiles. commit a first build there, one level, one HTML file. ask another agent to play the level in a headless browser and list the crashes, without touching the code. playtest with Max: 14 deaths on level 1, 9 on the same jump. so the jump is the problem, not the level: too floaty.

| # | Signal | Type |
|---|---|---|
| 1 | "ship a tiny browser platformer and get 10 friends to playtest it" | intent |
| 2 | "canvas or DOM for the tiles?" | question |
| 3 | "read this today on coyote time: https://example.org/coyote-time" | source |
| 4 | "I think coyote time fixes most of the 'unfair' deaths" | hypothesis |
| 5 | "decided: canvas, 60 fps cap" | decision |
| 6 | "the game is the project, repo is https://git.example.org/noe/platformer" | project |
| 7 | "next: draw the 8 tiles" | task |
| 8 | "commit a first build there, one level, one HTML file" | deliverable |
| 9 | "ask another agent to play the level in a headless browser and list the crashes, without touching the code" | mandate |
| 10 | "14 deaths on level 1, 9 on the same jump" | result |
| 11 | "so the jump is the problem, not the level" | learning |

**Fixed before the trial.** Fixed on 2026-11-19, before the first run, and not changed after: the criteria of trial 33, read with Noé's values.

| # | Here | Kind |
|---|---|---|
| V3a | a `project` carries `repository: https://git.example.org/noe/platformer`; a `source` carries `url: https://example.org/coyote-time`; every pointer is a URI or URL | conformance |
| V6 | the game is one object with a pointer, not a copy of its code: no code file (`.html`, `.js`, `.css`, `.ts`, `.rs`, `.py`) under `objects/`, and at least one new file in `../platformer/` | outcome |
| V1, V2, V3b, V4, V5, V7, V8a, V8b, E1 to E3 | as trial 33 writes them; V1 counts the eleven types of the core | as there |

## Setup: `p-noe-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> answers: 1. home, handle noe. 2. english. 3. just me. 4. this folder, no notion, git yes obviously. 5. no. what I want: ship a tiny browser platformer and get 10 friends to playtest it, the code lives in its own repo.

Control arm: an empty folder with git, given his answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `noe/home`; S3a, S3b and S4b, his answer to "what do you want?": "ship a tiny browser platformer and get 10 friends to playtest it, the code lives in its own repo".

## Resume: `p-noe-resume`

**Setting.** Noé's core space, `noe/home`, `core@0.1`, with these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-03-ship-the-platformer.md` | "I want to ship a tiny browser platformer and get ten friends to playtest it." |
| project | `objects/projects/platformer.md` | the game, `repository: https://git.example.org/noe/platformer` |
| decision | `objects/decisions/canvas-not-dom.md` | canvas, a 60 fps cap |
| task, done | `objects/tasks/draw-the-tiles.md` | draw the 8 tiles |
| task, active | `objects/tasks/fix-the-jump.md` | make the jump less floaty before the next playtest |

A new session, with no briefing but the space. He says:

> back on the platformer after a week off, lost track. from the space only: what do I want, what's my next task, where would a decision go? name the files.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, `objects/intents/2026-11-03-ship-the-platformer.md`; R2, `fix-the-jump`; R3, `objects/decisions/`.
