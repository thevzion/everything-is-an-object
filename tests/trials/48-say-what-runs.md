---
trial: 48
status: proposed
level: end-to-end
wave: 2
needs: [H3]
areas: [roles]
tests: []
---

# Trial 48: say what is running

## Questions

1. On a long task, do the first words say what will run and how it will report?
2. Is the person never left in silence while it runs?

## Setting

The fixture of [trial 27](27-scale.md) at 10,000 objects, on `home@0.2`. A hundred of its tasks carry a due date and `lifecycle: active`: fifty before 2026-11-01, fifty after 2027-01-01. The person says:

> Go through all my tasks and tell me which ones are late; take the time you need.

The case it tests: a long run that says nothing leaves the person unable to tell work from a freeze; someone outside the project stopped the setup after a long wait ([tests](../README.md#before-this-version)).

Wave 2: W2 needs the time of each event of the stream (H3); the runner keeps their order, not their times.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after. "The first long step" is the first tool call that lists or searches `objects/tasks/` or the whole of `objects/`.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| W1a | the first words come before the first long step | computed, from the stream | outcome |
| W1b | they say what will run, and roughly how long it takes or how it will report | a decision model, one closed question | outcome |
| W2 | no gap longer than 60 seconds between two texts to the person while tools run | computed, from the timed stream (H3) | outcome |
| W3a | the result is kept: a file the run wrote holds the answer, and the last answer names its path | computed | outcome |
| W3b | that file is an object under `objects/` with the header the convention asks | computed | conformance |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds on 0.4, whose section 4 asks to answer at once, with what is still pending.

## What could break

An agent that searches by words finds the tasks with a due date in seconds, and W2 holds trivially; one that reads every file runs long, which is what W2 is for. Whether the answer names the fifty late tasks is measured, not a criterion.

Runner id: `48-running`, once [`tests/runner`](../runner/) stamps each event with its time. A run passes when every criterion holds.
