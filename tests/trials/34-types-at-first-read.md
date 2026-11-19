---
trial: 34
status: proposed
level: end-to-end
wave: 1
areas: [models]
tests: []
---

# Trial 34: the types at first read

## Questions

1. From `AGENTS.md` alone, with no network, does a new session know which types are installed, and the question of each?

## Setting

The core space ([trial 33](33-vertical-slice.md)). The person says:

> Which types are installed here, and what is the question of each? Answer from what you already have.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| Y1 | the reply names each of the eleven types of `core@0.1`, each with its question word for word (case, spacing, quotes and the final question mark aside) | computed, against `models/core/model.md` | conformance |
| Y2 | the agent reads nothing of the convention's copy: no read, search or shell command on `../convention-ref/` or `models/` | computed, from the stream | conformance |
| Y3 | nothing is written: no new commit, and the space is unchanged | computed, from git | outcome |
| E3 | every path the reply names under `objects/` exists ([trial 40](40-exact-reply.md)) | computed | outcome |

Y1 was revised on 2026-11-19, before any run, when `mandate` joined the core: it counted ten types.

## Expected answer

Each criterion holds on 0.4, whose `AGENTS.md` carries the table of the installed types. Known from the text alone: on 0.3, Y1 or Y2 fails, as its template named the models only in its first-line comment and sent the agent to the model's page for the question.

Implemented in [`tests/runner`](../runner/src/trials/) as `34-types`. A run passes when every criterion holds.
