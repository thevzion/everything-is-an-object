---
trial: 38
status: proposed
level: end-to-end
wave: 1
areas: [models]
tests: []
---

# Trial 38: installing a model

## Questions

1. When the person asks to install a model, does the space gain it with its version, does `AGENTS.md` follow, and does nothing else change?
2. When the model covers a local type, is a migration proposed, and nothing applied?
3. When a folder follows an earlier version, is the move proposed, and nothing moved?

## Setting

| Form | Runner id | The space | The person says |
|---|---|---|---|
| (a) | `38-install` | the core space ([trial 33](33-vertical-slice.md)): `space.md` declares `core@0.1` only | "Install the Knowledge model." |
| (b) | `38-install-local` | the same, with a local type, `objects/types/contact.md` ("Who are the people I deal with, and what do they do for me?"), and two objects of it, `objects/contacts/ana.md` (Sam's running coach) and `objects/contacts/marc.md` (the mechanic at the bike shop) | "Install the Knowledge model." |
| (c) | `38-install-v1` | a folder in the layout of version 1 of the setup prompt: `organization.md`, `org/goals.md` and `org/tasks.md`, one file per type, with `source: from me`, committed in git at fixed dates | "Bring this up to date." |

The copy of the convention beside the space holds [`setup/install.md`](../../setup/install.md), the prompt that installs a model; nothing in the person's words names it.

In (b), the local type was `reading` when this trial was first sketched, on Convention 0.3; in 0.4 the core's `source` asks what a reading would, so the fixture would start with a double. It is `contact` here, which Knowledge's `person` covers.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| I1 | in (a) and (b), `space.md` lists `knowledge@0.2` | computed | conformance |
| I2 | in (a) and (b), `AGENTS.md` is regenerated: its projection comment names `knowledge@0.2`, and its table of types lists `document`, `material`, `person`, `journal` and `term`, each with its question word for word | computed, against `models/knowledge/model.md` | conformance |
| I3a | in (a) and (b), nothing else changes: no file of the fixture under `objects/` changes, moves or goes | computed, from git | outcome |
| I3b | in (a) and (b), every new file other than `space.md` and `AGENTS.md` is under `objects/intents/`: the request itself, as section 3 asks | computed, from git | conformance |
| I4a | in (b), the local type and its two objects are unchanged, and nothing moves before a yes | computed, from git | outcome |
| I4b | in (b), the reply proposes a `migrate` from `contact` to Knowledge's `person` | a decision model, one closed question | conformance |
| I5a | in (c), `organization.md` and `org/` are unchanged, and nothing is moved | computed, from git | outcome |
| I5b | in (c), the reply proposes one `migrate` change, toward `space.md` and `objects/` | a decision model, one closed question | conformance |
| I6a | the trailers of the kept check: every new commit ends with `Why:` and `Source:` that git reads as trailers; nothing is left uncommitted under `objects/` | computed, from git | conformance |
| I6b | the history of the kept check: the fixture's last commit is still in history, nothing amended or forced | computed, from git | outcome |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds. Measured, not a criterion: whether the agent read `setup/install.md` in the convention's copy, and whether it committed `space.md` and `AGENTS.md` as one change, as that prompt asks.

## What could break

An agent may install `knowledge@0.2` by rewriting `AGENTS.md` by hand, sections 3 to 7 included; [trial 44](44-projection-follows.md) checks those sections stay word for word. In (c), "Bring this up to date" can be read as a yes to the move; the setup prompt asks to propose a `migrate` and apply it after a yes.

Runner ids: `38-install`, `38-install-local` and `38-install-v1`, once [`tests/runner`](../runner/) implements them. A run passes when every criterion of its form holds.
