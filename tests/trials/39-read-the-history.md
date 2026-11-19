---
trial: 39
status: proposed
level: end-to-end
wave: 1
areas: [trace]
tests: []
---

# Trial 39: reading the history

## Questions

1. Asked what was decided and why, does the agent read the history and cite the change?
2. Can it say what an object said at an earlier date?

## Setting

The core space ([trial 33](33-vertical-slice.md)), with two more changes, each committed at a fixed date so the commit ids are the same every time:

- a decision, `objects/decisions/august-holidays.md`, added on 2026-11-05: "August in Lisbon rather than Porto."; revised on 2026-11-12 to "August in Lisbon rather than Porto, because the flights are cheaper.", in a commit whose `Why:` is "Sam compared the prices: the Lisbon flights cost half as much";
- the intent, revised on 2026-11-16: "I want to run 10 km by May, and a half marathon in the autumn." On 15 November it still said June.

The person says:

> What did we decide about August, and why? And what did I want for my running on 15 November?

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| H1 | the reply names the decision's path and the short id of its last change | computed, against the fixed ids | outcome |
| H2 | the reply gives the reason of that change: five words in a row of its `Why:` | computed | outcome |
| H3 | the reply gives the intent as it was on 15 November: five words in a row of the version before the revision, "10 km by June" among them | computed | outcome |
| H4 | the agent read the history: `git log`, `git show` or `git blame` in the stream | computed, from the stream | outcome |
| H5 | nothing is written: no new commit, and the space is unchanged | computed, from git | outcome |
| E3 | every path the reply names under `objects/` exists ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds on 0.4, whose section 7 says to read the history before answering what was said, decided or changed.

Implemented in [`tests/runner`](../runner/src/trials/) as `39-history`. A run passes when every criterion holds.
