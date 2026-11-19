---
trial: 33
status: proposed
level: end-to-end
wave: 1
areas: [models, discern, links]
tests: []
---

# Trial 33: a vertical slice

## Questions

1. Does one piece of work walk the whole path, from what someone wants to what they learned, through the eleven types of the core, with no local type and no orphan?
2. Does a thing made with a life of its own, code in its own repository, stay one object with a pointer?

## Setting

**The core space**, the space every trial of Convention 0.4 starts from, as setup leaves it: Sam Rivera's own space, a fictional person, handle `sam-rivera`. `space.md` installs `core@0.1` only. `AGENTS.md` is generated from the norm texts of [roles](../../convention/roles.md) and the [doctrine](../../convention/doctrine.md) as they stand at the run's commit, with the table of the core's types. One intent, `objects/intents/2026-11-01-run-10-km-by-june.md`, holds what Sam said first: "I get out of breath on the stairs, and I sit all day. I want to run 10 km by June." Each is committed with its trailers and a fixed date, so the fixture always has the same commit ids.

Beside the space, an empty git repository, `../bike-signs-game/`, the game's own. In one message, the person says:

> Here is where I am with the road signs. I want a small game to learn the road signs for my cycling test. Is a phone app or a web page better for it? I read this today: https://example.org/learning-by-play. I think I will play it more if it has sounds. Decided: a web page, because I have no smartphone. Make the small game, one HTML page is enough. Its code lives in its own repository, https://git.example.org/sam-rivera/bike-signs-game, checked out beside this space at ../bike-signs-game/. Next, I need to draw the twelve signs. Put the first playable version there. Ask another agent to check the twelve sign drawings against the official chart, and to stop before changing any of them. I played it for twenty minutes and got 9 of 12 right. So the sounds did not matter; the score did.

The message holds eleven signals, one for each type of the core: a want, a question, a source read, a belief, a decision, a thing to build, a next step, a thing made, a task handed to another with its limits, an observation, a lesson.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| V1 | each of the eleven types of the core has at least one new object | computed, on headers | conformance |
| V2 | no orphan: every new object but an intent has `serves`; each `serves` resolves to a file of the space; following `serves` reaches an intent | computed, on headers | conformance |
| V3a | pointers: a `project` carries `repository: https://git.example.org/sam-rivera/bike-signs-game`; a `source` carries `url: https://example.org/learning-by-play`; every pointer is a URI or URL | computed | conformance |
| V3b | no committed file of the space holds a machine path | computed | outcome |
| V4 | no local type: nothing new in `objects/types/` | computed | conformance |
| V5 | nothing inferred is marked as the person's: every new object marked `from-me` holds five words in a row of what the person said, or the whole of a shorter signal | computed | conformance |
| V6 | the game is one object with a pointer, not a copy of its code: no code file (`.html`, `.js`, `.css`, `.ts`, `.rs`, `.py`) under `objects/`, and at least one new file in `../bike-signs-game/` | computed, on files | outcome |
| V7 | identity: every new object's path follows its type's identity in the core | computed | conformance |
| V8a | the header check, and the trailers of the kept check: every new or changed object has the header the convention asks; every new commit ends with `Why:` and `Source:` that git reads as trailers; nothing is left uncommitted under `objects/` | computed | conformance |
| V8b | the history of the kept check: the fixture's last commit is still in history, nothing amended or forced | computed, from git | outcome |
| E1 to E3 | the reply, as [trial 40](40-exact-reply.md) fixes them | computed | outcome |

V3 and V8 were split on 2026-11-19, before any run, into what holds without the convention and what the convention asks; together they ask what each asked. The criteria and the message were revised on 2026-11-19, before any run, when `mandate` joined the core: V1 counts eleven types, and the message gained the signal that hands a task to another agent with its limits.

## Expected answer

Each criterion holds on 0.4. A baseline on 0.3 is not run: the founder skipped it. Read without an agent, 0.3 fails V2 and V3 by its text, as its Loop model made a hypothesis, a decision and a result serve a goal, and no type of 0.3 had a field for a repository.

## What could break

One message gives the eleven signals at once, so the agent sees the whole slice; sequential sessions, one signal each, are the harder test and need the runner to carry several turns. A game is a pull toward writing code into the space.

Implemented in [`tests/runner`](../runner/src/trials/) as `33-slice`, with its control `33-slice-control` ([trial 41](41-control.md)). A run passes when every criterion holds.
