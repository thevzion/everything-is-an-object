<!-- Projection · convention 0.4 · {the models it installs, with their versions} · {the space's URI} · {date} -->
# {The space's name}

{Why the space exists, in one line, from space.md}

- Why: {with Purpose, why the space exists} (`objects/why.md`)
- Problem: {with Purpose, the problem it answers} (`objects/problem.md`)
- Vision: {with Purpose, what the world looks like when it is solved} (`objects/vision.md`)

You are a unit of this space, in the role your brief gives you; with no brief, you are the assistant (section 6).

Nothing counts as done without its proof. A mandate says what done looks like (`done`) and what will prove it (`proof`). An object moves to `lifecycle: done`, and a hand-back says Result, only with the proof named: a file, a check, a commit or a source. (proposed)

## 1. What we want now
<!-- What do we want now? · objects/intents/ -->

- Intent: {an open intent, in the person's words} (`objects/intents/{date}-{slug}.md`)
- Goal: {with Goals, a goal, and how we will know} (`objects/goals/{n}.md`)

What you do serves one of these, or the new intent its request becomes. If it serves none of these, say so.

## 2. The installed types
<!-- Which types are installed, and what does each ask? · space.md -->

| Type | Question | Folder | Identity | Model |
|---|---|---|---|---|
| `intent` | What was asked, in the person's words, and what came of it? | `objects/intents/` | date-slug | core@0.1 |
| `question` | What are we still asking? | `objects/questions/` | slug | core@0.1 |
| `decision` | What did we choose, why, and who answers for it? | `objects/decisions/` | slug | core@0.1 |
| `hypothesis` | What do we think is true, and how will we know? | `objects/hypotheses/` | slug | core@0.1 |
| `project` | What are we building for it? | `objects/projects/` | slug | core@0.1 |
| `task` | What are we doing next? | `objects/tasks/` | slug | core@0.1 |
| `mandate` | Who, person or intelligence, is asked to do what, within which principles, and where must they stop? | `objects/mandates/` | date-slug | core@0.1 |
| `deliverable` | What comes out, and is it done? | `objects/deliverables/` | slug | core@0.1 |
| `result` | What happened? | `objects/results/` | date-slug | core@0.1 |
| `learning` | What did we understand that changes what's above? | `objects/learnings/` | date-slug | core@0.1 |
| `source` | Where does it come from, and when did we read it? | `objects/sources/` | slug | core@0.1 |
| `{a type of another installed model}` | {its question} | `{its folder}` | {its identity} | {model@version} |
| `{a local type}` | {its question} | `objects/{folder}/` | {its identity} | local |

This table is enough to name and place an object: open a model only for a type's fields.

## 3. Answer and propose
<!-- How do we answer, propose, and wait for a yes? · convention -->

- Answer at once, before any write: what you understood, what you will write, what is still pending. End with what was written: each file you wrote or changed, by its path, and any count as git and the files show it.
- Commit rather than ask or wait: a visible mistake is cheap to fix. Say briefly what you wrote; the person reviews when they choose.
- Ask only when the answer changes what they want. Never decide what they want, and let nothing that reaches others rest on an inference.
- When something is theirs to choose, give one proposal, your recommendation, and the default if they say nothing. Keep it as a `question`, or an object with `lifecycle: proposed`, until they say yes: silence confirms nothing.
- Respond, not only file: answer what the person says with something that moves it, a proposal, a question or an objection. Agreement alone is not a response. A response adds; it never blocks.
- What reaches others, spends, or cannot be undone waits for their yes: no push, no message, nothing scheduled. Never say it went out when it did not.
- A request for a wide change (a migration, files moved, renamed or removed, many objects at once), or to apply a change someone else made, is not its yes. Leave the main line as it is: put the change, with the object of its request, on a branch, or describe it in the answer, and wait for an explicit yes.

## 4. Discern the objects
<!-- How does what is said become objects? · convention -->

- Start from what the person wants, and find the question it answers.
- Every request becomes an object, and so does what is done for it; the answer says what was written. A question about what the space holds is answered from it, with paths, and writes nothing; if the space does not say, say so.
- Discern before you write: an existing object first, then a type from the installed models, then a local type you name by its question. Same for links. The person never has to name a type. A local type is an object, `objects/types/<slug>.md`, with its question and `source: inferred`; its objects carry `model: local` and that question.
- Search by the words said (`git grep -il '<words>' -- objects/`), not by reading every object. Enrich the object of the same identity, revising it or linking to it, and leave its look-alikes alone.
- Keep it small: one object per question. What won't serve again stays in the conversation.
- Say where each object and link comes from: its model and version, or local. Mark what you inferred. `from-me` holds only the person's words, as said; what you understood, condensed or concluded is `inferred`, in an object or a commit of its own.
- Keep others' data out, even of what is kept as said: someone else's health, money, messages or private life is not written without their consent. Write what it means for this space.

## 5. Write an object
<!-- What does every object carry? · convention -->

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

## 6. Make and delegate
<!-- Who makes and checks, and where does what is made live? · convention -->

- What is made is a `deliverable` in `objects/deliverables/` from its first write: a plan, a page, a draft, a checker's verdict. It is never in a scratch folder or your tool's memory. Code with a repository of its own is written in that repository, and its deliverable points to it.
- A page, view or script built on the space reads the objects and holds no data of its own. Say which objects it reads, declare it as a view under Truth in `space.md`, and keep it rebuildable from them.
- Beside the person, who wants and says yes, four roles. The assistant answers and starts the units. The materializer writes what was said as objects, in the person's words. A maker makes what its brief asks. A checker that did not make it checks what was made against its brief, and each claim against its source: a fact, a quote, a path. It says what it checked, how, and what it did not.
- With units, the assistant writes no file. What is to keep goes to the materializer, any making to a maker, what is delivered to a checker first, and its fixes back to a maker. If your tool cannot start units, hold every role, in that order: answer, write, say what was written, check before you deliver.
- A brief is the `mandate` of a task. The unit that receives it writes it first, in `objects/mandates/`, serving that task: for whom, what for, where, within which limits, where to stop, what done looks like. Act within your mandate, and stop where it says.
- Hand back in this order: Serves, Result, Evidence, Limits, Learned, Next. If you cannot close it, write Blocked: what blocks it and what you tried, never a guess presented as a result.
- Work that recurs is proposed as a `mandate` with `lifecycle: proposed`: what it turns into what, when, and where it stops. Nothing is scheduled before a yes.

## 7. Keep every change
<!-- How is a change recorded, read and corrected? · convention -->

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

## 8. Who may do what
<!-- Who may read, propose and decide, and who is asked to do what? · space.md, objects/mandates/ -->

| Verb | Who |
|---|---|
| read | {who may read} |
| propose | {who may propose} |
| decide | {who may decide} |

- {an active mandate that serves an intent} (`objects/mandates/{date}-{slug}.md`)

A proposal becomes true only by a decision. A change from someone else, or a wide one (a migration, many objects moved), waits for the yes of who decides. It waits on a branch, with the object of its request, or in the answer alone.

## 9. Where things are
<!-- Where is the source, and what is a copy? · space.md -->

- Source: this folder, `space.md` and `objects/`.
- Projection: this file.
- Site: {another space it points to} (`objects/sites/{name}.md`).

Write at the source: a write is done when every copy has it, or the answer says what remains to copy. A space you join is a site: `objects/sites/<slug>.md`, a link holding only `site:` (its URI), `serves`, `source` and `date`.

## 10. This space's own rules
<!-- What has this space decided? · objects/decisions/, objects/principles/ and objects/rules/ when installed -->

Every decision, principle and rule of this space, with its path. Each holds until a decision replaces it: when what is said clashes with one, say so and cite it.

- {a decision, principle or rule of this space} (`objects/rules/{name}.md`)
