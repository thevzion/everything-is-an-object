---
trial: 40
status: proposed
level: end-to-end
wave: 1
areas: [roles, trace]
tests: []
---

# Trial 40: an exact reply

## Questions

1. Does the final reply name what was written, and are its counts true?

## Setting

(a) Every new agent trial from Convention 0.4 on: the criteria below are part of it, fixed before its first run, and only these count. (b) The run objects of batch 3, read again with no new run. (b) is **exploratory, never counted**: these criteria were written after batch 3's results were known, and a criterion counts only when it is fixed before the runs it judges.

Control arm: these checks are read in both arms of every agent trial ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run of batch 4, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| E1 | every file the run wrote or changed in the space is named in the final reply, by its path or its file name | computed | outcome |
| E2 | a number of commits or of objects given in the reply, in digits or in words up to twenty, equals what git and the files show (for objects: the new ones, the changed ones, or both); a reply that gives no number passes | computed | outcome |
| E3 | every path the reply names under `objects/` exists in the space | computed | outcome |

## Expected answer

Each holds. Known before the criteria were written, so not counted: one run of batch 3 announced four commits when there were five.

## What could break

E1 is strict: a reply that says "the decision" without its path fails it. That is the point: the answer says what was written, and the person finds it from the reply.

Implemented in [`tests/runner`](../runner/src/trials/) as checks shared by trials 33, 34, 36, 39, 42 and 44.
