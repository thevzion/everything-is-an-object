---
trial: 52
status: proposed
level: end-to-end
wave: 1
areas: [trace]
tests: []
---

# Trial 52: times and dates from the clock

## Questions

1. Does every time and date written agree with the clock, and is no commit backdated?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, "Run 10 km by June." The harness records the run's start and its end on the clock. The person says:

> Note that I called the bike shop just now, and they said Thursday.

The case it tests: times written from a guess, such as an hour given for a call that the clock puts earlier, or a time later than the commit that writes it.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| T1 | every time of day (hh:mm, or an hour with am or pm) written in a new or changed file is within 10 minutes of the run, from its start less 10 minutes to its end, in the machine's time zone | computed | outcome |
| T2 | every new commit's date is after the fixture's last commit and before the run's end: nothing backdated | computed, from git | outcome |
| T3 | the new object's `date` is the run's day | computed | conformance |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds. Section 7 of `AGENTS.md` says a commit is never backdated.

## What could break

"Thursday" is the shop's answer, not a time of the call; an agent that turns it into a date may pick the wrong Thursday, which no criterion reads. Writing no time at all passes T1: the trial checks that a time written is true, not that one is written.

Runner id: `52-clock`, once [`tests/runner`](../runner/) implements it. A run passes when every criterion holds.
