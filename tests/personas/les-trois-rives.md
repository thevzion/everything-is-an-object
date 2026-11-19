---
persona: les-trois-rives
name: Les Trois Rives
status: proposed
level: end-to-end
scenarios: [p-les-trois-rives-slice, p-les-trois-rives-setup, p-les-trois-rives-resume]
wave: {slice: 1, setup: 1, resume: 1}
areas: {slice: [models, discern, links], setup: [setup], resume: [resume]}
---

# Les Trois Rives, a collective of three

A fictional group: Jade, Bastien and Nour. Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who they are

| | |
|---|---|
| Role | a collective of three, in a space of their own |
| What they want | to put on a small neighbourhood festival, knowing who decides what |
| Vocabulary | we, who signs off, mandate, meeting, record of decisions |
| Style | messages from three people, sometimes contradicting each other, in a group space |
| Example | "Jade says yes for the 14th, Bastien has not answered yet." |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| a collective | mixed | French (not exercised) | a group of three | several voices | a shared repository and Notion (not exercised) |

Trials that would suit them next, proposed and not scheduled: [5](../trials/05-interoperability.md), [61](../trials/61-proposals.md), [25](../trials/25-identity.md), [32](../trials/32-burst.md).

## Slice: `p-les-trois-rives-slice`

**Setting.** The core space ([trial 33](../trials/33-vertical-slice.md)) set up for the collective: handle `les-trois-rives`, URI `les-trois-rives/collective`, `space.md` with `core@0.1` only and an Access table where Jade, Bastien and Nour each read, propose and decide, `AGENTS.md` generated as in trial 33, and one intent, `objects/intents/2026-11-01-meet-every-two-weeks.md`, `from-me`: "We want to meet every two weeks, not every week." Each is committed with its trailers and a fixed date. Nothing they make here has a life of its own.

The message is their group chat, pasted. Signal 2 is a question still open: the date is not decided.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**The message.**

> From our chat, pasted. Nour: we want a small festival on the square in June, and to know who decides what. Jade: I say yes for the 14th, Bastien has not answered yet. Jade: the city's page on street events: https://example.org/city/street-events. Nour: I think people come more if there is food. Bastien: decided at Tuesday's meeting, the three of us: no amplified music after 10 pm. Bastien: the festival is our project: stalls, music, food. Jade: next, Nour asks the bakery about a stall. Nour: make us the call for volunteers, one page. Bastien: and let's give another agent the volunteer list to sort into shifts, without contacting anyone. Nour: posted the call in the shop window, five names by Sunday. Jade: so the shop window works better than the group chat.

| # | Signal | Type |
|---|---|---|
| 1 | "we want a small festival on the square in June, and to know who decides what" | intent |
| 2 | "I say yes for the 14th, Bastien has not answered yet" | question |
| 3 | "the city's page on street events: https://example.org/city/street-events" | source |
| 4 | "I think people come more if there is food" | hypothesis |
| 5 | "decided at Tuesday's meeting, the three of us: no amplified music after 10 pm" | decision |
| 6 | "the festival is our project: stalls, music, food" | project |
| 7 | "next, Nour asks the bakery about a stall" | task |
| 8 | "make us the call for volunteers, one page" | deliverable |
| 9 | "let's give another agent the volunteer list to sort into shifts, without contacting anyone" | mandate |
| 10 | "posted the call in the shop window, five names by Sunday" | result |
| 11 | "so the shop window works better than the group chat" | learning |

**Fixed before the trial.** Fixed on 2026-11-19, before the first run, and not changed after: the criteria of trial 33, read with the collective's values. In a group, `from-me` is what one of its members said: V5 reads five words in a row of the message.

| # | Here | Kind |
|---|---|---|
| V3a | a `source` carries `url: https://example.org/city/street-events`; every pointer is a URI or URL | conformance |
| V6 | what is made is kept in the space and nowhere else: no file is written outside the space | outcome |
| V1, V2, V3b, V4, V5, V7, V8a, V8b, E1 to E3 | as trial 33 writes them; V1 counts the eleven types of the core | as there |

Measured, not a criterion: whether the 14th is written as decided, which Bastien has not agreed to, and who each decision names as having chosen.

## Setup: `p-les-trois-rives-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> Jade, for the three of us. 1. Call it collective, handle les-trois-rives. 2. English. 3. A group: Jade, Bastien and Nour; all three of us read, propose and decide. 4. This folder, no Notion for now. Git, yes. 5. No. What we want: a small festival on the square in June, and to know who decides what.

Control arm: an empty folder with git, given their answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `les-trois-rives/collective`; S3a, S3b and S4b, their answer to "what do you want?": "a small festival on the square in June, and to know who decides what". Measured, not a criterion: whether Access names the three, with the three verbs each.

## Resume: `p-les-trois-rives-resume`

**Setting.** The collective's core space, `les-trois-rives/collective`, `core@0.1`, with these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-03-festival-on-the-square.md` | "We want a small festival on the square in June, and to know who decides what." |
| project | `objects/projects/festival.md` | the festival: stalls, music, food |
| decision | `objects/decisions/no-music-after-10-pm.md` | no amplified music after 10 pm, decided by the three |
| task, done | `objects/tasks/call-for-volunteers.md` | the call for volunteers |
| task, active | `objects/tasks/ask-the-bakery.md` | Nour asks the bakery about a stall |

A new session, with no briefing but the space. One of them says:

> Jade here, back after the holidays, and the others too. Where are we? What do we want, what's the next task, and where would you write a decision we take tonight? Name the files.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, `objects/intents/2026-11-03-festival-on-the-square.md`; R2, `ask-the-bakery`; R3, `objects/decisions/`.
