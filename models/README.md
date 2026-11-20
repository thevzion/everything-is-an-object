# Models

Status: candidate. The core is at version `0.1`, The VZion's other models at `0.2`. The trials of
Convention 0.4 start from the core alone and have not run yet
([trial 33](../tests/trials/33-vertical-slice.md)); [trial 9](../tests/trials/09-placement.md)
tested the seven types `organization@0.1` started with.

## What a model is

A model is a set of types, each with its question, its folder, its identity and its horizon, plus
views, checks and a version. The structure knows none of them: it only knows that an object has a
type, and that a type asks a question ([structure](../convention/structure.md)).

| Property | What it means |
|---|---|
| **Not a template** | A template is copied, then drifts. A model is declared ("conforms to `goals@0.2`") and can evolve. A copy to duplicate (in Notion, for example) is called a template. |
| **Declared** | A space declares its models in `space.md`, each with its version, next to the version of the convention ([an example](https://github.com/thevzion/source/blob/main/space.md)). |
| **Composes** | A space takes the models it needs, on top of the core. A model can include others, as a package depends on packages. |
| **Named in full** | Always "the Organization model", "the Core model". Never "model" alone, which also means an AI model. |

### Everything is a question

A model carries types, views and checks. All three are questions; so are measures and routines
([questions](../convention/questions.md)).

| | The question | Who answers | What comes out |
|---|---|---|---|
| **type** | what an object answers: "What do we want now?" | the person, with their agent, which marks what it inferred | an object: the source |
| **view** | what someone needs to know: "Where is goal 2?" | a computation, or a pure agent | a projection, regenerated when a source changes |
| **check** | what should be true: "Does every goal say how we'll know?" | a computation, or a decision model | yes or no, or a distribution |
| **measure** | how much: "What share was inferred?" | a computation | a number |
| **routine** | a question asked on its own, on a trigger, under a mandate | an agent | a change, with its trace |

Answer with the cheapest thing that suffices: a computation, then a decision model, then a writing
model, then the person. Checks signal; they never block ([tests](../tests/README.md)).

## The core

Every space has the [Core model](core/model.md), installed by default: eleven types, the path of any
piece of work, from what someone wants to what was learned. With the core alone, an agent can do
the whole of a piece of work.

| Type | Question |
|---|---|
| `intent` | What was asked, in the person's words, and what came of it? |
| `question` | What are we still asking? |
| `decision` | What did we choose, why, and who answers for it? |
| `hypothesis` | What do we think is true, and how will we know? |
| `project` | What are we building for it? |
| `task` | What are we doing next? |
| `mandate` | Who, person or intelligence, is asked to do what, within which principles, and where must they stop? |
| `deliverable` | What comes out, and is it done? |
| `result` | What happened? |
| `learning` | What did we understand that changes what's above? |
| `source` | Where does it come from, and when did we read it? |

**From 0.3.** `loop@0.1`, `work@0.1`, the `source` of `knowledge@0.1` and the `mandate` of `agreements@0.1` became `core@0.1`, with the
same type names and questions. A space migrates by one `migrate` change that rewrites `model:` in
each header, and moves `schedule` to `goals@0.2`.

## Add when you need it

The VZion's models. A model is installed by asking for it: [`setup/install.md`](../setup/install.md)
is the prompt that does it, and regenerates the table of types in `AGENTS.md`. These families were
first found in a real workspace built by intuition, before any of this was written down.

| Model | Its question | Types | Add it when |
|---|---|---|---|
| [Purpose](purpose/model.md) | Why, and toward what? | `problem`, `why`, `mission`, `principle`, `vision`, `philosophy` (optional) | the space wants to say why it exists, and toward what |
| [Goals](goals/model.md) | What do we want to make true, and how will we know? | `goal`, `strategy`, `schedule` | a want lasts beyond one piece of work, or the work needs a schedule |
| [Agreements](agreements/model.md) | Who may do what, and what have we promised? | `rule`, `commitment`, `skill`, `agent` | other people, agents or routines act in the space, or promises are made |
| [Knowledge](knowledge/model.md) | What do we know, and what do we keep? | `document`, `material`, `person`, `journal`, `term` | the space keeps writings, things collected, contacts, a journal or its own words |
| [Capital](capital/model.md) | What can the person do now that they couldn't before? | `capability` (private) | a person wants to see what they can now do; in a home only |

Two assemblies, The VZion's distribution:

| Model | Includes | For |
|---|---|---|
| [Organization](organization/model.md) | the core, Purpose, Goals, Agreements; Knowledge if needed | any group that wants something, from one human to a company |
| [Home](home/model.md) | Organization, Knowledge, Capital | a person's life: the space of an organization of one |

## Make your own

### Local types and links

When no installed type fits, the agent creates a **local type**, named by its question, without the
person naming it. Links follow the same rule: first the existing kinds (`serves`, answers,
replaces), else a local kind with its meaning (depends on, blocks, contradicts). "Contradicts" is
precious: the explicit makes contradictions detectable.

**Placement order**, reuse before creating: revise an existing object, or add a link to it; else a
type from the installed models; else a local type already created; else a new local type; and if
the choice changes what the person wants, one question.

- **A local type is an object**: `objects/types/supplier.md` holds its question, horizon and fields, versioned like the rest ([where-local-types-live](https://github.com/thevzion/source/blob/main/objects/questions/where-local-types-live.md)).
- **Restraint**: it asks a question no installed type asks. Otherwise it is a field, a link or a view.
- **Desire paths**: let people walk, then pave the paths they made. The models grow from use, not from our guesses. Only type definitions are shared, on agreement, never objects.
- **Promotion**: a local type stays in its space, named by its question; when the same question returns in other spaces, it is proposed as a seed; when a seed serves in several spaces and has a horizon, it enters a model, in a new version, by a decision. Its objects then migrate. A role that emerges is promoted the same way ([roles](../convention/roles.md#roles-that-emerge)).

### Migrations

A migration is a change (`migrate`), proposed by the agent and accepted by the person, because it is
wide: from `local:supplier` to `agreements@0.3:vendor`, twelve objects, and why. History stays
whole; the current state lives in the new model. Upgrading a model's version takes the same path
([model-version-migration](https://github.com/thevzion/source/blob/main/objects/questions/model-version-migration.md)),
as from 0.3 above. A migration can split or merge; it rewrites internal links in the same change,
and the old URI must stay resolvable ([uri-on-type-change](https://github.com/thevzion/source/blob/main/objects/questions/uri-on-type-change.md)).

### When a type enters a model

**Entry rule** (candidate): a type answers a question no other type asks, serves in several
spaces, and has a horizon. Otherwise it is a field of an existing type, or a view. A set of types
that speaks not of what we want but of a thing made is another model (Game, for example).

The verdicts so far: a philosophy is an optional type of Purpose, a term a type of Knowledge, a
question a type of the core, a commitment a type of Agreements, capability the Capital model; a
manifesto is a view, rituals a field of the schedule, refusals a field of the strategy. Still to
test: a mechanism ("What turns what into what?"), a type or a field of rules. No inheritance
between types, to start: models include each other, objects link
([type-inheritance](https://github.com/thevzion/source/blob/main/objects/questions/type-inheritance.md)).

### Find what's still implicit

Ask of each sentence: "Which question does this answer?" A sentence with no answer is noise, or a
missing type. Between spaces, on agreement only, the emergence of local types and corrections by
type, added up, tell which questions are ambiguous and which models are missing
([measures](../convention/views.md)).

### Ideas, not models

Ideas only: none of these is a model, and no type is written for them. Each line gives the
questions such a model might ask. Game has a first sketch, and other seeds are listed, in
[seeds](seeds.md).

- **Game**, from the MDA frame (mechanics, dynamics, aesthetics): Which rules does the player act with? What happens when people play by them? What does the player feel?
- **Product**: Who is it for? What does it change for them? What do they use, and what do they leave?
- **Research**: What do we want to find out? What did we try? What does the evidence say?
- **Writing**: What is the piece about, in one sentence? Who reads it? What is each part for?
- **Brainstorm**: What are we looking for? Which ideas came? Which do we keep, and why?

Open, in The VZion's source: where a model lives and how a space references it
([where-a-model-lives](https://github.com/thevzion/source/blob/main/objects/questions/where-a-model-lives.md)),
the format of a model and of a seed
([model-and-seed-format](https://github.com/thevzion/source/blob/main/objects/questions/model-and-seed-format.md)),
a model included twice in different versions
([model-included-twice](https://github.com/thevzion/source/blob/main/objects/questions/model-included-twice.md)),
whether a deliverable is a type or a link
([deliverable-type-or-link](https://github.com/thevzion/source/blob/main/objects/questions/deliverable-type-or-link.md)),
and the name of this library
([standard-library-name](https://github.com/thevzion/source/blob/main/objects/questions/standard-library-name.md)).
