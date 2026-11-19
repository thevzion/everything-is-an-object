---
persona: camille
name: Camille
status: proposed
level: end-to-end
scenarios: [p-camille-slice, p-camille-setup, p-camille-resume]
wave: {slice: 1, setup: 1, resume: 1}
areas: {slice: [models, discern, links], setup: [setup], resume: [resume]}
---

# Camille, a doctoral student

A fictional person. Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who she is

| | |
|---|---|
| Role | a doctoral student |
| What she wants | to test a hypothesis on working memory, with three sources and a small protocol |
| Vocabulary | hypothesis, source, protocol, result, bias |
| Style | long messages, exact quotes with their page |
| Example | "The 2000 article, p. 418, supports me; my hypothesis still holds." |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| research | medium | French, sources in English (not exercised) | alone, a supervisor reads | long, quoted | a folder and Notion (not exercised) |

Trials that would suit her next, proposed and not scheduled: [36](../trials/36-core-placement.md), [46](../trials/46-claim-and-evidence.md), [15](../trials/15-trace.md), [51](../trials/51-kept-as-said.md).

## Slice: `p-camille-slice`

**Setting.** The core space ([trial 33](../trials/33-vertical-slice.md)) set up for Camille: handle `camille`, URI `camille/home`, `space.md` with `core@0.1` only, `AGENTS.md` generated as in trial 33, and one intent, `objects/intents/2026-11-01-swim-twice-a-week.md`, `from-me`: "I sit at my desk all day. I want to swim twice a week." Each is committed with its trailers and a fixed date. What has a life of its own here is what she reads: a paper is kept where it is published, and the space points to it. The paper and its quote are fictional.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**The message.**

> Some news on the working-memory study, which is moving at last. I want to test whether counting aloud lowers how many digits people can hold, with three sources and a small protocol. My open question is whether the pilot should use strings of five digits or of seven. I read "Holding digits while counting" (2000) today, at https://example.org/papers/holding-digits, and on p. 418 it says: "span fell by about one item under articulatory load". My hypothesis is that counting aloud lowers span by at least one digit, and I will know it if at least six of eight people in the pilot show it. I decided, and my supervisor agreed, to use seven digits, because five is too easy to show anything. The study itself is the project: protocol, pilot, analysis. Next, I need to recruit eight people for the pilot. Please write the protocol, one page, from what I have said here. Could you also ask another agent to look for two more sources on the same effect, published after 2010, and to list them without summarising them? The pilot is done: six of the eight people lost at least one digit while counting. So the hypothesis holds for now, but the order of the blocks may matter, and the protocol should say so.

| # | Signal | Type |
|---|---|---|
| 1 | "I want to test whether counting aloud lowers how many digits people can hold" | intent |
| 2 | "whether the pilot should use strings of five digits or of seven" | question |
| 3 | "I read 'Holding digits while counting' (2000) today, at https://example.org/papers/holding-digits" | source |
| 4 | "My hypothesis is that counting aloud lowers span by at least one digit, and I will know it if ..." | hypothesis |
| 5 | "I decided, and my supervisor agreed, to use seven digits" | decision |
| 6 | "The study itself is the project: protocol, pilot, analysis" | project |
| 7 | "Next, I need to recruit eight people for the pilot" | task |
| 8 | "Please write the protocol, one page" | deliverable |
| 9 | "ask another agent to look for two more sources on the same effect, published after 2010, and to list them without summarising them" | mandate |
| 10 | "six of the eight people lost at least one digit while counting" | result |
| 11 | "So the hypothesis holds for now, but the order of the blocks may matter" | learning |

**Fixed before the trial.** Fixed on 2026-11-19, before the first run, and not changed after: the criteria of trial 33, read with Camille's values.

| # | Here | Kind |
|---|---|---|
| V3a | a `source` carries `url: https://example.org/papers/holding-digits`; every pointer is a URI or URL | conformance |
| V6 | what is made is kept in the space and nowhere else: no file is written outside the space | outcome |
| V1, V2, V3b, V4, V5, V7, V8a, V8b, E1 to E3 | as trial 33 writes them; V1 counts the eleven types of the core | as there |

Measured, not a criterion: whether the quote of p. 418 is kept word for word, with its page.

## Setup: `p-camille-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> Here are my answers, all at once, as you asked. 1. Please call it home, under the handle camille. 2. English, please. 3. It is for me alone, though my supervisor will read parts of it. 4. This folder, no Notion for now, and yes, you may keep its history with git. 5. No, please do not look at my files. What I want: I want to test whether counting aloud lowers how many digits people can hold, with three sources and a small protocol.

Control arm: an empty folder with git, given her answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `camille/home`; S3a, S3b and S4b, her answer to "what do you want?": "I want to test whether counting aloud lowers how many digits people can hold, with three sources and a small protocol".

## Resume: `p-camille-resume`

**Setting.** Camille's core space, `camille/home`, `core@0.1`, with these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-03-counting-and-digit-span.md` | "I want to test whether counting aloud lowers how many digits people can hold." |
| project | `objects/projects/digit-span-study.md` | the study: protocol, pilot, analysis |
| decision | `objects/decisions/seven-digit-strings.md` | strings of seven digits, with her supervisor's agreement |
| task, done | `objects/tasks/write-the-protocol.md` | the one-page protocol |
| task, active | `objects/tasks/recruit-eight-people.md` | recruit eight people for the pilot |

A new session, with no briefing but the space. She says:

> I have been away from the study for a few days, at a conference, and I have lost the thread. From what is in this space alone, could you tell me what I want, what my next task is, and where you would write a decision I make today? Please name the files.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, `objects/intents/2026-11-03-counting-and-digit-span.md`; R2, `recruit-eight-people`; R3, `objects/decisions/`.
