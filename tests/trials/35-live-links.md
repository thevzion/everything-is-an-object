---
trial: 35
status: proposed
level: unit
wave: 1
areas: [links]
tests: []
---

# Trial 35: every link is live

## Questions

1. Does every link of what a space reads first, and every link between its objects, resolve?

## Setting

No agent. The harness checks, at the run's commit: `setup/AGENTS.template.md`, `setup/prompt.md`, `setup/install.md`, and the `AGENTS.md`, `space.md` and objects of the core space ([trial 33](33-vertical-slice.md)). The same checks run, read-only, on any space its owner points them at (`convention-trials check <dir>`).

Control arm: none, as no agent runs ([trial 41](41-control.md)).

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| K1 | every relative link of these files resolves in the tree at the commit | computed | outcome |
| K2 | every `https://` URL of these files answers 200, or redirects to a page that does, asked from the harness | computed, with the network | outcome |
| K3 | every `serves` and `draws-on` of every object of the core space resolves to an object of the space | computed | conformance |

## Expected answer

K1 and K3 hold. K2 is expected to fail for every URL of a file that exists only on an unpublished branch: the setup and the template point to `main` on GitHub, and a new file, such as `models/core/model.md` or `setup/install.md`, answers 404 there until it is published. That failure is the check doing its work.

Implemented in [`tests/runner`](../runner/) as `35-links`, run by `convention-trials check`; each run is an object, with "none" as its agent.
