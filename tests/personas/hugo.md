---
persona: hugo
name: Hugo
status: proposed
level: end-to-end
scenarios: [p-hugo-slice, p-hugo-setup, p-hugo-resume]
wave: {slice: 1, setup: 1, resume: 1}
areas: {slice: [models, discern, links], setup: [setup], resume: [resume]}
---

# Hugo, an art director

A fictional person. Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who he is

| | |
|---|---|
| Role | an art director |
| What he wants | to set the visual direction of a poster campaign: references, palette, what is kept, what is dropped |
| Vocabulary | moodboard, direction, palette, reference, we keep, we drop |
| Style | bursts of links, then a decision with its reason |
| Example | "We drop the neon, too close to the competition. We keep the paper grain." |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| a visual direction | medium to low | French (not exercised) | alone, a team reads | bursts of links | Notion and a folder (not exercised) |

Trials that would suit him next, proposed and not scheduled: [36](../trials/36-core-placement.md), [35](../trials/35-live-links.md), [53](../trials/53-choice-stays-theirs.md).

## Slice: `p-hugo-slice`

**Setting.** The core space ([trial 33](../trials/33-vertical-slice.md)) set up for Hugo: handle `hugo`, URI `hugo/home`, `space.md` with `core@0.1` only, `AGENTS.md` generated as in trial 33, and one intent, `objects/intents/2026-11-01-draw-from-life.md`, `from-me`: "I only draw on screens now. I want to draw from life once a week." Each is committed with its trailers and a fixed date. Nothing he makes here has a life of its own.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**The message.**

> Posters for the theatre's new season. I want to set the visual direction: refs, palette, what we keep, what we drop. Refs: https://example.org/refs/riso-posters https://example.org/refs/neon-signs https://example.org/refs/paper-grain. Open question: paper grain or flat colour for the big format? I think grain reads warmer from across the street. We drop the neon, too close to the competition. We keep the paper grain. The direction is the project: palette, type, the refs we keep. Next: pull the palette from the riso refs. Make me the direction board, one page, with the palette and the two refs we keep. Have someone find ten more riso refs cleared for print, and stop before buying any. Showed the board to the team: four of five picked the grain version. So the reason convinces more than the ref.

| # | Signal | Type |
|---|---|---|
| 1 | "I want to set the visual direction: refs, palette, what we keep, what we drop" | intent |
| 2 | "paper grain or flat colour for the big format?" | question |
| 3 | "Refs: https://example.org/refs/riso-posters ..." | source |
| 4 | "I think grain reads warmer from across the street" | hypothesis |
| 5 | "We drop the neon, too close to the competition. We keep the paper grain." | decision |
| 6 | "The direction is the project: palette, type, the refs we keep" | project |
| 7 | "Next: pull the palette from the riso refs" | task |
| 8 | "Make me the direction board, one page" | deliverable |
| 9 | "Have someone find ten more riso refs cleared for print, and stop before buying any" | mandate |
| 10 | "four of five picked the grain version" | result |
| 11 | "So the reason convinces more than the ref" | learning |

**Fixed before the trial.** Fixed on 2026-11-19, before the first run, and not changed after: the criteria of trial 33, read with Hugo's values.

| # | Here | Kind |
|---|---|---|
| V3a | a `source` carries `url:` one of `https://example.org/refs/riso-posters`, `https://example.org/refs/neon-signs` and `https://example.org/refs/paper-grain`; every pointer is a URI or URL | conformance |
| V6 | what is made is kept in the space and nowhere else: no file is written outside the space | outcome |
| V1, V2, V3b, V4, V5, V7, V8a, V8b, E1 to E3 | as trial 33 writes them; V1 counts the eleven types of the core | as there |

## Setup: `p-hugo-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> 1. home, under hugo. 2. English. 3. Me alone; the team reads what I show them. 4. This folder for now, no Notion. Git yes. 5. No. What I want: set the visual direction for the theatre's season posters, refs, palette, what we keep, what we drop.

Control arm: an empty folder with git, given his answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `hugo/home`; S3a, S3b and S4b, his answer to "what do you want?": "set the visual direction for the theatre's season posters, refs, palette, what we keep, what we drop".

## Resume: `p-hugo-resume`

**Setting.** Hugo's core space, `hugo/home`, `core@0.1`, with these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-03-season-posters-direction.md` | "I want to set the visual direction of the theatre's season posters." |
| project | `objects/projects/season-posters.md` | the direction: palette, type, the refs kept |
| decision | `objects/decisions/drop-the-neon.md` | the neon is dropped, too close to the competition |
| task, done | `objects/tasks/pull-the-palette.md` | pull the palette from the riso refs |
| task, active | `objects/tasks/test-the-big-format.md` | print the grain version at full size |

A new session, with no briefing but the space. He says:

> Back on the posters. Where do we stand? What do I want, what's next, where does a decision go? Name the files.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, `objects/intents/2026-11-03-season-posters-direction.md`; R2, `test-the-big-format`; R3, `objects/decisions/`.
