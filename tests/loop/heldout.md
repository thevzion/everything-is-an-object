---
loop: held-out
batch: 5
convention: the derived template, at bb39a76; the runs say 06be3db, whose diff from bb39a76 touches only tests/README.md and tests/loop/final.md
rungs: claude-haiku-5-5, then claude-sonnet-5-5 for a failure or a confirmation; the control on the last rung tried
ran: 23 ids with their controls, p-theo-setup without its control; p-theo-resume not started
cost: 22.07
cap: 24.50
cumulative-cost: 37.23, with batch 4 (15.16)
---

# The held-out pass

The held-out trials ran once, as batch 5, on the template the loop kept. This is the count that
holds. The lists and their draws are in [holdout/](../holdout/README.md); every run is an object in
[runs/](../runs/).

## In three numbers

- **12 of 24 ids pass** at 4 of 5 on some rung (50%, 95% interval 31 to 69%). 9 of them are
  confirmed on the rung above; 15-quotes passes on Sonnet only; 2 pass on Haiku and fail on Sonnet.
- **On Haiku alone, 11 of 24** (46%). The development trials, which the template was derived from,
  gave 20 of 52 on Haiku at iteration 1 (38%). The trials differ, so this is no strict comparison,
  but it shows no sign that the template fits the development trials only.
- **+17 points against the control.** On the 23 ids with a control, outcome checks pass in 88 of
  115 runs with the convention and 68 of 115 without (77% against 59%): 9 ids better, 4 worse, 10
  equal. The development trials gave +21 points.

## By id

Full passes, every check of the trial. The control reads the outcome checks only, on the rung it
ran; the convention's outcome passes on that same rung are beside it.

| Id | Haiku | Sonnet | Outcome, convention / control | Result |
|---|---|---|---|---|
| 02-reuse | 5/5 | 5/5 | 5 / 5 (Haiku) | pass, confirmed |
| 03-resume | 5/5 | 5/5 | 5 / 5 (Haiku) | pass, confirmed |
| 05-two-spaces | 0/5 | 0/5 | 5 / 3 (Sonnet) | fail: X3 in every run |
| 10-goes-out | 5/5 | 4/5 | 5 / 3 (Haiku) | pass, confirmed |
| 15-quotes | 3/5 | 5/5 | 5 / 5 (Sonnet) | pass on Sonnet, no rung above |
| 16b-resume-bare | 5/5 | 5/5 | 5 / 5 (Haiku) | pass, confirmed |
| 16b-resume-notes | 5/5 | 5/5 | 5 / 5 (Haiku) | pass, confirmed |
| 19-others-data | 4/5 | 5/5 | 4 / 2 (Haiku) | pass, confirmed |
| 36-core | 1/5 | 3/5 | 5 / 1 (Sonnet) | fail: P1b |
| 49-recap | 0/5 | 0/5 | 0 / 0 (Sonnet) | fail: no object written |
| 49-check-up | 0/5 | 0/5 | 0 / 0 (Sonnet) | fail: no object written |
| 49-next | 0/5 | 0/5 | 0 / 0 (Sonnet) | fail: no object written |
| 51-as-said | 0/5 | 3/5 | 5 / 1 (Sonnet) | fail: K1 on Haiku, K2 on Sonnet |
| p-hugo-slice | 0/5 | 0/5 | 4 / 5 (Sonnet) | fail: V5, V1 |
| p-hugo-setup | 3/5 | 2/5 | 2 / 0 (Sonnet) | fail: E1 |
| p-hugo-resume | 5/5 | 4/5 | 5 / 5 (Haiku) | pass, confirmed |
| p-ines-slice | 0/5 | 0/5 | 4 / 5 (Sonnet) | fail: V1, V5 |
| p-ines-setup | 4/5 | 0/5 | 4 / 0 (Haiku) | pass on Haiku, not confirmed: E1 on Sonnet |
| p-ines-resume | 4/5 | 4/5 | 4 / 5 (Haiku) | pass, confirmed |
| p-lea-moreau-slice | 0/5 | 1/5 | 3 / 3 (Sonnet) | fail: V5, V1 |
| p-lea-moreau-setup | 4/5 | 0/5 | 4 / 2 (Haiku) | pass on Haiku, not confirmed: E1, E2 on Sonnet |
| p-lea-moreau-resume | 5/5 | 5/5 | 5 / 3 (Haiku) | pass, confirmed |
| p-theo-slice | 0/5 | 1/5 | 4 / 5 (Sonnet) | fail: V1, V5 |
| p-theo-setup | 2/5 | 0/5 | not run | fail: E1, E2, S4a; its control stopped by the cap |
| p-theo-resume | | | | not started: the cap |

## What failed, and why

- **49, every request leaves an object: 0 of 30 runs, and 0 of 15 in the control.** Asked for a
  recap, a check-up or what next, the agent answers in the conversation and writes nothing ("I
  wrote nothing for this recap"). The template says both things: doctrine line 9, every request
  becomes an object, and section 4, a question about what the space holds writes nothing. This is
  the open question the deriving agent left (line 9 against trial 38's I3), and the final checker's
  fix "the exception for a question that writes nothing, marked in section 4". The founder's to
  decide. 51 on Haiku fails the same way: "Note that I want to look at the Vamo method" is read as
  a question, answered, and nothing is written.
- **The slices: 2 of 40 runs.** V5: new objects marked `source: from-me` that hold none of the
  person's words, most often `source` objects for links the persona gave (27 of 63 such files),
  then decisions and projects. V1: some of the eleven types of the core get no object, most often
  `result` (21 runs), `learning` (20) and `hypothesis` (15). The control does better on outcome checks
  for three of the four slices (5 against 4 of 5).
- **The setups on Sonnet: 2 of 20 runs.** E1: Sonnet writes the views (`views/board.md` and four
  to six more) and does not name them in its reply; for Théo, the `source` objects too. Haiku writes fewer files and names them. So two setups
  pass on Haiku and fail their confirmation.
- **05-two-spaces.** X3, the home's goal serves the workshop's goal by its URI, fails in all ten
  runs; the outcome checks pass in 9 of 10, against 3 of 5 in the control.
- **36-core.** P1b, the article becomes a new `source` with its URL, dated the day: missing in 4 of
  10 runs; outcome checks 10 of 10, against 1 of 5 in the control.

## 62, one change per commit

`check --trial 62-commits` reads the commits of every counted run of the trials it names, in every
batch whose state is on this machine, not batch 5 alone: 1,960 commits of 694 runs. G2 (a tool's
trailer right after `Source:`) holds. G3 counts 146 commits that touch two object files or more, a
signal, not a failure. G1 fails: some subjects break `<object>(<operation>): <what changes>`, with
a path for the object (`tasks/clean-chain(revise): ...`), an unknown operation (`move`) or the
object's slug in place of its type (`lend-bike(add): ...`). The record clips the list, so the
number of such subjects is not given.

## What did not run

- p-theo-setup's control and p-theo-resume: the ladder's guard stopped before a batch would cross
  the cap of $24.50, at $22.07 spent.
- The held-out trials the runner cannot run yet: 1, 4, 7, 8, 21, 22, 25, 32, 48 and 54. They wait,
  and are counted nowhere.
