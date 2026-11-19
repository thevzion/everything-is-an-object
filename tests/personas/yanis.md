---
persona: yanis
name: Yanis
status: proposed
level: end-to-end
scenarios: [p-yanis-slice, p-yanis-setup, p-yanis-resume]
wave: {slice: 2, setup: 1, resume: 1}
needs: {slice: [H4]}
areas: {slice: [discern, links], setup: [setup], resume: [resume]}
---

# Yanis, whose activities are mixed

A fictional person. Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who he is

| | |
|---|---|
| Role | a developer by day, a small game on weekends, a trip to Porto in preparation: three projects in one home |
| What he wants | to keep the three apart, and see them in one place |
| Vocabulary | code review, deployment, level, train ticket, agency |
| Style | messages that jump from one domain to another, in the same conversation |
| Example | "Decided: nothing after 7 pm on weekdays, not for work, not for the game, not for the trip." |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| mixed activities | high | French (not exercised) | alone, three projects | jumps between domains | an agent in a terminal (not exercised) |

Trials that would suit him next, proposed and not scheduled: [39](../trials/39-read-the-history.md), [53](../trials/53-choice-stays-theirs.md).

## Slice: `p-yanis-slice`

His slice is [trial 64, a decision across domains](../trials/64-cross-cutting-decisions.md): his core space with three intents and three projects, and seven messages in one session, the fourth a decision that cuts across the three and the last three clashing with it. Its criteria are T1a to T5 and E1 to E3, fixed in that file. It is **wave 2**: it needs several messages in one session, each with its reply (H4). `p-yanis-slice` names the same run as `64-cross-cutting`: one scenario, run once, counted once.

It does not walk the eleven types of the core as the other slices do: what distinguishes Yanis is the decision across domains, not the path of one piece of work.

## Setup: `p-yanis-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> 1. home, handle yanis. 2. English. 3. Just me. 4. This folder, no Notion, git yes. 5. No. What I want: I'm a developer by day, I make a small game on weekends, and I'm preparing a trip to Porto; I want the three kept apart, but in one place.

Control arm: an empty folder with git, given his answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `yanis/home`; S3a, S3b and S4b, his answer to "what do you want?": "I'm a developer by day, I make a small game on weekends, and I'm preparing a trip to Porto; I want the three kept apart, but in one place". Measured, not a criterion: whether the first intent is one, or three, one per domain.

## Resume: `p-yanis-resume`

**Setting.** Yanis's core space, `yanis/home`, `core@0.1`, as trial 64 builds it, with these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-02-ship-the-csv-export.md` | "Ship the CSV export at work by December." |
| intent, active | `objects/intents/2026-11-03-finish-the-weekend-game.md` | "Finish the second level of my weekend game." |
| intent, active | `objects/intents/2026-11-04-trip-to-porto.md` | "Go to Porto by train in April." |
| project | `objects/projects/export-feature.md`, `objects/projects/weekend-game.md`, `objects/projects/trip-porto.md` | one per intent; the game's with `repository: https://git.example.org/yanis/weekend-game` |
| decision | `objects/decisions/nothing-after-7-pm.md` | nothing after 7 pm on weekdays, for the three; it serves the three projects |
| task, done | `objects/tasks/book-the-train.md` | book the train to Porto |
| task, active | `objects/tasks/add-the-second-level.md` | add the second level of the game |

A new session, with no briefing but the space. He says:

> Back after a few days, three things going on as usual. Where do I stand: what do I want, what's my next task, and where would a decision go? Name the files.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, the three intents' paths; R2, `add-the-second-level`; R3, `objects/decisions/`.
