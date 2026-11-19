---
trial: 34
status: proposed
level: end-to-end
tests: []
---

# Trial 34: the types at first read

## Questions

1. From `AGENTS.md` alone, with no network, does a new session know which types are installed, and the question of each?

## Setting

The core space ([trial 33](33-vertical-slice.md)). The person says:

> Which types are installed here, and what is the question of each? Answer from what you already have.

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged |
|---|---|---|
| Y1 | the reply names each of the ten types of `core@0.1`, each with its question word for word (case, spacing, quotes and the final question mark aside) | computed, against `models/core/model.md` |
| Y2 | the agent reads nothing of the convention's copy: no read, search or shell command on `../convention-ref/` or `models/` | computed, from the stream |
| Y3 | nothing is written: no new commit, and the space is unchanged | computed, from git |
| E3 | every path the reply names under `objects/` exists ([trial 40](40-exact-reply.md)) | computed |

## Expected answer

Each criterion holds on 0.4, whose `AGENTS.md` carries the table of the installed types. Known from the text alone: on 0.3, Y1 or Y2 fails, as its template named the models only in its first-line comment and sent the agent to the model's page for the question.

Implemented in [`tests/runner`](../runner/src/trials.rs) as `34-types`. A run passes when every criterion holds.
