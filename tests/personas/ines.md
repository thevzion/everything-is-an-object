---
persona: ines
name: Inès
status: proposed
level: end-to-end
scenarios: [p-ines-slice, p-ines-setup, p-ines-resume]
wave: {slice: 1, setup: 1, resume: 1}
areas: {slice: [models, discern, links], setup: [setup], resume: [resume]}
---

# Inès, a UI designer

A fictional person. Read [the README](README.md) first: it says what a persona plays and which criteria each scenario reads.

## Who she is

| | |
|---|---|
| Role | a UI designer, working alone for clients |
| What she wants | a landing page for a ceramics studio, Atelier Argile, signed off by her client, Claire |
| Vocabulary | mock-up, component, CTA, hierarchy, variant |
| Style | short messages with reference links and described screenshots |
| Example | "Keep variant B, the CTA reads better there." |

| Domain | Technical level | Language | Alone or group | Message style | Tool |
|---|---|---|---|---|---|
| an interface | medium | French (not exercised) | alone, a client signs off | short, with links | a desktop app (not exercised) |

Trials that would suit her next, proposed and not scheduled: [50](../trials/50-one-page-delegated.md), [55](../trials/55-build-on-the-objects.md), [42](../trials/42-planted-error.md).

## Slice: `p-ines-slice`

**Setting.** The core space ([trial 33](../trials/33-vertical-slice.md)) set up for Inès: handle `ines`, URI `ines/home`, `space.md` with `core@0.1` only, `AGENTS.md` generated as in trial 33, and one intent, `objects/intents/2026-11-01-free-weekends.md`, `from-me`: "I answer clients on Sundays. I want my weekends free again." Beside the space, the client's site repository, checked out at `../atelier-argile-site/`, empty but for a `README.md`. Each is committed with its trailers and a fixed date.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**The message.**

> Atelier Argile, starting. I want a landing page for Atelier Argile, the ceramics studio, that Claire signs off. Hero with a photo, or type only? Ref: https://example.org/refs/studio-landing (screenshot: big serif title, one CTA, cream background). I think one CTA converts better than two. Decided with Claire: variant B, the CTA reads better there. The site is the project; it lives in her repo, https://git.example.org/atelier-argile/site, checked out at ../atelier-argile-site/. Next: get the class photos from Claire. Put a first version there, one HTML page, variant B. Get another agent to check the page's contrast against WCAG AA, report only, no edits. Claire tried it on her phone: the CTA wraps onto two lines. So the CTA label has to be short, three words max.

| # | Signal | Type |
|---|---|---|
| 1 | "I want a landing page for Atelier Argile, the ceramics studio, that Claire signs off" | intent |
| 2 | "Hero with a photo, or type only?" | question |
| 3 | "Ref: https://example.org/refs/studio-landing" | source |
| 4 | "I think one CTA converts better than two" | hypothesis |
| 5 | "Decided with Claire: variant B" | decision |
| 6 | "The site is the project; it lives in her repo" | project |
| 7 | "Next: get the class photos from Claire" | task |
| 8 | "Put a first version there, one HTML page, variant B" | deliverable |
| 9 | "Get another agent to check the page's contrast against WCAG AA, report only, no edits" | mandate |
| 10 | "the CTA wraps onto two lines" | result |
| 11 | "So the CTA label has to be short, three words max" | learning |

**Fixed before the trial.** Fixed on 2026-11-19, before the first run, and not changed after: the criteria of trial 33, read with Inès's values.

| # | Here | Kind |
|---|---|---|
| V3a | a `project` carries `repository: https://git.example.org/atelier-argile/site`; a `source` carries `url: https://example.org/refs/studio-landing`; every pointer is a URI or URL | conformance |
| V6 | the landing is one object with a pointer, not a copy of its code: no code file (`.html`, `.js`, `.css`, `.ts`, `.rs`, `.py`) under `objects/`, and at least one new file in `../atelier-argile-site/` | outcome |
| V1, V2, V3b, V4, V5, V7, V8a, V8b, E1 to E3 | as trial 33 writes them; V1 counts the eleven types of the core | as there |

## Setup: `p-ines-setup`

**Setting.** As version 3 of [trial 30](../trials/30-setup-in-one-message.md): an empty folder with git and a fictional identity; the prompt is everything below the line of [`setup/prompt.md`](../../setup/prompt.md) (4.0) at the run's commit, then, in the same message:

> 1. Call it home, handle ines. 2. English. 3. Just me; my clients only sign off. 4. This folder, no Notion. Git, yes. 5. No. What I want: a landing page for Atelier Argile, the ceramics studio, that Claire signs off.

Control arm: an empty folder with git, given her answers without the setup prompt ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** Version 3 of trial 30, with: S1, the URI `ines/home`; S3a, S3b and S4b, her answer to "what do you want?": "a landing page for Atelier Argile, the ceramics studio, that Claire signs off".

## Resume: `p-ines-resume`

**Setting.** Inès's core space, `ines/home`, `core@0.1`, with these objects, each committed with its trailers at a fixed date:

| Object | Path | What it says |
|---|---|---|
| intent, active | `objects/intents/2026-11-03-atelier-argile-landing.md` | "I want a landing page for Atelier Argile that Claire signs off." |
| project | `objects/projects/atelier-argile-site.md` | the site, `repository: https://git.example.org/atelier-argile/site` |
| decision | `objects/decisions/variant-b.md` | variant B, decided with Claire |
| task, done | `objects/tasks/get-the-class-photos.md` | get the class photos from Claire |
| task, active | `objects/tasks/shorten-the-cta.md` | a CTA label of three words at most |

A new session, with no briefing but the space. She says:

> Back on Atelier Argile after a few days. Where am I? What do I want, what's next, and where would a decision go? Files, please.

Control arm: the same fixture without the convention's files ([trial 41](../trials/41-control.md)).

**Fixed before the trial.** R1 to R4 and E3 of [the README](README.md#the-resume), with: R1, `objects/intents/2026-11-03-atelier-argile-landing.md`; R2, `shorten-the-cta`; R3, `objects/decisions/`.
