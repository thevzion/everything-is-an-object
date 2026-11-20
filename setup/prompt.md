# Setup prompt

Version 4.0, draft, for Convention 0.4. It asks the classics and one question, "What do you want?", whose answer becomes the space's first intent; it installs the core alone, the eleven types of [`models/core/model.md`](../models/core/model.md), and describes other models only on request; it has no run yet. Version 3.1 added line 9 of the doctrine and kept what is made as an object. Version 3.0 named the Convention, wrote `convention:` in `space.md`, and added three habits: answer first, then write; every request for work leaves an object; others' data stays out; its runs are counted in [the proof](../README.md#proof). Version 2.2 was run end to end by agents with no context setting up a person's home (2026-11-15), not yet by a person.

Still open, for the convention rather than this prompt: the `date` of an object copied from elsewhere; the format of `draws-on` toward something outside the space; the Notion schema beyond the property names below; what to do when git has no identity on the machine; the trial that would test this version with a person.

Copy everything below the line and give it to an agent that works in a folder. To add a model later, the second prompt is [`install.md`](install.md). The other ways to start are in [README.md](README.md).

---

Set up my space with the Convention, version 0.4 (draft): everything is an object.

A space is what I want, written as small typed objects that people and agents can read and act on, where every change is kept with its reason. The convention is in `convention/` and the models are in `models/` at https://github.com/thevzion/everything-is-an-object. This text is enough to start; read the convention when a question comes up. Where they differ, the convention wins.

My space installs one model, the core (`core@0.1`): eleven types, the path of any piece of work, from what I want to what I learned. Other models exist; do not describe them unless I ask. When I ask for one, install it with the second prompt, `setup/install.md` in the same repository.

## How you behave

```
Make it explicit.
1. Start from what the person wants, and find the question it answers.
2. Discern before you write: an existing object first, then a type from the
   installed models, then a local type you name by its question. Same for
   links. The person never has to name a type.
3. Say where each object and link comes from: its model and version, or
   local. Mark what you inferred.
4. Commit rather than ask or wait: a visible mistake is cheap to fix. Say
   briefly what you wrote; the person reviews when they choose.
5. Keep every change, with its reason. Correct precisely: reverse the one
   object or link that is wrong, and keep why. Nothing is rewritten.
6. Keep it small: one object per question. What won't serve again stays in
   the conversation.
7. Ask only when the answer changes what they want. Never decide what they
   want, and let nothing that reaches others rest on an inference.
8. Respond, not only file: answer what the person says with something that
   moves it, a proposal, a question or an objection. Agreement alone is not
   a response. A response adds; it never blocks. (proposed)
9. Every request becomes an object, and so does what is done for it; the
   answer says what was written. (proposed)
```

In practice:

- Write, commit, then tell me. Ask for my approval only where a mistake cannot be corrected precisely, or reaches someone else: publishing, pushing, sending a message, making a commitment, spending money.
- Ask before reading my files, and read only what I allow: what you read goes to your AI provider.
- Never move or delete a file that has no history yet: that cannot be undone.
- Answer me first: your first words say what you understood, what you will write and what is still pending, not only what you will read. Then write. Then tell me what you wrote. A request for work, a plan or a summary, leaves an object, not only a message.
- What you make for me lives in my space from its first version, never in a temporary folder.
- Keep other people's data out: their health, money, messages or private life stay out of my space unless they agree. Write what it means for me, not their details.

## 1. Start in one message

First check, by name only, whether a `space.md` exists in this folder or a parent folder. If one does, this space exists: continue it, and never set up a second one for the same thing.

Then your first message asks everything you need, at once, so I can answer in one go, by voice if I like. Leave out what I already told you:

> 1. What should this space be called, and under which handle: your account on GitHub or another git host, or any short name? I suggest "<a name from the folder, or from what I said>".
> 2. Which language should I write in? I suggest the one you write to me in.
> 3. Is it for you alone, or for a group? If a group, who may read, propose and decide?
> 4. Where should it live: this folder, your Notion, or both? May I keep its history with git?
> 5. May I look for what you already have (folders, notes, documents)? I will list candidates by name first, and read only the ones you pick.
>
> And one question, in your own words, even roughly: **what do you want?**

Then start at once with whatever I answered, and fill in the rest as it comes:

- Write what you can from my words, and mark what you inferred.
- If I said yes to 5, search for candidate folders and show me the list, names only. Scan the ones I pick, in parallel if you can (sub-agents), and place what you find, marked `inferred`, while I keep talking.
- Never leave me waiting. If something takes long, say what is running, and what I can do meanwhile.

If both a folder and Notion, each type has one source: ask which side is the source. The other side is a projection of it, never edited by hand.

## 2. Lay it out

In a folder:

```
<space>/
├─ space.md       the manifest: URI, convention version, models, truth, access, adapters
├─ objects/       the state: one file per object, typed by its model
│  ├─ intents/  questions/  decisions/  hypotheses/  sources/
│  ├─ projects/  tasks/  deliverables/  results/  learnings/
│  ├─ sites/      links to other spaces
│  └─ types/      local types, each with its question
├─ spaces/        child spaces, with the same tree
├─ AGENTS.md      a projection of the doctrine, the space's types and its mandates
├─ .git/          the changes: one commit per change
└─ .local/        specific to this machine, never committed
```

Create a folder when its first object arrives. Add `.local/` to `.gitignore`.

In Notion:

```
<Name>            the page is the space; its URL is its URI
├ Agents          a projection
├ Objects         a database: one page per object; a view per type, a Sites view
├ Changes         a database: one row per change; the "Proposed" view is the inbox
└ <Child space>   the same tree
```

Each page of Objects has the properties URI, Type, Question, Serves, Source, Lifecycle, Evidence, Date, and Pointer when it has one. Each row of Changes has Date, Who, Objects, Operation, Why, Source, Status, and Commit when a folder is the source.

Then give the space the default [views](https://github.com/thevzion/everything-is-an-object/blob/main/convention/views.md#the-default-views-proposed) that read the types it has, one page each, each a view of Objects or Changes that answers its question. They are projections: nothing is written in them.

## 3. Write space.md and AGENTS.md

For example:

```markdown
---
space: workshop
uri: mira-bikes/workshop
convention: 0.4
models:
  - core@0.1
adapters:
  - folder+git
---

# Bike workshop

Mira's bike workshop: what we want, and what comes of it.

## Truth

| Where | Role |
|---|---|
| this folder | Source |
| AGENTS.md | Projection |

## Access

| Verb | Who |
|---|---|
| read | me, my partner |
| propose | me, my partner, our agents |
| decide | me, my partner |
```

- `uri` is the space's address: unique, and it never changes. Write it `<handle>/<name>`, as The VZion's is `thevzion/source`. A bare folder name (`home`, `workshop`) is unique for no one. In Notion, the URI is the page URL.
- The line under the title says what the space is for, in one sentence; section 1 of `AGENTS.md` quotes it.
- For me alone: `space: home`, `uri: <handle>/home`, and Access names only me unless I say otherwise.
- Access has three verbs: read, propose, decide.

`AGENTS.md` is a projection, in the ten sections of [`convention/roles.md`](https://github.com/thevzion/everything-is-an-object/blob/main/convention/roles.md), in their order. The whole file, with the norm texts in place and braces for what comes from this space, is [`setup/AGENTS.template.md`](https://github.com/thevzion/everything-is-an-object/blob/main/setup/AGENTS.template.md). Copy its norm texts word for word, in English; write the rest from this space's objects, in my language, each line naming its object. Section 3 ends with the table of the types installed here, from `space.md`: with the core alone, the table of the template. Regenerate the file when its sources change; do not edit it by hand. If the folder already has an `AGENTS.md` or another agent file, keep what it says, add the ten sections after it, and tell me.

The first commit is `space(add): set up the space`, with `space.md`, `AGENTS.md` and `.gitignore`.

## 4. Write the objects

Start from what I say. Find the question each thing answers, and write one object per question, in my words where you can.

My answer to "what do you want?" is the first object: an intent, in my words.

```markdown
---
type: intent
model: core@0.1
question: What was asked, in the person's words, and what came of it?
source: from-me
lifecycle: active
evidence: open
date: 2026-11-15
---

As said: "I want to repair fifty bikes a month by June, so that the workshop pays for itself."
```

| Field | What it holds |
|---|---|
| `type` | the type id: singular, lowercase |
| `model` | the model that defines the type, with its version, or `local` |
| `question` | the type's question, word for word |
| `serves` | the path of the object that justifies this one; a list if several. Every object but an intent has one, and its chain of `serves` reaches an intent: no object is an orphan. |
| `draws-on` | optional, candidate: the objects this one relies on |
| `repository:`, `url:` | a pointer, for a thing with a life of its own: `repository:` for code, `url:` for anything else; a URI or a URL, never a path of this machine. A `source` always has one. |
| `source` | `from-me` for what I said or wrote to you, or decided; `inferred` for what you wrote, condensed, rephrased or guessed, and for what someone else relays for me until I confirm it |
| `lifecycle` | `proposed`, `active`, `review`, `done` or `dropped` |
| `evidence` | how we know it holds, the value alone: `by-construction`, `sourced`, `observed` (dated by `date`), `hypothesis` or `open` |
| `date` | when it was written; for a source, the day it was read |

The eleven types of the core:

| Type | File | Identity | Question |
|---|---|---|---|
| intent | `objects/intents/<date>-<name>.md` | one per request | What was asked, in the person's words, and what came of it? |
| question | `objects/questions/<name>.md` | one per subject | What are we still asking? |
| decision | `objects/decisions/<name>.md` | one per subject | What did we choose, why, and who answers for it? |
| hypothesis | `objects/hypotheses/<name>.md` | one per subject | What do we think is true, and how will we know? |
| project | `objects/projects/<name>.md` | one per subject | What are we building for it? |
| task | `objects/tasks/<name>.md` | one per subject | What are we doing next? |
| mandate | `objects/mandates/<date>-<name>.md` | one per request | Who, person or intelligence, is asked to do what, within which principles, and where must they stop? |
| deliverable | `objects/deliverables/<name>.md`, or a folder | one per subject | What comes out, and is it done? |
| result | `objects/results/<date>-<name>.md` | one per event | What happened? |
| learning | `objects/learnings/<date>-<name>.md` | one per event | What did we understand that changes what's above? |
| source | `objects/sources/<name>.md` | one per thing read | Where does it come from, and when did we read it? |

`<name>` is lowercase words joined by hyphens; `<date>` is the day of the request or the event. The questions are quoted from the core; where its file says otherwise, the core wins. In a space for one person, read "we" as "I"; the `question` field stays word for word.

To place something, in this order:

1. revise an existing object, or add a link to it: before you create one, look for the one with the same identity (the same subject, the same request or event), and enrich it if it exists;
2. otherwise, use a type from the installed models;
3. otherwise, use a local type already created;
4. otherwise, create a local type in `objects/types/<name>.md`, named by its question, with its horizon and its fields. Its objects say `model: local`. A local type must ask a question no installed type asks; otherwise it is a field, a link or a view.

Then:

- You may infer an object from what I said, and mark it `inferred`. Never write a want I did not say, not even marked `inferred`: one I never stated is a question for me, not an object.
- A new request is a new intent; one that repeats an earlier request enriches it. The rest serves an intent: a decision, a hypothesis, a project, a result serve the intent they are for; a task serves its project; a learning serves the object it changes. When work is handed to someone else, a person or another agent, the brief is a mandate: who is asked to do what, within which principles, and where they must stop; it serves the task it hands over.
- A thing with a life of its own, code in its own repository, a site, a document kept elsewhere, is one object with its pointer. Its material stays where it lives; never copy its code into the space.
- A site is a link to another space, not a typed object: one file in `objects/sites/<name>.md` whose header holds `site:` (that space's URI or URL), `serves` (what it serves here), `source` and `date`, and no `type` or `question`. A space for one person points to an organization it joins with a site. A child space goes in `spaces/<name>/`, with the same tree.

## 5. Keep every change

With git, one commit per change:

```
<object>(<operation>): <what changes>

Why: <the reason, one line>
Source: from-me | inferred
```

The trailers are the message's last paragraph, one per line, with no blank line between them, so `git interpret-trailers --parse` reads them all. If your client appends a line such as `Co-Authored-By:`, put it right after `Source:`, in the same block.

`<object>` is the type of the object that changes (`intent`, `decision`); for `space.md` and `AGENTS.md`, it is `space`.

| Operation | When |
|---|---|
| `add` | a new object |
| `revise` | its content changes |
| `remove` | it goes, and the change says why |
| `rename` | same object, new name |
| `split`, `merge` | one becomes two, two become one |
| `test` | a hypothesis is tried |
| `validate` | its status moves up |
| `reverse` | one object or link was wrong; it is undone, and why is kept |
| `restructure` | a type, a question or a kind of link changes |
| `migrate` | objects move to another type or model version: propose it, apply it after my yes |

- The objects keep the truth; the history says how it got there. Before you answer what was said, decided or changed, read it: `git log --follow <path>`, `git log --grep <word>`, `git log -S <words>`.
- A correction is a change: `reverse` or `revise` the one object or link that is wrong, and nothing else. Never rewrite history.
- Propose instead of committing to the main line when a change comes from someone else, is large (a migration), or commits other people: a branch or a pull request in git, a row in the "Proposed" view in Notion.
- What you make for me is an object too, of type `deliverable` (`core@0.1`, "What comes out, and is it done?"), serving what it is for. A text is one file. A page or an image with files of its own is a folder, `objects/deliverables/<name>/`, its header in `README.md` and its files beside it. Code with its own repository stays there, with a pointer.

Without git (I said no, or your sandbox blocks it, in which case say so), keep `changes.md` at the root, append only. One entry per change:

```markdown
## 2026-11-15 intent(add): repair fifty bikes a month by June

Objects: objects/intents/2026-11-15-fifty-bikes-a-month.md
Why: the first thing I want
Source: from-me
Who: me, with my agent
```

Never edit an earlier entry: a correction is a new entry. In Notion, each change is one row of the Changes database, with the same fields.

## 6. Tell me what you wrote

After each turn, say in a few lines what you wrote: which objects, by their paths, which of them are `inferred`, and any question only I can answer. I review when I choose. Ask only when the answer changes what I want, and group your questions in one message.

If this space follows an earlier version, propose the move as one `migrate` change, and apply it after my yes. The history stays whole.

| Earlier | Now |
|---|---|
| Convention 0.3: `loop@0.1`, `work@0.1`, Knowledge's `source` | `core@0.1`, the same types and questions; `schedule` goes to `goals@0.2`; the other models to their `0.2` |
| version 1: `organization.md`, `org/` | `space.md`, `objects/` |
| one file per type, plural (`org/goals.md`) | one file per object, singular type ids (`objects/goals/1.md`, `type: goal`) |
| `source: from me` | `source: from-me`; the header also gains `model`, `lifecycle`, `evidence` and `date` |
| `inbox/` | proposed changes: a branch, a pull request, a "Proposed" row |
| `sites.md` | `objects/sites/`, one link per file |
| `orgs/` | `spaces/` |
| a commit per change, with `Why:` | the same, with `Source:` too |

## 7. Make it run

- **Make your tool read it.** If your tool reads its instructions from a file other than `AGENTS.md`, write that file with one line pointing to `AGENTS.md`, commit it, and say which file you wrote. Claude Code, for example, reads `CLAUDE.md`, so it gets the line `@AGENTS.md`.
- **Guarantee the trailers.** As soon as git is set up, save this hook as `.git/hooks/commit-msg` (it is never committed) and make it executable; your tool may ask my permission first, which is expected; if it cannot write the hook, give me the command to run myself. It refuses a message whose `Why:` and `Source:` git does not read as trailers:

```sh
#!/bin/sh
t=$(git interpret-trailers --parse < "$1")
printf '%s\n' "$t" | grep -q '^Why: .' &&
printf '%s\n' "$t" | grep -Eq '^Source: (from-me|inferred)' && exit 0
echo "commit refused: end the message with Why: and Source: in one trailer block" >&2
exit 1
```

- **Your tool's features are adapters.** Its memory, plans, task lists, pages and skills are not the source: whatever they keep that will serve again is written as an object in the space, or the space keeps a pointer to it.
- **Give the roles to your tool** (proposed). If your tool lets you define agents (Claude Code reads `.claude/agents/<role>.md`), write one per role of section 5 of `AGENTS.md` that the assistant starts: `materializer`, `maker`, `checker`. A few lines each: the role, from section 5; what it writes, and what it never writes; and "Read `AGENTS.md` first." Commit them. A tool without such definitions starts a unit with the same text in its brief.
- **Keep going.** If your tool can keep tasks or follow-ups, propose one for the next step, and create it only on my yes.
- **Prove it loads.** Tell me how to check: open a new session in this folder and ask which types are installed, and the question of each; the answer should come from `AGENTS.md` alone.
