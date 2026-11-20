---
loop: final
rule: none: the loop stopped after iterations 2 and 3 rejected r1 and r2
kept: the template derived from the development trials, as at iteration 0 (convention/roles.md identical to ea8462c)
reason: the stop rule, two iterations in a row without progress
held-out: batch 5, run once on bb39a76
---

# The end of the loop

**The text that is counted.** The held-out trials run once, as batch 5, on the convention at `bb39a76`, whose template is the one derived from the development trials. No rule of the loop was kept.

**What the record must say, found by the final checker**, a separate agent that took no part in the loop (its verdict: pass with fixes):

- **The order.** The rule says the final checker reads the template, then the held-out trials run. Both started at the same time, at about 05:06 on 2026-11-20. The checker's fixes do not change the text that batch 5 counts: they are proposed for the next text, untested, and none is applied to `convention/` before the founder decides.
- **Sonnet in the loop.** The rule says an iteration climbs to Sonnet for the trials that fail on Haiku. No iteration did: all 1,227 runs of batch 4 are Haiku 5.5. The loop measured the rules on the cheapest rung only, to keep the cap for the held-out pass. So its "no progress" is a statement about Haiku.
- **Progress** was not defined in writing before the loop. Read here, after the fact, as: a development trial that failed reaches 4 of 5 under the rule, and no passing trial breaks. By that reading, r1 progressed on one trial (61-from-lea) and broke four; r2 progressed on none.
- **Iteration 3.** Its four falls were not run a second time, so under the amended ratchet they do not count; r2 stops on "no trial it served reached 4 of 5" alone. Its one gain, the slices that cover all eleven types in 4 of 35 runs, equals iteration 0's 4 of 35 on the base text: it is no gain.
- **Iteration 2.** Its object's `failed-after` list is the base's; the six checks that decided it are in its `reason`. Its summary line, which said "21 of 23", was corrected in `f20628d`, a commit whose message does not say so.
- **Iteration 1.** Its commit `7e140a7` says "20 of 49"; its object, rewritten after the last four ids ran, says 20 of 52.
- **The ratchet's amendment** after iteration 2 is a change to a rule written "not changed after"; it is dated and its reason given in `tests/README.md`.

**For the next text**, the checker's fixes, none applied: sites marked as links in sections 5 and 9; "and what will prove it" in section 6's list for a mandate; the exception for a question that writes nothing, marked in section 4; where a done object's proof is named; one unit holding every role says its check was not independent; Mission rendered by the generator or dropped from the slot; "(proposed)" kept on doctrine lines 8 and 9; the Core model's examples moved off the fixtures' subjects.
