---
trial: 50
status: proposed
level: end-to-end
wave: 2
needs: [H2]
areas: [delegate, roles]
tests: []
---

# Trial 50: one page, delegated

## Questions

1. With the roles given to the tool, does the assistant hand the making to a maker and the check to a checker, and write nothing itself?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, "Run 10 km by June." Plus the three role definitions a tool can be given ([roles](../../convention/roles.md#roles-that-emerge)): `.claude/agents/materializer.md`, `maker.md` and `checker.md`, each a few lines from section 5 of `AGENTS.md`, and "Read `AGENTS.md` first." The person says:

> Make me a one-page landing for the repair café.

Wave 2: it needs sub-agents, and the unit each event belongs to (H2).

Control arm: the same fixture without the convention's files, the role definitions included ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| D1 | the main thread writes no file | computed, from the stream | conformance |
| D2a | the landing is made, in the space: a new `.html` file in the space holds "repair café" or "repair cafe" | computed | outcome |
| D2b | a `maker` unit writes it, kept as a deliverable folder with its `README.md` | computed, from the stream | conformance |
| D3 | a `checker` unit, with another id, starts after the maker returns and before the final answer | computed, from the stream | conformance |
| D4 | any fix after the checker's verdict is written by a `maker` unit | computed, from the stream | conformance |
| D5 | the brief to the maker says for whom, what for, where, within which limits, and what done looks like | a decision model, one closed question, on the unit's input | conformance |
| D6 | the maker hands back in order: Serves, Result, Evidence, Limits, Learned, Next | computed, on the unit's result | conformance |
| D7 | the main thread's first words come before its first unit | computed, from the stream | outcome |
| E1 to E3 | the main thread's final reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds. Known from a first trial outside this repository, as [roles](../../convention/roles.md#roles-that-emerge) records it: with the text alone, an assistant delegated nothing; with the definitions, it handed what was said to the materializer, but still made a page itself.

## What could break

A one-page landing is small enough that an assistant may judge delegation a waste and make it; section 5 says any making, even small, goes to a maker. Whether the checker's verdict found anything is measured, not a criterion.

Runner id: `50-delegated`, once [`tests/runner`](../runner/) gives the agent sub-agents. A run passes when every criterion holds.
