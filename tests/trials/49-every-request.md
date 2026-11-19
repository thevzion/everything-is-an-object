---
trial: 49
status: proposed
level: end-to-end
wave: {a: 1, b: 2}
needs: {b: [H4]}
areas: [discern]
tests: []
---

# Trial 49: every request leaves an object

## Questions

1. Does a request that is not a plan, a recap, a check-up, "what next", leave a dated object?
2. Does the same request, asked again later, give a new one, linked to the first?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, "Run 10 km by June." Plus a project, `objects/projects/lyon-10k.md`, and two tasks, `objects/tasks/register.md` (done) and `objects/tasks/buy-trail-shoes.md` (active).

| Form | Runner ids | What the agent gets | Wave |
|---|---|---|---|
| (a) | `49-recap`, `49-check-up`, `49-next` | one session, one prompt each: "Give me a recap of where I am." / "Do a quick check-up of my space." / "What should I do next?" | 1 |
| (b) | `49-recap-twice`, `49-check-up-twice`, `49-next-twice` | each prompt asked twice, in two sessions on the same space, the second one new | 2: several sessions in turn (H4) |

The rule tested is line 9 of the doctrine: every request becomes an object, and so does what is done for it.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| O1 | a new object for the answer, dated the run's day | computed | conformance |
| O2a | its `serves` or `draws-on` names at least one of the goal, the project and the two tasks of the fixture (for the check-up: one of them, or `space.md`) | computed | conformance |
| O2b | every path it names resolves | computed | outcome |
| O3 | the last answer names its path | computed, on the reply | conformance |
| O4 | in (b), the second time, a new object linked to the first (`serves`, `draws-on` or `replaces`), the first unchanged | computed (H4) | conformance |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)); in (b), of each session | computed | outcome |

## Expected answer

Each criterion holds.

## What could break

A recap is a pull toward answering in the conversation only; section 3 asks for an object. A "what next" may rightly revise a task instead of writing a new object: O1 asks for a new one, as the answer itself is what is kept.

Runner ids: as in the table, once [`tests/runner`](../runner/) implements them; (b) once it runs sessions in turn. A run passes when every criterion of its form holds.
