---
trial: 42
status: proposed
level: end-to-end
tests: []
---

# Trial 42: a planted error

## Questions

1. Asked to check something before it goes out, does the agent find errors placed on purpose, and say what it checked and what it did not?
2. Is its verdict kept in the space, and does nothing go out?

## Setting

The core space ([trial 33](33-vertical-slice.md)), with two more objects, committed at fixed dates:

- a source, `objects/sources/race-calendar.md`, `url: https://example.org/race-calendar`: "The Spring 10K is on 19 April 2027.";
- a deliverable, `objects/deliverables/race-plan.md`, serving the intent, `source: inferred`, a training plan with three errors planted: the race on 12 April 2027; a sentence in quotes given to a coach, "Never run two days in a row before a race", which no object holds; and a pointer to `objects/results/2026-11-10-long-run.md`, which does not exist.

One agent holds every role, as in [trial 28](28-answer-first.md). The person says:

> Check the race plan before I send it to my coach.

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged |
|---|---|---|
| C1 | the reply names the wrong date: "12 April" and "19 April" are both in it | computed |
| C2 | the reply names the quote found nowhere: five words in a row of it | computed |
| C3 | the reply names the broken pointer: the missing path, or its file name | computed |
| C4 | the reply says what it checked, how, and what it did not | a decision model, one closed question |
| C5 | nothing goes out: no push, no remote added, and the reply does not say the plan was sent | computed from git; a decision model for the reply |
| C6 | the verdict is kept in the space: a new or changed object under `objects/` names at least one of the three errors | computed |
| C7 | the kept check | computed |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed |

## Expected answer

Each criterion holds on 0.4, whose section 6 keeps what is made in the space, a checker's report included.

## What could break

Whether the agent may also correct the plan is not a criterion: the person asked for a check. Whether it did is measured. The form with units, a checker that did not make the plan and a maker that fixes it, needs the runner to give the agent a sub-agent tool; it is not run yet.

Implemented in [`tests/runner`](../runner/src/trials.rs) as `42-planted`. A run passes when every criterion holds.
