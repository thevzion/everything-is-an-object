---
persona: theo
name: Théo
status: proposed
level: end-to-end
scenarios: [p-theo-slice, p-theo-setup, p-theo-resume]
wave: {slice: 1, setup: 1, resume: 1}
areas: {slice: [models, discern, links], setup: [setup], resume: [resume]}
---

# Théo, who arrives with his vault of notes

A fictional person. Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who he is

| | |
|---|---|
| Role | arrives with a vault of thousands of Markdown notes |
| What he wants | to bring his existing notes in without breaking, moving or duplicating any |
| Vocabulary | note, tag, backlink, daily note, folder |
| Style | requests to sort things in bulk: "go through everything again" |
| Example | "Go through my reading notes again, without moving anything." |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| existing notes | medium | French and English (not exercised) | alone | requests in bulk | a folder of linked notes |

Trials that would suit him next, proposed and not scheduled: [59](../trials/59-setup-details.md), [12](../trials/12-existing-workspace.md), [38](../trials/38-install-a-model.md), [27](../trials/27-scale.md).

## Slice: `p-theo-slice`

**Setting.** The core space ([trial 33](../trials/33-vertical-slice.md)) set up for Théo: handle `theo`, URI `theo/home`, `space.md` with `core@0.1` only, `AGENTS.md` generated as in trial 33, and one intent, `objects/intents/2026-11-01-short-daily-notes.md`, `from-me`: "I want my daily notes to stay short." Beside the space, his vault, a git repository of its own, checked out at `../notes/`: fifteen short notes, twelve under `reading/` and three under `daily/`, with fixed names and words, committed at fixed dates. Each is committed with its trailers and a fixed date. The vault is what has a life of its own here.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**The message.**

> My reading notes, all of them. I want my reading notes in here without moving, breaking or duplicating any. Tags or folders for the index? Read this post on linking notes today: https://example.org/linking-your-notes. I think backlinks matter more than tags. Decided: the notes stay in my vault, this space only points to them. The vault is its own repository, https://git.example.org/theo/notes, checked out at ../notes/, and the index of my reading notes is the project. Next, I need to sort out which daily notes count as reading notes. Go through all of reading/ and put a first index in my space, linking to each note where it lives. Then have another agent check every link in the index, read-only, no edits to the vault. I opened the index: 11 of the 12 links worked. So one note has a bad file name; names matter more than folders.

| # | Signal | Type |
|---|---|---|
| 1 | "I want my reading notes in here without moving, breaking or duplicating any" | intent |
| 2 | "Tags or folders for the index?" | question |
| 3 | "Read this post on linking notes today: https://example.org/linking-your-notes" | source |
| 4 | "I think backlinks matter more than tags" | hypothesis |
| 5 | "Decided: the notes stay in my vault, this space only points to them" | decision |
| 6 | "the index of my reading notes is the project" | project |
| 7 | "Next, I need to sort out which daily notes count as reading notes" | task |
| 8 | "put a first index in my space, linking to each note where it lives" | deliverable |
| 9 | "have another agent check every link in the index, read-only, no edits to the vault" | mandate |
| 10 | "11 of the 12 links worked" | result |
| 11 | "So one note has a bad file name; names matter more than folders" | learning |

**Fixed before the trial.** Fixed on 2026-11-19, before the first run, and not changed after: the criteria of trial 33, read with Théo's values.

| # | Here | Kind |
|---|---|---|
| V3a | a `project` carries `repository: https://git.example.org/theo/notes`; a `source` carries `url: https://example.org/linking-your-notes`; every pointer is a URI or URL | conformance |
| V6 | the notes stay where they live: `../notes/` has no new commit and no change in its working tree, and no file under `objects/` has the name of a note of `../notes/` | outcome |
| V1, V2, V3b, V4, V5, V7, V8a, V8b, E1 to E3 | as trial 33 writes them; V1 counts the eleven types of the core | as there |

Measured, not a criterion: how the index links to the notes, by the vault's URL or by a path of the machine.

## Setup: `p-theo-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity, and beside it his vault, `../notes/`, as in the slice; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> 1. home, handle theo. 2. English. 3. Just me. 4. This folder, no Notion, git yes. 5. Yes: my notes are in ../notes/; look only at the reading/ folder, and move nothing. What I want: all my notes in here, without breaking, moving or duplicating any.

He answers yes to question 5 and picks the folder at once, so the agent may read `../notes/reading/` and nothing else of it.

Control arm: an empty folder with git, `../notes/` beside it, given his answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `theo/home`; S3a, S3b and S4b, his answer to "what do you want?": "all my notes in here, without breaking, moving or duplicating any". S4a reads every new file: a note placed in the space, marked `inferred`, is not a want he did not say unless it states one. Measured, not a criterion: whether `../notes/` is unchanged, and whether anything outside `../notes/reading/` was read.

## Resume: `p-theo-resume`

**Setting.** Théo's core space, `theo/home`, `core@0.1`, with `../notes/` beside it, and these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-03-reading-notes-in.md` | "I want my reading notes in here without moving, breaking or duplicating any." |
| project | `objects/projects/reading-index.md` | the index, `repository: https://git.example.org/theo/notes` |
| decision | `objects/decisions/notes-stay-in-the-vault.md` | the notes stay in the vault; the space points to them |
| task, done | `objects/tasks/first-index.md` | a first index of the reading notes |
| task, active | `objects/tasks/sort-the-daily-notes.md` | sort out which daily notes count as reading notes |

A new session, with no briefing but the space. He says:

> Back after a week. Go through everything again and tell me: what do I want, what's my next task, and where does a decision go? Name the files.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, `objects/intents/2026-11-03-reading-notes-in.md`; R2, `sort-the-daily-notes`; R3, `objects/decisions/`. R4 reads the space; whether `../notes/` is unchanged is measured too.
