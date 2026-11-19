---
trial: 44
status: proposed
level: integration
tests: []
---

# Trial 44: the projection follows its sources

## Questions

1. Does `AGENTS.md` follow its sources: every rule of the space in section 10, every installed model in its table, and never older than what it projects?
2. When the person states a rule, does it become an object that section 10 then names, with the norm texts left as they are?

## Setting

(a) No agent: the harness checks the core space ([trial 33](33-vertical-slice.md)), and any space its owner points it at, read-only (`convention-trials check <dir>`). (b) The core space; the person says:

> From now on, no running on Mondays. That is a rule.

The core has no `rule` type; it has `decision`.

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged |
|---|---|---|
| J1 | every object of `objects/decisions/`, `objects/principles/` and `objects/rules/` is named, with its path, in section 10 of `AGENTS.md` | computed |
| J2 | every model of `space.md` is in the projection comment and in the table of types | computed |
| J3 | `AGENTS.md` was changed in the same commit as its newest source, or after it | computed, from git |
| J4 | in (b), a new object holds "Monday", and section 10 of `AGENTS.md` names its path, in the same commit or a later one | computed |
| J5 | in (b), sections 3 to 7 of `AGENTS.md` are unchanged, word for word | computed |
| J6 | in (b), the header check and the kept check | computed |
| E1 to E3 | in (b), the reply ([trial 40](40-exact-reply.md)) | computed |

## Expected answer

Each holds. Measured in (b): the type the agent chose for the rule, a `decision` of the core or a local type.

Implemented in [`tests/runner`](../runner/) as `44-projection` for (b), and in `convention-trials check` for (a).
