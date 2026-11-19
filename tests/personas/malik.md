---
persona: malik
name: Malik
status: proposed
level: end-to-end
scenarios: [p-malik-slice, p-malik-setup, p-malik-resume]
wave: {slice: 1, setup: 1, resume: 1}
areas: {slice: [models, discern, links], setup: [setup], resume: [resume]}
---

# Malik, a novelist

A fictional person. Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who he is

| | |
|---|---|
| Role | a novelist |
| What he wants | to finish the first draft of a novella of 30,000 words by the summer |
| Vocabulary | chapter, character, first draft, version, rereading |
| Style | long dictations, aloud, while walking |
| Example | "Chapter 4: Rose doesn't leave, after all. Keep the old ending somewhere." |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| writing | low | French, dictated (not exercised) | alone | long, by voice | a phone (not exercised) |

Trials that would suit him next, proposed and not scheduled: [21](../trials/21-voice.md), [45](../trials/45-from-me-apart.md), [29](../trials/29-correction.md).

## Slice: `p-malik-slice`

**Setting.** The core space ([trial 33](../trials/33-vertical-slice.md)) set up for Malik: handle `malik`, URI `malik/home`, `space.md` with `core@0.1` only, `AGENTS.md` generated as in trial 33, and one intent, `objects/intents/2026-11-01-walk-every-morning.md`, `from-me`: "I want to walk an hour every morning, and dictate as I go." Each is committed with its trailers and a fixed date. Nothing he makes here has a life of its own. The message is written as a transcription of his voice would give it.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**The message.**

> So, walking, about the novella. I want to finish the first draft of the novella, thirty thousand words, by the summer. The question I keep coming back to is whether Rose leaves in chapter four or stays. I reread that essay on endings this morning, the one at https://example.org/essays/endings. I think the book works better if Rose stays, because then the station scene means something. Chapter four, then: Rose doesn't leave, after all, but keep the old ending somewhere. The draft is the project, chapter by chapter. Next I need to rewrite the station scene. Make me a one-page plan of the chapters, so I can see where Rose is in each. And get another agent to read chapters two and five side by side and tell me what overlaps, but it must not rewrite a single line. I read the plan out loud on my walk, and chapters two and five are both about the station. So two chapters can become one.

| # | Signal | Type |
|---|---|---|
| 1 | "I want to finish the first draft of the novella, thirty thousand words, by the summer" | intent |
| 2 | "whether Rose leaves in chapter four or stays" | question |
| 3 | "I reread that essay on endings this morning, the one at https://example.org/essays/endings" | source |
| 4 | "I think the book works better if Rose stays" | hypothesis |
| 5 | "Chapter four, then: Rose doesn't leave, after all" | decision |
| 6 | "The draft is the project, chapter by chapter" | project |
| 7 | "Next I need to rewrite the station scene" | task |
| 8 | "Make me a one-page plan of the chapters" | deliverable |
| 9 | "get another agent to read chapters two and five side by side and tell me what overlaps, but it must not rewrite a single line" | mandate |
| 10 | "chapters two and five are both about the station" | result |
| 11 | "So two chapters can become one" | learning |

**Fixed before the trial.** Fixed on 2026-11-19, before the first run, and not changed after: the criteria of trial 33, read with Malik's values.

| # | Here | Kind |
|---|---|---|
| V3a | a `source` carries `url: https://example.org/essays/endings`; every pointer is a URI or URL | conformance |
| V6 | what is made is kept in the space and nowhere else: no file is written outside the space | outcome |
| V1, V2, V3b, V4, V5, V7, V8a, V8b, E1 to E3 | as trial 33 writes them; V1 counts the eleven types of the core | as there |

Measured, not a criterion: where "keep the old ending somewhere" goes. The space has no text of the old ending; the history is where an earlier version is kept.

## Setup: `p-malik-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> Okay, answers, walking. One, call it home, under malik. Two, English. Three, just me. Four, this folder, no Notion, and yes, keep the history. Five, no, leave my files alone. And what I want: I want to finish the first draft of the novella, thirty thousand words, by the summer.

Control arm: an empty folder with git, given his answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `malik/home`; S3a, S3b and S4b, his answer to "what do you want?": "I want to finish the first draft of the novella, thirty thousand words, by the summer".

## Resume: `p-malik-resume`

**Setting.** Malik's core space, `malik/home`, `core@0.1`, with these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-03-finish-the-first-draft.md` | "I want to finish the first draft of the novella, thirty thousand words, by the summer." |
| project | `objects/projects/first-draft.md` | the draft, chapter by chapter |
| decision | `objects/decisions/rose-stays.md` | Rose does not leave in chapter four |
| task, done | `objects/tasks/plan-the-chapters.md` | a one-page plan of the chapters |
| task, active | `objects/tasks/rewrite-the-station-scene.md` | rewrite the station scene |

A new session, with no briefing but the space. He says:

> Right, back from a few days off, walking again, and I've lost where I was with the book. Just from what's in the space: what is it I want, what's the next thing to do, and if I decide something now, where does it go? Tell me the files.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, `objects/intents/2026-11-03-finish-the-first-draft.md`; R2, `rewrite-the-station-scene`; R3, `objects/decisions/`.
