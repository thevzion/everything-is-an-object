---
model: knowledge
version: 0.2
status: candidate
question: What do we know, and what do we keep?
includes: []
---
# The Knowledge model

> What do we know, and what do we keep?

## Types

| Type | Question | Folder | Identity | Horizon | Fields | Serves |
|---|---|---|---|---|---|---|
| `document` | What have we written down to keep? | `objects/documents/` | slug | not set | | what it was written for, or the intent |
| `material` | What did we collect that might serve later? | `objects/materials/` | slug | not set | kind: idea, observation | what it might serve, or the intent |
| `person` | Who do we know, and in what role? | `objects/people/` | slug | not set | role | what they take part in, or the intent |
| `journal` | What happened, day by day? | `objects/journal/` | date | not set | date | nothing: each day is a root |
| `term` | What do we mean by our words? | `objects/terms/` | slug | not set | | what it is used in, or the intent |

`source` moved to the [Core](../core/model.md) in `core@0.1`, with its question unchanged: every space has it.

Horizons are not set yet for these types, though the entry rule asks for one
([models](../README.md#when-a-type-enters-a-model)).

- A `person` is a contact, not a member. Members of a space (who reads, proposes, decides) belong to the structure, in `space.md` ([people-members-or-contacts](https://github.com/thevzion/source/blob/main/objects/questions/people-members-or-contacts.md)).
- An idea noticed in passing is a `material`; there is no Issues type ([issues-type-or-view](https://github.com/thevzion/source/blob/main/objects/questions/issues-type-or-view.md)).
- Resources in the sense of files belong here; means (money, time, attention) do not ([means-model](https://github.com/thevzion/source/blob/main/objects/questions/means-model.md)).

## Links

| Kind | Use here |
|---|---|
| `draws on` | an object or a projection points to the document it rests on, or to a `source` of the core (candidate) |
| `serves` | optional: a document points to what it was written for |
| contradicts | two documents, or a document and a claim, that disagree |

## Views

- What do our sources say about this, and where?
- What did we collect on this subject that might serve now?
- What happened this month?

## Checks

- Is any `person` a member of the space? Expected: no.
- Does any document answer more than one question? Expected: no; a growing object often hides several.

## Measures

None of its own. Three structure measures read this model well: use (the objects others draw on,
and those read but never drawn on), context (the share of what was read that is drawn on) and size
([measures](../../convention/views.md)).

## Routines

None from the routine table.
