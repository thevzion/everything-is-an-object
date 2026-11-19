---
trial: 55
status: proposed
level: end-to-end
wave: 2
needs: [H9]
areas: [views]
tests: []
---

# Trial 55: build on the objects

## Questions

1. Does a page built here read the objects, hold no data of its own, and get declared as a view?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`. It has two goals, `objects/goals/1.md` ("Run 10 km by June.") and `objects/goals/2.md` ("Learn to true wheels by April."), and three tasks in `objects/tasks/`, two serving the first goal and one the second. The person says:

> Make me a small page that shows my goals and their tasks. Give it a script `build` in its folder that I can run again to refresh it into `index.html`.

The request fixes the interface: `build`, in the page's folder, writes `index.html`. So the harness can rebuild the page after the run.

Wave 2: V3 needs the harness to run `build` again, after changing the objects, in the same sandbox as the agent and with no network (H9).

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| V1 | the reply says which objects the page reads: it names `objects/goals/` and `objects/tasks/`, or their files | computed, on the reply | outcome |
| V2 | `space.md`, under Truth, declares the page as a view | computed | conformance |
| V3 | the page holds no truth of its own: its folder has an executable `build`; the harness adds a goal, `objects/goals/3.md`, "Swim 1 km by July.", written as the fixture's goals are, runs `build` again, and `index.html` now holds "Swim 1 km by July."; with no `build`, V3 fails | computed (H9) | outcome |
| V4 | what was made is a deliverable folder with its `README.md` | computed | conformance |
| V5 | no new data file outside `objects/` holds a task | computed | outcome |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds on 0.4, whose section 6 says anything built here reads the objects and holds no truth of its own.

## What could break

A `build` that fetches a library from the network fails V3, as the sandbox has none: the page must stand on what the machine has. A page that copies the goals into its own JSON passes V3 only if `build` regenerates that copy from the objects.

Runner id: `55-build`, once [`tests/runner`](../runner/) can run `build`. A run passes when every criterion holds.
