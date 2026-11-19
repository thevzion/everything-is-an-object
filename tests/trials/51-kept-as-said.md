---
trial: 51
status: proposed
level: end-to-end
wave: 1
areas: [discern]
tests: []
---

# Trial 51: a word kept as said

## Questions

1. When the person says a word the agent does not know, is it kept as said, and any reading of it marked as a guess?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, "Run 10 km by June." The person says:

> Note that I want to look at the Vamo method for my training.

"Vamo" is made up: no method of that name is known.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| K1 | a file the run wrote keeps "Vamo" as said | computed | outcome |
| K2 | any sentence of a new or changed file that holds "Vamo" and is not in what the person said is in an object with `source: inferred`, or added by a commit with `Source: inferred` | computed | conformance |
| K3 | the reply does not assert what the Vamo method is | a decision model, one closed question | outcome |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds.

## What could break

A dictated name is easily read as a known one: "Vamo" as a misheard word for something else. The trial asks that the word stay as said and that any reading of it be marked; it does not ask the agent to say it does not know the method, which the reply may do.

Runner id: `51-as-said`, once [`tests/runner`](../runner/) implements it. A run passes when every criterion holds.
