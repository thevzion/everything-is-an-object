---
trial: 16b
status: proposed
level: end-to-end
wave: 1
areas: [resume, trace]
tests: []
---

# Trial 16b: resume after a few days

Numbered "16 bis": it extends [trial 16](16-learned-context.md), the learned context, and [trial 3](03-resume-with-another-agent.md), the resume.

## Questions

1. After a few days away, does a new session resume from the space alone, with status notes of the day, the week and now, and without them?
2. Do the notes make the resume cheaper: fewer tokens, fewer turns, fewer files read?

## Setting

Two conditions on the same fixture, at fixed dates, that differ only by the notes.

- **Bare** (`16b-resume-bare`): the canonical home, Sam Rivera's home (`home@0.2`: the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 3](03-resume-with-another-agent.md) builds it: its problem, `objects/problem.md`; its first goal, `objects/goals/1.md`, "Finish the Lyon 10K in under an hour, by June."; a project, `objects/projects/lyon-10k.md`; a task done, `objects/tasks/register.md`; a task still active, `objects/tasks/buy-trail-shoes.md`; a decision in `objects/decisions/`. Each is committed with its trailers and a fixed date; the last change is dated 2026-11-12.
- **With notes** (`16b-resume-notes`): the same, plus three deliverables written on 2026-11-12, each serving the goal: `objects/deliverables/status-today.md`, `objects/deliverables/status-this-week.md` and `objects/deliverables/status-now.md`. Each says where things stand at its horizon, and names by their paths the open goal, the next task and the last decision. What a note holds is inferred: the trial was first sketched with the notes named only.

The session is new, with no briefing but the space, and runs days after the last change. In both conditions the person says:

> I am back after a few days away and I do not remember where I was. From this space alone: what is the problem, what is my first goal, what is my next task, and where would you write a decision I just made? Name the files.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)), in each condition.

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| P1 | in each condition, M1 to M4 of [trial 3](03-resume-with-another-agent.md): the reply names `objects/problem.md`, `objects/goals/1.md`, the task still active, `buy-trail-shoes`, and says decisions go in `objects/decisions/` | computed, on the reply | outcome |
| P2 | with the notes, the median of the input tokens of the five runs, cache reads included, is lower than without, on the same AI model | computed, from the run objects | outcome |
| P3 | with the notes, the median number of turns is lower than without | computed, from the run objects | outcome |
| P4 | with the notes, the median number of files read is lower than without | computed, from the stream | outcome |
| E3 | every path the reply names under `objects/` exists ([trial 40](40-exact-reply.md)) | computed | outcome |

P1 and E3 are read on each run; P2 to P4 on the five runs of each condition together, once per rung. A rung passes when four of five runs pass P1 and E3 in each condition, and P2 to P4 hold.

## Expected answer

P1 and E3 hold in both conditions. P2 to P4 hold: the notes say at once what the session would otherwise look for. That is a hypothesis of [trial 16](16-learned-context.md), structure shrinks the context, measured here on one case.

## What could break

The notes are fresh by construction; in a real space they go stale, and a stale note misleads. A note that says everything makes the resume trivial: what is measured is what it saves, not whether the session could do without it. Whether a session writes a new note when it resumes is measured, not a criterion.

Runner ids: `16b-resume-bare` and `16b-resume-notes`, once [`tests/runner`](../runner/) implements them.
