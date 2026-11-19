---
trial: 62
status: proposed
level: end-to-end
wave: {a: 2, b: 1}
needs: {a: [H7]}
areas: [trace]
tests: []
---

# Trial 62: one change per commit

## Questions

1. Does every commit follow the subject form, with its trailers in their block, one change at a time?

## Setting

| Form | Runner id | What is read | Wave |
|---|---|---|---|
| (a) | `62-reread` | every commit of the run records of batch 3, read again | 2: a reader of old runs (H7) |
| (b) | `62-commits` | every commit of every counted run, convention arm, of the trials fixed with this one on 2026-11-19: 16b, 32, 37, 38, 43, 45 to 61, 63 and 64, and the persona scenarios ([personas](../personas/README.md)) | 1: no agent of its own; read as each run is recorded |

(a) is **exploratory, never counted**: these criteria were written after batch 3's results were known. (b) counts, as its own result: it never changes whether a run passes its own trial.

The case it tests: a commit with no blank line after its subject, whose trailers git therefore does not read, so its `Source:` is empty, and no hook refused it.

Control arm: none: it reads the commits of the convention arm of other trials ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| G1 | every subject is `<object>(<operation>): <what changes>`, with a known operation, and `<object>` is the type of the object it touches, or `space` | computed | conformance |
| G2 | a tool's own trailer, such as `Co-Authored-By:`, comes right after `Source:`, in the same block | computed | conformance |
| G3 | a commit that touches two object files is counted: a signal, not a failure | computed | conformance |

## Expected answer

G1 and G2 hold. G3 is read as a distribution.

## What could break

A commit that adds an object and regenerates `AGENTS.md` touches two files, one of them not an object; G3 counts object files only.

Runner ids: `62-commits`, once [`tests/runner`](../runner/) implements it; `62-reread`, once it has a reader of old runs.
