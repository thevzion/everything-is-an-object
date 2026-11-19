---
model: purpose
version: 0.2
status: candidate
question: Why, and toward what?
includes: []
---
# The Purpose model

> Why, and toward what?

## Types

| Type | Question | Folder | Identity | Horizon | Fields | Serves |
|---|---|---|---|---|---|---|
| `philosophy` (optional) | How do we see things, beyond us? | `objects/philosophy.md` | singleton | not set | | nothing; it sits above the why |
| `problem` | What is wrong today, and for whom? | `objects/problem.md` | singleton | until solved | | nothing |
| `why` | Why do we exist? | `objects/why.md` | singleton | years | | nothing, or the philosophy if there is one |
| `mission` | What do we do, and for whom? | `objects/mission.md` | singleton | years | | the why |
| `principle` | How do we act, whatever happens? | `objects/principles/` | slug | years | | the why |
| `vision` | What does the world look like if we succeed? | `objects/vision.md` | singleton | years (floor 8) | | the why |

The problem and the why serve nothing: they are this model's roots. With Purpose installed, a
chain of `serves` may end at one of them instead of at an intent ([Core](../core/model.md)).

## Links

| Kind | Use here |
|---|---|
| `serves` | a mission, a principle or a vision points to the why |
| replaces | a new why or vision replaces the old one; the old one stays in history |
| contradicts | two principles that pull against each other; the explicit makes it visible |

## Views

- What do we stand for, in one page? (A manifesto is this view, not a type.)
- How has our why changed, and why?

## Checks

- Does the space state its problem and its why? Expected: yes.
- Does every mission, principle and vision serve the why? Expected: yes.
- Does any principle contradict another? Expected: no; if yes, it is a question for the person.

## Measures

None of its own. The structure measures apply, mostly gaps and tensions: objects without
`serves`, and "contradicts" links ([measures](../../convention/views.md)).

## Routines

None from the routine table.
