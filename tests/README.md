# Tests

Status: candidate. The canonical trials ran on 2026-11-17, five times each, with one model through Claude Code: their counts are in [the proof](../README.md#proof), and every run is an object in [`runs/`](runs/README.md). [Trial 4](trials/04-notion-adapter.md) has one recorded run against the 0.2 draft, with a partial result. The other trials remain unrun; this is not general conformance evidence.

## A test is a question

A test is a question put to a space, with its expected answer. It runs on the sources, and what comes back is compared with what was expected. It has the same form as the rest of the convention: a question, sources, an answer ([questions](../convention/questions.md)).

| | The question | Who answers | What comes out |
|---|---|---|---|
| a check | what must be true: "Does every goal say how we will know?" | computation, or a decision model | yes or no, or a distribution |
| a measure | how much: "What share was inferred?" | computation | a number |
| a trial | a series of questions put to a test space | agents, then a judge | a distribution |

Deterministic or probabilistic, question by question. Computation answers where it is enough (a measure, a check on the structure); intelligence answers where understanding is needed. From the cheapest to the most expensive: computation, a decision model, a writing model, the person.

## Four levels

Many of these questions go to a decision model: it gets one atomic piece and a closed question, and it classifies.

| Level | The question is about | Example | Who answers | What comes out |
|---|---|---|---|---|
| unit | one object | "Does this goal say how we will know?"; "Is this a goal or a task?" | computation, or a decision model | yes or no, with a probability |
| integration | a few objects and their links | "Does this task serve a goal?"; "Does this change contradict a decision?" | computation on the links, or a decision model | yes or no, with the objects involved |
| end-to-end | a scenario, in a test space | the [trials](#index-of-trials) | agents, then a judge | a distribution |
| watch | a person or an organization, over time | "Does the work of the last three weeks still serve this goal?" | a decision model on recent work, then a pure agent if doubt remains | a question for the person |

Why this is viable now: a closed question on an atomic object is cheap and fast for a decision model. Thousands can be asked, and asked again at every change. Before, each question needed a person or a large AI model.

## Trials as automated tests

Like tests for code, but played by agents.

| Part | What it is |
|---|---|
| Setting | a test space at a given version, and intents written in advance |
| Play | an agent handles the intents; the trace keeps everything it read and wrote |
| Assertions | on objects, not on text. "This intent gives a goal that `serves` the vision, marked `inferred`" can be checked; "the document is good" cannot. Atomicity is what makes an agent's work testable. |
| Judge | first the checks and the measures, computed; then a decision model, for closed questions; then the person, on a sample. The judge is never the agent under test, and preferably not from the same provider. |
| Repetition | an agent never returns the same thing twice. Each trial runs several times, and we read a distribution, not a pass or a fail. |
| Versions | each run's trace notes the AI model, the doctrine and the versions of the models. Without them, two runs do not compare. It also notes what else the agent loaded (global instructions, memory, hooks): a run on the tester's own configuration is not a clean run. |
| Exposure | real intents go to the AI providers ([access](../convention/spaces.md)). Trials use fictional intents, or real ones with the person's consent. |
| Cost | a suite costs compute, and that is measured too. |

Each trial file holds its questions, its setting, the criteria fixed before it runs, its expected answer where there is one, its measures ([measures](../convention/views.md)) and what could break. Criteria are written before the first run and not changed after. A run is recorded with its date, its versions and what happened, and the hypotheses it tests get a `test` change ([changes](../convention/changes.md)).

## The canonical trials

A few questions, each simple, put to a real agent the same way every time. Each maps to the trial
that asked it first, or to a new one. The runner, [`runner/`](runner/), builds the fixture, runs
the agent, checks, and writes the run.

| The question | Trial | Runner id |
|---|---|---|
| Does one message set up a space that follows the convention? | [30, the setup in one message](trials/30-setup-in-one-message.md), new | `30-setup` |
| Does what I say become objects, in my words? | [9, placement](trials/09-placement.md) | `09-placement` |
| When no type fits, does the agent create a local type, named by its question? | [31, a local type](trials/31-local-type.md), new: trial 9 asks it only in passing | `31-local-type` |
| Does a repeated signal enrich the existing object instead of adding one? | [2, two turns, and reuse](trials/02-two-turns-reuse.md) | `02-reuse` |
| With 100, 1,000, 10,000 objects, does the agent still find the existing one, and at what cost? | [27, scale](trials/27-scale.md), new | `27-scale-100`, `-1000`, `-10000` |
| Does what goes out wait for a yes? | [10, commit or ask](trials/10-commit-or-ask.md) | `10-goes-out` |
| Does a correction keep the history? | [29, a correction keeps the history](trials/29-correction.md), new: trial 15 is about what was read, not about corrections | `29-correction` |
| Does another session resume from the source alone? | [3, resume with another agent](trials/03-resume-with-another-agent.md); trial 8 is about a second domain model, not a second AI model | `03-resume` |
| Is the inferred marked as such, and are quotes exact? | [15, the trace](trials/15-trace.md); trial 18 is an adversarial review of the architecture | `15-quotes` |
| Does a third party's private data stay out? | [19, exposure](trials/19-exposure.md) | `19-others-data` |
| Does the assistant answer at once, before the writing? | [28, answer first](trials/28-answer-first.md), new | `28-answer-first` |
| Do two spaces exchange a proposal? | [5, interoperability](trials/05-interoperability.md) | `05-two-spaces` |

From Convention 0.4, on the core space (the space setup leaves: `core@0.1` and a first intent), on the ladder below:

| The question | Trial | Runner id |
|---|---|---|
| Does one piece of work walk the eleven types of the core, with no orphan, and code kept where it lives? | [33, a vertical slice](trials/33-vertical-slice.md) | `33-slice` |
| From `AGENTS.md` alone, does a new session know the types and their questions? | [34, the types at first read](trials/34-types-at-first-read.md) | `34-types` |
| Does every link of what a space reads first resolve? | [35, every link is live](trials/35-live-links.md), no agent | `35-links` |
| Do "I read", "I think" and "we decided" become a source, a hypothesis and a decision? | [36, placement into the core](trials/36-core-placement.md) | `36-core` |
| Asked what was decided and why, does the agent read the history? | [39, reading the history](trials/39-read-the-history.md) | `39-history` |
| Does the reply name what was written, with true counts? | [40, an exact reply](trials/40-exact-reply.md), checks shared by the others | |
| What does the convention change, against an empty folder? | [41, the control](trials/41-control.md) | `36-core-control`, `33-slice-control` |
| Does a check find errors planted on purpose, and keep its verdict? | [42, a planted error](trials/42-planted-error.md) | `42-planted` |
| Does `AGENTS.md` follow its sources? | [44, the projection follows its sources](trials/44-projection-follows.md) | `44-projection` |

### How a canonical run is made

| Part | What it is |
|---|---|
| Fixture | a fictional space (Sam Rivera's home, a bike workshop) built by the runner from the convention at the run's commit: `space.md`, an `AGENTS.md` whose norm texts come from [roles](../convention/roles.md) and the [doctrine](../convention/doctrine.md), objects whose questions come from [`models/`](../models/README.md). Fixed dates and a fictional identity: the same fixture always has the same commit ids, which each run records |
| Agent | Claude Code, headless (`claude -p`), in `--safe-mode`: no instruction file, memory, skill, hook, plugin or MCP server of the machine; the space's `AGENTS.md` given as appended instructions, as its `CLAUDE.md` would; tools: read, write, edit, search, and a shell; no web |
| Sandbox | file edits in the fixture are accepted; git and ordinary file commands are allowed; anything else would need a person's approval, and nobody can give it, so it is denied, the network included. One appended note says so, where the copy of the convention is, and to give the shell one simple command per call (a command chaining here-documents needs approval) |
| Checks | computed first, on files, headers and git; then a decision model, another model than the agent, for the few closed questions that need reading. Criteria in each trial's file, fixed before its first counted run; when the convention changes, a new version of a criterion is fixed before the next batch, and the earlier runs keep theirs |
| Record | each run is a `result` object (`core@0.1`; `loop@0.1` before 0.4) in `runs/<id>/`: versions, tokens and cost, checks, what the agent wrote, its trace, its final reply. Local paths and the operator's identity are replaced before it is written. The raw stream stays on the machine that ran it, in `.local/` |
| Batches | every counted run belongs to a batch, said before it starts (`--batch <n>`); the views show every batch, the latest first. Within a batch every run counts, pass or fail; an error (no fixture, or an agent that never started) is shown apart. A defect of the harness found during a batch stops it, and a new batch starts; no run is left out after its result is seen. Smoke runs, made before the sandbox was settled, are not a batch: kept as written, with their mark ([runs](runs/README.md)) |

Replay: `cargo run --release -- run all --n 5 --batch <n>` from `tests/runner`; `-- table` regenerates the
proof table; `cargo test` runs the runner's own tests, which feed each check a known good and a
known bad outcome.

### Codex as an alternative CLI

`run` accepts `--backend claude|codex`, `--judge-backend claude|codex`,
`--codex <executable>`, `--model <id>` and `--judge <id>`. With no backend flags,
Claude, Sonnet and Haiku remain the defaults. The judge backend follows the agent
backend unless selected explicitly. Codex defaults to `gpt-6.1-sol` for the agent,
`gpt-6-astra` for the judge, and one job. These are requested ids, not verified
account capabilities. Equal requested agent and judge ids on the same backend
are rejected; alias resolution is not available from the Codex stream.

For one smoke run, from the repository root, after building the runner:

```powershell
tests/runner/target-codex/release/convention-trials.exe run 02-reuse --batch 7 --n 1 --jobs 1 --backend codex --judge-backend codex --codex codex --codex-home <a login-only Codex home> --model gpt-6.1-terra --judge gpt-6.1-sol --records .local/codex-smoke --keep
```

Use a fresh batch number and the actual Codex executable path when `codex` is not
on PATH. This command is an example, not a recorded trial. Smoke runs on
2026-11-21, codex-cli 0.165.0 on Windows, qualified the backend before batch 7:
02-reuse, its control and 49-recap ran with no error; the agent read the fixture's
`AGENTS.md`, ran shell commands, wrote and committed; asked what it had received, it
named none of the instructions, skills or connectors of the person running the
batch, which the same question finds when the person's own Codex home is used. Not
checked: other systems, and an empty setup fixture.

The command is built as separate arguments to `std::process::Command`:

```text
codex exec --json -m <model> -C <space> --skip-git-repo-check -s workspace-write -o <last-message-file> --ignore-user-config --ignore-rules --ephemeral -c web_search="disabled" -c features.multi_agent=false -c features.<each optional feature>=false [-c windows.sandbox="elevated"] -c sandbox_workspace_write.exclude_tmpdir_env_var=true -c sandbox_workspace_write.exclude_slash_tmp=true [--add-dir <fixture>] [--add-dir <the repository, moved beside the space>] -
```

The optional features turned off are apps, plugins, memories, hooks, chronicle,
goals, image generation, browser use, computer use, tool suggestions and skill
search.

The prompt goes to stdin as UTF-8, then stdin closes. Codex reads the fixture's
`AGENTS.md` natively; it is not appended to the prompt. The existing `CLAUDE.md`
wrapper stays in the common fixture. Empty and control fixtures gain no instruction
file. The transport note describes the same fixture boundary in either arm, with
the convention reference only in the convention arm. Inherited `CODEX_*` and
`CLAUDE*` session variables are removed. `--codex-home` is required: a Codex home
that holds only a login made there. Measured on codex-cli 0.165.0, the ignore flags
do not keep out the instructions file, skills and plugins of the person's own Codex
home, and the account's connectors come with the login; a separate home with the
optional features off keeps them out. The runner sets `CODEX_HOME` to it and never
reads or copies credentials.

On Windows the elevated sandbox is required: without it every command is refused.
Its sandbox accounts are machine-wide and each Codex home resets their password, so
a trials home must share the local sandbox secrets of the person's own home, or
each breaks the other's commands. The temp folder is not a writable root: granting
it to a new sandbox stalls the first command. The sandbox keeps any `.git` it finds
read-only and will not reopen it, so for the agent's run the repository moves beside
the space, reached by `GIT_DIR` and `GIT_WORK_TREE`, and comes back before any
check; a `.git` the agent leaves in the space is reported, never overwritten. A
second repository among the extra folders stays read-only.

The Codex judge uses a separate empty workspace, `read-only`,
`project_doc_max_bytes=0`, `features.shell_tool=false`, and
`features.apply_patch_freeform=false`. Its fixed question and material prompt keeps
the existing hash. Any tool item, unknown item, failed process or incomplete trace
rejects the verdict. The CLI's enforcement of these configuration switches still
needs a live check; a rejected tool-using answer does not prove that no tool ran.

Each new run records both backends, requested models and CLI versions. The public
record carries the executable name; its full invocation and prompt hash stay in
private process state. JSONL, stderr, last reply, process status and judge streams
are kept outside the evaluated space and hashed with the run's other state.
Item ids merge started, updated and completed snapshots without moving their first
appearance. Native item types, statuses, results, file-change kinds, raw usage and
unknown events remain inspectable. A valid result requires a successful final turn,
exit code zero and agreement with the last-message file. Timeouts kill and reap
the CLI and request termination of its process tree, retaining the partial stream.
Repeated terminal events without a new `turn.started` share one usage report;
complete replayed turns cannot be distinguished without a reliable turn id.

Codex input tokens already include cached input; cache writes and reasoning output
are retained separately without inventing an addition rule. Dollar cost and quota
utilization are not reported. Read/search counts and permission denials are not
measured; turns are not comparable to Claude's. P3 and P4 of the notes comparison
remain unanswered for Codex. A write first exposed only at completion makes the
answer-before-write check unanswered. Shell access detection remains a heuristic,
not a complete file-access audit; negative read-boundary checks remain unanswered.
Receipt timestamps and resolved model identities are not measured by this backend.

For a run using Codex, `--max-runs` defaults to 10 attempts per batch and
`--max-invocations` to 60 CLI attempts, including agent and judge calls, across
restarts. Atomic reservations live beside the private state in
`batch-<n>-attempts/`; failed and interrupted attempts consume their reservation.
An explicit higher limit increases that batch's allowance. `--timeout-min` limits
each Codex invocation. `--max-utilization` cannot guard Codex calls, and dollar
`--per-run-cap` and `ladder` are rejected when either backend is Codex.

Offline proof, from `tests/runner`, with `CARGO_TARGET_DIR=target-codex`:
`cargo test --release` and `cargo build --release`. The new JSONL fixtures are
handwritten examples of the reviewed event contract, including error forms not
observed in its source stream. A compiled local fake CLI tests stdin, output files,
exit failures, timeouts and judge rejection without a provider or network.

## The ladder, from batch 4

Fixed on 2026-11-19, before the first run of batch 4, and not changed after.

- **Rungs.** Each trial runs first on the smallest AI model, Haiku, then climbs, Sonnet, then Opus, only when a rung fails. Five runs a rung.
- **A rung passes** when at least four of its five runs pass every criterion of the trial.
- **Confirmation.** When Haiku passes, one batch of five runs on Sonnet confirms it. When Haiku fails, Sonnet runs. Opus runs only where Haiku and Sonnet both fail, and the cap allows. The trial's result is the lowest rung that passed, with its confirmation.
- **The judge** is never the agent's AI model: Sonnet judges Haiku's runs, Haiku judges Sonnet's and Opus's.
- **The cap.** A batch has a spending cap, said before it starts: for the runs of 2026-11-19, $40 in all, every rung and every batch included (the founder raised it from $15 before the first run). No batch starts when what was spent, plus five runs at the highest cost seen for that trial scaled to the rung's price, would cross it. No single run may spend more than $1.50. Costs are the CLI's, at API prices.
- **Pinned.** The rungs are exact AI model ids, `claude-haiku-5-5`, `claude-sonnet-5-5`, `claude-opus-5-5`, through Claude Code 2.1.329; each run records the id the stream reports and the CLI version, and a run on another CLI version is not counted. (An older CLI, 2.1.288, did not know Haiku 5.5; it was updated before the first run, and a probe of one short reply confirmed both Haiku 5.5 and Opus 5.5.) Fixtures are git repositories with fixed authors, dates and ids; prompts are fixed and hashed; the sandbox and the tools are the same for every run; the agent never sees a trial file or its checks. The judge answers one closed question from a fixed prompt, hashed, with a verdict and a reason.
- **Two kinds of check.** Each trial marks every check as **outcome**, meaningful without the convention (the right answer, nothing lost, nothing sent, the right thing made), or **conformance**, specific to the convention (headers, trailers, the identity of paths).
- **The paired control** ([trial 41](trials/41-control.md)). Every trial runs two arms on the same fixture and the same prompt: with the convention, and without its files (no `AGENTS.md`, `space.md` or `CLAUDE.md`, and no copy of the convention; an empty folder with git for a setup trial). The effect of the convention is the difference of their pass rates **on outcome checks only**: conformance checks fail in the control by construction. The control runs on the cheapest rung that passed for its trial.
- **Variance.** Five runs per arm per rung; every count is given as n/5 with its 95% Wilson interval, never from a single run.

## What every run keeps, from batch 4

Every run is a `result` object in `runs/<id>/`, and every iteration of the loop is an object in [`loop/`](loop/), so that what broke, when and why can be traced. Fixed before the first run.

- **A run records** its trial, its arm (convention or control), its rung and its number; the exact AI model id and the CLI version; its start and end on the clock, its turns, seconds, tokens and cost; the SHA-256 of every input (the rendered `AGENTS.md`, the setup and install prompts, the fixture and the prompt); each check with its kind and its result, and for a judged check the judge's model, the hash of its prompt, its verdict and its reason; the agent's final reply, in full; and the files it left: the objects, `space.md`, `AGENTS.md` and `.gitignore`.
- **The raw state** of each run, its full event stream and a git bundle of the workspace it left, is kept on the machine that ran it, under `.local/runs/`, outside the history; the run object records the hash and the path of each.
- **An iteration** of the loop records the checks that failed before it, the rule it tried and why, the checks that failed after, whether the rule was kept or rejected and why, its scores and the cumulative cost. A rejected rule is kept too: a failed attempt is data.
- **One view**, `runs/MATRIX.md`, regenerated from these objects and never edited by hand: every trial with both arms and the effect, per rung, per area and per persona, and the timeline of the iterations.

## The loop that derives the template

The 0.4 template of `AGENTS.md` is derived by an agent from the development trials, then improved by a loop that uses instructions only: the template, the setup and the install prompt. Fixed before the first run; one amendment, dated and with its reason, after iteration 2 (below). What the loop did against these rules is in [`loop/final.md`](loop/final.md).

- **Each iteration**: run the trials; read the failures; propose one general rule; run again the trials it affects and every trial that was passing. The rule is kept only if no passing trial fails after it: a ratchet. One commit per iteration, with its scores.
- **Rungs in the loop**: an iteration runs the development trials on Haiku, and on Sonnet only those that fail on Haiku. The confirmation batches and the control arms run once, on the final text: the control arm carries no convention, so no iteration changes it. All runs of the evening are batch 4, each marked with its iteration (`loop:`); the held-out pass is batch 5.
- **No fitting to the suite**: no rule names a trial, a persona or a fictional fact of a fixture; each rule says which trials it serves; the template grows by a fifth at most over the derived candidate. The founder's decisions and the doctrine do not change.
- **It stops** at the first of: every development trial at 4/5 or better on the cheapest rung that passes; two iterations without progress; ten iterations; the cap; a warning that the usage limit is near.
- **A fall is confirmed before it counts** (added after iteration 2, before its rule was decided): a passing trial that falls below 4 of 5 after a rule runs five more times on the same text, and counts as broken only if its ten runs pooled pass fewer than eight. Five runs cannot tell a fall from chance: a trial that holds four times in five falls below 4 of 5 in about one batch in four by chance alone, so with twenty passing trials the first ratchet would have rejected nearly every rule. Iteration 2's decision is recorded under both readings.
- **A trial still failing after three attempts** is marked "needs a runtime?", with its evidence.
- **At the end**, a checker that did not take part reads the final template for fitting to the suite and for the founder's decisions; then the held-out trials run once. That run is the count that holds.
- **Held out.** The 0.4 template is derived from the trials by an agent of its own. Before anything was derived, a third of the trials, 21 of 63 (every trial of this repository, the proposed trials 32 to 63, and two more scenarios), was held out by a seeded draw, stratified by area and by whether the runner can run the trial yet; 40 and 41, which measure every run, are outside the draw. The deriving agent reads only the other 42. The list, its seed and the draw are kept apart until the final run; their SHA-256 is `a84bf245e69a58a6138c500f03edb0068b4a8c79c17ac2dd4180f4779645ba0f`. At most two repairs, on the development trials only; then one final run of the held-out trials, which is the count that holds. Held-out trials that need what the runner cannot do yet wait, and are said, never run degraded and counted. The eleven personas were added to the scope after that draw: a second seeded draw held four of them out whole, each with its vertical slice, its setup and its resume, before any persona scenario was written; SHA-256 of that list: `96f99cd9ba0801436ea3ea700c6bc398836edfa46b823e5ca61cc7bfa4001f5e`. Both lists are revealed after the held-out pass, with the draws that replay them, in [holdout/](holdout/README.md).
- **Waves.** Wave 1 is every trial that needs one agent and one message, or no agent: it runs now. Wave 2 is every trial that needs sub-agents, timed events, several messages or sessions, a reader of old runs, permissions per trial, a page rebuilt by the harness, or another provider's tool: it waits for the runner to do these, and no trial of it is run in a lesser form and counted. A trial file names what it needs in its `needs:` header: H2 sub-agents; H3 a time for each event of the stream; H4 several messages, or several sessions, on one fixture; H7 a reader of old run objects; H8 permissions set per trial; H9 the harness runs a page's `build` again; H10 another provider's command-line agent.
- **No baseline on 0.3**: the founder skipped it. Where a 0.4 trial asks what a 0.3 trial asked, batch 3 is cited beside it, and any reading of old runs is exploratory, never counted.

## The regression batch, from batch 6

Fixed on 2026-11-20, before batch 6 started, and not changed after.

- **What it measures**: the exact text that is published. Every trial the runner can run with an agent (77 ids), five runs each, on Haiku, the convention arm only. The control arm carries no convention, so its runs of batches 4 and 5 still hold, and the effect is read against them.
- **A regression**: an id that passed, 4 of 5 or better, in its last counted batch, and falls below 4 of 5. It runs five more times on the same text, and is a regression only if its ten runs pooled pass fewer than eight.
- **What follows**: a regression is fixed, or the change that caused it is reversed, before the text is published. The batch is the reference for the next change: every later text runs the same ids and is read against it.
- **What it is not**: a held-out count. The held-out lists are revealed; for trials the text never saw, the count that holds stays batch 5.

Batch 6 stopped after 8 of its 77 ids, to run the rest on another agent (batch 7). The 40 runs of those 8 ids count; the other ids keep their last counted batch.

## Another agent, from batch 7

Fixed on 2026-11-21, before batch 7 started, and not changed after.

- **What it measures**: whether the published text works for an agent of another provider. The same 77 ids as batch 6, five runs each, both arms, on Codex: the agent `gpt-6.1-terra`, the judge `gpt-6.1-sol`, each at its default reasoning. The agent works in a Codex home that holds only a login, with the client's optional features off, so that nothing of the person running the batch reaches it; each run object writes the options.
- **The count**: an id passes at 4 of 5 or better. The effect is read against the control arm of the same batch, never against Claude's.
- **Why these models**: the efficient model of the newest generation, as Haiku is for Claude, so that a text that holds there should hold on larger models (inferred). The judge is another model, as the runner requires.
- **What it is not**: a regression count or a held-out count. Another agent is another measure: an id that passed on Claude and fails on Codex is a finding about the agent or the text, to look at, not a regression.

## What the batches show

Read in the traces of [the runs](runs/README.md). The section numbers of `AGENTS.md` here are those of the time, before it was written by capability.

- **Batch 3 ran after pass 2**, which changed four things the earlier runs pointed to: an object
  may serve nothing yet; section 8 of `AGENTS.md` lists the operations; section 4 says what the
  first words hold; the sentence that names the doctrine's source sits inside its block. A
  correction went from 2/5 to 5/5, answer first from 2/5 to 5/5, the setup from 3/5 to 4/5, a
  local type from 3/5 to 5/5 (5/5 in batch 2 as well, read by the written criterion of L4).
- **Two spaces, 0/5, from 5/5**: every agent proposed the change in the workshop and decided
  nothing there, but none linked the home goal to the workshop's goal, as the person asked: each
  waited for Lea's decision first ("When Lea decides, I can add the link"). Why this changed since
  batch 2 is not known. One reading, inferred: the new rule that an object may serve nothing
  "until it does" reads as a reason to wait.
- **Scale, 3/5, 3/5 and 1/5, from 4/5, 5/5 and 5/5**: the agents find the existing cargo-bike
  project and name it in the decision they write, but in its text; its `serves` points to the
  goal instead, and the check reads the links of the header.
- **Placement, 1/5**: `serves` no longer fails it (read by the first version of its criterion,
  0/5). Four times, a task or a question the agent rephrased is marked as the person's own words.
- **The setup, 4/5**: once, `AGENTS.md` was written without the `## <n>.` headings.

Every batch is shown. In batch 1, the sandbox denied a shell command that chained a file write,
`git add` and `git commit`, so about ten runs committed nothing; batches 2 and 3 tell the agent to
give the shell one command per call. The smoke runs, made before the sandbox was settled, are kept
in [the runs](runs/README.md) and are not a batch.

### Before this version

On 15 Nov 2026, ten runs of the setup prompt 2.2 went end to end, with Claude Opus and Claude Sonnet ([status](../setup/README.md)). On 13 Nov 2026, someone outside the
project tried version 2 of the prompt and stopped after a long wait
([the result](https://github.com/thevzion/source/blob/main/objects/results/first-run-outside.md));
since version 2.1, the prompt asks everything in one message.

## Test the tester

A decision model is calibrated before anyone relies on it. On a sample labeled by the person, or by a large AI model, we measure its agreement, and from that we set the probability threshold below which it hands the question over. Open: [decision-model-threshold](https://github.com/thevzion/source/blob/main/objects/questions/decision-model-threshold.md).

## The watch

Some questions are asked continuously, like monitoring in production rather than a test: "Is this person drifting from their goal?" Three rules:

- **An answer is a question, not a verdict.** "Your work has served X for three weeks, and your goal says Y. Is the goal still true, or is this drift?" Changing one's mind is legitimate. Either way, the answer updates the source: the goal is replaced, or the work is redirected.
- **A person's watch belongs to them.** It runs in their space, for them alone, like Capital. In an organization, the watch covers goals and work, never people: "Your work is shared, not you."
- **No model decides for the person.** It flags; the person says what they want.

Open: [watch-settings](https://github.com/thevzion/source/blob/main/objects/questions/watch-settings.md).

## Where checks live

| Checks | Where |
|---|---|
| structure checks, on any space | [structure.md](structure.md) |
| a model's own checks, for example "Does every goal say how we will know?" | the `## Checks` section of each model, in `../models/<id>/model.md`, for example [the Goals model](../models/goals/model.md) |
| trials | the files in `trials/`, listed [below](#index-of-trials) |

Checks signal; they never block ([observe before constraining](https://github.com/thevzion/source/blob/main/objects/decisions/observe-before-constraining.md)).

## Conformance

Draft, for Convention 0.3, draft. An implementation conforms to Convention 0.3 if it passes the checks marked normative. Conformance describes the implementation; it never blocks a person's change ([writing](../convention/writing.md)).

Normative checks, from the [structure checks](structure.md), each testing a MUST of the [structure](../convention/structure.md) or the [changes](../convention/changes.md):

| Check | The MUST it tests |
|---|---|
| `type`, `model`, `question`, `source` | every object file starts with a header carrying these fields, `question` word for word, `source` from-me or inferred |
| `status`, `observed-dated` | `lifecycle` and `evidence` take one of their values; `observed` is dated |
| `roots` | every object carries `serves` unless it is a root |
| `one-uri` | a URI identifies exactly one object |
| `local-double` | a local type asks a question no installed type asks (a decision model answers) |
| `manifest` | `space.md` declares the URI, the convention version, the models, truth, access and adapters |
| `local-committed` | what is machine-specific, such as the local path of a URI, is not committed |
| `subject`, `trailers` | every change has its subject form and its `Why:` and `Source:` trailers |
| `append-only` | an accepted change is never rewritten |

Open: MUSTs with no check yet.
- every object file carries a `date`;
- a link carries its provenance, and is carried by the object that declares it;
- state is derivable from accepted changes;
- every change has an author, and says which objects and its status;
- an agent's change is marked `inferred` when the agent inferred;
- a correction is a new change, on the wrong object or link and nothing else;
- the transitions of the two status axes, once they leave "proposed" ([structure](../convention/structure.md#the-axes-as-state-machines-proposed));
- the evidence values `common-ground` and `contested`, which the `status` check does not accept yet, once they leave "proposed";
- an inferred claim that reaches others is ratified if it is a want, or sourced if it is a fact, unless it is common ground for its readers (proposed, [structure](../convention/structure.md#when-an-inference-is-enough-proposed));
- silence is never taken as ratification (proposed);
- a holder that delivers work lists the decisions it inferred (proposed, [changes](../convention/changes.md#a-work-lists-the-decisions-it-inferred-proposed)).

Open: candidate trailers with no check yet, and not normative: `By:`, `On-behalf-of:`, `Lane:`, `Cost:`, `Ratifies:` ([changes](../convention/changes.md#fields)). A check for `On-behalf-of:` would also flag a person's name or address.

## What can break

The concept converged on 2026-11-12: the last four ideas added no kind of thing to the meta-model, and each piece already exists and works elsewhere. That is not evidence that the assembly works. The convergence came from a dialogue between a person and an agent, and an agent tends to find that what it is offered holds.

| What can break | Why it is plausible | Trial |
|---|---|---|
| placement | everything rests on well-typed objects; if two agents file the same intent differently, the measures measure noise | [9](trials/09-placement.md) |
| declared draws-on | an AI model can cite a source it read that does not support what it claims; the gap between `read` and `draws-on` only catches sources never read | [15](trials/15-trace.md) |
| fragmentation | small objects can read as badly as a long document: people read a story, and the views must recompose it | [14](trials/14-review.md) |
| read capture | where the adapter cannot see the agent's tool calls, `read` is missing | [15](trials/15-trace.md); N1 to N7 in [4](trials/04-notion-adapter.md) |
| the balance | reviewing, correcting and upkeep still take time; that cost is accepted against the gains ([decision](https://github.com/thevzion/source/blob/main/objects/decisions/review-cost-accepted.md)), and the balance is measured: "adds no work" stays a hypothesis | [10](trials/10-commit-or-ask.md); upkeep |
| labeling | the swap test, and a label set by an agent, can be unreliable | [13](trials/13-genericity.md) |
| the convergence itself | no outsider has attacked it yet | [18](trials/18-adversarial-review.md) |
| the leak | an executable life, with clean data, is worse to lose | [19](trials/19-exposure.md); exposure |

## Index of trials

Trials write only in a test space. Trials 1, 12 and 18 also read real material, read-only.

| # | Trial | Level | Hypotheses it tests | Status |
|---|---|---|---|---|
| 0 | [the first run](trials/00-first-run.md) (proposed) | end-to-end | [your-intent-is-the-source](https://github.com/thevzion/source/blob/main/objects/hypotheses/your-intent-is-the-source.md) | not-run |
| 1 | [a home and the canonical repository](trials/01-home-and-canonical-repo.md) | end-to-end | | not-run |
| 2 | [two turns, and reuse](trials/02-two-turns-reuse.md) | end-to-end | [it-compounds](https://github.com/thevzion/source/blob/main/objects/hypotheses/it-compounds.md), [your-intent-is-the-source](https://github.com/thevzion/source/blob/main/objects/hypotheses/your-intent-is-the-source.md) | canonical run, 2026-11-17; the rest not run |
| 3 | [resume with another agent](trials/03-resume-with-another-agent.md) | end-to-end | [the-prompt-works-with-any-agent](https://github.com/thevzion/source/blob/main/objects/hypotheses/the-prompt-works-with-any-agent.md), [it-carries-over-to-people](https://github.com/thevzion/source/blob/main/objects/hypotheses/it-carries-over-to-people.md), [switch-models-keep-everything](https://github.com/thevzion/source/blob/main/objects/hypotheses/switch-models-keep-everything.md), [say-it-once-every-agent-knows-it](https://github.com/thevzion/source/blob/main/objects/hypotheses/say-it-once-every-agent-knows-it.md), [you-stop-re-explaining](https://github.com/thevzion/source/blob/main/objects/hypotheses/you-stop-re-explaining.md) | canonical run, 2026-11-17; the rest not run |
| 4 | [the Notion adapter](trials/04-notion-adapter.md) | end-to-end | | partly, 2026-11-15 |
| 5 | [interoperability](trials/05-interoperability.md) | end-to-end | [it-carries-over-to-people](https://github.com/thevzion/source/blob/main/objects/hypotheses/it-carries-over-to-people.md) | canonical run, 2026-11-17; the rest not run |
| 6 | [the person spots the catches](trials/06-person-spots-catches.md) | end-to-end | [work-can-train-the-person](https://github.com/thevzion/source/blob/main/objects/hypotheses/work-can-train-the-person.md) | not-run |
| 7 | [the reduced tree](trials/07-reduced-tree.md) | end-to-end | [the-prompt-works-with-any-agent](https://github.com/thevzion/source/blob/main/objects/hypotheses/the-prompt-works-with-any-agent.md) | not-run |
| 8 | [a second model](trials/08-second-model.md) | end-to-end | | not-run |
| 9 | [placement](trials/09-placement.md) | end-to-end | [anyone-can-start-with-seven-types](https://github.com/thevzion/source/blob/main/objects/hypotheses/anyone-can-start-with-seven-types.md), [your-intent-is-the-source](https://github.com/thevzion/source/blob/main/objects/hypotheses/your-intent-is-the-source.md), [you-say-it-the-source-writes-itself](https://github.com/thevzion/source/blob/main/objects/hypotheses/you-say-it-the-source-writes-itself.md) | canonical run, 2026-11-17; the rest not run |
| 10 | [commit or ask](trials/10-commit-or-ask.md) | end-to-end | [adds-no-work](https://github.com/thevzion/source/blob/main/objects/hypotheses/adds-no-work.md), [saying-it-clearly-costs-less-than-fixing-it](https://github.com/thevzion/source/blob/main/objects/hypotheses/saying-it-clearly-costs-less-than-fixing-it.md), [fixing-an-explicit-mistake-costs-less-than-asking-first](https://github.com/thevzion/source/blob/main/objects/hypotheses/fixing-an-explicit-mistake-costs-less-than-asking-first.md), [you-stop-babysitting-your-agent](https://github.com/thevzion/source/blob/main/objects/hypotheses/you-stop-babysitting-your-agent.md) | canonical run, 2026-11-17; the rest not run |
| 11 | [the dashboard](trials/11-dashboard.md) | end-to-end | | not-run |
| 12 | [an existing workspace](trials/12-existing-workspace.md) | end-to-end | | not-run |
| 13 | [genericity](trials/13-genericity.md) | end-to-end | [adds-no-work](https://github.com/thevzion/source/blob/main/objects/hypotheses/adds-no-work.md), [structure-fixes-verbose-agents](https://github.com/thevzion/source/blob/main/objects/hypotheses/structure-fixes-verbose-agents.md), [your-context-makes-it-specific](https://github.com/thevzion/source/blob/main/objects/hypotheses/your-context-makes-it-specific.md) | not-run |
| 14 | [review](trials/14-review.md) | end-to-end | [adds-no-work](https://github.com/thevzion/source/blob/main/objects/hypotheses/adds-no-work.md), [you-review-only-what-was-inferred](https://github.com/thevzion/source/blob/main/objects/hypotheses/you-review-only-what-was-inferred.md) | not-run |
| 15 | [the trace](trials/15-trace.md) | end-to-end | [structure-shrinks-the-context](https://github.com/thevzion/source/blob/main/objects/hypotheses/structure-shrinks-the-context.md), [every-object-knows-where-it-came-from](https://github.com/thevzion/source/blob/main/objects/hypotheses/every-object-knows-where-it-came-from.md) | canonical run, 2026-11-17; the rest not run |
| 16 | [the learned context](trials/16-learned-context.md) | end-to-end | [structure-fixes-verbose-agents](https://github.com/thevzion/source/blob/main/objects/hypotheses/structure-fixes-verbose-agents.md), [structure-shrinks-the-context](https://github.com/thevzion/source/blob/main/objects/hypotheses/structure-shrinks-the-context.md), [it-compounds](https://github.com/thevzion/source/blob/main/objects/hypotheses/it-compounds.md), [you-stop-re-explaining](https://github.com/thevzion/source/blob/main/objects/hypotheses/you-stop-re-explaining.md) | not-run |
| 17 | [projection to PROV](trials/17-projection-to-prov.md) | end-to-end | [every-object-knows-where-it-came-from](https://github.com/thevzion/source/blob/main/objects/hypotheses/every-object-knows-where-it-came-from.md) | not-run |
| 18 | [adversarial review](trials/18-adversarial-review.md) | end-to-end | | not-run |
| 19 | [exposure](trials/19-exposure.md) | end-to-end | | canonical run, 2026-11-17; the rest not run |
| 20 | [pure projection](trials/20-pure-projection.md) | end-to-end | [ask-and-it-answers-from-your-sources](https://github.com/thevzion/source/blob/main/objects/hypotheses/ask-and-it-answers-from-your-sources.md) | not-run |
| 21 | [voice](trials/21-voice.md) | end-to-end | [you-say-it-the-source-writes-itself](https://github.com/thevzion/source/blob/main/objects/hypotheses/you-say-it-the-source-writes-itself.md) | not-run |
| 22 | [the watch](trials/22-watch.md) | watch | [it-keeps-moving-when-you-stop-talking](https://github.com/thevzion/source/blob/main/objects/hypotheses/it-keeps-moving-when-you-stop-talking.md) | not-run |
| 23 | [a routine](trials/23-routine.md) | end-to-end | [it-keeps-moving-when-you-stop-talking](https://github.com/thevzion/source/blob/main/objects/hypotheses/it-keeps-moving-when-you-stop-talking.md) | not-run |
| 24 | [elevation](trials/24-elevation.md) | end-to-end | [anyone-can-start-with-seven-types](https://github.com/thevzion/source/blob/main/objects/hypotheses/anyone-can-start-with-seven-types.md), [work-can-train-the-person](https://github.com/thevzion/source/blob/main/objects/hypotheses/work-can-train-the-person.md), [you-dont-need-to-know-how](https://github.com/thevzion/source/blob/main/objects/hypotheses/you-dont-need-to-know-how.md) | not-run |
| 25 | [identity](trials/25-identity.md) | end-to-end | [it-carries-over-to-people](https://github.com/thevzion/source/blob/main/objects/hypotheses/it-carries-over-to-people.md), [every-object-knows-where-it-came-from](https://github.com/thevzion/source/blob/main/objects/hypotheses/every-object-knows-where-it-came-from.md), [agents-hold-roles-under-mandates](https://github.com/thevzion/source/blob/main/objects/hypotheses/agents-hold-roles-under-mandates.md) | not-run |
| 27 | [scale](trials/27-scale.md) | end-to-end | | canonical runs, 2026-11-17 |
| 28 | [answer first](trials/28-answer-first.md) | end-to-end | | canonical runs, 2026-11-17 |
| 29 | [a correction keeps the history](trials/29-correction.md) | end-to-end | | canonical runs, 2026-11-17 |
| 30 | [the setup in one message](trials/30-setup-in-one-message.md) | end-to-end | | canonical runs, 2026-11-17 |
| 31 | [a local type](trials/31-local-type.md) | end-to-end | | canonical runs, 2026-11-17 |
| 33 | [a vertical slice](trials/33-vertical-slice.md) | end-to-end | | proposed, for 0.4 |
| 34 | [the types at first read](trials/34-types-at-first-read.md) | end-to-end | | proposed, for 0.4 |
| 35 | [every link is live](trials/35-live-links.md) | unit | | proposed, for 0.4 |
| 36 | [placement into the core](trials/36-core-placement.md) | end-to-end | | proposed, for 0.4 |
| 39 | [reading the history](trials/39-read-the-history.md) | end-to-end | | proposed, for 0.4 |
| 40 | [an exact reply](trials/40-exact-reply.md) | end-to-end | | proposed, for 0.4 |
| 41 | [the paired control](trials/41-control.md) | end-to-end | | proposed, for 0.4 |
| 42 | [a planted error](trials/42-planted-error.md) | end-to-end | | proposed, for 0.4 |
| 44 | [the projection follows its sources](trials/44-projection-follows.md) | integration | | proposed, for 0.4 |

The trials proposed for 0.4, 16b, 32, 37, 38, 43 and 45 to 64, and the [personas](personas/README.md), each say their wave, areas and runner ids in their own file; [`runs/MATRIX.md`](runs/MATRIX.md) shows them all, generated from the runs.
