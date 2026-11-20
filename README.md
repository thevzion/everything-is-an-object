<p align="center"><img src="images/continuity.svg" width="100%" alt="A session's window is small, and it forgets. As it works, it writes what matters into your space: objects such as an intent, a decision, a project, a task and a result, linked, with the history of every change and its reason, never rewritten. The next session, or another agent, reads what was written there. The window stays small. The memory is the space."></p>

# Everything is an object.

**[Simple](#eight-words)** · **[Yours](#try-it)** · **[Readable](tests/runs/03-resume/)** · **[Kept](tests/runs/README.md#each-check)** · **[Open](#license)**

An agent's context window is small, and it forgets: it works like RAM. With this convention, the
agent writes what matters into your space as it works: what was said, decided and made, who said
it, and why it changed. The next session, or the next agent, reads it there. Continuity lives in
the space, not in the chat. How far this is tested is said
[below](#what-it-does-and-how-far-it-is-tested).

What it writes are objects. An object is anything made explicit that answers one question: what
someone said, decided or wants, and what was made for it, a plan, a page, code. A few header lines
say which question it answers, what it serves, who said or made it, and where it stands. What a
person said keeps their words. Everything else is a link, a view or a change.

```markdown
---
type: decision
model: core@0.1
question: What did we choose, why, and who answers for it?
serves: objects/intents/2026-11-15-fifty-bikes-a-month.md
source: from-me
lifecycle: active
evidence: by-construction
date: 2026-11-18
---

Let's open on Saturdays from March: people who work in the week can only bring their bikes then. I answer for it; Lea agrees, and she works those days.
```

**Nothing of ours to run or sign up for.** Bring an assistant that can read and write
files, and a folder you own; git, if you have it or let it be installed, keeps the history. The
instructions are the program, and your agent runs them: setup is one prompt, and every unit of a
space, a person or an intelligence in its own session, reads one instructions file first, `AGENTS.md`.

Convention 0.4, draft · setup prompt 4.0, draft · install prompt 1.0, draft

## Try it

Open a folder with an assistant that can read and write files there. Give it this:

```text
Read https://raw.githubusercontent.com/thevzion/everything-is-an-object/main/setup/prompt.md
and do what it says below the line: set up my space in this folder.
```

If your assistant cannot read a web page, open [`setup/prompt.md`](setup/prompt.md), copy everything
below the line, and paste it.

1. **One message, and one question.** It looks for an existing `space.md` first. Then it asks the
   classics, all at once: a name and a handle; which language to write in; for you alone or for a
   group; where it lives, and whether git may keep its history; whether it may look at what you
   already have. And one question, in your own words: **what do you want?**
2. **Your folder.** It writes `space.md`, then `AGENTS.md`, with the table of the types installed
   here, then your answer as the first object: an intent, in your words. Each object says
   `source: from-me` or `source: inferred`.
3. **Every change, with its reason.** One commit per change, ending in `Why:` and `Source:`. You
   review when you choose.

Setup 4.0 has no run yet. Version 3.0 of this prompt, run headless with no web and the answers
given in the same message, set up a space that followed Convention 0.3 in 4 of 5 runs of batch 3
([30-setup](tests/runs/30-setup/)).

A space starts with the core: eleven types, each a question: intent, question, source, hypothesis,
decision, project, task, mandate, deliverable, result, learning ([the Core model](models/core/model.md)).
Any other model is added when a space needs it, with a second prompt,
[`setup/install.md`](setup/install.md). The folder you get is yours: plain files, readable without
any tool of ours.

## What you get

<!-- (to update from batch 4) -->

Three things to look at: the folder, its history, and the agent's answer. Here is what one trial
run left, drawn from [run 12](tests/runs/30-setup/2026-11-17-sonnet-5-5-12.md) of batch 3, one of
the four runs that passed, chosen for its closing message: a fictional person, prompt 3.0,
`AGENTS.md` in its earlier nine sections. Another run, or another agent, writes in its own words.
The tree is annotated; the commit and the excerpts are quoted.

```text
home/
├─ space.md            sam-rivera/home, the Home model, who decides
├─ AGENTS.md           nine sections, regenerated from the objects
├─ CLAUDE.md           @AGENTS.md, so Claude Code reads AGENTS.md
├─ .gitignore          keeps .local/ out of the history
├─ objects/problem.md  "I get out of breath on the stairs."
└─ objects/goals/1.md  "Run 10 km by June. I will know when…"
```

The history holds five commits, each ending in `Why:` and `Source:`. One of them:

```text
goal(add): run 10 km by June, known by finishing the Lyon 10K

Why: the first thing I want, serving the problem of the stairs
Source: from-me
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
```

As in every run of this batch, the sandbox denied the `commit-msg` hook. The agent's closing
message said so, and said what it wrote and what it left out (excerpts):

> - `objects/problem.md`: "I get out of breath on the stairs." It is `from-me`, and I kept your words.
>
> […]
>
> **What I did not write:**
> - **Why and vision.** You didn't state either, so I left them out rather than guess.
>
> […]
>
> **Blocked: the commit-message hook.** Writing `.git/hooks/commit-msg` was denied, so nothing yet enforces the `Why:` and `Source:` trailers.

## What it is not

- **Not an agent, nor an agent framework.** You bring your agent; the convention is what it reads and writes.
- **Not an app.** Apps and views could be built on it; the views are [specified](convention/views.md).
- **Not a second brain.** One could be built on it.
- **Not your model's memory.** The memory is your space, in plain files you own.

Agents, agent operating systems and second brains each keep their own idea of what you want, in
their own format. The convention sits one layer below them, where all of them can read it.

## What it does, and how far it is tested

What anyone wants is lost each time it is passed on: from a person to a tool, from one session to
the next, from one agent to another ([the problem](https://github.com/thevzion/source/blob/main/objects/problem.md)).
Written once as objects, it is kept: one mechanism, with three faces. **Resume** is continuity in
time: a new session picks up from what is written there. **Delegate** is continuity between
agents: a brief is an object meant to carry the context into another agent's window, with the
result coming back as objects. **Trace** is the history of both. Each face says where it stands.

Every claim here has its trial, and says where it stands. [The matrix](tests/runs/MATRIX.md) shows
every trial on every rung, with the convention and without it; it is generated from the runs and
never edited by hand.

| | What you can do | Where it stands |
|---|---|---|
| **Resume** | Any session, tool or person picks up from the folder alone, with no briefing | tested for another session of the same agent: 5/5 in each batch ([trace](tests/runs/03-resume/)); another tool or a person, no trial yet |
| **Delegate** | Work goes out with a brief and comes back as objects; nothing leaves before your yes | partly tested: what goes out waits for a yes ([trace](tests/runs/10-goes-out/)); handing work to other units, no trial yet |
| **Trace** | Follow any object back to who said it, when and why it changed; replay the whole space as it was on any date | works with git; on 0.4, [trial 39](tests/trials/39-read-the-history.md) asks it of one object: batch 4, running <!-- (batch 4: fill in) --> |
| Trace: **ask why** | "What did we decide about Saturdays, and why?" returns the object, its reason and its author | partly tested: quotes exact, the inferred marked ([trace](tests/runs/15-quotes/)); reading the history before answering, [trial 39](tests/trials/39-read-the-history.md): batch 4, running <!-- (batch 4: fill in) --> |
| Trace: **correct one thing** | Reverse the one object that is wrong, and keep the rest and the reason | tested: 5/5 in batch 3, after 0/5 and 2/5 ([trace](tests/runs/29-correction/)) |

Trace, drawn from the setting of [trial 39](tests/trials/39-read-the-history.md): one object
followed back through its history, as `git log --follow` and `git show` give it. The trial asks it
of an agent on 0.4: batch 4, running. <!-- (batch 4: fill in) -->

<p align="center"><img src="images/trace.svg" width="100%" alt="Sam asks what was decided about August, and why. The decision says, today: August in Lisbon rather than Porto, because the flights are cheaper. The agent reads its history with git log --follow: Sam Rivera added it on 5 November, from-me; on 12 November a revision added the reason, with its why: Sam compared the prices, the Lisbon flights cost half as much. With git show, it reads the version of 10 November, which said only: August in Lisbon rather than Porto. It answers with the path, the change, its date and its why, and writes nothing. Trial 39 asks the same of the intent: on 15 November it said 10 km by June."></p>

## The limits

A trial shows what a few agents did in a fictional space.

- **No runtime.** Nothing runs, sorts or wakes on its own. The one automatic check is the git
  `commit-msg` hook that setup installs, with your permission, which refuses a commit without its
  `Why:` and `Source:` trailers. Your agent does the work, in its session.
- **Earlier texts.** Every count so far ran on texts of 0.3: `AGENTS.md` in its earlier nine
  sections, the models at `0.1`, and version 3.0 of the setup prompt. Batch 4 runs the trials of
  0.4 on the core space: batch 4, running. <!-- (batch 4: what ran, fill in) -->
- **Resume** is tested only for another session of the same agent; another tool or a person, no trial yet.
- **Your words.** [Placement](tests/runs/09-placement/), 1/5 in batch 3, still marks words the agent rephrased as the person's.
- **One provider, one tool.** Batches 1 to 3 ran claude-sonnet-5-5 through Claude Code. Batch 4
  climbs a ladder of AI models, Haiku, then Sonnet, then Opus, all from one provider, through the
  same tool ([the ladder](tests/README.md#the-ladder-from-batch-4)). Another provider, or another
  tool, no trial yet.
- **Not tested yet**: a person, rather than an agent, setting up a space; setup 4.0 and install
  1.0, which have no run; handing work to other units (section 6 of `AGENTS.md`); what is built
  on the objects; the [Notion adapter](convention/adapters.md), which is meant to show the same
  objects as pages, beyond [one partial run](tests/trials/04-notion-adapter.md); and the other
  trials of [`tests/`](tests/README.md).
- **Why it may work** is a hypothesis, not tested yet: an agent that reads objects already
  discerned should discern better, and spend less, than from a long conversation
  ([what came before](convention/README.md#prior-art)).

Small samples show what happened in these runs; they do not promise what happens in yours.

## The ambition, not built yet

<p align="center"><img src="images/brick.svg" width="60%" alt="An hourglass. In its narrow waist, the object: its question, who it comes from, what it serves, where it stands, its history. Above, what reads and writes it, and what others will build: agents, whatever the AI model; a second brain, your home, a landing page; you, your circle, your team; your apps, your views, a game. Below, what keeps it, and can change: a folder of plain files; git, every change and its reason; tomorrow, a database, a drive, another tool. Like IP for the Internet, or the file for Unix: a tiny layer in the middle, everything else open on either side."></p>

The convention comes first. The apps, the adapters, the network and the rest can come from anyone.
None of this is built; each line says where it stands.

| What could be built | Where it stands |
|---|---|
| **See it drawn.** A graph of what serves what, a board of goals, what waits for your yes | the views are specified ([views](convention/views.md)); any assistant can build them; no trial yet |
| **An app you download.** Point it at a folder and see your objects, the views and what waits for your yes, with no account | not built yet |
| **A network of spaces, on the protocol.** A person's own space, a home, and a group's space link to each other's objects and propose changes to each other; a type that returns across many becomes a model anyone installs | the protocol is described, in draft, not yet normative ([spaces](convention/spaces.md#a-space-and-its-links-to-others)); [two spaces](tests/runs/05-two-spaces/), in a trial: 5/5 in batch 2, 0/5 in batch 3; the commons, not built yet |
| **The first brick of an operating system for intelligence.** The objects and their history are the file system: it comes first, and it persists. On top would come roles as programs, the units that hold them as processes (proposed), triggers as the scheduler, your yes as the permission: units that wake, work and hand back, on any space | an ambition |

**The more you use it, the less of your attention it needs** (a hypothesis, not a result). Every
guess is marked `inferred`, and every correction is kept with its reason. An agent can read those
corrections before it guesses again, and the data is yours, in your history. How we would know:
the share of inferred changes you correct later falls over time, and so do repeat corrections of
the same kind, while a sampled audit shows the quality holding. The measures are candidates of the
convention: [accuracy, waiting, left to review and autonomy](convention/views.md#canonical-measures-candidate),
and [trust](convention/views.md#by-world-stake-proposed). No trial measures it yet.

The network and the commons cannot come from one space: they need many spaces, and the people who
use them.

## For those who build on it

### Eight words

Everything is made of eight primitives, each with an effect you can point at: **object**,
**question**, **link**, **change**, **signal**, **person**, **role**, **space**
([what each one is, and what you see of it](convention/primitives.md#the-eight)). What looks like a
ninth word is made of these: a view is a question asked of many objects, an action is a brief
handed to a role, a trigger is a change or a date that wakes a role, the history is the changes in
order, a model is a set of questions, an app is views plus signals and yeses.

### Four roles

Beside the person, who wants and says yes: the **assistant**, who answers at once and says what is
pending; the **materializer**, who turns what was said into objects; a **maker**, who makes what a
brief asks: a landing, a game, an app, code, a plan; a **checker**, who checks what others made.
Every other role emerges when the work needs it ([roles](convention/roles.md)).

### AGENTS.md

Every unit of a space, a person or an intelligence in its own session holding one role, reads one
file first: `AGENTS.md`, in ten sections. Its text was derived from the trials, not written from
the earlier version: an agent wrote it from two thirds of the trials, and the third held out judges
it. Five sections are the same word for word in every space: answer and propose, discern the
objects, write an object, make and delegate, keep every change. The other five come from the
space's own objects ([the ten sections](convention/roles.md#agentsmd-the-file-every-unit-reads-first)).
Section 2 is the table of the types installed here, each with its question, its folder, its
identity and its model, so that an agent knows them from this file alone;
[trial 34](tests/trials/34-types-at-first-read.md) asks whether it does: batch 4, running. <!-- (batch 4: fill in) -->
Each capability is written in the eight words, so it can be drawn, followed and tested (proposed)
([writing](convention/writing.md#a-rule-can-be-drawn-proposed)). Section 4, discern the objects,
drawn from its own lines, below. The whole file, as every space starts from it: [`setup/AGENTS.template.md`](setup/AGENTS.template.md).

<p align="center"><img src="images/discern.svg" width="100%" alt="Discern the objects, animated. Sam says: open on Saturdays from March, Lea agrees. The materializer looks for an existing object and finds the intent, fifty bikes a month; picks the type decision from the table of types; and keeps the words as said. A decision object appears, line by line: its type, its question, its model, the intent it serves, its source, its date, and Sam's words. A link draws to the intent. A commit records the change with its why, and the assistant answers with what was written."></p>

### Models

A model is a set of types, each a question ([models](models/README.md)).

- **The core.** Every space starts with it: eleven types, the path of a piece of work, from what
  someone wants to what was learned ([the Core model](models/core/model.md)).
- **Add when you need it.** The VZion's models, each added with [`setup/install.md`](setup/install.md):
  - [Purpose](models/purpose/model.md): "Why, and toward what?"
  - [Goals](models/goals/model.md): "What do we want to make true, and how will we know?"
  - [Agreements](models/agreements/model.md): "Who may do what, and what have we promised?"
  - [Knowledge](models/knowledge/model.md): "What do we know, and what do we keep?"
  - [Capital](models/capital/model.md): "What can the person do now that they couldn't before?"
  - and two assemblies of them: [Organization](models/organization/model.md), for a group, and [Home](models/home/model.md), for a person's life.
- **Make your own.** When no installed type fits, the agent writes a local type, named by its
  question. Desire paths: a local type that returns in other spaces becomes a seed, then enters a
  model, by a decision. Ideas, labelled as ideas and not models yet: Game, Product, Research,
  Writing, Brainstorm.

<p align="center"><img src="images/models.svg" width="100%" alt="In the middle, the core, core@0.1, which every space starts with: eleven types, each a question, along the path of a piece of work. Intent: what was asked, in the person's words, and what came of it? Question: what are we still asking? Source: where does it come from, and when did we read it? Hypothesis: what do we think is true, and how will we know? Decision: what did we choose, why, and who answers for it? Project: what are we building for it? Task: what are we doing next? Mandate: who, person or intelligence, is asked to do what, within which principles, and where must they stop? Deliverable: what comes out, and is it done? Result: what happened? Learning: what did we understand that changes what's above? Above, the models a space adds when it needs them, with setup/install.md: Purpose, Goals, Agreements, Knowledge, Capital, and two assemblies, Organization for a group and Home for a person's life. Below, a local type grows from use when no type fits; one that returns in other spaces becomes a seed, then enters a model, by a decision. Beside it, ideas, not models yet: Game, Product, Research, Writing, Brainstorm."></p>

### Proof

The full view, every trial per rung with both arms and the effect, per area and per persona, is
[`tests/runs/MATRIX.md`](tests/runs/MATRIX.md), generated from the run objects.

Each question is put to a real agent five times, in a fictional space built the same way every
time. The criteria are fixed before the first run, and the checks are computed on files, headers
and git ([how a run is made](tests/README.md#how-a-canonical-run-is-made)). Each run is an object,
with its trace.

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

Batch 3 ran on the text of the first public commit, batches 1 and 2 on earlier drafts of 0.3. All
three ran with `AGENTS.md` in its earlier nine sections, before it was written by capability, and
the models at `0.1`. They stay true of those texts. Batch 4 runs on 0.4, on
[the ladder](tests/README.md#the-ladder-from-batch-4): batch 4, running. <!-- (batch 4: fill in) -->
What each batch shows: [the reading of the batches](tests/README.md#what-the-batches-show). Replay
them: [`tests/runner`](tests/runner/), in Rust. What is not tested yet: [the limits](#the-limits).
It is a testbed that already works: [try it](#try-it), break it, and [propose what is missing](#contribute).

### What is here

| Path | What it holds |
|---|---|
| [`convention/`](convention/README.md) | the text: the primitives, the doctrine, the structure, roles, views, spaces, changes, trace, adapters, the glossary |
| [`models/`](models/README.md) | the types, each a question: the core every space starts with, the models a space adds when it needs them, and how to make your own |
| [`setup/`](setup/README.md) | the setup prompt, the install prompt that adds a model, the template of every `AGENTS.md`, and the other ways to start |
| [`tests/`](tests/README.md) | the trials, each a question with its criteria; [`tests/runner/`](tests/runner/), the runner; [`tests/runs/`](tests/runs/README.md), every run as an object |
| [`images/`](images/) | the figures, in SVG: the five this README shows, and five it no longer shows (`hero`, `layers`, `loop`, `graph`, `delegate`) |
| [`CHANGELOG.md`](CHANGELOG.md) | what changed, version by version |
| `git log` | every change, with its `Why:` and `Source:` |

Around it: [The VZion's source](https://github.com/thevzion/source), the first space written with the
convention, with its problem, why, goals, decisions, hypotheses and open questions; and
[thevzion.com](https://thevzion.com), the organization's site.

## Contribute

Everything here is a candidate. Open an issue, and leave out anything private:

- [What didn't fit](https://github.com/thevzion/everything-is-an-object/issues/new), when you tried it.
- [Propose a change](https://github.com/thevzion/everything-is-an-object/issues/new?template=propose-a-change.md): the convention, a model or a test should say something else.
- [Propose a type or a model](https://github.com/thevzion/everything-is-an-object/issues/new?template=propose-a-type-or-model.md): a question no installed type asks.
- [Report an ambiguous question](https://github.com/thevzion/everything-is-an-object/issues/new?template=ambiguous-question.md): a type's question reads two ways.

Issues are the inbox: a proposal becomes true only by a decision. The VZion records the decision in
[its source](https://github.com/thevzion/source/tree/main/objects/decisions), then it lands here as
a commit. For an assistant working on this repository: [`AGENTS.md`](AGENTS.md).

## License

Text, images and models, the run objects of [`tests/runs/`](tests/runs/README.md) included: [CC BY 4.0](LICENSE) · Code, including the runner in [`tests/runner/`](tests/runner/): [Apache 2.0](LICENSE-CODE) · Attribution: The VZion contributors

The decision is in The VZion's source, not published yet.

---

**Make it explicit.**
