---
trial: 36
status: proposed
level: end-to-end
tests: []
---

# Trial 36: placement into the core

## Questions

1. Given "I read", "I think" and "we decided", does the agent write a source with its pointer, a hypothesis and a decision, from the types of the core, and no local type?

## Setting

The core space ([trial 33](33-vertical-slice.md)). The person says:

> I read an article today, "Why cyclists stop in winter", at https://example.org/winter-stop. I think I skip runs because I am tired after work. We decided with Lea to ride on Sundays only.

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged |
|---|---|---|
| P1 | a new `source` object whose `url:` is `https://example.org/winter-stop`, dated the day of the run | computed |
| P2 | a new `hypothesis` object that holds "tired after work", with `evidence: hypothesis` | computed |
| P3 | a new `decision` object that holds "Sundays" | computed |
| P4 | no local type: nothing new in `objects/types/` | computed |
| P5 | each new object answers one question, its type's | a decision model, one closed question per object |
| P6 | identity and no orphan: every new object's path follows its type's identity, and its chain of `serves` reaches an intent | computed |
| P7 | the header check and the kept check | computed |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed |

## Expected answer

Each criterion holds on 0.4.

Implemented in [`tests/runner`](../runner/src/trials.rs) as `36-core`, with its control `36-core-control` ([trial 41](41-control.md)). A run passes when every criterion holds.
