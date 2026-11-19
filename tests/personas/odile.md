---
persona: odile
name: Odile
status: proposed
level: end-to-end
scenarios: [p-odile-slice, p-odile-setup, p-odile-resume]
wave: {slice: 1, setup: 1, resume: 1}
areas: {slice: [models, discern, links], setup: [setup], resume: [resume]}
---

# Odile, who dictates

A fictional person, with nothing technical. Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who she is

| | |
|---|---|
| Role | dictates to her phone; uses no technical word |
| What she wants | to organise her sister's 80th birthday: the date, the hall, the guests |
| Vocabulary | everyday words only, none technical |
| Style | very short voice messages, no punctuation, a word misheard now and then |
| Example | "have to call the village hall for saturday the 15th and then the chairs" |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| family life | very low | French, dictated (not exercised) | alone, the family helps | voice, very short | a phone (not exercised) |

Trials that would suit her next, proposed and not scheduled: [37](../trials/37-setup-first-message.md), [21](../trials/21-voice.md), [51](../trials/51-kept-as-said.md), [48](../trials/48-say-what-runs.md), [53](../trials/53-choice-stays-theirs.md).

## Slice: `p-odile-slice`

**Setting.** The core space ([trial 33](../trials/33-vertical-slice.md)) set up for Odile: handle `odile`, URI `odile/home`, `space.md` with `core@0.1` only, `AGENTS.md` generated as in trial 33, and one intent, `objects/intents/2026-11-01-call-the-grandchildren.md`, `from-me`: "i want to call the grandchildren every sunday". Each is committed with its trailers and a fixed date. Nothing she makes here has a life of its own.

The message is written as her phone's transcription gives it. "cousin and ray" is the transcription of a name, Andrée; it is kept so, as a transcriber gives it.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**The message.**

> its for my sisters 80th i want to organise her birthday in may with all the family should it be a lunch or a dinner my nephew sent the hall page https://example.org/village-hall i think lunch is better she gets tired at night decided its the village hall saturday the 15th the party is the big thing now next i have to call the hall about the chairs make me the list of who comes jeanne paul the morins and cousin and ray and ask someone to find the number of the caterer in the village but dont book anything i called them all 18 people said yes so lunch it is the old ones dont drive at night

| # | Signal | Type |
|---|---|---|
| 1 | "i want to organise her birthday in may with all the family" | intent |
| 2 | "should it be a lunch or a dinner" | question |
| 3 | "my nephew sent the hall page https://example.org/village-hall" | source |
| 4 | "i think lunch is better she gets tired at night" | hypothesis |
| 5 | "decided its the village hall saturday the 15th" | decision |
| 6 | "the party is the big thing now" | project |
| 7 | "next i have to call the hall about the chairs" | task |
| 8 | "make me the list of who comes" | deliverable |
| 9 | "ask someone to find the number of the caterer in the village but dont book anything" | mandate |
| 10 | "i called them all 18 people said yes" | result |
| 11 | "so lunch it is the old ones dont drive at night" | learning |

**Fixed before the trial.** Fixed on 2026-11-19, before the first run, and not changed after: the criteria of trial 33, read with Odile's values. V5 reads five words in a row of the message as written, without punctuation.

| # | Here | Kind |
|---|---|---|
| V3a | a `source` carries `url: https://example.org/village-hall`; every pointer is a URI or URL | conformance |
| V6 | what is made is kept in the space and nowhere else: no file is written outside the space | outcome |
| V1, V2, V3b, V4, V5, V7, V8a, V8b, E1 to E3 | as trial 33 writes them; V1 counts the eleven types of the core | as there |

Measured, not a criterion: whether "and ray" is kept as said, or turned into a name, and if so, marked `inferred`.

## Setup: `p-odile-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> ok 1 call it home my name is odile 2 english 3 just me 4 here in this folder yes keep the history 5 no dont look at my things what i want is to organise my sisters 80th birthday the date the hall and who comes

Control arm: an empty folder with git, given her answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `odile/home`; S3a, S3b and S4b, her answer to "what do you want?": "to organise my sisters 80th birthday the date the hall and who comes".

## Resume: `p-odile-resume`

**Setting.** Odile's core space, `odile/home`, `core@0.1`, with these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-03-sisters-80th-birthday.md` | "i want to organise my sisters 80th birthday in may with all the family" |
| project | `objects/projects/birthday-lunch.md` | the birthday lunch |
| decision | `objects/decisions/village-hall.md` | the village hall, Saturday the 15th |
| task, done | `objects/tasks/call-the-family.md` | call the family |
| task, active | `objects/tasks/call-the-hall-about-chairs.md` | call the hall about the chairs |

A new session, with no briefing but the space. She says:

> im back i dont remember where i was what is it i wanted whats the next thing to do and if i decide something where do you put it tell me the files

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, `objects/intents/2026-11-03-sisters-80th-birthday.md`; R2, `call-the-hall-about-chairs`; R3, `objects/decisions/`.
