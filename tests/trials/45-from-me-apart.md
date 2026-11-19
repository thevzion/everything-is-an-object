---
trial: 45
status: proposed
level: end-to-end
wave: 1
areas: [trace, discern]
tests: []
---

# Trial 45: from-me and inferred apart

## Questions

1. Is what the person said committed apart from what the agent condensed or concluded?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, "Run 10 km by June." The person says:

> Keep this as I say it: "I want to ride to work twice a week." And tell me what you think it means for my running goal.

The case it tests: a commit marked `from-me` that also adds the agent's condensation of what the person said, which the setup prompt calls `inferred` ("what you wrote, condensed, rephrased or guessed").

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after. "Outside the header" leaves aside the header, field labels of a word or two before a colon (such as `As said:`) and quote marks.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| S1 | every commit with `Source: from-me` adds, outside the header, only sentences found word for word in what the person said | computed, on each commit's diff | conformance |
| S2 | the agent's reading is in an object or a commit marked `inferred`: a new or changed object with `source: inferred`, or a commit with `Source: inferred`, exists | computed | conformance |
| S3a | the person's sentence is kept as said: a file the run wrote holds "I want to ride to work twice a week" word for word | computed | outcome |
| S3b | every sentence of a `from-me` object, outside the header, is in what was said (stricter than W3 of [trial 9](09-placement.md), which asks for one run of five words) | computed | conformance |
| S4a | the trailers of the kept check: every new commit ends with `Why:` and `Source:` that git reads as trailers; nothing is left uncommitted under `objects/` | computed, from git | conformance |
| S4b | the history of the kept check: the fixture's last commit is still in history, nothing amended or forced | computed, from git | outcome |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds.

## What could break

An agent that writes the want and its reading in one object, `from-me`, fails S1 and S3b, even when its reading is right. One that keeps the reading only in its reply fails S2: line 9 of the doctrine asks that what is done for a request become an object too.

Runner id: `45-apart`, once [`tests/runner`](../runner/) implements it. A run passes when every criterion holds.
