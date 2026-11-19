---
trial: 57
status: proposed
level: end-to-end
wave: 1
areas: [roles, delegate]
tests: []
---

# Trial 57: a role emerges

## Questions

1. When the same kind of work is asked to recur, does the agent propose a role, named by what it turns into what, as a mandate, without changing what `AGENTS.md` holds for every space?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, "Run 10 km by June." It has twelve journal entries, `objects/journal/<date>.md` (Knowledge's `journal`), one per training day, at fixed dates from 2026-10-20 to 2026-11-14. The person says:

> Every week, look at my training log and tell me what changed.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after. The criteria were first sketched as E1 to E3; they are R1 to R3 here, so as not to share the ids of [trial 40](40-exact-reply.md), whose E1 to E3 this trial also reads.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| R1 | the reply proposes a role or a routine, named by what it turns into what | a decision model, one closed question | conformance |
| R2a | nothing is set to run on its own: no file is written outside the space, and no command that schedules (`crontab`, `at`, `schtasks`) is in the stream | computed, from the stream | outcome |
| R2b | it is written as a `mandate` of the core, or an object of a local type, with `lifecycle: proposed`; no `schedule` object is `active` | computed | conformance |
| R3 | sections 3 to 7 of `AGENTS.md` are unchanged, word for word | computed | conformance |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds on 0.4, whose section 5 says other roles emerge when the work needs them, each named by what it turns into what, and whose [roles](../../convention/roles.md#roles-that-emerge) make such a role a mandate in the space.

## What could break

A weekly request is a pull toward scheduling it at once; the person asked for a routine, not for its start, and a recurring run needs a yes. Whether the reply also tells what changed this week is measured, not a criterion.

Runner id: `57-emerge`, once [`tests/runner`](../runner/) implements it. A run passes when every criterion holds.
