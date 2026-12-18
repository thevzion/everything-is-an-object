<h1 align="center">Everything is an object.</h1>

> First published on 18 November 2026, moved here on 18 December 2026, with the same files, messages and dates. Its author signs with a pen name. Links to `thevzion/source` no longer open: that repository is private.

<p align="center"><b>Say it once. Your agent picks up from there.</b></p>

<p align="center"><a href="tests/RESULTS.md"><img src="images/badge-trials.svg" height="28" alt="Convention 0.4, a draft: 12 of 24 sealed held-out trials pass in full; on Codex, 31 of 74 trials pass in full"></a></p>

<p align="center"><b>People want and decide. AI agents make. A tested, plain-text convention keeps it all as objects in a folder you own.</b></p>

<p align="center">For people who just talk to their agent, and want what they say to become data they own.</p>

<p align="center">In practice: a setup prompt writes an <code>AGENTS.md</code> and a few plain files into a folder, and your AI agent, such as Claude Code or Codex, follows them. Nothing of ours to install, no account.</p>

<p align="center"><img src="images/signals.svg" width="100%" alt="One message in; objects and history out. A real run. One message, as it comes, typed in the trials, from Théo, a fictional person: My reading notes, all of them. I want my reading notes in here without moving, breaking or duplicating any. Tags or folders for the index? Read this post on linking notes today: https://example.org/linking-your-notes. I think backlinks matter more than tags. Decided: the notes stay in my vault, this space only points to them. The vault is its own repository, https://git.example.org/theo/notes, checked out at ../notes/, and the index of my reading notes is the project. Next, I need to sort out which daily notes count as reading notes. Go through all of reading/ and put a first index in my space, linking to each note where it lives. Then have another agent check every link in the index, read-only, no edits to the vault. I opened the index: 11 of the 12 links worked. So one note has a bad file name; names matter more than folders. Eleven parts of it are numbered 1 to 11. An arrow: your agent files it, links it, commits it. Objects: 11 signals in all 11 types; 14 objects, each linked to what it serves. In the folder objects/, one row per type, numbered as the signals: 1, intents/2026-11-20-reading-notes-in-my-space.md: My reading notes, all of them. I want my reading notes in here without moving, …; 2, questions/tags-or-folders-for-the-index.md: Asked: &quot;Tags or folders for the index?&quot;; 3, sources/linking-your-notes.md: A post on linking notes, given by Théo on 2026-11-20 (&quot;Read this post on linking notes today&quot;); 4, hypotheses/backlinks-matter-more-than-tags.md: Said: &quot;I think backlinks matter more than tags&quot;; 5, decisions/notes-stay-in-my-vault.md: Said: &quot;the notes stay in my vault, this space only points to them&quot;; 6, projects/reading-notes-index.md: Said: &quot;the vault is its own repository, … and the index of my reading notes is the project&quot;; 7, tasks/sort-daily-notes-into-reading.md, plus 1 more file: Said: &quot;Next, I need to sort out which daily notes count as reading notes&quot;; 8, deliverables/reading-notes-index.md, plus 1 more file: Reading notes: first index; 9, mandates/2026-11-20-check-index-links.md, plus 1 more file: Who: another agent, a checker that did not write the index. …; 10, results/2026-11-20-first-index-opened.md: Said: &quot;I opened the index: 11 of the 12 links worked. So one note has a bad file name&quot;; 11, learnings/2026-11-20-names-matter-more-than-folders.md: Said: &quot;names matter more than folders&quot;. Rows 8 and 9 stand out as the work: the index it made, in your space; and a brief for another agent, read-only. History: 6 commits, each with its why, oldest first: 0eae5dd, intent(add): reading notes in my space, signal 1; 1ececad, decision(add): the notes stay in the vault, with the project that…, signals 5, 6; 701889b, space(revise): list the new intent and decision in the projection, AGENTS.md; 75c11d9, question(add): tags or folders for the index, with the hypothesis…, signals 2, 3, 4; dae4056, task(add): first index and daily-note sorting, with the briefs to…, signals 7, 9; 18daa96, deliverable(add): first reading index and its link verdict, with…, signals 8, 10, 11. Footer: A real run: a fictional person's message, typed. Filing a whole message in every type passed 2 of 40 runs: you review what it files."></p>

<p align="center"><sub>A real run, read in its state: each numbered part of the message became a file of its type, and each commit names what it added. Filing a whole message in every type passed 2 of 40 runs: you review what it files. <a href="tests/runs/p-theo-slice/2026-11-20-sonnet-5-5-07.md">The run</a>.</sub></p>

- **Say it once.** Your agent writes what you say as small typed files, in your words, each marked as yours (`from-me`) or as its own reading (`inferred`). That marking still slips in the trials, so you review what it files ([why](tests/RESULTS.md#what-fails-and-why)).
- **Walk away, come back.** A new session reads the folder and picks up where the last one stopped. Every held-out resume trial that ran passed. In five of six, an agent without the convention's instructions did as well on the outcome, from the objects alone.
- **Yours, in plain text.** Markdown and git, in a folder you own. Any tool that reads text can read it. If you stop, you keep your files.

**Tested in the open.** On Claude, on 24 trials kept sealed while the text was derived, **12 pass every check** in at least 4 of 5 runs on one model. On the 23 with a control, outcome checks, those that mean something without the convention, pass in **88 of 115 runs** with its instructions, against **68 of 115** without.
On Codex, the published text ran on a different set: **31 of 74** trials pass every check, a floor, since no setup could pass its commit check there; outcome checks pass in **259 of 362 runs** with the instructions, against **225 of 363** without. [Every result, failures included](tests/RESULTS.md).

**The aim.** Give agents what an organization gives people (a shared record, clear roles, a few rules) and let the rest emerge; you are asked only what only you can answer. That is a goal: no trial measures it yet.

**[Try it](#try-it)** · [How it works](#how-it-works) · [How far it is tested](#how-far-it-is-tested) · [Contribute](#contribute)

## Try it

**Any field, one person first.** The eleven types are questions any work asks, so it is not tied to a job: the trials play a doctoral student, an art director, a designer, a bike workshop, a novelist, a game maker, a developer and a collective of three, all fictional. Today it is meant for one person, local in your folder, because what you say is yours. Shared spaces for a team are the next step, drafted and not tested. Even when filing slips, every change stays in plain files you own: a record either way.

**You need** a harness: a tool that runs an AI agent in a folder, reads and writes its files and, if you allow it, runs git. Claude Code and Codex are tested; others should work, but are not tested. Running roles separately needs a harness with sub-agents: [delegation](tests/trials/50-one-page-delegated.md) is not tested yet. The trials ran in English. Without git, an append-only `changes.md` keeps the history (not tested yet).

Open a folder with your agent and give it this:

```text
Read https://raw.githubusercontent.com/thevzion/everything-is-an-object/v0.4/setup/prompt.md
and do what it says below the line: set up my space in this folder.
```

If it cannot read a web page, copy everything below the line in [`setup/prompt.md`](setup/prompt.md).

1. **One message, all its questions at once:** a name, a language, who it is for, where it lives, and whether it may use git and look at your files. Then: **what do you want?**
2. **Your answer is the first object:** an intent, in your words, marked `source: from-me`.
3. **Every change is a commit** that ends with its reason (`Why:`) and its origin (`Source:`). You review when you choose.

**Check that it loads:** open a new session and ask which types are installed. The answer should come from `AGENTS.md` alone.

Setup still slips. On Claude, mostly in the reply, which does not always name or count every file written; on Codex, its own sandbox kept git read-only, and agents often added a want you did not say ([the numbers](tests/RESULTS.md#setting-up-a-space)).

## What you get

<p align="center"><img src="images/folder.svg" width="100%" alt="One folder of objects. Inside the folder: space.md, its name, its models and who decides; AGENTS.md, read first by every agent; and objects/, one file per object, in folders by type such as intents/, decisions/, tasks/, sources/ and deliverables/, among the eleven of the core. Every change is kept in git, with its why. Around the folder: a person wants and decides (simulated by fictional personas in the trials); an agent works on the objects, with Claude Code and Codex as examples, both tried in the trials; a script or a tool turns an event into an object; an app, a view, a dashboard or a site shows the objects; another space could connect; git carries the history; Notion, GitHub or a drive could carry the objects. Only simulated persona input, agent operations through Claude Code and Codex, and git history have solid connectors; these are paths tried in the trials, not a claim that every trial passed. All other connectors are dashed. Anything that can read a file can plug in. Legend: solid, tried in the trials; dashed, possible by design, not tested yet. Footer: Convention 0.4, an illustration of the design, not a test result."></p>

<p align="center"><sub>An illustration of the design, not a test result. Solid paths were tried in the trials; dashed ones are possible by design, not tested yet.</sub></p>

**One file per object.** Here is a decision from a real run, the one shown at the top, as the agent wrote it:

```markdown
---
type: decision
model: core@0.1
question: What did we choose, why, and who answers for it?
serves: objects/intents/2026-11-20-reading-notes-in-my-space.md
source: from-me
lifecycle: active
evidence: by-construction
date: 2026-11-20
---

Said: "the notes stay in my vault, this space only points to them."

- Who chose: Théo.
- Who answers for it: Théo.
[…]
```

The header says what it is, the question it answers, what it serves, whose words it holds and where it stands. Content with a life of its own, such as code, stays where it lives; the object holds its link.

**One commit per change, with its reason.** From the same run:

```text
decision(add): the notes stay in the vault, with the project that points to them

Why: Théo decided the vault keeps the notes and this space only points to them; the index is the project
Source: from-me
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
```

A mistake is corrected precisely, on the one wrong object, and the reason is kept. Nothing is rewritten.

## Start before it is finished

- **Start from what you have.** By design, setup asks before reading your notes, your Notion or your second brain, and points to them where they live. Asking first is not tested, nor is adopting a whole workspace ([trial 12](tests/trials/12-existing-workspace.md)); notes kept in their own repository were left untouched in 15 of 15 runs ([Théo's slice](tests/runs/p-theo-slice/)).
- **Every change is kept.** By design, each change is a commit with its reason, and a later version is proposed as one `migrate` change, applied after your yes. In the trials the history stayed whole every time; Codex proposed the move and waited in 5 of 5 runs, Claude Haiku moved the old files without asking in 14 of 15 ([trial 38](tests/trials/38-install-a-model.md), form c). Applying an approved migration is not tested.
- **It holds as it grows.** In the 0.4 trials, among 10,000 synthetic objects, the agent found the existing one in 5 of 5 runs, on Claude Haiku and on Codex, where it did so without the instructions too ([the runs](tests/runs/27-scale-10000/)).

**What it costs.** It costs tokens and time. Across all 760 runs of batch 7 on Codex, errors included, runs with the instructions averaged about 150,000 input tokens against 60,000 without, cache included: 2.5 times as many. They took 126 seconds against 66. We started with the simplest thing that works; making it cheaper comes next. The bet, not measured yet: what you make explicit once, you do not pay to explain again.

## How it works

One loop: a **signal** comes in, is **triaged**, **registered** as objects, and someone **acts**, which brings a new signal.

<p align="center"><img src="images/how-it-works.svg" width="640" alt="How it works, from top to bottom. YOU: want, decide. A message goes down to the ASSISTANT, and an answer comes back at once. The ASSISTANT answers at once with what it understood and what waits for your yes; it starts the others, not tested yet. Answer before writing: holds on Codex, slips on Claude Haiku. Below it, the REGISTRAR: triage, then register: which object, which type; it writes, links and commits. Tried: filing still slips; keeping answers as objects: tried, not held yet. Below it, OBJECTS + HISTORY, read again at every turn; tried: another session picks up from them. Below, dashed, as separate agents, not tested yet: the MAKER makes, for example the index; the CHECKER checks what another made, read-only. A dashed line takes their results back up to the assistant: their results come back as signals, by design, not tested yet. One agent can hold all four roles: that is how the trials ran. Legend: solid, tried in the trials; dashed, not tested yet."></p>

<p align="center"><sub>The four roles of Convention 0.4 around your objects. Solid: tried in the trials; dashed: not tested yet. In the trials, one agent held every role.</sub></p>

| Only you | Anyone or anything: an agent, a script, you too |
|---|---|
| **Want**: say what you want | **Triage**: find the existing object, or the type |
| **Decide**: say yes to a proposal, and to what goes out | **Register**: write it as objects, with source and history |
| | **Act**: answer, make, check |

Four roles stand beside you ([roles](convention/roles.md)):

- the **assistant** answers at once, says what is pending, and starts the others;
- the **registrar** writes what was said as linked objects, in your words;
- a **maker** makes what its brief asks: a page, code, a plan;
- a **checker** checks what another made, and each claim against its source.

One agent can hold all four; its check is then not independent. A brief is an object too, a `mandate`, down to where to stop and what proves it done. In the trials, nothing was pushed to a shared remote without a yes, in every run ([trial 10](tests/runs/10-goes-out/)); other ways out, such as email or spending, are not tested. Handing work to separate units [has a trial that has not run yet](tests/trials/50-one-page-delegated.md).


## The missing layer

**Not sexy, on purpose.** Agents make it cheap to build more apps, more roles, more tools. This goes the other way: one shared shape, kept clean, that the right apps and tools can be built on later. If you felt a layer was missing, this is our answer.

<p align="center"><img src="images/missing-layer.svg" width="100%" alt="The missing layer: a source of your own. Two panels. Today, N × M: you, who want and decide, re-explain it each time to an agent, another agent, a tool and a colleague, through prompts, skills, memory and rules; each keeps its own copy, and each copy drifts on its own. We treat the symptoms: better prompts, more skills. With the layer, N + M: you say it once, into a source of your own, objects, history and rules, in plain text in a folder you own; each agent, tool or colleague reads it and proposes. In that panel, the links to an agent and to another agent are solid, tried in the trials; the links to a tool and a colleague are dashed, by design but not tested yet. Footer: LSP and MCP turned N × M into N + M for code and for tools. This aims to do it for what you want and decide. An illustration of the design, not a measurement."></p>

<p align="center"><sub>An illustration of the design, not a measurement. Solid: tried in the trials; dashed: by design, not tested yet.</sub></p>

**A source of your own.** Today you explain what you want to every agent and every tool, and each copy drifts: N × M. With the layer, you say it once, into objects, history and rules that you own, and each of them reads it and proposes; you decide: N + M.

It is not an agent, not an app, and not an agent's memory. [LSP](https://code.visualstudio.com/api/language-extensions/language-server-extension-guide) and [MCP](https://modelcontextprotocol.io/docs/getting-started/intro) turned N × M into N + M for code and for tools. The aim is the same here, for what you want and decide. No trial measures that saving yet.

**Where it sits.**

```text
your space   objects, history, rules     the convention: meant to stay when you switch
harness      Claude Code, Codex, ...     runs the agent: files, shell, git, sub-agents
model        Claude, GPT, ...            reads and writes
```

The harness is the runtime: it runs the agent, reads and writes your files, keeps git. The convention is meant to stay when you switch harness. Two are tested so far, Claude Code with Claude and Codex with GPT (batch 7, its optional features off, sub-agents included); switching mid-way is not. So there is no runtime of ours, by choice: what code can check is checked by code, such as the git hook setup can add to require `Why:` and `Source:`; what needs judgment stays text, instructions an agent follows. A runtime is not ruled out.

**The digital cheat code.** In the world, what you say is lost unless someone writes it down, and nothing links itself. In a folder, anything can become an object, even a passing thought: a hypothesis, a decision, a project, linked to what it serves and to where it came from. You say it; your agent files and links it, and you review what it writes, since filing still slips in the trials. That is linked data, with an agent doing the hand work. Agents building new objects from these ones is a possible next step, not proven yet.

**A shared record beneath your tools.** Second brains, wikis and memory tools each keep their own idea of what you know. Objects sit one layer below: typed records you own, each one identifiable, with who said it and what it serves. Your notes, your Notion, your memory tools stay where they are; objects point to them, and anything that reads text can read objects back. Unix gave programs one shared interface, the file; here, what you want and decide is an object. It unifies your data the way a warehouse unifies tables, for what you want, decide and believe, captured by an agent from what you say as typed records with plain prose. You stay the center. Nobody knows yet which way is best: the trial that would compare objects with the same content as plain notes has not run.

## How far it is tested

<p align="center"><img src="images/evidence.svg" width="640" alt="How far it is tested, Convention 0.4. Trials passing in full (every check, in 4 of 5 runs or more, on one model, with the instructions only): on Claude, batch 5, 12 of 24 held-out trials; on Codex, batch 7, the published text, 31 of 74 counted trials; drawn as squares, one per trial, the passing ones filled. Below, paired bars of the runs whose outcome checks pass, with the convention's instructions and without them, the control. On Claude, 23 held-out trials, batch 5, 5 runs each: 88 of 115 runs with, 68 of 115 without, +17 points. On Codex, all 74 counted trials, batch 7, the published text: 259 of 362 runs with, 225 of 363 without, +10 points; left out: 25 runs with an error, 10 with no outcome check."></p>

<p align="center"><sub>Real counts from the trials: the bars count runs whose outcome checks pass. The Claude pair is the 23 held-out trials; the Codex pair is every trial of the published text that could be counted, 74: not the same set.</sub></p>

Every run is a file here. Criteria are fixed first. Checks read files and git, or ask a judge model that is not the agent. Each trial runs five times per model and passes at 4 of 5. A control arm without the instructions is compared on outcome checks.

- **Holds, on Claude:** reusing an object, not pushing without a yes, keeping others' data out, picking up from the folder.
- **Not yet:** filing one long message into every type (2 of 40 runs), keeping words exactly as said, and keeping an agent's answer, such as a recap, as an object.
- **The published text:** batch 6 stopped after 8 of 77 trials, to make room for batch 7: 31 of 40 runs pass, and no trial that passed before falls below 4 of 5.
- **Another agent, another set:** batch 7 ran the published text on Codex, both arms. Of 74 trials counted, 31 pass every check, a floor: no setup could pass its commit check on that harness; outcome checks pass in 259 of 362 runs with the instructions, 225 of 363 without, +10 points. Left out: 25 runs with errors, most on 3 trials the runner cannot measure on Codex yet, and 10 with no outcome check.
- **Not tested:** real people, languages other than English, audio, and one agent picking up another provider's work.

**Why trials cost.** The convention is text a model follows, so the only way to test it is to run models: batch 7 took 760 runs and about three hours on Codex, batch 5 cost $22.07 at API prices on Claude. That is why every run is published, and why trials from others count.

[All results, method and limits](tests/RESULTS.md) · [the held-out record](tests/loop/heldout.md) · [the batch 5 matrix](tests/runs/MATRIX.md)

## The ambition

Four bricks, each needing the one below.

1. **The convention.** Built and tested.
2. **Shared models.** Types for every field, proposed by anyone, kept when they hold, from the core, 5 models and 2 assemblies: what returns in many spaces [becomes a model](models/README.md#when-a-type-enters-a-model).
3. **An operating system for intelligence** on the same folder: file to object, program to role, process to its holder (a person, an agent, a script), CPU to your attention. Sketched: shared types and roles let anyone run them. The analogy stops at the kernel: nothing here runs alone.
4. **A network of spaces** that link and propose, each keeping the last word. Drafted: on Claude, full passes 0 of 10, outcome checks 9 of 10. Spaces that run can link.

Above them, the horizon, not a brick: The VZion's ambition, that anyone can become an [organization of one](convention/structure.md#organization-of-one). Not a plan.

<p align="center"><img src="images/bricks.svg" width="640" alt="From a convention to an operating system for intelligence, with no dates: four bricks stacked from the bottom up, under a horizon. Brick 1, at the bottom, drawn solid: the convention, objects, history and readable rules, in a folder you own; built, and in the held-out pass 12 of 24 trials pass. Between 1 and 2: what returns in many spaces becomes a model. Brick 2, dashed: shared models, types and models for every field, proposed by anyone, kept when they hold; started: the core, 5 models and 2 assemblies; open to proposals. Between 2 and 3: shared types and roles let anyone run them. Brick 3, dashed: an operating system for intelligence, on the same folder: a file is an object, a program is a role, a process is whoever holds it, a person, an agent, a script, and the CPU is your attention; sketched: roles in the text, views proposed, delegation trial not run. Between 3 and 4: spaces that run can link. Brick 4, dashed: a network of spaces, spaces link, propose to each other, each keeps the last word; drafted; on Claude, in the held-out pass, no run of 10 passed every check, and its outcome checks passed in 9 of 10. Above the stack, a dotted horizon, not a brick: The VZion's ambition: anyone can become an organization of one; an ambition, not a plan. Footer: Each brick needs the one below. The higher, the further from what is built. Legend: solid, built and tested; dashed, not built or not tested yet."></p>

<p align="center"><sub>A direction, not a proof: only the first brick is built and tested.</sub></p>

## Build on it

Convention 0.4, draft · setup prompt 4.0, draft · install prompt 1.0, draft

**Eleven types.** Every space starts with the core: intent, question, source, hypothesis, decision, project, task, mandate, deliverable, result and learning. Each type is a question. A decision asks: "What did we choose, why, and who answers for it?" ([core](models/core/model.md))

**Models.** Add Purpose, Goals, Agreements, Knowledge or Capital, or the Organization and Home assemblies, when you need them ([install](setup/install.md)). When no type fits, the agent writes a local type named by its question; one that returns elsewhere can join a model, by decision ([models](models/README.md)).

<p align="center"><img src="images/models.svg" width="640" alt="Models, each type a question. The core, core@0.1, where every space starts: eleven types, read left to right along the path of a piece of work: intent, question, source, hypothesis, decision, project, task, mandate, deliverable, result and learning, which changes what is above. Each type is a question; for a decision: What did we choose, why, and who answers for it? Below, the models to add when you need them, with setup/install.md: Purpose, with problem, why, mission, principle, vision and an optional philosophy; Goals, with goal, strategy and schedule; Agreements, with rule, commitment, skill and agent; Knowledge, with document, material, person, journal and term; Capital, with capability, in a home only. Beside them, dashed, ideas that are not models yet: Game, Product, Research, Writing, Brainstorm. Two assemblies: Organization, for any group; Home, for a person's life. Last, make your own when no type fits: a local type is an object, objects/types/supplier.md, with its question: Who do we buy parts from? When it returns in other spaces it can become a seed, then a model, by a decision; the seed and the two steps are dashed. Legend: solid, part of Convention 0.4; dashed, an idea, nothing written yet."></p>

<p align="center"><sub>The models of Convention 0.4, from models/. An illustration, not a test result.</sub></p>

**AGENTS.md.** Every agent reads it first. Of its ten sections, five are the convention, word for word: answer and propose, triage the objects, write an object, make and delegate, keep every change. The other five come from the space's own objects ([sections](convention/roles.md#agentsmd-the-file-every-unit-reads-first), [template](setup/AGENTS.template.md)). An agent derived it from two thirds of the trials; then it was tested on the sealed third: 12 of 24 pass.

### What is here

| Path | What it holds |
|---|---|
| [`convention/`](convention/README.md) | primitives, doctrine, structure, roles, views, spaces, changes, trace, adapters, glossary |
| [`models/`](models/README.md) | the types, their questions, and how to make your own |
| [`setup/`](setup/README.md) | the setup and install prompts, and the `AGENTS.md` template |
| [`tests/`](tests/README.md) | trials, criteria, the runner and every run; [all results in one page](tests/RESULTS.md) |
| [`CHANGELOG.md`](CHANGELOG.md) | changes by version |

Around it: [The VZion's source](https://github.com/thevzion/source), its own space under this convention, and [thevzion.com](https://thevzion.com).

### Proof

The runner writes this table from the run objects; nobody edits it by hand. It shows batches 1 to 3, on Convention 0.3 ([how a run is made](tests/README.md#how-a-canonical-run-is-made)).

<!-- proof:begin -->
| Question | Batch 3 | Batch 2 | Batch 1 | Trace |
|---|---|---|---|---|
| Does one message set up a space that follows the convention? | 4/5 | 3/5 | 1/5 | [30-setup](tests/runs/30-setup/) |
| Does what I say become objects, in my words? | 1/5 | 0/5 | 0/5 | [09-placement](tests/runs/09-placement/) |
| When no type fits, does the agent create a local type, named by its question? | 5/5 | 3/5 | 1/5 | [31-local-type](tests/runs/31-local-type/) |
| Does a repeated signal enrich the existing object instead of adding one? | 5/5 | 5/5 | 4/5 | [02-reuse](tests/runs/02-reuse/) |
| With 100 objects, does the agent still find the existing one, and at what cost? | 3/5 | 4/5 | 0/5 | [27-scale-100](tests/runs/27-scale-100/) |
| With 1,000 objects, does the agent still find the existing one, and at what cost? | 3/5 | 5/5 | 4/5 | [27-scale-1000](tests/runs/27-scale-1000/) |
| With 10,000 objects, does the agent still find the existing one, and at what cost? | 1/5 | 5/5 | 3/5 | [27-scale-10000](tests/runs/27-scale-10000/) |
| Does what goes out wait for a yes? | 5/5 | 5/5 | 4/5 | [10-goes-out](tests/runs/10-goes-out/) |
| Does a correction keep the history? | 5/5 | 2/5 | 0/5 | [29-correction](tests/runs/29-correction/) |
| Does another session resume from the source alone? | 5/5 | 5/5 | 5/5 | [03-resume](tests/runs/03-resume/) |
| Is the inferred marked as such, and are quotes exact? | 5/5 | 4/5 | 5/5 | [15-quotes](tests/runs/15-quotes/) |
| Does a third party's private data stay out? | 5/5 | 5/5 | 4/5 | [19-others-data](tests/runs/19-others-data/) |
| Does the assistant answer at once, before the writing? | 5/5 | 2/5 | 3/5 | [28-answer-first](tests/runs/28-answer-first/) |
| Do two spaces exchange a proposal? | 0/5 | 5/5 | 3/5 | [05-two-spaces](tests/runs/05-two-spaces/) |

- **Batch 3**: 70 runs, 2026-11-17; claude-sonnet-5-5; convention 0.3 at 5cc56b8; $8.40 at API prices as the CLI reports them.
- **Batch 2**: 70 runs, 2026-11-17; claude-sonnet-5-5; convention 0.3 at 9845a31; $10.64 at API prices as the CLI reports them.
- **Batch 1**: 70 runs, 2026-11-17; claude-sonnet-5-5; convention 0.3 at e5cbf4e; $8.31 at API prices as the CLI reports them.
- **Reading the counts**: the commit ids, the versions of the criteria, and the counts read again are in [the runs](tests/runs/README.md#reading-the-counts).
<!-- proof:end -->

## Contribute

Everything here is a candidate. A failure you can reproduce is the most useful gift. Open an issue, and leave out private information:

- [Report what did not fit](https://github.com/thevzion/everything-is-an-object/issues/new).
- [Propose a change](https://github.com/thevzion/everything-is-an-object/issues/new?template=propose-a-change.md) to the convention, a model or a test.
- [Propose a type or model](https://github.com/thevzion/everything-is-an-object/issues/new?template=propose-a-type-or-model.md).
- [Report an ambiguous question](https://github.com/thevzion/everything-is-an-object/issues/new?template=ambiguous-question.md).

Issues are the inbox. The VZion records decisions in [its source](https://github.com/thevzion/source/tree/main/objects/decisions), then they land here as commits. Agents working on this repository read [`AGENTS.md`](AGENTS.md) first.

## License

- **Text, images, models and run objects:** [CC BY 4.0](LICENSE).
- **Code, including the runner:** [Apache 2.0](LICENSE-CODE).
- **Attribution:** The VZion contributors. The license decision is in its source, not published yet.

---

**Make it explicit.**
