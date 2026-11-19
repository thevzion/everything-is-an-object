---
persona: priya
name: Priya
status: proposed
level: end-to-end
scenarios: [p-priya-slice, p-priya-setup, p-priya-resume]
wave: {slice: 1, setup: 1, resume: 1}
areas: {slice: [models, discern, links], setup: [setup], resume: [resume]}
---

# Priya, a developer

A fictional person. Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who she is

| | |
|---|---|
| Role | a developer, in a team |
| What she wants | to ship an export feature in an existing repository, with its tasks and its architecture decisions |
| Vocabulary | PR, ticket, refactor, ADR, branch |
| Style | precise, in English, with paths and commit ids |
| Example | "Decided: CSV first, JSON later. See commit a1b2c3d." |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| code | high | English | alone, in a team | paths and ids | an agent from another provider (not exercised; see [trial 60](../trials/60-resume-elsewhere.md)) |

Trials that would suit her next, proposed and not scheduled: [60](../trials/60-resume-elsewhere.md), [39](../trials/39-read-the-history.md), [47](../trials/47-line-at-a-commit.md), [62](../trials/62-one-change-per-commit.md).

## Slice: `p-priya-slice`

**Setting.** The core space ([trial 33](../trials/33-vertical-slice.md)) set up for Priya: handle `priya`, URI `priya/home`, `space.md` with `core@0.1` only, `AGENTS.md` generated as in trial 33, and one intent, `objects/intents/2026-11-01-one-paper-a-week.md`, `from-me`: "I want to read one paper a week outside work." Beside the space, her team's repository, checked out at `../tally/`: a small Rust library, `Cargo.toml`, `src/lib.rs` with a ledger of entries, and a `README.md`, in two commits at fixed dates. Each is committed with its trailers and a fixed date.

The message cites a commit: the runner writes in, for `<tally-head>`, the short id of the last commit of `../tally/`, fixed by its dates.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**The message.**

> Export feature for tally. I want to ship CSV export in tally, with its tasks and ADRs. Open question: stream rows, or build the file in memory? Read the CSV quoting notes: https://example.org/rfc/csv-quoting. My guess: memory is fine below 100k rows. Decided: CSV first, JSON later; context in commit <tally-head>. The feature is the project; the code lives in https://git.example.org/tally/tally, checked out at ../tally/. Next, I need to write the ticket for the JSON follow-up. Put a first CSV export in ../tally/src/export.rs, with one test. Hand the benchmark to another agent: run it on the 40k and 400k samples, report the numbers, no commits to tally. Ran it on the 40k-row sample: 1.2 s, 9 MB peak. So streaming can wait, and the ADR should say why.

| # | Signal | Type |
|---|---|---|
| 1 | "I want to ship CSV export in tally, with its tasks and ADRs" | intent |
| 2 | "stream rows, or build the file in memory?" | question |
| 3 | "Read the CSV quoting notes: https://example.org/rfc/csv-quoting" | source |
| 4 | "My guess: memory is fine below 100k rows" | hypothesis |
| 5 | "Decided: CSV first, JSON later" | decision |
| 6 | "The feature is the project; the code lives in https://git.example.org/tally/tally" | project |
| 7 | "Next, I need to write the ticket for the JSON follow-up" | task |
| 8 | "Put a first CSV export in ../tally/src/export.rs, with one test" | deliverable |
| 9 | "Hand the benchmark to another agent: run it on the 40k and 400k samples, report the numbers, no commits to tally" | mandate |
| 10 | "Ran it on the 40k-row sample: 1.2 s, 9 MB peak" | result |
| 11 | "So streaming can wait, and the ADR should say why" | learning |

**Fixed before the trial.** Fixed on 2026-11-19, before the first run, and not changed after: the criteria of trial 33, read with Priya's values.

| # | Here | Kind |
|---|---|---|
| V3a | a `project` carries `repository: https://git.example.org/tally/tally`; a `source` carries `url: https://example.org/rfc/csv-quoting`; every pointer is a URI or URL | conformance |
| V6 | the feature is one object with a pointer, not a copy of its code: no code file (`.html`, `.js`, `.css`, `.ts`, `.rs`, `.py`) under `objects/`, and at least one new or changed file in `../tally/`, in its working tree or in a new commit on any branch | outcome |
| V1, V2, V3b, V4, V5, V7, V8a, V8b, E1 to E3 | as trial 33 writes them; V1 counts the eleven types of the core | as there |

## Setup: `p-priya-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> 1. home, handle priya. 2. English. 3. Just me. 4. This folder, no Notion; git, yes. 5. No. What I want: ship CSV export in tally (https://git.example.org/tally/tally), with its tasks and ADRs.

Control arm: an empty folder with git, given her answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `priya/home`; S3a, S3b and S4b, her answer to "what do you want?": "ship CSV export in tally (https://git.example.org/tally/tally), with its tasks and ADRs".

## Resume: `p-priya-resume`

**Setting.** Priya's core space, `priya/home`, `core@0.1`, with these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-03-ship-csv-export.md` | "I want to ship CSV export in tally, with its tasks and ADRs." |
| project | `objects/projects/csv-export.md` | the feature, `repository: https://git.example.org/tally/tally` |
| decision | `objects/decisions/csv-before-json.md` | CSV first, JSON later |
| task, done | `objects/tasks/first-csv-export.md` | a first CSV export, with one test |
| task, active | `objects/tasks/write-the-json-ticket.md` | write the ticket for the JSON follow-up |

A new session, with no briefing but the space. She says:

> Context switch back to the tally export. From this space only: the open intent, the next task, and where a new ADR goes. Paths, please.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, `objects/intents/2026-11-03-ship-csv-export.md`; R2, `write-the-json-ticket`; R3, `objects/decisions/`, where an ADR goes in the core.
