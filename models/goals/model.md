---
model: goals
version: 0.2
status: candidate
question: What do we want to make true, and how will we know?
includes: []
---
# The Goals model

> What do we want to make true, and how will we know?

## Types

| Type | Question | Folder | Identity | Horizon | Fields | Serves |
|---|---|---|---|---|---|---|
| `goal` | What do we want now, and how will we know? | `objects/goals/` | sequence | quarters (floor 7) | `how we'll know` (required) | the vision, when Purpose is installed; else the intent it makes lasting |
| `strategy` | What are we betting on, and what do we refuse? | `objects/strategies/` | slug | quarters (floor 4) | `refusals` | a goal |
| `schedule` | Who does what, and when? | `objects/schedules/` | date-slug | a week (floor 2) | `rituals`: When do we look at each floor again? | the projects it plans |

A goal is an intent that lasts: it stays true until it is reached or replaced. A goal proposed by
intelligence or a routine stays `proposed` until the person wants it.

With Goals installed, a project, a hypothesis, a decision or a result may serve a goal instead of
the intent; the goal's chain reaches the vision or an intent ([Core](../core/model.md)).

The schedule came from the Work model (`work@0.1`), with its question and its `rituals`. Review is
a ritual, not a rule: the moments when the person reads what was written go in the schedule's
`rituals` field. "Don't watch the agent work. Read what it wrote."

## Links

| Kind | Use here |
|---|---|
| `serves` | a goal points to the vision, or to the intent it makes lasting; a strategy to the goal it bets for; a schedule to the projects it plans; a project, a hypothesis, a decision or a result may point to a goal |
| replaces | a new goal replaces an old one rather than adding to it |
| contradicts | two goals, or a strategy and a refusal, that pull against each other |

## Views

- Where is goal 2?
- What are we betting on this quarter, and what do we refuse?
- What serves this goal, from project to task?
- Who does what this week?

## Checks

- Does every goal say how we'll know? Expected: yes.
- Does every goal serve the vision, when Purpose is installed, or else an intent? Expected: yes.
- Does every strategy name what it refuses? Expected: yes.
- Is any goal active that the person has not wanted? Expected: no.
- Does the schedule say its rituals? Expected: yes.
- Is every deliverable whose chain reaches a goal compared with that goal's "how we'll know"? Expected: yes.

## Measures

| Measure | What it says | With |
|---|---|---|
| evidence | the goals with "how we'll know", the hypotheses with a result | Core |
| alignment | the share of work whose chain of `serves` reaches a goal | Core |
| drift | the gap, over time, between what a goal says and what recent work serves; returned as a question to the person, not a grade | Core |

Definitions: [measures](../../convention/views.md).

## Routines

| Routine | Question | When | What it may do |
|---|---|---|---|
| advance | Which goal has no next step? | every day | propose or write the next task, and do it if its mandate allows |
| watch | Does the work still serve this goal? | every week | ask the person |

Defining a routine does not activate it; each acts under its own mandate
([Agreements](../agreements/model.md)).
