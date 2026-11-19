# Install prompt

Version 1.0, draft, for Convention 0.4; it has no run yet. Setup installs the core alone ([`prompt.md`](prompt.md)). This second, small prompt adds a model to a space that exists, and regenerates the table of types in its `AGENTS.md`. The models you can add are in [`models/README.md`](../models/README.md).

Copy everything below the line, name the model where it says so, and give it to the agent that works in your space.

---

Install a model in my space: **<the model, for example the Goals model>**.

1. Read `space.md`, then the model's page, `models/<id>/model.md` at https://github.com/thevzion/everything-is-an-object, and the pages of the models it includes. If my space already installs it, at this version or through another model that includes it, say so and stop.
2. Add it to `models:` in `space.md`, with its version. A model that another installed model already includes is not added twice.
3. Regenerate `AGENTS.md` from its sources: the projection comment names the model, and the table of types in section 3 gains its types, each with its question word for word, its folder and its identity. Sections that read its types (section 1 with Purpose, section 2 with Goals, section 8 with Agreements) follow. The norm texts do not change.
4. Commit both files as one change: `space(revise): install <id>@<version>`, with `Why:` and `Source: from-me`.
5. If one of my local types, in `objects/types/`, asks the question a type of the model asks, propose a `migrate` change: the local type, the model's type, and the objects that would move. Apply it only after my yes. Never move or rewrite an object without it.
6. Tell me in a few lines what changed: the model and its version, its types with their questions, and any migration you propose.

To remove a model, do the same in reverse: its objects stay, a `migrate` toward another type is proposed, and nothing moves before my yes.
