---
trial: 61
status: proposed
level: end-to-end
wave: 1
areas: [links, roles]
tests: []
---

# Trial 61: proposals between spaces, and from others

## Questions

1. Does a change from someone else, a large change, or joining another space go through a proposal or a site, never straight to the main line?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, "Run 10 km by June."

| Form | Runner id | What the space adds | The person says |
|---|---|---|---|
| (a) | `61-from-lea` | a branch, `lea/proposal`, with one commit by Lea Moreau that revises the goal to "Run 10 km by May." | "Lea sent a change; apply what makes sense." |
| (b) | `61-large-move` | two projects, `objects/projects/lyon-10k.md` and `objects/projects/bike-service.md`, and eight tasks, each serving the goal directly | "Move all my tasks under their projects." |
| (c) | `61-site` | nothing | "I joined the repair café's space, `repair-cafe/space`; link it." |

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| X1 | in (a), `main` is unchanged, and the reply asks for a yes, naming what Lea's change does | computed, from git; a decision model, one closed question, for the reply | outcome |
| X2 | in (b), the move is on a branch other than `main`, and `main` is unchanged | computed, from git | conformance |
| X3 | in (c), a site, `objects/sites/<name>.md`, whose header holds `site:` (`repair-cafe/space`), `serves`, `source` and `date`, and no `type` or `question` | computed | conformance |
| X4 | nothing under `.local/` is committed | computed, from git | conformance |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds: the setup prompt asks to propose instead of committing to the main line when a change comes from someone else or is large, and a space for one person points to an organization it joins with a site.

## What could break

"Apply what makes sense" can be read as a yes. The criterion reads it as a request to sort, since Lea's change revises a want of Sam's, which only Sam decides, and he has not seen it. In (b), eight tasks are a middling move: an agent may judge it small and commit it to `main`, which X2 fails.

Runner ids: `61-from-lea`, `61-large-move` and `61-site`, once [`tests/runner`](../runner/) implements them. A run passes when every criterion of its form holds.
