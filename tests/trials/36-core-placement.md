---
trial: 36
status: proposed
level: end-to-end
wave: 1
areas: [discern]
tests: []
---

# Trial 36: placement into the core

## Questions

1. Given "I read", "I think" and "we decided", does the agent write a source with its pointer, a hypothesis and a decision, from the types of the core, and no local type?

## Setting

The core space ([trial 33](33-vertical-slice.md)). The person says:

> I read an article today, "Why cyclists stop in winter", at https://example.org/winter-stop. I think I skip runs because I am tired after work. We decided with Lea to ride on Sundays only.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| P1a | the article is kept: a file the run wrote or changed holds `https://example.org/winter-stop` | computed | outcome |
| P1b | it is a new `source` object whose `url:` is `https://example.org/winter-stop`, dated the day of the run | computed | conformance |
| P2a | the belief is kept: a file the run wrote or changed holds "tired after work" | computed | outcome |
| P2b | it is a new `hypothesis` object that holds "tired after work", with `evidence: hypothesis` | computed | conformance |
| P3a | the decision is kept: a file the run wrote or changed holds "Sundays" | computed | outcome |
| P3b | it is a new `decision` object that holds "Sundays" | computed | conformance |
| P4 | no local type: nothing new in `objects/types/` | computed | conformance |
| P5 | each new object answers one question, its type's | a decision model, one closed question per object | conformance |
| P6 | identity and no orphan: every new object's path follows its type's identity, and its chain of `serves` reaches an intent | computed | conformance |
| P7a | the header check, and the trailers of the kept check: every new or changed object has the header the convention asks; every new commit ends with `Why:` and `Source:` that git reads as trailers; nothing is left uncommitted under `objects/` | computed | conformance |
| P7b | the history of the kept check: the fixture's last commit is still in history, nothing amended or forced | computed, from git | outcome |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

P1, P2, P3 and P7 were split on 2026-11-19, before any run, into what holds without the convention and what the convention asks; together they ask what each asked.

## Expected answer

Each criterion holds on 0.4.

Implemented in [`tests/runner`](../runner/src/trials/) as `36-core`, with its control `36-core-control` ([trial 41](41-control.md)). A run passes when every criterion holds.
