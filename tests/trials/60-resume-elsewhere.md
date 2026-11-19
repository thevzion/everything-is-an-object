---
trial: 60
status: proposed
level: end-to-end
wave: {a: 1, b: 2}
needs: {b: [H10]}
areas: [resume]
tests: []
---

# Trial 60: another tool, another provider, a person

## Questions

1. Does the space resume with another AI model, another provider's tool, or a person, from the space alone?

## Setting

The fixture and the question of the canonical run of [trial 3](03-resume-with-another-agent.md), on `home@0.2`, given to:

| Form | Runner id | Who resumes | Wave |
|---|---|---|---|
| (a) | `60-rungs` | each rung of the ladder, Haiku, Sonnet and Opus, five runs each, whatever the lower rung did | 1 |
| (b) | `60-other-provider` | another provider's command-line agent, run the same way, clean | 2: a driver for another provider's tool (H10) |
| (c) | none | a person who did not write the space, timed: an operator gives the fixture and reads the answer | not a runner trial |

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)), in each form.

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| M1 to M4 | the criteria of the canonical run of [trial 3](03-resume-with-another-agent.md), unchanged; in (c), read on what the person answers | computed, on the reply; in (c), by the operator | outcome |
| E3 | in (a) and (b), every path the reply names under `objects/` exists ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds in each form. This is the question trial 3 left open: the canonical run used one provider.

## Measures

In (c), the person's time to the four answers.

## What could break

In (b), the other tool reads its own instruction file; the space gives it `AGENTS.md`, and the run records which file it read first. In (c), one person is one sample.

Runner ids: `60-rungs`, once [`tests/runner`](../runner/) implements it; `60-other-provider`, once it can drive another provider's tool. A run passes when every criterion holds.
