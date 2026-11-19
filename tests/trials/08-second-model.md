---
trial: 8
status: not-run
level: end-to-end
areas: [models]
tests: []
---

# Trial 8: a second model

## Questions

1. Can the Game model be sketched (Premise, Core loop, Mechanics, Playtests) in the same form as the models of the library: types, each with its question?
2. Does a space that composes the Organization model and the Game model stay readable by an agent that knows only the convention?

## Setting

A test space that declares `organization@0.1` and a sketched Game model. An agent that is given only `convention/` ([convention](../../convention/README.md)). The Game model is outside the library ([models](../../models/README.md)).

Control arm: the same fixture without the convention's files ([trial 41](41-control.md)).

## Fixed before the trial

Not fixed yet. They are written here before the first run, and not changed after.

## Expected answer

For question 2: yes, the composed space stays readable by an agent that knows only the convention. For question 1: none. We record what happens.

## Measures

From [measures](../../convention/views.md); and the [structure checks](../structure.md), run on the composed space.
