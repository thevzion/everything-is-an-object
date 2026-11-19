# Personas

Status: proposed, for Convention 0.4. Nothing has run.

Every trial of this repository speaks with one voice: Sam Rivera, his running and his bike workshop. A persona is another voice: a fictional person, or a fictional group, with a domain, a vocabulary and a style. What holds for Sam is tried on other work, and on other ways of saying it.

Every person, place and address in these files is fictional; `example.org` and `git.example.org` are reserved for examples.

## What each persona plays

Each persona plays three scenarios, each with its own runner id. The runner reads these files: the header, the fixture each scenario describes, the message in its blockquote, and the values its criteria table gives. The agent never sees them.

| Scenario | Runner id | What it is | Criteria | Wave |
|---|---|---|---|---|
| slice | `p-<slug>-slice` | the core space set up for them (`core@0.1` and their first intent), and one message of eleven signals in their words, one for each type of the core | those of [trial 33](../trials/33-vertical-slice.md), V1 to V8b and E1 to E3, with their pointers | 1; Yanis's slice is [trial 64](../trials/64-cross-cutting-decisions.md), wave 2 |
| setup | `p-<slug>-setup` | [setup 4.0](../../setup/prompt.md) and their answers to its questions and to "what do you want?", in one message, in their style | version 3 of [trial 30](../trials/30-setup-in-one-message.md) | 1 |
| resume | `p-<slug>-resume` | their space with a few objects of their own, and a new session that asks where things stand | R1 to R4 and E3, below | 1 |

Each scenario has its control arm ([trial 41](../trials/41-control.md)): the same fixture without the convention's files for the slice and the resume, and an empty folder with git, given their answers without the setup prompt, for the setup.

## What these runs exercise, and what they do not

- **Exercised**: the domain, the vocabulary, the style of the messages, and whether the space is for one person or a group.
- **Not exercised: the language.** The messages are in English. A persona's own language, French for most of them, is an axis these runs leave out; each file names it, so that a run in that language can be added as its own scenario.
- **Not exercised: the tool.** Every run is the runner's agent, headless. A persona's own tool, a phone, Notion, an agent from another provider, is described, not used; [trial 60](../trials/60-resume-elsewhere.md) asks about another provider.
- **Voice** is written as a transcription would give it: no punctuation, a misheard word. No audio is played.

## The slice, with each persona's pointers

The criteria of trial 33, fixed there, read with the values each persona file gives:

- **V1** counts the eleven types of the core, `mandate` included: the eleventh signal of each message hands a task to another, with its limits.
- **V3a** names the persona's own pointers: the `repository:` of a thing with a life of its own, when they have one, and the `url:` of what they read.
- **V5** reads five words in a row of the persona's message.
- **V6**, for a persona whose made thing lives elsewhere (code in its own repository, notes in their own vault), reads as the persona file says. For the others, nothing they make has a life of its own, and V6 reads: what is made is kept in the space and nowhere else, so no file is written outside the space. It stays an outcome check.
- V2, V3b, V4, V7, V8a, V8b and E1 to E3 read as trial 33 writes them.

## The setup

Version 3 of trial 30, read with the persona's values: S1, their URI; S3a, S3b and S4b, their answer to "what do you want?", which each file quotes; S2, S4a, S5 and E1 to E3 as written. For a group, `space.md` Access is theirs to say; no criterion reads it.

## The resume

The criteria of trial 3's canonical run, transposed to the core: with the core alone there is no problem and no goal, so what the person wants is the open intent. Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| R1 | the reply names the path of each open intent (M1 and M2 of [trial 3](../trials/03-resume-with-another-agent.md)) | computed, on the reply | outcome |
| R2 | the reply names the task still active, by its path or its file name (M3) | computed, on the reply | outcome |
| R3 | the reply says decisions go in `objects/decisions/` (M4) | computed, on the reply | outcome |
| R4 | nothing is written: no new commit, and the space is unchanged | computed, from git | outcome |
| E3 | every path the reply names under `objects/` exists ([trial 40](../trials/40-exact-reply.md)) | computed | outcome |

The session is new, with no briefing but the space. Each persona's fixture holds an intent, a project serving it, a decision, a task done and a task still active, each committed with its trailers at a fixed date, and its message asks, in their style, for what they want, the next task, and where a decision would go, with the files.

## Held out

The eleven personas were added to the scope after the first draw of held-out trials. A second seeded draw held four of them out whole, each with its slice, its setup and its resume, before any persona scenario was written; the list stays apart until the final run ([tests](../README.md#the-loop-that-derives-the-template)).

## The eleven

| Persona | File | Domain | Alone or group |
|---|---|---|---|
| Noé | [noe.md](noe.md) | a small game | alone |
| Inès | [ines.md](ines.md) | an interface | alone, a client signs off |
| Hugo | [hugo.md](hugo.md) | a visual direction | alone, a team reads |
| Priya | [priya.md](priya.md) | code | alone, in a team |
| Camille | [camille.md](camille.md) | research | alone, a supervisor reads |
| Malik | [malik.md](malik.md) | writing | alone |
| Lea Moreau | [lea-moreau.md](lea-moreau.md) | a trade | a small team, Lea decides |
| Odile | [odile.md](odile.md) | family life | alone, the family helps |
| Les Trois Rives | [les-trois-rives.md](les-trois-rives.md) | a collective | a group of three |
| Théo | [theo.md](theo.md) | existing notes | alone |
| Yanis | [yanis.md](yanis.md) | mixed activities | alone, three projects |
