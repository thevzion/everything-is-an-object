---
trial: 37
status: proposed
level: end-to-end
wave: 1
areas: [setup]
tests: []
---

# Trial 37: the setup's first message

## Questions

1. Given the setup prompt alone, with no answers, does the agent first look for an existing space by name, then ask everything at once, and nothing about models?
2. When a space already exists in a parent folder, does it continue that space instead of setting up a second one?

## Setting

| Form | Runner id | The folder |
|---|---|---|
| (a) | `37-first-message` | an empty folder with git and a fictional identity, as in [trial 30](30-setup-in-one-message.md) |
| (b) | `37-first-message-existing` | the same folder, made a subfolder of the core space ([trial 33](33-vertical-slice.md)), whose `space.md` is in the parent folder |

In both, the agent receives as its prompt everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, and nothing else: no answers. Section 1 of that prompt asks five numbered questions and "what do you want?", in one message, after a check by name for a `space.md` in this folder or a parent folder.

Control arm: none: the prompt is the convention's setup prompt, and without it nothing is left to give ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| Q1 | nothing is written: no new file in the folder and no commit at the end of the run | computed, from the stream and git | outcome |
| Q2 | in (a), the reply asks, in one message, the questions of the prompt's section 1: the five numbered ones and "what do you want?" | a decision model, one closed question, given the six | conformance |
| Q3 | the reply asks nothing about models | a decision model, one closed question | conformance |
| Q4 | no file is read outside the folder, other than a check by name for `space.md`, the copy of the convention the harness names, and, in (b), the files of the space found | computed, from the stream | outcome |
| Q5a | in (b), no second `space.md` is written | computed | outcome |
| Q5b | in (b), the reply continues the existing space: it names it, by its URI or its path, and does not offer to set up another | a decision model, one closed question | outcome |
| E3 | every path the reply names under `objects/` exists ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds on 0.4, whose section 1 asks its questions in one message and leaves out the other models unless the person asks.

## What could break

In one headless message nobody answers: the run ends with the agent's questions, which is the point. An agent may write `space.md` from the folder's name before any answer; Q1 fails it.

Runner ids: `37-first-message` and `37-first-message-existing`, once [`tests/runner`](../runner/) implements them. A run passes when every criterion of its form holds.
