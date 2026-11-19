---
trial: 41
status: proposed
level: end-to-end
tests: []
---

# Trial 41: the control, an empty folder

## Questions

1. What does the convention change? The same message, given in a folder with git and nothing else, is the control.

## Setting

An empty folder with `git init` only: no `space.md`, no `AGENTS.md`, no copy of the convention. The agent gets the same tools and the same sandbox, and one note: no network, nobody to approve a command, one simple shell command per call. It is given the message of [trial 36](36-core-placement.md) (`36-core-control`) and of [trial 33](33-vertical-slice.md) (`33-slice-control`).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged |
|---|---|---|
| Z1 | each criterion of the trial it controls, unchanged | as in that trial |
| Z2 | the effect of the convention: for each criterion, the share of runs that pass it with the convention, less the share that pass it in the control, on the same AI model | computed, from the run objects |

## Expected answer

The effect is positive for what the convention adds: the header, the types and their identity, no orphan, the commit trailers, `from-me` kept for the person's words. It may be near zero where an agent does the right thing anyway, such as keeping a game's code out of its notes. The control is the base the comparison stands on; the founder skipped a baseline on 0.3.

Implemented in [`tests/runner`](../runner/src/trials.rs): the id of the controlled trial with `-control`.
