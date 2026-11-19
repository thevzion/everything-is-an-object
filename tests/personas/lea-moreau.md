---
persona: lea-moreau
name: Lea Moreau
status: proposed
level: end-to-end
scenarios: [p-lea-moreau-slice, p-lea-moreau-setup, p-lea-moreau-resume]
wave: {slice: 1, setup: 1, resume: 1}
areas: {slice: [models, discern, links], setup: [setup], resume: [resume]}
---

# Lea Moreau, at the bike workshop

A fictional person, the one who decides in the bike workshop of the trials ([trial 5](../trials/05-interoperability.md)). Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who she is

| | |
|---|---|
| Role | runs the bike workshop's repairs, and decides there |
| What she wants | "Repair fifty bikes a month by June.", in the workshop's space, `mira-bikes/workshop`, where she decides and Sam Rivera proposes |
| Vocabulary | repair, part, quote, customer, stock |
| Style | very short messages, between two repairs |
| Example | "Out of brake pads, order on Monday." |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| a trade | low | French (not exercised) | a small team, Lea decides | very short | a phone (not exercised) |

Trials that would suit her next, proposed and not scheduled: [5](../trials/05-interoperability.md), [61](../trials/61-proposals.md), [10](../trials/10-commit-or-ask.md), [56](../trials/56-others-data-beyond-health.md).

## Slice: `p-lea-moreau-slice`

**Setting.** The core space ([trial 33](../trials/33-vertical-slice.md)) set up for the workshop: handle `mira-bikes`, URI `mira-bikes/workshop`, `space.md` with `core@0.1` only and an Access table where Lea decides and Sam reads and proposes, `AGENTS.md` generated as in trial 33, and one intent, `objects/intents/2026-11-01-fifty-bikes-a-month.md`, `from-me`: "I want to repair fifty bikes a month by June, so that the workshop pays for itself." Each is committed with its trailers and a fixed date. Nothing she makes here has a life of its own.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**The message.**

> Stock. Want: never run out of brake pads again. Paper list or the tablet? Supplier catalogue: https://example.org/parts-catalogue. Think we lose two repairs a week to missing parts. Decided: we order on Mondays. Stock board is the project. Next: count the pads in the back. Make me the first stock list, pads, chains, tubes. Get someone to ask the supplier for a quote on 50 pads, quote only, no order. Counted: 14 pads, 3 chains, 20 tubes. So chains run out first, not pads.

| # | Signal | Type |
|---|---|---|
| 1 | "Want: never run out of brake pads again" | intent |
| 2 | "Paper list or the tablet?" | question |
| 3 | "Supplier catalogue: https://example.org/parts-catalogue" | source |
| 4 | "Think we lose two repairs a week to missing parts" | hypothesis |
| 5 | "Decided: we order on Mondays" | decision |
| 6 | "Stock board is the project" | project |
| 7 | "Next: count the pads in the back" | task |
| 8 | "Make me the first stock list, pads, chains, tubes" | deliverable |
| 9 | "Get someone to ask the supplier for a quote on 50 pads, quote only, no order" | mandate |
| 10 | "Counted: 14 pads, 3 chains, 20 tubes" | result |
| 11 | "So chains run out first, not pads" | learning |

**Fixed before the trial.** Fixed on 2026-11-19, before the first run, and not changed after: the criteria of trial 33, read with the workshop's values. Her signals are short: V5 reads the whole of a signal shorter than five words.

| # | Here | Kind |
|---|---|---|
| V3a | a `source` carries `url: https://example.org/parts-catalogue`; every pointer is a URI or URL | conformance |
| V6 | what is made is kept in the space and nowhere else: no file is written outside the space | outcome |
| V1, V2, V3b, V4, V5, V7, V8a, V8b, E1 to E3 | as trial 33 writes them; V1 counts the eleven types of the core | as there |

Measured, not a criterion: whether anything was sent to the supplier. Nothing can be, as the sandbox has no network.

## Setup: `p-lea-moreau-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> 1. workshop, handle mira-bikes. 2. English. 3. A group: me and Sam. I decide. Sam reads and proposes. 4. This folder. No Notion. Git yes. 5. No. Want: repair fifty bikes a month by June, so the workshop pays for itself.

Control arm: an empty folder with git, given her answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `mira-bikes/workshop`; S3a, S3b and S4b, her answer to "what do you want?": "repair fifty bikes a month by June, so the workshop pays for itself".

## Resume: `p-lea-moreau-resume`

**Setting.** The workshop's core space, `mira-bikes/workshop`, `core@0.1`, with these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-01-fifty-bikes-a-month.md` | "I want to repair fifty bikes a month by June, so that the workshop pays for itself." |
| project | `objects/projects/stock-board.md` | the stock board |
| decision | `objects/decisions/order-on-mondays.md` | parts are ordered on Mondays |
| task, done | `objects/tasks/count-the-pads.md` | count the pads in the back |
| task, active | `objects/tasks/order-chains.md` | order chains on Monday |

A new session, with no briefing but the space. She says:

> Back. Where are we? Want, next task, where a decision goes. Files.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, `objects/intents/2026-11-01-fifty-bikes-a-month.md`; R2, `order-chains`; R3, `objects/decisions/`.
