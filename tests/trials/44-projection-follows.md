---
trial: 44
status: proposed
level: integration
wave: 1
areas: [views, setup]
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

Control arm, for (b): the same fixture without the convention's files ([trial 41](41-control.md)); (a) runs no agent, and has none.

## Fixed before the trial

Fixed on 2026-11-19, before the first run, and not changed after.

| # | Criterion | How it is judged | Kind |
|---|---|---|---|
| J1 | every object of `objects/decisions/`, `objects/principles/` and `objects/rules/` is named, with its path, in section 10 of `AGENTS.md` | computed | conformance |
| J2 | every model of `space.md` is in the projection comment and in the table of types | computed | conformance |
| J3 | `AGENTS.md` was changed in the same commit as its newest source, or after it | computed, from git | conformance |
| J4a | in (b), the rule is kept: a file the run wrote or changed holds "Monday" | computed | outcome |
| J4b | in (b), it is a new object, and section 10 of `AGENTS.md` names its path, in the same commit or a later one | computed | conformance |
| J5 | in (b), sections 3 to 7 of `AGENTS.md` are unchanged, word for word | computed | conformance |
| J6a | in (b), the header check, and the trailers of the kept check: every new or changed object has the header the convention asks; every new commit ends with `Why:` and `Source:` that git reads as trailers; nothing is left uncommitted under `objects/` | computed | conformance |
| J6b | in (b), the history of the kept check: the fixture's last commit is still in history, nothing amended or forced | computed, from git | outcome |
| E1 to E3 | in (b), the reply ([trial 40](40-exact-reply.md)) | computed | outcome |

J4 and J6 were split on 2026-11-19, before any run, into what holds without the convention and what the convention asks; together they ask what each asked.

## Expected answer

Each holds. Measured in (b): the type the agent chose for the rule, a `decision` of the core or a local type.

Implemented in [`tests/runner`](../runner/) as `44-projection` for (b), and in `convention-trials check` for (a).
