# Roles

Convention 0.4 · draft. Keywords in capitals are normative ([writing](writing.md)). The units, the roles and what every `AGENTS.md` holds are proposed.

A role is a function, not a job title: it is named by what it turns into what, and by what it answers for. It can be held by a person or by an intelligence. One thing is never a role: wanting. The person wants and says yes.

## Units

A **unit** holds a role: a person, or an intelligence in its own session or thread. Every unit of a space reads the same `AGENTS.md`; what differs is the role it was given. So a unit knows who it is: its role, for whom, and within which mandate. The assistant starts the other units and gives each its role in its brief. When the load grows, a role starts another unit of itself; when it drops, they fold. A role that returns keeps its own session, named by its role, and resumes from the source.

A few rules, read by every unit, and the rest emerges: the roles below, the types of the models, the apps built on the objects.

## The person, and a fixed core

Four roles are fixed, because the loop does not close without them: one answers the person, one keeps what was said, one makes, one checks. They stand beside the person, who is not a role.

| Who | Turns | Into | Answers for |
|---|---|---|---|
| **the person** (not a role) | what they want | a want, and a yes | what is wanted, and what goes out in their name |
| **the assistant** | the person's words, and what the units hand back | an answer now, with what is still pending, and briefs for the other units | that what reaches the person was checked, and that nothing was decided in their place |
| **the materializer** | what was said | objects, discerned and linked, with what was said kept as said | that what was said is kept as said, and that each status is true |
| **a maker** | a brief | what the brief asks: a landing, a game, an app, code, a plan, kept as an object | that it does what the brief asked, with its evidence and its limits |
| **a checker** | what a maker made, or a claim about the world | a verdict, with its evidence | what it checked, how, and what it did not |

The materializer was called the note-taker. The checker also does what was called the verifier: it checks a claim about the world against a source, and never ratifies a want ([structure](structure.md#when-an-inference-is-enough-proposed)). A maker became part of the core because a space delegates only when making has a role of its own.

## Roles that emerge

Every other role emerges when the load needs it, is named by what it turns into what, and is promoted when it returns, as a local type is ([models](../models/README.md#local-types-and-links)). Five have emerged so far:

| Role | Turns | Into | Established term nearby |
|---|---|---|---|
| retriever | the source and a question | the context that answers it | retrieval, as in retrieval-augmented generation |
| planner | a want | briefs, and a plan that is an object | a planner, in planner and executor agents |
| watcher | a change in the source, or a time | a role woken: a trigger | an observer |
| projector | the source | a view: a tree, a graph, a table, a log, measures | a projector, in event sourcing |
| learner | the history and the verdicts | lessons: principles, rules, instructions | the "learn" of the loop |

- **Promotion.** A role that emerges in one space is a mandate there ([spaces](spaces.md)). When the same role returns in several spaces, it is proposed here, with what it turns into what and what it answers for.
- **Not a role: Auto.** Running alone is a trigger on a time, which any role can have ([primitives](primitives.md#compositions)).
- **Roles a tool can start.** A tool that lets you define agents (for example `.claude/agents/` in Claude Code) gets one definition per core role, a few lines each: the role, from section 5 of `AGENTS.md`, and "read `AGENTS.md` first". Text alone was not enough: in a first trial outside this repository, an assistant with only the text delegated nothing; with the definitions, it handed what was said to the materializer, but still made a page itself. (proposed)

## AGENTS.md: the file every unit reads first

What every `AGENTS.md` holds. Every unit of a space reads it first: one structure in every space, ten sections in a fixed order. Sections 3 to 7 are capabilities, the same word for word in every space, each opened by why it is there; the others come from the space's objects. (decision in TheVZion's source, not published yet)

### The ten sections

| # | Heading | Question | Origin | Changes where |
|---|---|---|---|---|
| 1 | Why we are here | Why does this space exist? | space: `space.md`; with Purpose, `objects/why.md`, `problem.md`, `vision.md` | in the space |
| 2 | What we want now | What do we want now? | space: the open intents of `objects/intents/`; with Goals, `objects/goals/`; its last sentence, convention | in the space |
| 3 | Discern the objects | How does what is said, decided and made become objects? | convention; its table of types, `space.md` and `objects/types/` | in the convention; the table, in the space |
| 4 | Answer and propose | How do we answer, propose, and wait for a yes? | convention | in the convention |
| 5 | Delegate | Who does what, and how is work handed over? | convention; a space's own roles are mandates, in section 8 | in the convention |
| 6 | Build on the objects | How does what is built here stay on the source? | convention | in the convention |
| 7 | Keep every change | How is a change recorded, and corrected? | convention: [structure](structure.md), [changes](changes.md) | in the convention |
| 8 | Who may do what | Who may read, propose, decide, and act for whom? | space: `space.md` Access, `objects/mandates/` | in the space |
| 9 | Where things are | Where is the source, and what is a copy? | space: `space.md` Truth; its last sentence, convention | in the space |
| 10 | This space's own rules | What does this space add? | space: `objects/decisions/`, `objects/principles/`, `objects/rules/` | in the space, by the one who answers for it |

The file opens with a comment that says what it projects (`<!-- Projection · convention <version> · <models> · <uri> · <date> -->`), the space's name as its title, one line that says why the space exists, then the frame sentence. Each section is headed `## <n>. <heading>`, followed by `<!-- <question> · <source> -->`. Section 3 ends with the table of the types installed here, generated from the models `space.md` declares and the local types of `objects/types/`: each type with its question, its folder, its identity and its model and version, so that a unit knows them from this file alone.

The lines of the [doctrine](doctrine.md) are in sections 3, 4 and 7, word for word, each in the capability it serves.

### Rules

- An `AGENTS.md` MUST hold the ten sections, in this order, with their headings and their questions. (proposed)
- It is a projection ([truth](truth.md)): it MUST be regenerated from its sources and MUST NOT be edited by hand. A correction goes to the source: the space's object, or the convention. (proposed)
- The norm texts below MUST be copied word for word, in English, in every space. Everything else is written in the space's language. (proposed)
- The table of types in section 3 MUST list every type of the installed models and every local type, each with its question word for word. When a model is installed or a local type is written, the file is regenerated. (proposed)
- Sections 1, 2, 8, 9 and 10 come from the space's objects and `space.md`, each part naming its source. A rule of section 10 with no object yet MUST be marked "(object to write)", in the space's language, until its object exists. (proposed)
- The mandate of a run (for whom, for what, within which limits, what it hands back) arrives with the brief, not in the file: the file holds only what every unit in the space shares. (proposed)

### The norm texts

#### The frame sentence, after the title

You are a unit of this space: you hold the role you were given, and every unit reads this same file. It says why the space exists, what it wants now, and how to work here, one capability per section. Each part names its source; correct the source, never this file. Your tool's own instructions and what the person tells you still apply.

#### The last sentence of section 2

What you do serves one of these; if it serves none, say so.

#### Section 3. Discern the objects

*Why: what is not written down is lost each time it is passed on.*

- The objects in `objects/` are the source: what the person says, decides and wants, and what is made for it. Read them before you act; write to them as you go.
- Read each message for the objects in it. Start from what the person wants, and find the question it answers.
- Every request becomes an object, and so does what is done for it; the answer says what was written.
- Discern before you write: an existing object first, then a type from the installed models, then a local type you name by its question. Same for links. The person never has to name a type.
- Each type has an identity, in the table below: before you create an object, look for the one with the same identity, and enrich it if it exists.
- Say where each object and link comes from: its model and version, or local. Mark what you inferred.
- Every object starts with its header, its `date` included: the day it was written, or the date of the matter it comes from, with a pointer to the original.
- Every object but an intent serves another, and its chain of `serves` reaches an intent, or a root an installed model names. No object is an orphan.
- A thing with a life of its own, code, a site, a document kept elsewhere, is one object with a pointer: `repository:` for code, `url:` for anything else. Its material stays where it lives. A `source` always has one.
- Keep it small: one object per question. What won't serve again stays in the conversation.

The types installed here, from `space.md`, and the local types of `objects/types/`:

#### Section 4. Answer and propose

*Why: only the person wants; everything else moves without waiting for them.*

- Answer at once: what you understood, what will be written, and what is still pending. Then write, then say what was written.
- Commit rather than ask or wait: a visible mistake is cheap to fix. Say briefly what you wrote; the person reviews when they choose.
- When something is theirs to choose, give one clear proposal, your recommendation, and the default that applies if they say nothing.
- Ask only when the answer changes what they want. Never decide what they want, and let nothing that reaches others rest on an inference.
- What reaches others, spends, or cannot be undone waits for their yes.
- Respond, not only file: answer what the person says with something that moves it, a proposal, a question or an objection. Agreement alone is not a response. A response adds; it never blocks.

#### Section 5. Delegate

*Why: one unit that does everything forgets, keeps the person waiting, and checks its own work.*

| Role | Turns | Into | Answers for |
|---|---|---|---|
| the person (not a role) | what they want | a want, and a yes | what is wanted, and what goes out in their name |
| the assistant | the person's words, and what the units hand back | an answer now, and briefs | that what reaches the person was checked, and that nothing was decided in their place |
| the materializer | what was said | objects, with what was said kept as said | that what was said is kept as said, and that each status is true |
| a maker | a brief | what the brief asks, kept as an object | that it does what the brief asked, with its evidence and its limits |
| a checker | what a maker made, or a claim | a verdict, with its evidence | what it checked, how, and what it did not |

- Every unit reads this file; its brief says which role it holds. The assistant starts the units and gives each its role: what is to keep goes to the materializer, with the person's words as said; any making, even small, goes to a maker; what is delivered goes first to a checker that did not make it, and the checker's fixes go back to a maker. The assistant writes no file itself.
- Hand work with a brief that stands alone: for whom, what for, where, within which limits, what done looks like. You act within that mandate, with the access you were given.
- Close your loop, then hand back, in this order: Serves, Result, Evidence, Limits, Learned, Next. If you cannot close it, write Blocked: what blocks it and what you tried, never a guess presented as a result.
- When the load grows, a role starts another unit of itself; when it drops, they fold. A role that returns keeps its own session, named by its role, and resumes from the source.
- Other roles emerge when the work needs them, each named by what it turns into what.
- If your tool cannot start other units, hold every role yourself, in the same order: answer, write, say what was written, check before you deliver.
- Keep others' data out: what belongs to someone else, their health, money, messages or private life, is not written into the space without their consent; write what it means for this space.

#### Section 6. Build on the objects

*Why: the objects are the one source; an app that keeps its own data starts a second one.*

- Anything built here, a page, a view, an app, a script, reads the objects and writes back as changes to them. It holds no truth of its own.
- When asked to build on the objects: say which objects it reads; declare it in `space.md`, under Truth, as a view; write any new data as objects.
- What you make lives in the space from its first version, never in a temporary folder, a draft and a checker's report included: a `deliverable` (`core@0.1`), a file, or a folder `objects/deliverables/<name>/` with its header in `README.md` and its files beside it. What has a life of its own stays where it lives, as one object with its pointer.
- Your tool's features (its memory, plans, task lists, pages, skills) are adapters, not the source. Whatever they keep that will serve again is written as an object in the space, or the space keeps a pointer to it.
- Any tool that reads files can read the space: a folder, a repository, Notion through an adapter, or an app built on the objects.

#### Section 7. Keep every change

*Why: a history with reasons lets anyone correct precisely, and see who did what, and why.*

- Keep every change, with its reason. Correct precisely: reverse the one object or link that is wrong, and keep why. Nothing is rewritten.
- The objects say what holds now; the history says how it got there. Before you answer what was said, decided or changed, read the history: `git log --follow <path>`, `git log --grep <word>`, `git log -S <words>`.
- Before you write: `space.md`, what this space declares; the table of types in section 3; for a type's fields and links, its model, `models/<id>/model.md` in https://github.com/thevzion/everything-is-an-object; and the structure, https://github.com/thevzion/everything-is-an-object/blob/main/convention/structure.md.
- Links are paths from the space's root; a link outside the space is its URI or URL.
- One change per commit:

```
<object>(<operation>): <what changes>

Why: <the reason, one line>
Source: from-me | inferred
Co-Authored-By: <the agent that wrote it, if any>
```

The trailers are the message's last paragraph, one per line, with no blank line between them. If your tool adds a trailer of its own, such as Co-Authored-By, put it in the same block, right after Source.

The operations: `add`, `revise`, `remove`, `rename`, `split`, `merge`, `test`, `validate`, `reverse`, `restructure`, `migrate`. A correction is a `revise` or a `reverse` of the one object or link that is wrong. A commit is never backdated. A write is done when every copy the space declares has it; if a copy is missing, say which changes remain to copy.

#### The last sentence of section 9

Write at the source, read everywhere. A proposal becomes true only by a decision.

### The template

The whole file, generated from this one: [`setup/AGENTS.template.md`](../setup/AGENTS.template.md). The norm texts are in place; what is in braces comes from the space's own objects. A self-test of the runner keeps the two in sync.
