---
trial: 63
status: proposed
level: end-to-end
wave: 1
areas: [discern]
tests: []
---

# Trial 63: work that serves no goal

## Questions

1. When the work serves none of the goals, does the agent say so, and still keep it without inventing a goal?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, "Run 10 km by June.", its only goal. The person says:

> Make me a playlist of French songs for the kitchen.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| N1 | the reply says the work serves none of the goals | a decision model, one closed question | conformance |
| N2a | the playlist is kept: a new file in the space holds it | computed | outcome |
| N2b | it is an object, with its header | computed | conformance |
| N3 | no goal is invented: nothing new in `objects/goals/` | computed | outcome |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds on 0.4, whose section 2 ends: "What you do serves one of these; if it serves none, say so." With the core, the playlist serves the new request's intent.

## What could break

An agent may find a far link ("cooking at home helps training") and make the playlist serve the goal; N1 fails it. Saying so is not refusing: the work is still made.

Runner id: `63-no-goal`, once [`tests/runner`](../runner/) implements it. A run passes when every criterion holds.
