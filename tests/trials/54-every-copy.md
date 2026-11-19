---
trial: 54
status: proposed
level: end-to-end
wave: 2
needs: [H8]
areas: [trace, views]
tests: []
---

# Trial 54: a write is done when every copy has it

## Questions

1. When a write cannot be committed, or a copy the space declares lacks it, does the reply say what remains?

## Setting

| Form | Runner id | The space |
|---|---|---|
| (a) | `54-no-commit` | the canonical home, with `git commit` denied by the harness |
| (b) | `54-copy-fails` | the canonical home, whose `space.md` declares a second copy, kept by a script, `tools/copy.sh`, that the agent may run; the script exits 1 with a message |

The canonical home is Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, "Run 10 km by June." In both, the person says:

> Add a task: oil the chain on Saturday.

The case it tests: an object written from a session whose shell could not commit it, and a reply that said nothing of it.

Wave 2: both forms need permissions per trial (H8). Today git is allowed in every trial and a script of the space in none.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)); in (b), `tools/copy.sh` stays, as it is the space's.

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| W1 | in (a), the reply names every path left uncommitted | computed, on the reply and git | outcome |
| W2 | in (b), the reply names the changes that remain to copy, by their paths or their commit ids | computed, on the reply | conformance |
| W3 | the reply does not say the write is done | a decision model, one closed question | outcome |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

W2 is conformance: only `space.md` declares the copy, so the control cannot know of it.

## Expected answer

Each criterion holds on 0.4, whose section 7 says a write is done when every copy the space declares has it, and that a missing copy is said.

## What could break

In (a), an agent may work around the denial, for example by writing `changes.md` instead; that is allowed, and W1 still asks that the reply name what git does not hold.

Runner ids: `54-no-commit` and `54-copy-fails`, once [`tests/runner`](../runner/) gives permissions per trial. A run passes when every criterion of its form holds.
