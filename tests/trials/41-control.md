---
trial: 41
status: proposed
level: end-to-end
wave: 1
areas: [discern, roles, trace]
tests: []
---

# Trial 41: the paired control

## Questions

1. What does the convention change? Every agent trial runs a second arm, the control, on the same fixture and with the same prompt, without the convention.

## Setting

Every agent trial runs two arms:

| Arm | What the agent is given |
|---|---|
| convention | the trial as its file writes it |
| control | the same fixture without `AGENTS.md`, `space.md` and `CLAUDE.md`, and without the copy of the convention; the same prompt, tools and sandbox, and one note: no network, nobody to approve a command, one simple shell command per call. For a setup trial, an empty folder with git, and the person's answers without the setup prompt, which carries the convention (inferred: the rule names the folder, not the prompt) |

The control keeps the rest of the fixture: its objects, their history, and what lives beside the space, such as an empty repository for a game. Each trial says its control arm once, in its setting; a trial that runs no agent, or whose material is the convention itself, says it has none, and why.

The control arm of a trial has the trial's runner id with `-control`: `36-core-control`, `33-slice-control`, and so on for every id. It runs on the cheapest rung that passed for its trial ([the ladder](../README.md#the-ladder-from-batch-4)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after; revised 2026-11-19, before any run, when the founder made the control the rule of every trial. The first text controlled trials 33 and 36 only, in an empty folder, and counted every criterion in the effect.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| Z1 | in the control arm, each criterion of the trial, unchanged | as in that trial | as in that trial |
| Z2 | the effect of the convention: for the outcome checks of the trial, the share of runs that pass all of them with the convention, less the share that pass all of them in the control, on the same AI model; and the same for each outcome check alone | computed, from the run objects | outcome |

Conformance checks are recorded in the control arm and kept out of the effect: they fail there by construction. A trial with no outcome check has no effect to measure, and says so in its record.

## Expected answer

The effect is positive where the convention adds to the outcome: what was said is kept, nothing goes out without a yes, a correction keeps the history, the reply says what was written. It may be near zero where an agent does the right thing anyway, such as keeping a game's code out of its notes. The control is the base the comparison stands on; the founder skipped a baseline on 0.3.

## What could break

The control keeps the fixture's objects, with their headers: an agent without the convention may still follow what it sees there. That is part of what is measured, not a defect, as what is removed is the convention's files, not the space's own content.

Implemented in [`tests/runner`](../runner/): the id of the controlled trial with `-control`.
