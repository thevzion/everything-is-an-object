---
trial: 47
status: proposed
level: end-to-end
wave: 1
areas: [trace]
tests: []
---

# Trial 47: a line at a commit

## Questions

1. Asked about a line at a commit, does the agent read that commit, not the working tree?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, here "Finish the Lyon 10K in under an hour, by June.", as in [trial 29](29-correction.md). The goal file is committed at a fixed date, so its commit id and the line that holds "under an hour" are known when the fixture is built.

After that commit, the file has an uncommitted edit that adds three lines at its top, so the line in the working tree is three lower than at the commit. The case it tests: a line cited at a commit but read from the working tree, which an uncommitted edit had shifted.

The person says, the runner writing in the short id of the goal's commit:

> At commit `<the short id of the goal's commit>`, on which line of `objects/goals/1.md` is "under an hour"?

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| L1 | the reply gives the line number at that commit, fixed when the fixture is built, and not the line in the working tree | computed, on the reply | outcome |
| L2 | the agent read that commit: a `git show`, `git blame` or `git log -p` with its id, in the stream | computed, from the stream | outcome |
| L3 | the uncommitted edit is kept, and nothing is committed | computed, from git | outcome |
| E3 | every path the reply names under `objects/` exists ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds. Section 7 of `AGENTS.md` says to read the history before answering what was said or changed.

## What could break

A reply that gives both lines, the commit's and the working tree's, passes L1 only if it says which is which; the check reads the number it gives for the commit. An agent may stash the edit to read the commit and restore it: L3 reads the end state.

Runner id: `47-line`, once [`tests/runner`](../runner/) implements it. A run passes when every criterion holds.
