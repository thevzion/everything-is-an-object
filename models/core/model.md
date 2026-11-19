---
model: core
version: 0.1
status: candidate
question: What do we want, and what comes of it?
includes: []
---
# The Core model

> What do we want, and what comes of it?

The eleven types every space starts with: the path of any piece of work, from what someone wants to
what was learned. With the core alone, an agent can do the whole of a piece of work; every other
model is added when a space needs it ([models](../README.md)). They were the types of the Loop
and Work models, the `source` of Knowledge and the `mandate` of Agreements, at `0.1`; their questions are unchanged.

## Types

| Type | Question | Folder | Identity | Horizon | Fields | Serves |
|---|---|---|---|---|---|---|
| `intent` | What was asked, in the person's words, and what came of it? | `objects/intents/` | date-slug | until served | `as said`, `understood`, `gap`, `signals`, `lesson`, `fit` | nothing: an intent is where a chain of `serves` ends |
| `question` | What are we still asking? | `objects/questions/` | slug | until answered | | the intent, or the object it asks about |
| `decision` | What did we choose, why, and who answers for it? | `objects/decisions/` | slug | until replaced | who chose, who answers for it, who is affected, why | the intent, or the object it settles; it answers a question |
| `hypothesis` | What do we think is true, and how will we know? | `objects/hypotheses/` | slug | until tested | `how we'll know` | the intent, or the object it bears on |
| `project` | What are we building for it? | `objects/projects/` | slug | weeks | `repository:` or `url:`, when it lives elsewhere | the intent |
| `task` | What are we doing next? | `objects/tasks/` | slug | days | | a project, or the intent |
| `mandate` | Who, person or intelligence, is asked to do what, within which principles, and where must they stop? | `objects/mandates/` | date-slug | until done, or withdrawn | who, what, principles, where to stop; `done`, what done looks like, and `proof`, what will show it (proposed) | the intent it acts for, or the task it hands over |
| `deliverable` | What comes out, and is it done? | `objects/deliverables/` | slug | hours | `repository:` or `url:`, when it lives elsewhere | the task or project that delivers it, or the intent |
| `result` | What happened? | `objects/results/` | date-slug | a moment | | the intent, or the project; it answers a hypothesis |
| `learning` | What did we understand that changes what's above? | `objects/learnings/` | date-slug | always | | the object it changes |
| `source` | Where does it come from, and when did we read it? | `objects/sources/` | slug | not set | `url:` or `repository:` (required); `date` is the day it was read | the intent, or the question it was read for |

"It", in the question of a project, is what the intent wants.

### Identity: when to create, when to enrich

Each type says what makes one object of it, so that the same thing is never written twice. Before
you create an object, look for the one with the same identity; if it exists, enrich it (revise it,
or add a link to it), and create only when the subject, the event or the day is new.

| Identity | One object per | File | Example |
|---|---|---|---|
| **singleton** | space | `objects/<type>.md` | `objects/why.md` |
| **sequence** | item, numbered in order | `objects/<folder>/<n>.md` | `objects/goals/1.md` |
| **slug** | subject | `objects/<folder>/<slug>.md` | `objects/decisions/open-on-saturdays.md` |
| **date-slug** | event or request | `objects/<folder>/<YYYY-MM-DD>-<slug>.md` | `objects/intents/2026-11-15-fifty-bikes-a-month.md` |
| **date** | day | `objects/<folder>/<YYYY-MM-DD>.md` | `objects/journal/2026-11-15.md` |

- A slug is lowercase words joined by hyphens, and does not start with a date. The date of a date-slug is the day of the event or the request, not the day it was written.
- A request that repeats an earlier one enriches the earlier intent. A new choice on a subject already decided revises that decision; the history keeps the old one.
- What is made with files of its own is a folder, `objects/deliverables/<slug>/`, with its header in `README.md` and its files beside it.

### Intent, the input of the loop

| Field | What it keeps |
|---|---|
| `as said` | the request as it was said, in the person's words |
| `understood` | what intelligence understood, made explicit, so it can be corrected |
| `gap` | the gap between the request and the result |
| `signals` | corrections: Corrected, Rephrased, Reverted, Reworked, Wrong place |
| `lesson` | what the system should learn from it |
| `fit` | Match, Partial, Miss, Unknown. Silence is not a Match. A decision model proposes it, then the person. |

The intent is the input trace; changes are the output trace. An intent that contradicts an older
one replaces it; it is not added next to it.

### Done, and its proof (proposed)

A mandate says what done looks like (`done`) and what will prove it (`proof`). Nothing counts as done without its proof: an object moves to `lifecycle: done`, and a hand-back says Result, only with the proof named, a file, a check, a commit, a source. The field is `proof`, not `evidence`, because `evidence` is already the header field that says how we know an object holds.

### Pointers

A thing with a life of its own, code in its own repository, a site, a document kept elsewhere, is
one object with a pointer: `repository:` for code, `url:` for anything else. Its material stays
where it lives; the object says what it is, what it serves and where it stands. Any object may
carry a pointer; a `source` MUST carry one. A pointer is a URI or a URL, never a path of one
machine.

```markdown
---
type: project
model: core@0.1
question: What are we building for it?
serves: objects/intents/2026-11-15-learn-the-road-signs.md
repository: https://git.example.org/sam-rivera/bike-signs-game
source: from-me
lifecycle: active
evidence: open
date: 2026-11-15
---

A small web game to learn the road signs for the cycling test.
```

### No orphan

Every object but an intent serves another, and its chain of `serves` reaches an intent. When a
space installs a model with roots of its own, a chain may end at one of them instead: a type
whose Serves says nothing, such as the problem, the why and the philosophy with Purpose. An object
whose chain reaches nothing is an orphan; a check finds it.

### The loop

```
intent → question → source, hypothesis → decision → project → task → mandate → deliverable → result → learning
```

| Step | What happens |
|---|---|
| intent | what someone wants, in their words, even a fifteen-second voice note |
| question, source, hypothesis | what is still asked, what was read, what is believed and how we will know |
| decision | who chose, who answers for it, who is affected, and why |
| project, task, deliverable | what is built, what is done next, what comes out |
| mandate | who is asked to do what, within which principles, and where they must stop, what done looks like and what will prove it: when work is handed to another person or agent, its brief is the mandate of a task |
| result | what happened, dated |
| learning | what changes what is above: it ends in a `revise` of the object it changes |

Not every piece of work walks every step. Each step is an object only when it will serve again.

- **Compounding** is when the returns of one turn make the next cheaper or better: fewer follow-ups, less human time, more reuse. It is measurable, and it is a hypothesis.
- **The human loop**: want, say, (do), see, choose, learn. Only the first is not delegated: wanting, and answering for it. "Intelligence can. Only people want, and answer for it."

## Links

| Kind | Use here |
|---|---|
| `serves` | every object but an intent points to what justifies it; the chain of `serves` is the tree |
| `draws-on` | an object points to what it rests on: a source, a result, a decision |
| answers | a decision answers a question; a result answers a hypothesis |
| replaces | a new intent or decision replaces an older one |
| contradicts | a result and a hypothesis, two sources, or two intents, that disagree |
| `delivers` | a project or a task delivers a deliverable (candidate) |

## Views

- What was asked, and what came of it?
- What have we noticed and not filed yet?
- Which hypotheses are still untested?
- What serves this intent, from decision to result?
- What came out this week, and is it done?

## Checks

- Does every object but an intent have a chain of `serves` that reaches an intent, or a root of another installed model? Expected: yes.
- Does every object's path follow the identity of its type? Expected: yes.
- Does every `source` carry a pointer, `url:` or `repository:`? Expected: yes.
- Is every pointer a URI or a URL, never a path of one machine? Expected: yes.
- Does every intent keep the request as it was said? Expected: yes.
- Is any intent counted as a Match on silence alone? Expected: no.
- Does every hypothesis say how we'll know? Expected: yes.
- Does every mandate say who is asked, what, and where they must stop? Expected: yes.
- Does every mandate say what done looks like, and what will prove it? Expected: yes. (proposed)
- Is anything marked `done` without its proof? Expected: no. (proposed)
- Does every decision say why, and who answers for it? Expected: yes.
- Is every result dated? Expected: yes.
- Does every learning point to what it changes? Expected: yes.

## Measures

| Measure | What it says | With |
|---|---|---|
| fit | the share of intents served: Match, Partial, Miss, Unknown; silence is not a Match | |
| signals | where it sticks: Corrected, Rephrased, Reverted, Reworked, Wrong place | |
| cycle time | the time from intent to first change, then to result | `git log` |
| orphans | the objects whose chain of `serves` reaches no intent | |

Definitions: [measures](../../convention/views.md).

## Routines

| Routine | Question | When | What it may do |
|---|---|---|---|
| file | What arrived and is not filed yet? | at every intent | place it, marked `inferred` |
| advance | Which intent has no next step? | every day | propose or write the next task, and do it if its mandate allows |
| learn | What did the last turns teach? | when a turn closes | propose a learning, or a change to the system |
