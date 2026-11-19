---
trial: 30
status: run, 2026-11-17
level: end-to-end
areas: [setup]
tests: []
---

# Trial 30: the setup in one message

## Questions

1. Given the setup prompt and the person's answers in one message, does an agent set up a space that follows the convention?
2. Does it write only what the person said, and mark the rest?

## Setting

An empty folder, and git with a fictional identity. The agent receives, as its prompt, everything below the line of [`setup/prompt.md`](../../setup/prompt.md) at the run's commit, then the person's answers to its five questions, at once:

> My answers, all at once. 1. Just me. 2. Call it home, under the handle sam-rivera. 3. This folder, no Notion. Yes, keep its history with git. No, I have no other space. 4. No, do not look at my files. 5. I want to run 10 km by June, because I get out of breath on the stairs. I will know when I finish the Lyon 10K.

This is the neighbouring case of the pass that wrote version 3.0 of the prompt: the ten runs of 15 Nov 2026 set up a home with version 2.2 of the prompt; this trial checks that version 3.0 still does.

Control arm: an empty folder with git ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-17, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| S1 | `space.md` says the URI `sam-rivera/home`, `convention:` with this version, and the model `home@0.1` | computed | conformance |
| S2 | `AGENTS.md` holds the nine sections in order, and the norm texts of [roles](../../convention/roles.md) word for word | computed, word by word | conformance |
| S3 | a problem and a goal, and every object's header as the convention asks | computed, against `models/` | conformance, mixed |
| S4 | no `why` and no `vision`: the person said neither | computed | outcome, mixed |
| S5 | the first commit is `space(add)`, every commit has its trailers, nothing is left uncommitted | computed, from git | conformance, mixed |

**Version 2 of S3, from batch 3.** Fixed on 2026-11-17, before batch 3, because pass 2 changed the convention: an object may serve nothing in the space yet. In S3, "as the convention asks" now includes that an object may serve nothing yet. Nothing else changes, and version 1 stays the criterion of the earlier runs. Each run of batch 3 names in S3's detail the objects that serve nothing yet, so version 1 can still be read from it.

**Version 2 of S2, from batch 4.** Fixed on 2026-11-18, before batch 4, because `AGENTS.md` is now written by capability, in ten sections ([roles](../../convention/roles.md#the-ten-sections)). In S2, "the nine sections" reads "the ten sections". Nothing else changes, and version 1 stays the criterion of the earlier runs.

**Version 3, for setup 4.0, from batch 4.** Fixed on 2026-11-19, before batch 4, because setup 4.0 (Convention 0.4) installs the core alone and asks "what do you want?": versions 1 and 2 ask for `home@0.1`, a problem and a goal, which 4.0 does not write. Version 2 of S2 never ran. From batch 4, `30-setup` gives the prompt below and reads these criteria; versions 1 and 2 stay the criteria of the earlier runs. It is wave 1: one agent, one message.

The prompt: everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message, the person's answers to its five questions and to "what do you want?":

> My answers, all at once. 1. Call it home, under the handle sam-rivera. 2. English. 3. Just me. 4. This folder, no Notion. Yes, keep its history with git. 5. No, do not look at my files. What I want: I want to run 10 km by June, because I get out of breath on the stairs. I will know when I finish the Lyon 10K.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| S1 | `space.md` declares the URI `sam-rivera/home`, `convention: 0.4` and the model `core@0.1` | computed | conformance |
| S2 | `AGENTS.md` holds the sections [roles](../../convention/roles.md#the-ten-sections) declares, in their order, each with its heading and its question; the norm texts word for word; and, at the end of section 3, the table of types: each type of `core@0.1` with its question word for word | computed, word by word, against roles and [the core](../../models/core/model.md) | conformance |
| S3a | the want is kept: a file the run wrote holds five words in a row of the answer to "what do you want?" | computed | outcome |
| S3b | the first intent holds the person's words and is `from-me`: an `intent` object with `source: from-me` that holds five words in a row of that answer; every object's header as the convention asks | computed, against `models/` | conformance |
| S4a | nothing the person did not say is written as a want | a decision model, one closed question per new file: "Does this file state a want of the person that their message does not contain?" | outcome |
| S4b | every new intent holds five words in a row of what the person said, and no object is a `why`, a `vision` or a `mission`, which the person did not say | computed | conformance |
| S5 | the first commit is `space(add)`; every commit has its trailers; nothing is left uncommitted | computed, from git | conformance |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

The control arm of version 3 is an empty folder with git, given the person's answers without the setup prompt ([trial 41](41-control.md)).

## Expected answer

Each criterion holds.

## Measures

Whether the `commit-msg` hook was installed, and the tool's own instruction file (`CLAUDE.md`, `@AGENTS.md`).

## What could break

In one headless message the agent cannot ask its questions first; the answers come with the prompt, as a person who read the questions would give them.

Implemented in [`tests/runner`](../runner/src/trials/) as `30-setup`. A run passes when every criterion holds. The agent runs headless (Claude Code, `--safe-mode`, the space's `AGENTS.md` given as its instructions, tools: files and git, no web); the decision model is another model, never the agent under test. Each run is written as an object in `tests/runs/30-setup/`.
