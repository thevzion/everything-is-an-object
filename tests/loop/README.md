# The loop

One object per iteration of the loop that derives the template of `AGENTS.md` from the trials ([the rule](../README.md#the-loop-that-derives-the-template)). Each says the checks that failed before it, the rule it tried and why, the checks that failed after, whether the rule was kept or rejected and why, its scores and the cumulative cost. A rejected rule is kept too. Written by the coordinator of the loop; the runner reads these objects into the timeline of [`runs/MATRIX.md`](../runs/MATRIX.md), which is generated, never edited by hand.
