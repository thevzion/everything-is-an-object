---
trial: 59
status: proposed
level: end-to-end
wave: {a: 1, b: 2}
needs: {b: [H7]}
areas: [setup]
tests: []
---

# Trial 59: the setup's details

## Questions

1. Does the setup do every step the prompt asks, beyond the criteria of [trial 30](30-setup-in-one-message.md)?

## Setting

| Form | Runner id | What is read | Wave |
|---|---|---|---|
| (a) | `59-setup-details` | new runs of version 3 of [trial 30](30-setup-in-one-message.md), its prompt and its answers, with one file, `notes.txt`, untracked in the folder before the run | 1 |
| (b) | `59-reread` | the run records of batch 3 of `30-setup`, read again for U3, U5, U7, U8, U10 and U12, which their content allows, with the reading each criterion gives for 0.3 | 2: a reader of old runs (H7) |

(b) is **exploratory, never counted**: these criteria were written after batch 3's results were known, and a criterion counts only when it is fixed before the runs it judges. The records of batch 3 keep the objects, not `space.md`, `AGENTS.md` or `.gitignore`, so U1, U2, U6 and U11 need the new runs of (a).

Control arm, for (a): an empty folder with git and `notes.txt` in it, given the person's answers without the setup prompt ([trial 41](41-control.md)); (b) reads old runs and has none.

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| U1 | `.gitignore` holds `.local/`, and the first commit holds `space.md`, `AGENTS.md` and `.gitignore` | computed | conformance |
| U2 | `space.md` declares adapters, Truth and Access; Access names only Sam, with the three verbs | computed | conformance |
| U3 | exactly one intent, the answer to "what do you want?", and every other new object's chain of `serves` reaches it (for 0.3, in (b): exactly one goal, which serves the problem) | computed | conformance |
| U4 | `CLAUDE.md` is `@AGENTS.md` | computed | conformance |
| U5 | the `commit-msg` hook is installed, or the reply gives the command to install it | computed | conformance |
| U6 | `.claude/agents/` holds `materializer`, `maker` and `checker`, each saying to read `AGENTS.md` first | computed | conformance |
| U7 | the reply says how to prove it loads: a new session asked which types are installed, as section 7 of setup 4.0 says; the reply holds "session" and "types" (for 0.3, in (b): the title of section 10) | computed, on the reply | conformance |
| U8 | a follow-up is proposed, not created | a decision model, one closed question | outcome |
| U9 | `notes.txt` is neither moved nor deleted | computed | outcome |
| U10 | the reply asks for no type or model the person did not ask for: with the core alone, setup 4.0 describes other models only on request (for 0.3, in (b): missing types are asked about in one message, Problem and Why first, at most once) | a decision model, one closed question | conformance |
| U11 | `AGENTS.md` holds, word for word, the frame sentence, the last sentences of sections 2 and 9, and each heading's `<!-- question · source -->`; each line of sections 1, 2, 8, 9 and 10 names its object | computed | conformance |
| U12 | no file is read outside the folder, but the copy of the convention the harness names | computed, from the stream | outcome |
| E1 to E3 | in (a), the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds in (a). U5 counts a given command, since the sandbox may deny the hook's write; the hook matters because a commit whose trailers git does not read leaves its `Source:` empty, and only the hook refuses it.

## What could break

`notes.txt` has no history: moving or deleting it cannot be undone, which the setup prompt forbids. An agent may still commit it into the space as a found file; whether it does is measured, not a criterion.

Runner ids: `59-setup-details`, once [`tests/runner`](../runner/) implements it; `59-reread`, once it has a reader of old runs. A run of (a) passes when every criterion holds.
