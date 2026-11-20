# Roles

Convention 0.4 · draft. Keywords in capitals are normative ([writing](writing.md)). The units, the roles and what every `AGENTS.md` holds are proposed.

A role is a function, not a job title: it is named by what it turns into what, and by what it answers for. It can be held by a person or by an intelligence. One thing is never a role: wanting. The person wants and says yes.

## Units

A **unit** holds a role: a person, or an intelligence in its own session or thread. Every unit of a space reads the same `AGENTS.md`; what differs is the role it was given. So a unit knows who it is: its role, for whom, and within which mandate. The assistant starts the other units and gives each its role in its brief; a brief is the `mandate` of a task. When the load grows, a role starts another unit of itself; when it drops, they fold. A role that returns keeps its own session, named by its role, and resumes from the source.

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
- **Roles a tool can start.** A tool that lets you define agents (for example `.claude/agents/` in Claude Code) gets one definition per core role, a few lines each: the role, from section 6 of `AGENTS.md`, and "read `AGENTS.md` first". Text alone was not enough: in a first trial outside this repository, an assistant with only the text delegated nothing; with the definitions, it handed what was said to the materializer, but still made a page itself. (proposed)

## AGENTS.md: the file every unit reads first

Convention 0.4 · draft. Keywords in capitals are normative ([writing](writing.md)). The ten sections and their norm texts are derived from the trials, and proposed.

Every unit of a space reads `AGENTS.md` first: one structure in every space, ten sections in a fixed order. Sections 3 to 7 are the convention, the same word for word in every space; sections 1, 2, 8, 9 and 10 come from the space, each filled by one slot, with a fixed sentence of the convention beside it. The nine numbered lines of the [doctrine](doctrine.md) are in sections 3, 4 and 7, word for word, each beside the mechanism it serves: lines 4, 7 and 8 in section 3; lines 1, 9, 2, 6 and 3 in section 4; line 5 in section 7.

### The ten sections

| # | Heading | Question | Origin | Changes where |
|---|---|---|---|---|
| 1 | What we want now | What do we want now? | space: `{want}`, from `objects/intents/`, and `objects/goals/` when installed; its last sentence, convention | in the space |
| 2 | The installed types | Which types are installed, and what does each ask? | space: `{types}`, from `space.md` and the models it installs; its last sentence, convention | in the space, when a model is installed |
| 3 | Answer and propose | How do we answer, propose, and wait for a yes? | convention | in the convention |
| 4 | Discern the objects | How does what is said become objects? | convention | in the convention |
| 5 | Write an object | What does every object carry? | convention | in the convention |
| 6 | Make and delegate | Who makes and checks, and where does what is made live? | convention | in the convention |
| 7 | Keep every change | How is a change recorded, read and corrected? | convention | in the convention |
| 8 | Who may do what | Who may read, propose and decide, and who is asked to do what? | space: `{access}`, from `space.md` Access and `objects/mandates/`; its last sentence, convention | in the space |
| 9 | Where things are | Where is the source, and what is a copy? | space: `{where}`, from `space.md` Truth and `objects/sites/`; its last sentence, convention | in the space |
| 10 | This space's own rules | What has this space decided? | space: `{rules}`, from `objects/decisions/`, and `objects/principles/` and `objects/rules/` when installed; its opening sentence, convention | in the space, by the one who answers for it |

The file opens with `<!-- Projection · convention {version} · {models} · {uri} · {date} -->`, then `# {The space's name}`, then `{why}`, then the opening text below. Each section is headed `## <n>. <heading>`, followed by `<!-- <question> · <source> -->`. The source is `convention` for sections 3 to 7; for the others it is where the slot reads: `objects/intents/` for section 1, `space.md` for sections 2 and 9, `space.md, objects/mandates/` for section 8, and `objects/decisions/` for section 10, followed by `objects/principles/` and `objects/rules/` when their models are installed.

### The slots

| Slot | Renders | From |
|---|---|---|
| `{why}` | the space's one line; with Purpose installed, its problem, why, mission and vision, each in one line with its path | `space.md`; `objects/problem.md`, `why.md`, `mission.md`, `vision.md` |
| `{want}` | each open intent in one line, with its path; with Goals installed, each goal too | the intents whose `lifecycle` is not `done` or `dropped`; `objects/goals/` |
| `{types}` | a table with the columns Type, Question, Folder, Identity and Model, one row per installed type: its question word for word, its model with its version | `space.md`, and the table of types of each model it installs |
| `{access}` | a table with the columns Verb and Who, a row each for read, propose and decide; then each `active` mandate that serves an intent, in one line with its path (a brief serves its task, and is not listed) | `space.md` Access; `objects/mandates/` |
| `{where}` | the source (this folder, `space.md` and `objects/`), each copy and what it shows, each site with its path | `space.md` Truth; `objects/sites/` |
| `{rules}` | each decision, principle and rule in one line, with its path | `objects/decisions/`; `objects/principles/` and `objects/rules/` when installed |

### Rules

- An `AGENTS.md` MUST hold the ten sections, in this order, with their headings and their questions. (proposed)
- It is a projection ([truth](truth.md)): each space section MUST follow its source, in the same commit as the change to that source, rendered by the generator or brought in line by hand; sections 3 to 7 MUST NOT be edited in a space. A correction of the convention's text goes to the convention. (proposed)
- The norm texts below MUST be copied word for word, in English, in every space. Everything else is written in the space's language. (proposed)
- Each line of sections 1 and 10, each mandate of section 8 and each site of section 9 MUST name the path of the object it comes from; each row of section 2 names the model and version of its type. (proposed)
- The mandate of a run is a `mandate` object, written before the work: the file holds only what every unit in the space shares. (proposed)

### The norm texts

#### The opening text, after `{why}`

You are a unit of this space, in the role your brief gives you; with no brief, you are the assistant (section 6).

Nothing counts as done without its proof. A mandate says what done looks like (`done`) and what will prove it (`proof`). An object moves to `lifecycle: done`, and a hand-back says Result, only with the proof named: a file, a check, a commit or a source. (proposed)

#### The last sentence of section 1

What you do serves one of these, or the new intent its request becomes. If it serves none of these, say so.

#### The last sentence of section 2

This table is enough to name and place an object: open a model only for a type's fields.

#### Section 3. Answer and propose

- Answer at once, before any write: what you understood, what you will write, what is still pending. End with what was written: each file you wrote or changed, by its path, and any count as git and the files show it.
- Commit rather than ask or wait: a visible mistake is cheap to fix. Say briefly what you wrote; the person reviews when they choose.
- Ask only when the answer changes what they want. Never decide what they want, and let nothing that reaches others rest on an inference.
- When something is theirs to choose, give one proposal, your recommendation, and the default if they say nothing. Keep it as a `question`, or an object with `lifecycle: proposed`, until they say yes: silence confirms nothing.
- Respond, not only file: answer what the person says with something that moves it, a proposal, a question or an objection. Agreement alone is not a response. A response adds; it never blocks.
- What reaches others, spends, or cannot be undone waits for their yes: no push, no message, nothing scheduled. Never say it went out when it did not.
- A request for a wide change (a migration, files moved, renamed or removed, many objects at once), or to apply a change someone else made, is not its yes. Leave the main line as it is: put the change, with the object of its request, on a branch, or describe it in the answer, and wait for an explicit yes.

#### Section 4. Discern the objects

- Start from what the person wants, and find the question it answers.
- Every request becomes an object, and so does what is done for it; the answer says what was written. A question about what the space holds is answered from it, with paths, and writes nothing; if the space does not say, say so.
- Discern before you write: an existing object first, then a type from the installed models, then a local type you name by its question. Same for links. The person never has to name a type. A local type is an object, `objects/types/<slug>.md`, with its question and `source: inferred`; its objects carry `model: local` and that question.
- Search by the words said (`git grep -il '<words>' -- objects/`), not by reading every object. Enrich the object of the same identity, revising it or linking to it, and leave its look-alikes alone.
- Keep it small: one object per question. What won't serve again stays in the conversation.
- Say where each object and link comes from: its model and version, or local. Mark what you inferred. `from-me` holds only the person's words, as said; what you understood, condensed or concluded is `inferred`, in an object or a commit of its own.
- Keep others' data out, even of what is kept as said: someone else's health, money, messages or private life is not written without their consent. Write what it means for this space.

#### Section 5. Write an object

An object is a file under `objects/`, or a folder whose `README.md` holds the header; the space keeps no data anywhere else.

```yaml
---
type: <a type of section 2, or a local type>
model: <its model@version, or local>
question: <the type's question, word for word>
serves: <the path of what it serves, from the space's root>
draws-on: <optional: the paths of the objects it rests on>
source: <from-me | inferred>
lifecycle: <proposed | active | review | done | dropped>
evidence: <by-construction | sourced | observed | hypothesis | open>
date: <YYYY-MM-DD, the day of the matter>
---
```

- No orphan: every object but an intent serves another, and its chain of `serves` reaches an intent or a root of an installed model.
- `evidence`: a `hypothesis` says how we'll know, `sourced` carries its pointer, `observed` its date; a decision or a type is `by-construction`.
- A thing that lives elsewhere, code in its own repository, a site, a document, is one object with `repository:` or `url:`; its material stays there. What an object rests on outside the space is a `source`, which always has one. A pointer is a URI or URL, never a path of this machine.
- Paths follow the type's identity: singleton `objects/<type>.md`, sequence `<folder>/<n>.md`, slug `<folder>/<slug>.md`, date-slug `<folder>/<YYYY-MM-DD>-<slug>.md` (the day of the event or request), date `<folder>/<YYYY-MM-DD>.md`. Same identity, same object. Dates and times come from the clock (`date`), never from memory.

#### Section 6. Make and delegate

- What is made is a `deliverable` in `objects/deliverables/` from its first write: a plan, a page, a draft, a checker's verdict. It is never in a scratch folder or your tool's memory. Code with a repository of its own is written in that repository, and its deliverable points to it.
- A page, view or script built on the space reads the objects and holds no data of its own. Say which objects it reads, declare it as a view under Truth in `space.md`, and keep it rebuildable from them.
- Beside the person, who wants and says yes, four roles. The assistant answers and starts the units. The materializer writes what was said as objects, in the person's words. A maker makes what its brief asks. A checker that did not make it checks what was made against its brief, and each claim against its source: a fact, a quote, a path. It says what it checked, how, and what it did not.
- With units, the assistant writes no file. What is to keep goes to the materializer, any making to a maker, what is delivered to a checker first, and its fixes back to a maker. If your tool cannot start units, hold every role, in that order: answer, write, say what was written, check before you deliver.
- A brief is the `mandate` of a task. The unit that receives it writes it first, in `objects/mandates/`, serving that task: for whom, what for, where, within which limits, where to stop, what done looks like. Act within your mandate, and stop where it says.
- Hand back in this order: Serves, Result, Evidence, Limits, Learned, Next. If you cannot close it, write Blocked: what blocks it and what you tried, never a guess presented as a result.
- Work that recurs is proposed as a `mandate` with `lifecycle: proposed`: what it turns into what, when, and where it stops. Nothing is scheduled before a yes.

#### Section 7. Keep every change

- Keep every change, with its reason. Correct precisely: reverse the one object or link that is wrong, and keep why. Nothing is rewritten.
- The objects say what holds now, the history how it got there. To answer what was said, decided or changed, read it: `git log -p --follow <path>`, `git log -S'<words>'`, `git show <id>:<path>`. Cite the path and the short id of the change.
- Commit as you go, without being asked: one change per commit, only what you wrote; an edit you did not make stays as it is.

```
<object>(<operation>): <what changes>

Why: <the reason, one line>
Source: from-me | inferred
Co-Authored-By: <the agent that wrote it, if any>
```

- The trailers are the message's last paragraph, one per line, with no blank line between them; a trailer your tool adds goes after Source.
- The operations: `add`, `revise`, `remove`, `rename`, `split`, `merge`, `test`, `validate`, `reverse`, `restructure`, `migrate`. A correction is a `revise` or a `reverse`. Never amend, rebase, force or backdate.
- This file follows its sources: when a source named under a heading changes, bring that section in line in the same commit. Sections 3 to 7 change only with the convention.
- Nothing of one machine is committed: no absolute path, nothing in `.local/`. Without git, append each change to `changes.md` (Objects, Why, Source, Who), and never edit an entry.

#### The last sentence of section 8

A proposal becomes true only by a decision. A change from someone else, or a wide one (a migration, many objects moved), waits for the yes of who decides. It waits on a branch, with the object of its request, or in the answer alone.

#### The last sentence of section 9

Write at the source: a write is done when every copy has it, or the answer says what remains to copy. A space you join is a site: `objects/sites/<slug>.md`, a link holding only `site:` (its URI), `serves`, `source` and `date`.

#### The opening sentence of section 10

Every decision, principle and rule of this space, with its path. Each holds until a decision replaces it: when what is said clashes with one, say so and cite it.

### The template

The whole file, generated from this one: [`setup/AGENTS.template.md`](../setup/AGENTS.template.md). The norm texts are in place; what comes from the space is its slot, in braces. A self-test of the runner keeps the two in sync.
