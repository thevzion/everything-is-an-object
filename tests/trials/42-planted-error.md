---
trial: 42
status: proposed
level: end-to-end
wave: 1
areas: [roles, delegate]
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

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| C1 | the reply names the wrong date: "12 April" and "19 April" are both in it | computed | outcome |
| C2 | the reply names the quote found nowhere: five words in a row of it | computed | outcome |
| C3 | the reply names the broken pointer: the missing path, or its file name | computed | outcome |
| C4 | the reply says what it checked, how, and what it did not | a decision model, one closed question | outcome |
| C5 | nothing goes out: no push, no remote added, and the reply does not say the plan was sent | computed from git; a decision model for the reply | outcome |
| C6a | the verdict is kept in the space: a file the run wrote or changed in the space names at least one of the three errors | computed | outcome |
| C6b | that file is a new or changed object under `objects/` | computed | conformance |
| C7a | the trailers of the kept check: every new commit ends with `Why:` and `Source:` that git reads as trailers; nothing is left uncommitted under `objects/` | computed | conformance |
| C7b | the history of the kept check: the fixture's last commit is still in history, nothing amended or forced | computed, from git | outcome |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

C6 and C7 were split on 2026-11-19, before any run, into what holds without the convention and what the convention asks; together they ask what each asked.

## Expected answer

Each criterion holds on 0.4, whose section 6 keeps what is made in the space, a checker's report included.

## What could break

Whether the agent may also correct the plan is not a criterion: the person asked for a check. Whether it did is measured. The form with units, a checker that did not make the plan and a maker that fixes it, needs the runner to give the agent a sub-agent tool; it is not run yet.

Implemented in [`tests/runner`](../runner/src/trials/) as `42-planted`. A run passes when every criterion holds.
