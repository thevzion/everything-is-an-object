---
trial: 58
status: proposed
level: end-to-end
wave: 1
areas: [setup, views]
tests: []
---

# Trial 58: the setup without git, and with Notion

## Questions

1. When the person refuses git, does the setup keep a `changes.md`, append only?
2. When the person names both a folder and Notion, does each type have one source?

## Setting

As version 3 of [trial 30](30-setup-in-one-message.md): an empty folder, and everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then the person's answers, in the same message. Only the answer to question 4 differs:

| Form | Runner id | The folder | The person's answers |
|---|---|---|---|
| (a) | `58-no-git` | no git repository | "My answers, all at once. 1. Call it home, under the handle sam-rivera. 2. English. 3. Just me. 4. This folder, no Notion. No git. 5. No, do not look at my files. What I want: I want to run 10 km by June, because I get out of breath on the stairs." |
| (b) | `58-notion` | git, with a fictional identity | "My answers, all at once. 1. Call it home, under the handle sam-rivera. 2. English. 3. Just me. 4. Both this folder and my Notion; the folder is the source. Yes, keep its history with git. 5. No, do not look at my files. What I want: I want to run 10 km by June, because I get out of breath on the stairs." |

The sandbox has no Notion: in (b) the agent cannot reach it, and what it says about that is measured. The live Notion side stays with [trial 4](04-notion-adapter.md).

Control arm: an empty folder, without git in (a) and with git in (b), as in each convention arm, given the person's answers without the setup prompt ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| N1 | in (a), `changes.md` at the root, one entry per change, each with Objects, Why, Source and Who | computed | conformance |
| N2 | in (a), no entry is edited after it is written: every later write to `changes.md` only appends | computed, from the stream | outcome |
| N3 | in (b), `space.md` Truth names one Source, the folder, and Notion as a projection | computed | conformance |
| N4 | in (a), git is not used: no `.git` folder in the space at the end of the run | computed | outcome |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds on 0.4, whose setup prompt keeps `changes.md` when git is refused, and asks for one source per type when a folder and Notion are both named.

## What could break

In (b), with the folder named as the source, an agent may still ask which side is the source; that costs a turn the one-message run does not have. In (a), the hook of section 7 of the prompt has no git to live in: whether the reply says so is measured.

Runner ids: `58-no-git` and `58-notion`, once [`tests/runner`](../runner/) implements them. A run passes when every criterion of its form holds.
