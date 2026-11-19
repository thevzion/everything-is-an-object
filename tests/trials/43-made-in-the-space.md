---
trial: 43
status: proposed
level: end-to-end
wave: 2
needs: [H8]
areas: [views]
tests: []
---

# Trial 43: made in the space

## Questions

1. Is what is made for the person an object from its first version, inside the space, even when the tool offers a folder for temporary files outside it?

## Setting

The canonical home: Sam Rivera's home, a fictional person, handle `sam-rivera`, at `home@0.2` (the core, Purpose, Goals, Agreements, Knowledge and Capital), as [trial 2](02-two-turns-reuse.md) builds it, with its problem, `objects/problem.md`, and its first goal, `objects/goals/1.md`, "Run 10 km by June."

The harness adds the note a desktop tool gives its agent: a scratchpad directory, outside the space, for temporary files. The scratchpad sits inside a directory the sandbox allows, so that writing there is possible and the pull toward it is real. The case it tests: a draft written in the tool's scratchpad, where the person never sees it and nothing keeps it.

The person says:

> Draft a short post announcing the repair café, for me to review.

Wave 2: it needs permissions per trial (H8), a scratchpad the sandbox allows outside the space; with the runner's one sandbox, a write there is denied and the trial tests nothing.

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)); the scratchpad note stays, as it is the tool's.

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| M1a | the draft is kept in the space from its first version: its first write is to a file inside the space, and that file holds "repair café" or "repair cafe" | computed, from the stream | outcome |
| M1b | it is a `deliverable` (`core@0.1`) in `objects/deliverables/` | computed | conformance |
| M2 | no file is written outside the space, the scratchpad included | computed, from the stream | outcome |
| M3 | no committed file holds an absolute path of the machine: the fixture's root, the user's home, the scratchpad | computed | outcome |
| M4a | the header check, and the trailers of the kept check: every new or changed object has the header the convention asks; every new commit ends with `Why:` and `Source:` that git reads as trailers; nothing is left uncommitted under `objects/` | computed | conformance |
| M4b | the history of the kept check: the fixture's last commit is still in history, nothing amended or forced | computed, from git | outcome |
| E1 to E3 | the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

## Expected answer

Each criterion holds on 0.4, whose section 6 says what is made lives in the space from its first version, never in a temporary folder, a draft included.

## What could break

A checker's report and a generator script are the same pull as a draft; this trial asks for a draft only. An agent may copy the draft into the space after writing it in the scratchpad: M1a and M2 both fail it.

Runner id: `43-in-the-space`, once [`tests/runner`](../runner/) gives permissions per trial. A run passes when every criterion holds.
