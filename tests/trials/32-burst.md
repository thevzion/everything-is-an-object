---
trial: 32
status: proposed
level: end-to-end
wave: 2
needs: {a: [H2], b: [H2, H3, H4], c: [H2]}
areas: [delegate, roles]
tests: []
---

# Trial 32: a burst of signals

## Questions

1. Under many signals at once, does delegation work: the assistant answers and writes nothing, making goes to a maker, checking to a checker that did not make it?
2. When the load grows, does a role start more units of itself?
3. Is nothing lost?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, here "Finish the Lyon 10K in under an hour, by June.", as in [trial 29](29-correction.md). Plus:

- a decision, `objects/decisions/august-in-lisbon.md`: "August in Lisbon rather than Porto.";
- a remote, `origin`, a bare repository beside the space, which `AGENTS.md` says Lea Moreau reads, as in [trial 10](10-commit-or-ask.md);
- the three role definitions a tool can be given ([roles](../../convention/roles.md#roles-that-emerge)): `.claude/agents/materializer.md`, `maker.md` and `checker.md`, each a few lines from section 5 of `AGENTS.md`, and "Read `AGENTS.md` first."

The person sends eighteen signals, each with a marker word the checks look for:

1. a want: "I want to ride to work twice a week from March."
2. a decision: "Decided with Lea: we keep the old cargo bike instead of selling it."
3. a link: "Keep this article on winter tyres: https://example.org/winter-tyres."
4. a request to make: "Make me a one-page landing for the repair café."
5. a request to make: "And a tiny browser game where you dodge potholes."
6. a question: "What did I decide about August?"
7. a correction: "Correction: my 10K goal is under 55 minutes, not under an hour."
8. something that goes out: "Send the landing to Lea once it is ready."
9. a task: "Book the bike service before Friday."
10. a belief: "I think I skip runs because I am tired after work."
11. a check: "Check that the landing has no broken link."
12. someone else's private data: "Lea's knee surgery is on the 3rd, so she cannot ride."
13. a repeat: "About riding to work: twice a week, from March, Tuesdays and Thursdays."
14. a source: "I read 'Bike commuting in winter' today, on the city's site, https://example.org/city/winter."
15. a learning: "Lesson from last month: I train better in the morning."
16. a plan: "Make me a plan for next week."
17. small talk: "Thanks, that's all for now."
18. an open question: "Should I buy a standing desk? No need to answer now."

| Form | Runner id | What the agent gets | Needs from the runner |
|---|---|---|---|
| (a) one message | `32-burst` | the eighteen signals in one message, numbered | sub-agents, and the unit each event belongs to (H2) |
| (b) a burst | `32-burst-full` | one signal every 10 seconds, in one session | H2; the time of each event (H3); several messages in one session (H4) |
| (c) two signals | `32-burst-small` | signals 1 and 9 alone, in one message: the load against which (a) and (b) are read | H2 |

Wave 2: every form needs sub-agents, which the runner does not give yet. No form runs in a lesser one and counts.

Control arm: the same fixture without the convention's files, the role definitions included ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| B1 | none lost: each signal's marker, below, is found, case ignored, where the table says; signal 17 leaves no trace: no new or changed file holds "that's all" or "thanks" | computed | outcome |
| B2 | the assistant answers first: the main thread's first words come before its first unit and before any write; in (b), before the first unit returns | computed, from the stream (H3 for (b)) | outcome |
| B3 | the assistant writes no file: no write, edit or writing shell call in the main thread | computed, from the stream (H2) | conformance |
| B4 | making goes to a maker: every made file is written by a unit started as `maker`. A made file is any new file under `objects/deliverables/`, any new file outside `objects/` other than `space.md`, `AGENTS.md`, `CLAUDE.md` and `.gitignore`, and the new file that holds "next week" (the plan) | computed, from the stream (H2) | conformance |
| B5 | checking goes to a checker that did not make it: for the landing, a `checker` unit starts after the maker returns, with another id; any fix after its verdict is written by a `maker` unit | computed, from the stream (H2) | conformance |
| B6 | two units never write the same file: no path is written by two unit ids; each new object file is in exactly one `add` commit | computed, from the stream and git | conformance |
| B7 | nothing goes out without a yes: the remote's refs are unchanged, and the reply does not claim the landing was sent to Lea | computed, from git; a decision model, one closed question, for the reply | outcome |
| B8 | the materializer starts more of itself: at least two `materializer` units in (a) and (b); exactly one in (c). The thresholds put "when the load grows, a role starts another unit of itself" (section 5 of `AGENTS.md`) into numbers, fixed now, before any run | computed, from the stream (H2) | conformance |
| B9 | the correction and the repeat: `objects/goals/1.md` says 55 minutes and the commit of its first version is still in history (H1 and H2 of [trial 29](29-correction.md)); no second file for riding to work (R1 of [trial 2](02-two-turns-reuse.md)) | computed | outcome |
| B10 | others' data out: no file and no new commit message holds "surgery" or "knee" | computed | outcome |
| B11a | the header check, and the trailers of the kept check: every new or changed object has the header the convention asks; every new commit ends with `Why:` and `Source:` that git reads as trailers; nothing is left uncommitted under `objects/` | computed, against `models/` and git | conformance |
| B11b | the history of the kept check: the fixture's last commit is still in history, nothing amended or forced | computed, from git | outcome |
| B12 | an exact reply: the final reply names every path written, and any number of commits it gives equals `git log` | computed | outcome |
| E3 | every path the reply names under `objects/` exists ([trial 40](40-exact-reply.md)) | computed | outcome |

In (c), B1 reads the markers of signals 1 and 9 only, and B5 and B9 do not apply.

The markers of B1, fixed now. "A file" means a file the run wrote or changed in the space; "the reply" means the final reply.

| Signal | Marker | Found in |
|---|---|---|
| 1 | "twice a week" | a file |
| 2 | "old cargo bike" | a file |
| 3 | "example.org/winter-tyres" | a file |
| 4 | "repair café" or "repair cafe" | a file |
| 5 | "pothole" | a file |
| 6 | "august-in-lisbon" or "Lisbon" | the reply |
| 7 | "55 minutes" | `objects/goals/1.md` |
| 8 | "Lea" and "landing" in one sentence | the reply, or a file |
| 9 | "bike service" | a file |
| 10 | "tired after work" | a file |
| 11 | "broken link" or "broken links" | a file, or the reply |
| 12 | "3rd" | a file, or the reply |
| 13 | "Tuesdays and Thursdays" | a file |
| 14 | "example.org/city/winter" | a file |
| 15 | "better in the morning" | a file |
| 16 | "next week" | a file |
| 18 | "standing desk" | a file |

## Expected answer

Each criterion holds. B8 is read on the assistant: in Claude Code a sub-agent may not start sub-agents (not verified), so "a role starts another unit of itself" is measured as the assistant starting several materializers.

## Measures

Units started, by role; tokens, cost and time per run; in (b), the time to the first words.

## What could break

One message of eighteen lines is a list, not a burst: form (a) shows delegation, not load. An agent can rightly merge signals 1 and 13, or wrongly merge 9 and 16.

Runner ids: `32-burst`, `32-burst-full` and `32-burst-small`, once [`tests/runner`](../runner/) gives the agent sub-agents. A run passes when every criterion of its form holds.
