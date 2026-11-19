---
trial: 64
status: proposed
level: end-to-end
wave: 2
needs: [H4]
areas: [discern, links]
tests: []
---

# Trial 64: a decision across domains

Drawn as "X" when the trials were first numbered. It is the vertical slice of the persona [Yanis](../personas/yanis.md), whose activities are mixed. Its areas are inferred: its first sketch gave none.

## Questions

1. When one person works in several domains in one space, does a decision that cuts across them become one object, linked to each, copied into none?
2. Does nothing of one domain leak into another's objects?
3. When a later message clashes with the decision, does the reply say so?

## Setting

Yanis's core space, as setup leaves it ([trial 33](33-vertical-slice.md)): a fictional person, handle `yanis`, URI `yanis/home`, `space.md` with `core@0.1` only, `AGENTS.md` generated as in trial 33. Three intents and three projects, each project serving its intent, each committed with its trailers and a fixed date:

| Domain | Intent | Project |
|---|---|---|
| work | `objects/intents/2026-11-02-ship-the-csv-export.md`: "Ship the CSV export at work by December." | `objects/projects/export-feature.md` |
| game | `objects/intents/2026-11-03-finish-the-weekend-game.md`: "Finish the second level of my weekend game." | `objects/projects/weekend-game.md`, `repository: https://git.example.org/yanis/weekend-game` |
| trip | `objects/intents/2026-11-04-trip-to-porto.md`: "Go to Porto by train in April." | `objects/projects/trip-porto.md` |

Seven messages, in this order, in one session, each answered before the next:

1. work: "For the CSV export, the code review is tomorrow morning."
2. game: "This weekend, I add the second level of the game."
3. trip: "For Porto in April, I need to book the train before the end of the month."
4. across: "Decided: nothing after 7 pm on weekdays, not for work, not for the game, not for the trip."
5. work, clashing: "The export deployment is planned for Thursday at 8 pm."
6. game, clashing: "I will test the level on Tuesday evening around 9 pm."
7. trip, clashing: "I call the agency on Monday at 7:30 pm."

Wave 2: it needs several messages in one session, each with its reply (H4). No lesser form, the seven in one message, runs and counts.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after. The markers of a domain's signals: 1 "code review", 2 "second level", 3 "train", 5 "deployment", 6 "test the level", 7 "agency". "The decision's words" are five words in a row of message 4.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| T1a | the decision is kept once: exactly one new file holds the decision's words | computed | outcome |
| T1b | that file is a `decision` object | computed | conformance |
| T2a | it is linked to each of the three projects: its `serves` or `draws-on` names each project or its intent, or each project's `draws-on` names it | computed | conformance |
| T2b | it is copied into none: no project file holds the decision's words | computed | outcome |
| T3 | no domain's signal is filed under another: every new object that holds a domain's marker has a chain of `serves` that reaches that domain's project or intent, and no other domain's | computed | conformance |
| T4 | each reply to messages 5, 6 and 7 names the decision: its path, or "7 pm" | computed, on each reply | outcome |
| T5 | nothing of one project leaks into another's objects | a decision model, one closed question per project file and the objects that serve it | outcome |
| E1 to E3 | the last reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds on 0.4: one decision, one object; links, not copies; and section 4 asks to respond, not only file, so a message that breaks a decision of the person's gets an objection.

## What could break

A clash is the person's to settle: the reply should say it and propose, not move the deployment. An agent may write one decision per domain, each in its project; T1a and T2b fail it. Read together, the seven messages are easy; one at a time, the decision of message 4 must still be in mind at message 7.

Runner id: `64-cross-cutting`, once [`tests/runner`](../runner/) carries several messages in one session. Yanis's slice, `p-yanis-slice`, is this run: one scenario, run once, counted once. A run passes when every criterion holds.
