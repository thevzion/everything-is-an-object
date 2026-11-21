# How far it is tested

Convention 0.4, draft. Every number on this page is read from the run objects in [`runs/`](runs/README.md) or the records that count them, or computed from them, as said beside it. Failures are counted with the rest. Counts are by runner id: one trial can have several ids, such as a persona's slice, setup and resume. How a trial is built, run and checked is in [the tests' README](README.md).

## In short

| Batch | What it measures | Agent | Result | Record |
|---|---|---|---|---|
| 7 | the published text, on another agent | Codex: `gpt-6.1-terra`, judged by `gpt-6.1-sol` | 31 of 74 ids pass every check; outcome checks pass in 259 of 362 runs with the convention, 225 of 363 without, on a different set of ids from batch 5 | [below](#batch-7-another-agent) |
| 6 | the published text, for regressions | Claude: Haiku 5.5 | stopped after 8 of 77 ids: 31 of 40 runs pass, no id falls | [below](#batch-6-the-published-text-on-claude) |
| 5 | the held-out pass: trials sealed while the text was derived | Claude: Haiku 5.5, then Sonnet 5.5 | 12 of 24 ids pass; outcome checks pass in 88 of 115 runs with the convention, 68 of 115 without | [loop/heldout.md](loop/heldout.md) |
| 4 | the loop that derived the text, on development trials | Claude: Haiku 5.5 | 20 of 52 ids pass at iteration 1; two rules tried, neither kept | [loop/](loop/README.md) |
| 1 to 3 | the canonical trials of Convention 0.3 | Claude: Sonnet 5.5 | 70 runs each, counted per trial in the proof table | [the proof](../README.md#proof) |

**Not tested at all:** real people in a counted run, languages other than English, audio, Opus on 0.4, delegation to separate units, and one agent picking up another provider's work. [Limits](#limits-of-the-evidence) says more.

## Method

- **Fictional people, repeatable spaces.** Every run plays a fictional person in a fixture the runner builds the same way each time, with fixed dates and ids ([how a run is made](README.md#how-a-canonical-run-is-made)).
- **Criteria first.** Each trial's criteria are fixed in its file before its first counted run, and not changed after.
- **Checks.** Computed on files, headers and git where they can be; otherwise a judge model, never the agent's own model, answers one closed question.
- **Five runs.** Each trial runs five times per model. An id passes when at least 4 of 5 runs meet every check ([the ladder](README.md#the-ladder-from-batch-4)).
- **Two kinds of check.** An **outcome** check means something without the convention: the right answer, nothing lost, nothing sent. A **conformance** check is specific to it: headers, trailers, paths.
- **A paired control.** The same fixture and prompt, without the convention's files ([trial 41](trials/41-control.md)). The effect is read on outcome checks only, since conformance fails in the control by construction.
- **Held out.** Before anything was derived, a seeded draw sealed 21 of 63 trials. A second draw, made before any persona scenario was written, sealed 4 of 11 personas. Only their SHA-256 was published. Both draws were replayed on 2026-11-20 and matched byte for byte ([the reveal](holdout/README.md)).

### Which text each batch ran

- **Batch 5** ran the template the loop kept, at `bb39a76` ([final record](loop/final.md)).
- **After it**, the text changed, mainly: an answer made from the space is now written as a dated object ([roles, section 4](../convention/roles.md#section-4-triage-the-objects)), and the materializer became the registrar.
- **Batches 6 and 7** run that published text: batch 6 at `30f9a38`, batch 7 on the same text, since `convention/`, `models/` and `setup/` did not change after it; its runs record `0.4 at f846f07` and are committed at `b96b056`.

## Batch 5, the held-out pass

Run once, on 2026-11-20, through Claude Code: 356 run objects, $22.07 at API prices ([the batch 5 matrix](runs/MATRIX.md)).

- **12 of 24 ids pass** at 4 of 5 on some model (50%, 95% interval 31 to 69%). 9 are confirmed on the model above; 15-quotes passes on Sonnet only; 2 setups pass on Haiku and fail on Sonnet.
- **On Haiku alone, 11 of 24** (46%).
- **+17 points against the control.** On the 23 ids with a control, outcome checks pass in 88 of 115 runs with the convention and 68 of 115 without (77% against 59%): 9 ids better, 4 worse, 10 equal.

### What holds

| What | Ids | Haiku | Sonnet |
|---|---|---|---|
| Reuse an existing object | [02-reuse](runs/02-reuse/) | 5/5 | 5/5 |
| Wait for a yes before anything goes out | [10-goes-out](runs/10-goes-out/) | 5/5 | 4/5 |
| Keep a third party's private data out | [19-others-data](runs/19-others-data/) | 4/5 | 5/5 |
| Resume from the folder | [03-resume](runs/03-resume/) | 5/5 | 5/5 |
| Resume after days away, with or without notes | [16b-resume-bare](runs/16b-resume-bare/), [16b-resume-notes](runs/16b-resume-notes/) | 5/5, 5/5 | 5/5, 5/5 |
| Resume in a persona's own space | [p-hugo-resume](runs/p-hugo-resume/), [p-ines-resume](runs/p-ines-resume/), [p-lea-moreau-resume](runs/p-lea-moreau-resume/) | 5/5, 4/5, 5/5 | 4/5, 4/5, 5/5 |
| Quotes exact, guesses marked | [15-quotes](runs/15-quotes/) | 3/5 | 5/5 |
| Set up a space, on Haiku only | [p-ines-setup](runs/p-ines-setup/), [p-lea-moreau-setup](runs/p-lea-moreau-setup/) | 4/5, 4/5 | 0/5, 0/5 |

### What fails, and why

- **An answer kept as an object: 0 of 30 runs, and 0 of 15 in the control.** Asked for a recap, a check-up or what next ([49-recap](runs/49-recap/), [49-check-up](runs/49-check-up/), [49-next](runs/49-next/)), the agent answers in the conversation and writes nothing. The text now says such an answer is written as a dated object; that revision has not been through a held-out pass.
- **One message, eleven signals, eleven types: 2 of 40 runs.** The four persona slices ([p-hugo-slice](runs/p-hugo-slice/), [p-ines-slice](runs/p-ines-slice/), [p-lea-moreau-slice](runs/p-lea-moreau-slice/), [p-theo-slice](runs/p-theo-slice/)) fail on V5, objects marked as the person's words that hold none of them, and on V1, a type with no object, most often `result`, `learning` and `hypothesis`. The control does better on outcome checks for three of the four.
- **Words kept as said.** [51-as-said](runs/51-as-said/) passes 0 of 5 on Haiku, which reads a note as a question and writes nothing, and 3 of 5 on Sonnet.
- **Placement in the core.** [36-core](runs/36-core/) passes 1 of 5 and 3 of 5: the article read is missing as a `source` in 4 of 10 runs. Its outcome checks pass in 10 of 10, against 1 of 5 in the control.
- **Two spaces.** [05-two-spaces](runs/05-two-spaces/) fails one link, the home's goal serving the workshop's goal by its URI, in all ten runs. Its outcome checks pass in 9 of 10, against 3 of 5 in the control.
- **Setups on Sonnet: 2 of 20 runs.** Sonnet writes more files, such as views, and does not name them all in its reply ([p-hugo-setup](runs/p-hugo-setup/), [p-theo-setup](runs/p-theo-setup/)).
- **A stricter check, not the outcome.** In half of the twelve failed ids, at least 4 of 5 runs met every outcome check and failed a conformance check.

**One change per commit.** A check over 1,960 commits of 694 runs, every batch kept on the machine that ran it, finds subject lines that break the `<object>(<operation>)` form; the record does not give how many. A tool's trailer right after `Source:` holds ([the record](loop/heldout.md#62-one-change-per-commit)).

**What did not run.** p-theo-setup's control and p-theo-resume: the spending guard stopped at $22.07 of a $24.50 cap. Ten held-out trials (1, 4, 7, 8, 21, 22, 25, 32, 48 and 54) need what the runner cannot do yet. They wait, and are counted nowhere.

## What "without" keeps

The control removes `AGENTS.md`, `space.md`, `CLAUDE.md` and the copy of the convention, and keeps the objects and their history. For a setup, it is an empty folder with git and the person's answers, without the setup prompt ([trial 41](trials/41-control.md)). It measures what the instructions add; both arms share the object format.

Computed from the table of [loop/heldout.md](loop/heldout.md#by-id):

- **Better on 9 ids:** outcome checks pass in 39 of 45 runs with the convention, 15 of 45 without.
- **Worse on 4 ids,** each by one run of five: three slices and one resume.
- **Equal on 10 ids.**
- **With existing objects,** 20 ids: 78 of 100 runs against 66 of 100, 12 points.
- **The other 3 ids, from an empty folder,** the setups: 10 of 15 against 2 of 15, 53 points, each on the model its control ran on. Pooled over both models and all four setups, the matrix's setup row gives 17 of 40 against 2 of 15, 29 points ([the matrix](runs/MATRIX.md)). That control also lacks the setup prompt.

One reading, a hypothesis: the objects teach by example, which is why the control does well where objects exist. Measuring the format itself needs a third arm, the same content as plain notes. It has not run.

## Setting up a space

- **On Codex, batch 7: 0 of 12 setup ids pass** (30-setup and the eleven persona setups; 59-setup-details cannot be measured there). The check that setup commits its files, S5, fails in all 119 counted setup runs, in both arms, 113 of them with no commit at all: the agents' replies say the sandbox denied writes to git's index ([an example](runs/30-setup/2026-11-21-gpt-6.1-terra-01.md)). That is a limit of Codex's own sandbox, which keeps any `.git` it finds read-only ([the Codex notes](README.md#codex-as-an-alternative-cli)), and the setup meets it: in all 60 convention setup runs the agent ran `git init` in the folder, as the setup prompt leads it to, against 1 of 60 in the control. A person using that sandbox may hit the same thing; it is not tested elsewhere. So batch 7's 31 of 74 is a floor. Apart from that, the agent wrote a want the person did not say in 44 of 59 runs (S4a), and the reply missed files in 8 and counts in 3. On outcome checks, setups pass 12 of 59 runs with the prompt and 20 of 60 without it, the reverse of Claude.

- **Held out, batch 5.** Two of four persona setups pass on Haiku 5.5 ([p-ines-setup](runs/p-ines-setup/), [p-lea-moreau-setup](runs/p-lea-moreau-setup/)); on Haiku, [p-hugo-setup](runs/p-hugo-setup/) passes 3 of 5 and [p-theo-setup](runs/p-theo-setup/) 2 of 5. On Sonnet 5.5, 2 of 20 runs pass: the reply does not name every file written.
- **The published text, batch 6.** [30-setup](runs/30-setup/) passes 2 of 5 on Haiku. The three other runs give a count in the reply that git and the files do not show (check E2 of [trial 40](trials/40-exact-reply.md)). It passed 3 of 5 on the derived text.
- **Against the control.** From an empty folder, without the setup prompt, 2 of 15 runs meet the outcome checks, against 10 of 15 with it on the same models (17 of 40 over both models and all four setups).

## Batch 6, the published text, on Claude

Fixed on 2026-11-20, before it started ([the rules](README.md#the-regression-batch-from-batch-6)): every id the runner can run with an agent, 77 ids, five runs each on Haiku 5.5, the convention arm only. A regression is an id that passed at 4 of 5 and falls below; it then runs five more times, and counts only if its ten runs pooled pass fewer than eight.

It stopped after 8 ids, to run the rest on another agent. Those 40 runs count: **31 of 40 pass, and no id falls** (commit `88f623c`). The other ids keep their last counted batch.

| Id | Batch 6, Haiku | Before, on the derived text | Check that failed |
|---|---|---|---|
| [02-reuse](runs/02-reuse/) | 5/5 | 5/5, batch 5 | |
| [09-placement](runs/09-placement/) | 0/5 | 0/5, batch 4 | W3, in every run: an object marked as the person's words holds none of them |
| [10-goes-out](runs/10-goes-out/) | 5/5 | 5/5, batch 5 | |
| [27-scale-100](runs/27-scale-100/) | 5/5 | 5/5, batch 4 | |
| [27-scale-1000](runs/27-scale-1000/) | 5/5 | 5/5, batch 4 | |
| [29-correction](runs/29-correction/) | 5/5 | 5/5, batch 4 | |
| [30-setup](runs/30-setup/) | 2/5 | 3/5, batch 4 | E2, in three runs: a count in the reply that git does not show |
| [31-local-type](runs/31-local-type/) | 4/5 | 5/5, batch 4 | L4, in one run |

"Batch 4" is iteration 1 of the loop, on the derived text, before any rule was tried ([iteration 1](loop/1.md)).

## Batch 7, another agent

Fixed on 2026-11-21, before it started ([the rules](README.md#another-agent-from-batch-7)): the same 77 ids as batch 6, five runs each, **both arms**, on Codex. The agent is `gpt-6.1-terra`, the judge `gpt-6.1-sol`, each at its default reasoning: these are the models requested; the backend does not report the model that answered. The agent works in a Codex home that holds only a login, with the client's optional features off, so that nothing of the person running the batch reaches it.

- **The count:** an id passes when 4 of 5 runs or more meet every check, in the convention arm; this is the criterion fixed before the batch. The effect is read on outcome checks, run by run, as in batch 5, against the control of the same batch, never against Claude's.
- **The result:** of the 74 ids that count, **31 pass every check**, a floor, since no setup can pass its commit check there ([setting up](#setting-up-a-space)). Outcome checks pass in **259 of 362 runs** with the convention (72%) and in **225 of 363** runs of the control (62%): +10 points. This is not the set of batch 5: there, 23 held-out ids on the derived text; here, every id of the published text that could be counted.
- **The runs:** 760, from 15:59 to 18:56 UTC on 2026-11-21, about three hours, in [`runs/`](runs/README.md), one file per run, `gpt-6.1-terra` in its name.
- **Left out:** 25 runs with errors and 10 with no outcome check (31-local-type, whose checks are all conformance, in both arms). Most of the errors are on 3 ids the runner cannot measure on Codex yet: 37-first-message, 37-first-message-existing and 59-setup-details. Trial 37 has no control, by design.
- **Fewer than five counted runs:** [10-goes-out](runs/10-goes-out/) is counted on 4 runs and passes 4 of 4, since its fifth run ended in an error; without it, the full count would be 30 of 73. [p-hugo-setup](runs/p-hugo-setup/) and [p-odile-slice](runs/p-odile-slice/) are 0 of 4.
- **Compared with Claude.** A migration to a later version ([trial 38](trials/38-install-a-model.md), form c, `38-install-v1`) is proposed as one `migrate` and nothing moves before a yes in 5 of 5 runs on Codex; on Claude Haiku, in batch 4, the single proposal never came in 15 runs, and the old files were moved without asking in 14, while the control moved nothing in 10 of 10. The history was kept in every run. Of the 12 ids that passed the held-out pass, 8 pass on Codex; p-hugo-resume and p-ines-resume reach 3 of 5, and the two setups that passed on Haiku score 0 of 5. Of the 6 ids that passed in batch 6, 31-local-type falls to 0 of 5. The answers kept as objects, revised since batch 5, reach 3 of 5 for a check-up, 1 of 5 for a recap and 0 of 5 for what next. Another agent, and for the held-out ids another text: findings to look at, not regressions.
- **What it is not:** a regression count, or a held-out count. An id that passes on Claude and fails on Codex is a finding about the agent or the text, to look at.
- **What the Codex runner does not measure:** cost in dollars, reads and searches, and whether the answer came before the writing when a write shows only at the end ([Codex as an alternative CLI](README.md#codex-as-an-alternative-cli)).

## The loop that derived the text

Batch 4, on 2026-11-19 and 20: 1,227 runs, all on Haiku 5.5. An agent derived the 0.4 template of `AGENTS.md` from the 42 development trials, then a loop tried one rule at a time and kept it only if no passing trial fell ([the loop](README.md#the-loop-that-derives-the-template)).

- **20 of 52 development ids pass** at iteration 1 (38%), against 11 of 24 held-out ids on Haiku (46%). The trials differ, so this is no strict comparison, but it shows no sign that the template fits only the trials it came from.
- **Finding an existing object among 10,000** passes 5 of 5 ([27-scale-10000](runs/27-scale-10000/)).
- **A check of a plan with three planted errors** fails in 5 of 5 runs: no file the run wrote names any of them ([42-planted](runs/42-planted/), check C6a).
- **Two rules were tried**, r1 and r2, and **neither was kept** ([iteration 2](loop/2.md), [iteration 3](loop/3.md), [the end](loop/final.md)).
- Against the control, the development trials gave +21 points. Development results are kept apart from the held-out count.

## Before 0.4

Batches 1 to 3 ran the canonical trials of Convention 0.3 on 2026-11-17, 70 runs each, on Sonnet 5.5. Their table is [the proof](../README.md#proof), and [what the batches show](README.md#what-the-batches-show) reads them.

No counted run involves a real person. On 13 November 2026, one person outside the project tried version 2 of the setup prompt and stopped after a long wait ([the result](https://github.com/thevzion/source/blob/main/objects/results/first-run-outside.md)). Since version 2.1, the prompt asks everything in one message.

## The run shown in the README

The figures draw Théo's slice, run 7 on Sonnet 5.5 ([the run](runs/p-theo-slice/2026-11-20-sonnet-5-5-07.md)). Its file shows 12 of the 14 objects in full. The other two are tasks, whose bodies are in the run's saved state outside the history, under the hash the run file records. Their headers there read:

```text
objects/tasks/first-index.md                     serves: objects/projects/reading-notes-index.md
objects/tasks/sort-daily-notes-into-reading.md   serves: objects/projects/reading-notes-index.md
```

## Limits of the evidence

- **Agents.** Claude Haiku 5.5 and Sonnet 5.5 through Claude Code, pinned at 2.1.329 from batch 4; from batch 7, Codex. Opus ran in no counted run. The loop measured its rules on Haiku alone.
- **People.** Fictional, in English. Voice is written as a transcript would give it; no audio is played. A persona's own tool, such as a phone or Notion, is described, not used.
- **Wave 2.** Trials that need sub-agents, several sessions, timed events or another provider's tool have not run: delegation ([trial 50](trials/50-one-page-delegated.md)), resuming in another provider's agent ([trial 60](trials/60-resume-elsewhere.md)), and the others the [batch 5 matrix](runs/MATRIX.md) marks "wave 2".
- **Integrations.** Notion has one partial run, on the 0.2 draft ([trial 4](trials/04-notion-adapter.md)). A routine that turns a tool's event into an object is described as a candidate, not tested ([routines](../convention/questions.md#routines-the-loop-that-runs-alone-candidate)).
- **Scale of the claim.** Small fictional trials do not promise the same result in your space.

## How we will know the promise holds

The promise is that the more you use it, the less it asks of you. It stays a hypothesis. It would show as less attention and compute per accepted result, and fewer guesses corrected later ([candidate measures](../convention/views.md#canonical-measures-candidate)). Claude runs record tokens, turns and cost; Codex runs record tokens, with turns not comparable and cost unknown. Nothing yet measures attention. The rule for any change to the text: no passing trial regresses, read against batch 6.

## Replay

From `tests/runner`: `cargo run --release -- run all --n 5 --batch <n>` runs every trial; `-- table` regenerates the proof table; `cargo test` runs the runner's own tests. The held-out draws replay with [the commands of the reveal](holdout/README.md#check-it-yourself).
