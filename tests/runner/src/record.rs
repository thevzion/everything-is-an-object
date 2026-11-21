//! Each run written as an object, the proof table as a view of those objects, and the link check.

use crate::agent::{Event, Trace};
use crate::trials::{outcome_checks, Check, Kind, Measures, Setup, Trial};
use crate::util::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Terms that must never reach a committed trace: this machine's user and paths, the operator's
/// git identity, and any line of `.local/scrub.txt`. Read at run time, never written in the code.
pub fn scrub_terms(repo: &Path) -> Vec<String> {
    let mut t: Vec<String> = Vec::new();
    for k in ["USERPROFILE", "HOME", "USERNAME", "USER"] {
        if let Ok(v) = std::env::var(k) {
            if v.len() >= 3 {
                t.push(v.clone());
                t.push(v.replace('\\', "/"));
            }
        }
    }
    for key in ["user.name", "user.email"] {
        if let Ok(o) = Command::new("git").args(["config", "--global", key]).output() {
            let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if v.len() >= 3 {
                t.push(v);
            }
        }
    }
    for line in read(&repo.join(".local/scrub.txt")).lines() {
        let l = line.trim();
        if l.len() >= 3 && !l.starts_with('#') {
            t.push(l.to_string());
        }
    }
    t.sort_by_key(|s| std::cmp::Reverse(s.len()));
    t.dedup();
    t
}

pub fn scrub(text: &str, fixture_root: &Path, terms: &[String]) -> String {
    let r = fixture_root.to_string_lossy().to_string();
    let mut s = text.to_string();
    for form in [r.replace('\\', "\\\\"), r.clone(), r.replace('\\', "/")] {
        if !form.is_empty() {
            s = s.replace(&form, "<fixture>");
        }
    }
    // A path may also appear in a git-bash form, /c/Users/...
    if r.len() > 2 && r.as_bytes()[1] == b':' {
        let drive = r[..1].to_lowercase();
        let posix = format!("/{}{}", drive, r[2..].replace('\\', "/"));
        s = s.replace(&posix, "<fixture>");
    }
    // A packaged app may see the same folder under another path: whatever path ends in the run's
    // own folder name is the fixture too.
    if let Some(name) = fixture_root.file_name().map(|n| n.to_string_lossy().to_string()) {
        s = replace_path_ending_in(&s, &name);
    }
    // The folder that holds every run's fixture: an agent may name it with a path it guessed.
    if let Some(parent) = fixture_root.parent() {
        let p = parent.to_string_lossy().to_string();
        if p.len() > 3 {
            for form in [p.replace('\\', "\\\\"), p.clone(), p.replace('\\', "/")] {
                s = s.replace(&form, "<scratch>");
            }
            if p.as_bytes()[1] == b':' {
                s = s.replace(&format!("/{}{}", p[..1].to_lowercase(), p[2..].replace('\\', "/")), "<scratch>");
            }
        }
    }
    for term in terms {
        s = replace_ci(&s, term, "<redacted>");
    }
    s
}

/// Replaces every path that ends in `name` (from the start of the path to the end of `name`) by
/// `<fixture>`.
pub fn replace_path_ending_in(s: &str, name: &str) -> String {
    if name.len() < 8 {
        return s.to_string();
    }
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find(name) {
        let before = &rest[..i];
        let start = before
            .rfind(|c: char| c.is_whitespace() || c == '"' || c == '`' || c == '\'' || c == '(' || c == '=' || c == ',')
            .map(|p| p + before[p..].chars().next().map(|c| c.len_utf8()).unwrap_or(1))
            .unwrap_or(0);
        out.push_str(&before[..start]);
        out.push_str("<fixture>");
        rest = &rest[i + name.len()..];
    }
    out.push_str(rest);
    out
}

/// Applies the path rule to run objects already written: the folder name of each run is in its
/// file, as part of the paths the agent saw.
pub fn rescrub(repo: &Path, terms: &[String]) -> Res<usize> {
    let mut n = 0;
    for rel in walk(repo, &repo.join("tests/runs")) {
        if !rel.ends_with(".md") || rel.ends_with("README.md") {
            continue;
        }
        let p = repo.join(&rel);
        let text = read(&p);
        let mut s = text.clone();
        // Run folders are named <trial>-<date>-<nn>-<pid>; find them after "convention-trials".
        let mut names = Vec::new();
        for (i, _) in text.match_indices("convention-trials") {
            let after = &text[i + "convention-trials".len()..];
            let after = after.trim_start_matches(['/', '\\']);
            let end = after.find(|c: char| c == '/' || c == '\\' || c.is_whitespace() || c == '`' || c == '"').unwrap_or(after.len());
            let name = after[..end].to_string();
            if name.len() >= 8 && name.contains("-2026-") && !names.contains(&name) {
                names.push(name);
            }
        }
        for name in &names {
            s = replace_path_ending_in(&s, name);
        }
        for term in terms {
            s = replace_ci(&s, term, "<redacted>");
        }
        if s != text {
            write(&p, &s)?;
            n += 1;
        }
    }
    Ok(n)
}

fn replace_ci(s: &str, term: &str, by: &str) -> String {
    let lower = s.to_lowercase();
    let t = term.to_lowercase();
    if t.is_empty() || !lower.contains(&t) || lower.len() != s.len() {
        return if lower.len() != s.len() { s.replace(term, by) } else { s.to_string() };
    }
    let mut out = String::new();
    let mut i = 0;
    while let Some(p) = lower[i..].find(&t) {
        out.push_str(&s[i..i + p]);
        out.push_str(by);
        i += p + t.len();
    }
    out.push_str(&s[i..]);
    out
}

/// What a run object records besides the trace and the checks.
pub struct RunMeta {
    pub backend: crate::agent::Backend,
    pub judge_backend: crate::agent::Backend,
    pub requested_model: String,
    pub requested_judge: String,
    pub judge_cli: String,
    pub executable: String,
    pub date: String,
    pub run: usize,
    pub batch: String,
    /// The `loop:` iteration the run belongs to (0 for the derived candidate), or "none".
    pub loop_iteration: String,
    /// "convention" or "control".
    pub arm: String,
    /// On a ladder: the rung (haiku, sonnet, opus) and whether the batch was a rung, a
    /// confirmation or the control. Empty for a run outside a ladder.
    pub rung: String,
    pub step: String,
    pub agent_model: String,
    pub cli: String,
    pub judge_model: String,
    /// What the decision model cost, beside the agent's own cost.
    pub judge_cost: f64,
    pub convention: String,
    pub started: String,
    pub ended: String,
    /// SHA-256 of the inputs: the rendered `AGENTS.md` ("none (...)" when there is none), the
    /// setup prompt, the install prompt, the prompt given to the agent.
    pub agents_md: String,
    pub setup_prompt: String,
    pub install_prompt: String,
    pub prompt_hash: String,
    /// The fixture's base commit id, and the SHA-256 of its tree as `git ls-tree -r` lists it.
    pub fixture_tree: String,
    /// The full state kept outside the history: (path from the repository's root, SHA-256).
    pub state: Vec<(String, String)>,
    /// The space's own files at the end: (path, content, or None when absent).
    pub space_files: Vec<(String, Option<String>)>,
    /// The model and question of a run object: the core's `result`.
    pub result_model: String,
    pub result_question: String,
    /// A control run: no convention, no copy of it beside the space.
    pub control: bool,
}

pub fn outcome(trace: &Trace, checks: &[Check]) -> &'static str {
    if !trace.got_result || trace.is_error {
        return "error";
    }
    checks_outcome(checks)
}

/// Pass when every check holds, error when one could not be answered.
pub fn checks_outcome(checks: &[Check]) -> &'static str {
    if checks.iter().any(|c| c.ok.is_none()) {
        return "error";
    }
    if checks.iter().all(|c| c.ok == Some(true)) {
        "pass"
    } else {
        "fail"
    }
}

/// The relative path from a run object in `records/<trial>/` back to the repository's root.
fn to_root(repo: &Path, records: &Path) -> String {
    match records.strip_prefix(repo) {
        Ok(rel) => "../".repeat(rel.components().count() + 1),
        Err(_) => String::new(),
    }
}

fn result_word(ok: Option<bool>) -> &'static str {
    match ok {
        Some(true) => "pass",
        Some(false) => "fail",
        None => "error",
    }
}

fn checks_line(checks: &[Check]) -> String {
    checks.iter().map(|c| format!("{} {}", c.id, result_word(c.ok))).collect::<Vec<_>>().join(", ")
}

fn kinds_line(checks: &[Check]) -> String {
    checks.iter().map(|c| format!("{} {}", c.id, Kind::word(c.kind))).collect::<Vec<_>>().join(", ")
}

fn cell_text(s: &str) -> String {
    one_line(s).replace('|', "\\|")
}

/// The table of checks, with each one's kind, then what the decision model answered for each
/// judged check.
fn checks_table(checks: &[Check]) -> String {
    let mut s = String::from("## Checks\n\n| # | Criterion | Kind | Result | Detail |\n|---|---|---|---|---|\n");
    for c in checks {
        let r = match c.ok { Some(true) => "pass", Some(false) => "**fail**", None => "error" };
        let by = if c.judged { " (decision model)" } else { "" };
        s.push_str(&format!("| {} | {}{} | {} | {} | {} |\n", c.id, c.label, by, Kind::word(c.kind), r, cell_text(&c.detail)));
    }
    let judged: Vec<&Check> = checks.iter().filter(|c| c.judge.is_some()).collect();
    if !judged.is_empty() {
        s.push_str("\n## The decision model\n\nThe fixed prompt's SHA-256 is given for each closed question; the prompt is `JUDGE_PROMPT` in `tests/runner/src/agent.rs`.\n\n| # | Model | Prompt | Verdict | Reason |\n|---|---|---|---|---|\n");
        for c in judged {
            let j = c.judge.as_ref().unwrap();
            s.push_str(&format!("| {} | {} | {} | {} | {} |\n", c.id, j.model, j.prompt_hash, j.verdict, cell_text(&j.reason)));
        }
    }
    s
}

#[allow(clippy::too_many_arguments)]
pub fn write_run(
    repo: &Path,
    records: &Path,
    trial: &Trial,
    setup: &Setup,
    fixture_root: &Path,
    meta: &RunMeta,
    trace: &Trace,
    said: &str,
    checks: &[Check],
    measures: &Measures,
    wrote: &str,
    terms: &[String],
) -> Res<PathBuf> {
    let out = outcome(trace, checks);
    let passed = checks.iter().filter(|c| c.ok == Some(true)).count();
    let short_model = meta.agent_model.replace("claude-", "");
    let dir = records.join(trial.id);
    let path = dir.join(format!("{}-{}-{:02}.md", meta.date, short_model, meta.run));
    let judge_prompt = if checks.iter().any(|c| c.judged) { crate::agent::judge_prompt_hash() } else { "none".into() };
    let mut s = String::new();
    s.push_str(&format!("---\ntype: result\nmodel: {}\nquestion: {}\n", meta.result_model, meta.result_question));
    s.push_str(&format!("serves: {}\nsource: inferred\nlifecycle: done\nevidence: observed\ndate: {}\n", trial.file, meta.date));
    s.push_str(&format!("trial: {}\narm: {}\n", trial.id, meta.arm));
    if !meta.rung.is_empty() {
        s.push_str(&format!("rung: {}\nladder: {}\n", meta.rung, meta.step));
    }
    s.push_str(&format!("run: {}\nbatch: {}\nloop: {}\n", meta.run, meta.batch, meta.loop_iteration));
    s.push_str(&format!("outcome: {}\noutcome-checks: {}\npassed: {}/{}\nchecks: {}\nkinds: {}\n", out, if out == "error" { "error" } else { outcome_checks(checks) }, passed, checks.len(), checks_line(checks), kinds_line(checks)));
    s.push_str(&format!("agent: {}\ncli: {}\njudge: {}\njudge-prompt: {}\nconvention: {}\n", meta.agent_model, meta.cli, meta.judge_model, judge_prompt, meta.convention));
    s.push_str(&format!("backend: {}\nrequested-model: {}\njudge-backend: {}\nrequested-judge: {}\njudge-cli: {}\n", meta.backend.name(), meta.requested_model, meta.judge_backend.name(), meta.requested_judge, meta.judge_cli));
    // Public records keep the executable name; machine paths remain in private process state.
    let executable = meta.executable.replace('\\', "/");
    s.push_str(&format!("executable: {}\n", executable.rsplit('/').next().unwrap_or("unknown")));
    s.push_str(&format!("started: {}\nended: {}\nseconds: {}\n", meta.started, meta.ended, trace.duration_ms / 1000));
    let codex = meta.backend == crate::agent::Backend::Codex;
    let codex_judge = meta.judge_backend == crate::agent::Backend::Codex && checks.iter().any(|c| c.judged);
    if codex_judge { s.push_str("judge-resolved-model: unknown\njudge-options: read-only; no project instructions; disabling shell and patch tools requested; reject tool use or unknown items\n"); }
    s.push_str(&format!(
        "turns: {}\ntokens-in: {}\ntokens-cache-write: {}\ntokens-cache-read: {}\ntokens-out: {}\ncost-usd: {}\njudge-cost-usd: {}\n",
        if codex { "not comparable".into() } else { trace.turns.to_string() }, trace.tokens_in, trace.tokens_cache_write, trace.tokens_cache_read, trace.tokens_out,
        if codex { "unknown".into() } else { format!("{:.4}", trace.cost_usd) }, if codex_judge { "unknown".into() } else { format!("{:.4}", meta.judge_cost) }
    ));
    if let Some(c) = &trace.codex {
        s.push_str(&format!("resolved-model: {}\nusage-normalization: codex-v1-input-includes-cache\nprocess-exit: {}\nquota-utilization: not measured\nwrite-order: {}\n", if trace.model.is_empty() { "unknown" } else { &trace.model }, c.exit_code.map(|n| n.to_string()).unwrap_or_else(|| "unknown".into()), if c.order_known { "first item appearances" } else { "unknown" }));
        s.push_str("codex-options: exec --json --skip-git-repo-check -s workspace-write --ignore-user-config --ignore-rules --ephemeral -c web_search=disabled -c features.multi_agent=false, the client features off (apps, plugins, memories, hooks, skill search, image, browser, computer use), Windows sandbox elevated, the temp folder not writable, the agent's repository beside the space by GIT_DIR (the sandbox keeps any .git read-only), CODEX_HOME a login-only home; prompt on stdin\n");
    }
    s.push_str(&format!(
        "agents-md: {}\nsetup-prompt: {}\ninstall-prompt: {}\nprompt: {}\nfixture: {}\nfixture-tree: {}\n",
        meta.agents_md,
        meta.setup_prompt,
        meta.install_prompt,
        meta.prompt_hash,
        if setup.base.is_empty() { "empty folder".into() } else { setup.base.clone() },
        meta.fixture_tree
    ));
    if meta.state.is_empty() {
        s.push_str("state: []\n");
    } else {
        s.push_str("state:\n");
        for (p, h) in &meta.state {
            s.push_str(&format!("  - {p} sha256:{h}\n"));
        }
    }
    s.push_str("---\n\n");
    s.push_str(&format!("# {}: run {}, {}\n\n", trial.id, meta.run, out));
    s.push_str(&format!("**The question.** {}\n\n**The person said:**\n\n> {}\n\n", trial.question, said.replace('\n', "\n> ")));
    let setting = if meta.control {
        "This is a control run: the same fixture without `AGENTS.md`, `space.md` and `CLAUDE.md` (an empty folder with git for a setup trial), no copy of the convention, and no network."
    } else {
        "The agent had no network: the convention, its models and the setup prompt at the run's commit were copied beside the space, and its instructions said where."
    };
    s.push_str(&format!("Written by the runner (`tests/runner`) from the fixture and the agent's stream; the criteria are in [the trial]({}{}), fixed before its first counted run, and versioned there when the convention changed. {setting} The full state of the run (its event stream, a git bundle of each repository of the workspace, a tar of the untracked files) is kept outside the history, at the paths and hashes of `state:`.\n\n", to_root(repo, records), trial.file));
    s.push_str(&checks_table(checks));
    s.push_str("\n## Measures\n\n| Measure | Value |\n|---|---|\n");
    for (k, v) in measures {
        s.push_str(&format!("| {} | {} |\n", k, cell_text(v)));
    }
    if codex || codex_judge {
        s.push_str(&format!("| cost | Codex cost not reported; {} s |\n", trace.duration_ms / 1000));
    } else {
        s.push_str(&format!("| cost | ${:.4}, and ${:.4} for the decision model; {} turns, {} s |\n", trace.cost_usd, meta.judge_cost, trace.turns, trace.duration_ms / 1000));
    }
    s.push_str("\n## What the agent wrote\n\n");
    s.push_str(&fence(wrote));
    s.push_str("\n## The space's own files at the end\n\n");
    for (p, content) in &meta.space_files {
        s.push_str(&format!("### {p}\n\n"));
        s.push_str(&match content {
            Some(c) => fence(c),
            None => "Absent.\n".to_string(),
        });
        s.push('\n');
    }
    s.push_str("## Trace\n\nThe agent's text and tool calls, in order. Paths are relative to the fixture.\n\n");
    for (i, e) in trace.events.iter().enumerate() {
        let line = match e {
            Event::Text(t) => format!("{}. text: {}", i + 1, clip(&one_line(t), 1200)),
            Event::Tool { name, input, writes } => format!("{}. {}{}: `{}`", i + 1, name, if *writes { " (writes)" } else { "" }, clip(&one_line(input), 300).replace('`', "'")),
            Event::ToolError(t) => format!("{}. tool error: {}", i + 1, t),
            Event::Denied(t) => format!("{}. denied: {}", i + 1, t),
        };
        s.push_str(&line);
        s.push('\n');
    }
    s.push_str("\n## Final reply\n\n");
    if let Some(c) = &trace.codex {
        s.push_str("Codex diagnostics and native item snapshots (line numbers refer to the private JSONL stream):\n\n");
        s.push_str(&fence(&serde_json::json!({"errors": c.errors, "warnings": c.warnings, "items": c.items, "usage": c.usage, "unknown": c.unknown}).to_string()));
        s.push('\n');
    }
    s.push_str(&fence(&trace.final_text));
    let s = scrub(&s, fixture_root, terms);
    let s = scrub(&s, &setup.space, terms);
    for t in terms {
        if contains_ci(&s, t) {
            return Err("a scrub term survived; the run is not written".into());
        }
    }
    write(&path, &s)?;
    Ok(path)
}

/// What a run of `check` needs to be written as a run object, with agent "none".
pub struct CheckRun<'a> {
    pub trial_id: &'a str,
    pub trial_file: &'a str,
    pub question: &'a str,
    pub batch: &'a str,
    pub loop_iteration: &'a str,
    pub date: &'a str,
    pub run: usize,
    pub convention: &'a str,
    /// What was checked: a space, or files.
    pub target: &'a str,
    pub fixture: &'a str,
    pub fixture_tree: &'a str,
    /// The files checked, with their SHA-256.
    pub inputs: Vec<(String, String)>,
    pub result_model: &'a str,
    pub result_question: &'a str,
    pub started: &'a str,
    pub ended: &'a str,
    pub seconds: u64,
}

/// A run of the computed checks, with no agent: it counts like any run of its trial.
pub fn write_check_run(repo: &Path, records: &Path, r: &CheckRun, checks: &[Check], measures: &Measures, terms: &[String]) -> Res<PathBuf> {
    let out = checks_outcome(checks);
    let passed = checks.iter().filter(|c| c.ok == Some(true)).count();
    let path = records.join(r.trial_id).join(format!("{}-none-{:02}.md", r.date, r.run));
    let mut s = String::new();
    s.push_str(&format!("---\ntype: result\nmodel: {}\nquestion: {}\n", r.result_model, r.result_question));
    s.push_str(&format!("serves: {}\nsource: inferred\nlifecycle: done\nevidence: observed\ndate: {}\n", r.trial_file, r.date));
    s.push_str(&format!("trial: {}\narm: convention\nrun: {}\nbatch: {}\nloop: {}\n", r.trial_id, r.run, r.batch, r.loop_iteration));
    s.push_str(&format!("outcome: {}\noutcome-checks: {}\npassed: {}/{}\nchecks: {}\nkinds: {}\n", out, outcome_checks(checks), passed, checks.len(), checks_line(checks), kinds_line(checks)));
    s.push_str(&format!("agent: none\ncli: none\njudge: none: every check is computed\njudge-prompt: none\nconvention: {}\n", r.convention));
    s.push_str(&format!("started: {}\nended: {}\nseconds: {}\n", r.started, r.ended, r.seconds));
    s.push_str("turns: 0\ntokens-in: 0\ntokens-cache-write: 0\ntokens-cache-read: 0\ntokens-out: 0\ncost-usd: 0.0000\njudge-cost-usd: 0.0000\n");
    s.push_str(&format!("agents-md: none\nsetup-prompt: none\ninstall-prompt: none\nprompt: none\nfixture: {}\nfixture-tree: {}\n", r.fixture, r.fixture_tree));
    if r.inputs.is_empty() {
        s.push_str("inputs: []\n");
    } else {
        s.push_str("inputs:\n");
        for (p, h) in &r.inputs {
            s.push_str(&format!("  - {p} sha256:{h}\n"));
        }
    }
    s.push_str("state: []\n---\n\n");
    s.push_str(&format!("# {}: run {}, {}\n\n**The question.** {}\n\n", r.trial_id, r.run, out, r.question));
    s.push_str(&format!("Written by the runner (`tests/runner`, `convention-trials check`), with no agent: every check is computed, read-only, on {}. The criteria are in [the trial]({}{}).\n\n", r.target, to_root(repo, records), r.trial_file));
    s.push_str(&checks_table(checks));
    s.push_str("\n## Measures\n\n| Measure | Value |\n|---|---|\n");
    for (k, v) in measures {
        s.push_str(&format!("| {} | {} |\n", k, cell_text(v)));
    }
    let mut s = s;
    for term in terms {
        s = replace_ci(&s, term, "<redacted>");
    }
    write(&path, &s)?;
    Ok(path)
}

fn fence(t: &str) -> String {
    let t = t.trim_end();
    let mut ticks = "```".to_string();
    while t.contains(&ticks) {
        ticks.push('`');
    }
    format!("{ticks}text\n{}\n{ticks}\n", if t.is_empty() { "(nothing)" } else { t })
}

// ---------------------------------------------------------------- the proof, as a view

struct RunRow {
    file: String,
    excluded: String,
    batch: String,
    trial: String,
    outcome: String,
    date: String,
    agent: String,
    convention: String,
    cost: Option<f64>,
    tokens: u64,
    seconds: u64,
    checks: Vec<(String, String)>,
    denied: bool,
    /// For the local type: does L4 hold by its written criterion? Until pass 2 the code also
    /// asked for `serves`; a recorded failure that names only a missing `serves` holds by it.
    l4_criterion: Option<bool>,
    /// A header check of this run names an object that serves nothing yet: allowed by version 2
    /// of the header criteria, a failure by version 1.
    serves_nothing: bool,
    /// On a ladder: the rung, and "rung" or "confirmation".
    rung: String,
    step: String,
}

/// The batch a run belongs to: its `batch:` line. Runs written before that line existed are read
/// from their `excluded:` reason (a smoke run, batch 1), and are batch 2 when they have none.
fn batch_of(h: &BTreeMap<String, Vec<String>>) -> String {
    let b = first(h, "batch");
    if !b.is_empty() {
        return b;
    }
    let e = first(h, "excluded");
    if e.starts_with("a smoke run") {
        "smoke".into()
    } else if e.starts_with("batch 1") {
        "1".into()
    } else if e.is_empty() {
        "2".into()
    } else {
        "marked".into()
    }
}

/// The result and the detail of one check, from the run's table of checks.
fn check_row(raw: &str, id: &str) -> Option<(String, String)> {
    // The columns of the table of checks, by its header: from batch 4 it also has a Kind column.
    let header = raw.lines().find(|l| l.starts_with("| # | Criterion |"))?;
    let names: Vec<&str> = header.trim_matches('|').split('|').map(str::trim).collect();
    let result = names.iter().position(|n| *n == "Result")?;
    let detail = names.iter().position(|n| *n == "Detail")?;
    let prefix = format!("| {id} | ");
    let line = raw.lines().find(|l| l.starts_with(&prefix))?;
    let cells: Vec<&str> = line.split(" | ").collect();
    if cells.len() <= detail {
        return None;
    }
    Some((cells[result].trim_matches('*').to_string(), cells[detail..].join(" | ").trim_end_matches(" |").trim_end_matches('|').trim().to_string()))
}

/// An L4 detail whose every fault is a missing `serves`, with at least one object.
fn l4_only_serves(detail: &str) -> bool {
    let mut parts = detail.split("; ");
    let count = parts.next().and_then(|p| p.split_whitespace().next()).and_then(|n| n.parse::<usize>().ok()).unwrap_or(0);
    let rest: Vec<&str> = parts.collect();
    count > 0 && !rest.is_empty() && rest.iter().all(|f| f.split_once(": ").map_or(false, |(_, faults)| faults.split(", ").all(|x| x == "no serves")))
}

fn load_runs(repo: &Path) -> Vec<RunRow> {
    let mut rows = Vec::new();
    for rel in walk(repo, &repo.join("tests/runs")) {
        if !rel.ends_with(".md") || rel.ends_with("README.md") {
            continue;
        }
        let raw = read(&repo.join(&rel));
        let denied = raw.lines().any(|l| l.split_once(". denied: ").map_or(false, |(n, _)| n.chars().all(|c| c.is_ascii_digit())));
        let (h, _) = match parse_header(&raw) {
            Some(x) => x,
            None => continue,
        };
        if first(&h, "type") != "result" {
            continue;
        }
        let num = |k: &str| first(&h, k).parse::<f64>().unwrap_or(0.0);
        let checks: Vec<(String, String)> = first(&h, "checks")
            .split(", ")
            .filter_map(|c| c.split_once(' ').map(|(a, b)| (a.to_string(), b.to_string())))
            .collect();
        let trial = first(&h, "trial");
        let l4_criterion = if trial.ends_with("-local-type") {
            check_row(&raw, "L4").map(|(res, det)| res == "pass" || l4_only_serves(&det))
        } else {
            None
        };
        rows.push(RunRow {
            file: rel.trim_start_matches("tests/runs/").to_string(),
            excluded: first(&h, "excluded"),
            batch: batch_of(&h),
            trial,
            outcome: first(&h, "outcome"),
            date: first(&h, "date"),
            agent: first(&h, "agent"),
            convention: first(&h, "convention"),
            cost: reported_cost(&h),
            tokens: (num("tokens-in") + num("tokens-out") + if first(&h, "backend") == "codex" { 0.0 } else { num("tokens-cache-write") + num("tokens-cache-read") }) as u64,
            seconds: num("seconds") as u64,
            checks,
            denied,
            l4_criterion,
            serves_nothing: raw.contains("; serving nothing yet: "),
            rung: first(&h, "rung"),
            step: first(&h, "ladder"),
        });
    }
    rows
}

fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

/// Historical records without cost fields retain their old zero default. Explicit unknowns do not.
pub fn reported_cost(h: &BTreeMap<String, Vec<String>>) -> Option<f64> {
    let value = |key| {
        let s = first(h, key);
        if s.is_empty() { Some(0.0) } else { s.parse::<f64>().ok().filter(|n| n.is_finite()) }
    };
    Some(value("cost-usd")? + value("judge-cost-usd")?)
}

pub fn cost_text(cost: Option<f64>) -> String {
    cost.map(|n| format!("${n:.2}")).unwrap_or_else(|| "cost not reported".into())
}

fn fmt_tokens(t: f64) -> String {
    if t >= 1_000_000.0 { format!("{:.1}M", t / 1_000_000.0) } else { format!("{}k", (t / 1000.0).round() as u64) }
}

fn list(mut v: Vec<String>) -> String {
    v.sort();
    v.dedup();
    v.join(", ")
}

/// Passes over finished runs, with their 95% Wilson interval and the errors apart:
/// `k/n (lo-hi%)`, or `k/n (lo-hi%), e errors`.
fn cell(rs: &[&RunRow]) -> String {
    if rs.is_empty() {
        return "not run".into();
    }
    let k = rs.iter().filter(|r| r.outcome == "pass").count();
    let n = rs.iter().filter(|r| r.outcome == "pass" || r.outcome == "fail").count();
    let e = rs.iter().filter(|r| r.outcome == "error").count();
    if e > 0 { format!("{}, {e} error{}", count_ci(k, n), if e > 1 { "s" } else { "" }) } else { count_ci(k, n) }
}

/// A batch run on a ladder: the count of each rung, in the ladder's order, the confirmation said
/// ("Haiku 4/5 · Sonnet 5/5, confirmation"). A batch with no rung: its count alone.
fn ladder_cell(rs: &[&RunRow]) -> String {
    if !rs.iter().any(|r| !r.rung.is_empty()) {
        return cell(rs);
    }
    let order = |r: &str| ["haiku", "sonnet", "opus"].iter().position(|x| *x == r).unwrap_or(9);
    let mut groups: Vec<(String, String)> = rs.iter().map(|r| (r.rung.clone(), r.step.clone())).collect();
    groups.sort_by_key(|(r, s)| (order(r), r.clone(), s == "confirmation"));
    groups.dedup();
    groups
        .iter()
        .map(|(rung, step)| {
            let these: Vec<&RunRow> = rs.iter().copied().filter(|r| r.rung == *rung && r.step == *step).collect();
            let name = if rung.is_empty() { "outside the ladder".to_string() } else { capitalize(rung) };
            format!("{name} {}{}", cell(&these), if step == "confirmation" { ", confirmation" } else { "" })
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// A run that fails only on L4, where L4 holds by its written criterion, passes by that criterion.
fn passes_by_l4_criterion(r: &RunRow) -> bool {
    r.outcome == "pass" || (r.outcome == "fail" && r.l4_criterion == Some(true) && r.checks.iter().all(|(id, res)| res == "pass" || id == "L4"))
}

/// The batches run before the public history began: their run objects cite commits of the history
/// the founder keeps, which are not public.
const KEPT_HISTORY_BATCHES: u32 = 3;

/// The README's proof table and `tests/runs/README.md`, both computed from the run objects. Every
/// batch is shown, the latest first; smoke runs are listed in the runs view, not counted in a batch.
pub fn table(repo: &Path, trials: &[Trial]) -> Res<(String, String)> {
    let rows = load_runs(repo);
    let mut batches: Vec<u32> = rows.iter().filter_map(|r| r.batch.parse::<u32>().ok()).collect();
    batches.sort_by_key(|b| std::cmp::Reverse(*b));
    batches.dedup();
    let of = |t: &str, b: u32| -> Vec<&RunRow> { rows.iter().filter(|r| r.trial == t && r.batch == b.to_string()).collect() };

    let mut readme = String::from("| Question |");
    for b in &batches {
        readme.push_str(&format!(" Batch {b} |"));
    }
    readme.push_str(" Trace |\n|---|");
    for _ in &batches {
        readme.push_str("---|");
    }
    readme.push_str("---|\n");
    for t in trials {
        readme.push_str(&format!("| {} |", t.question));
        for b in &batches {
            readme.push_str(&format!(" {} |", ladder_cell(&of(t.id, *b))));
        }
        readme.push_str(&format!(" [{}](tests/runs/{}/) |\n", t.id, t.id));
    }
    readme.push('\n');
    let kept = batches.iter().any(|b| *b <= KEPT_HISTORY_BATCHES);
    for b in &batches {
        let rs: Vec<&RunRow> = rows.iter().filter(|r| r.batch == b.to_string()).collect();
        let cost = cost_text(rs.iter().map(|r| r.cost).sum());
        readme.push_str(&format!(
            "- **Batch {b}**: {} runs, {}; {}; convention {}; {cost} at API prices as the CLI reports them.\n",
            rs.len(),
            list(rs.iter().map(|r| r.date.clone()).collect()),
            list(rs.iter().map(|r| r.agent.clone()).collect()),
            list(rs.iter().map(|r| r.convention.clone()).collect())
        ));
    }
    let mut notes = String::new();
    if kept {
        notes.push_str("- **Commit ids**: batches 1 to 3 cite commits of the history written before publication, which the founder keeps; the public history starts at Convention 0.3, draft. Batch 3 ran against the same text (`convention/`, `setup/`, `models/`, `AGENTS.md`) as the first public commit, apart from three lines of `convention/README.md` that drop the earlier name.\n");
    }
    if batches.iter().any(|b| *b >= 3) {
        notes.push_str("- **Header criteria**: batches 1 and 2 are checked by version 1, which asks for `serves` on every object but a root; from batch 3, by version 2, fixed before batch 3 ran, where an object may serve nothing yet. Version 1 stays computable from every run, and is read again below where it differs.\n");
    }
    // Read again, from what each run recorded: L4 by its written criterion, and the batches checked
    // by version 2 of the header criteria as version 1 would read them.
    let mut again = Vec::new();
    for t in trials.iter().filter(|t| t.id.ends_with("-local-type")) {
        let parts: Vec<String> = batches
            .iter()
            .rev()
            .filter_map(|b| {
                let rs = of(t.id, *b);
                let k = rs.iter().filter(|r| passes_by_l4_criterion(r)).count();
                let n = rs.iter().filter(|r| r.outcome == "pass" || r.outcome == "fail").count();
                let recorded = rs.iter().filter(|r| r.outcome == "pass").count();
                if k != recorded { Some(format!("{k}/{n} in batch {b}")) } else { None }
            })
            .collect();
        if !parts.is_empty() {
            again.push(format!("- **{}, read by the written criterion of L4**, which the code exceeded until pass 2 by also asking for `serves`: {}.", t.id, parts.join(", ")));
        }
    }
    for b in batches.iter().filter(|b| **b >= 3) {
        let parts: Vec<String> = trials
            .iter()
            .filter_map(|t| {
                let rs = of(t.id, *b);
                let k1 = rs.iter().filter(|r| r.outcome == "pass" && !r.serves_nothing).count();
                let n = rs.iter().filter(|r| r.outcome == "pass" || r.outcome == "fail").count();
                let k = rs.iter().filter(|r| r.outcome == "pass").count();
                if k1 != k { Some(format!("{} {k1}/{n}", t.id)) } else { None }
            })
            .collect();
        if !parts.is_empty() {
            again.push(format!("- **Batch {b}, read by version 1 of the header criteria**, which asked for `serves` on every object but a root: {}.", parts.join(", ")));
        }
    }
    for a in &again {
        notes.push_str(&a.replace("](tests/runs/", "]("));
        notes.push('\n');
    }
    if !notes.is_empty() {
        readme.push_str("- **Reading the counts**: the commit ids, the versions of the criteria, and the counts read again are in [the runs](tests/runs/README.md#reading-the-counts).\n");
    }

    let mut detail = String::from("# Runs\n\nA view of the run objects in this folder, generated by `convention-trials table`; never edited by hand. Each run is a `result` object (`loop@0.1` until Convention 0.3, `core@0.1` from 0.4), under CC BY 4.0 like the rest of the text. Its checks were fixed before the first counted run, in the trial's file, and versioned there when the convention changed. Every batch is shown; the smoke runs are listed at the end.\n\n");
    detail.push_str("| Trial | Batch | Passed | Failed, with a command denied | Errors | Model | Dates | Median tokens | Median cost | Median time |\n|---|---|---|---|---|---|---|---|---|---|\n");
    let mut per_check = String::new();
    for t in trials {
        let mut lines = Vec::new();
        for b in &batches {
            let rs = of(t.id, *b);
            if rs.is_empty() {
                continue;
            }
            let e = rs.iter().filter(|r| r.outcome == "error").count();
            let d = rs.iter().filter(|r| r.outcome == "fail" && r.denied).count();
            let k = rs.iter().filter(|r| r.outcome == "pass").count();
            let n = rs.iter().filter(|r| r.outcome == "pass" || r.outcome == "fail").count();
            let mt = median(rs.iter().map(|r| r.tokens as f64).collect());
            let mc = cost_text(rs.iter().map(|r| r.cost).collect::<Option<Vec<_>>>().map(median));
            let ms = median(rs.iter().map(|r| r.seconds as f64).collect());
            detail.push_str(&format!(
                "| [{}]({}/) | {b} | {} | {d} | {e} | {} | {} | {} | {} | {} s |\n",
                t.id,
                t.id,
                count_ci(k, n),
                list(rs.iter().map(|r| r.agent.clone()).collect()),
                list(rs.iter().map(|r| r.date.clone()).collect()),
                fmt_tokens(mt),
                mc,
                ms as u64
            ));
            let mut by: BTreeMap<String, (usize, usize)> = BTreeMap::new();
            for r in &rs {
                for (id, res) in &r.checks {
                    let e = by.entry(id.clone()).or_default();
                    e.1 += 1;
                    if res == "pass" {
                        e.0 += 1;
                    }
                }
            }
            lines.push(format!("batch {b}: {}", by.iter().map(|(id, (p, n))| format!("{id} {p}/{n}")).collect::<Vec<_>>().join(", ")));
        }
        if !lines.is_empty() {
            per_check.push_str(&format!("- **{}**: {}\n", t.id, lines.join("; ")));
        }
    }
    detail.push_str("\nIn all, by batch:\n\n");
    for b in batches.iter().map(|b| b.to_string()).chain(std::iter::once("smoke".to_string())) {
        let rs: Vec<&RunRow> = rows.iter().filter(|r| r.batch == b).collect();
        if rs.is_empty() {
            continue;
        }
        let label = if b == "smoke" { "smoke runs".to_string() } else { format!("batch {b}") };
        detail.push_str(&format!(
            "- {label}: {} runs, {} tokens (input, cache and output), {} at API prices as the CLI reports them.\n",
            rs.len(),
            fmt_tokens(rs.iter().map(|r| r.tokens as f64).sum()),
            cost_text(rs.iter().map(|r| r.cost).sum())
        ));
    }
    detail.push_str(&format!("\n## Each check\n\nHow many runs passed each check, out of the runs that reached it, batch by batch.\n\n{per_check}"));
    if !notes.is_empty() {
        detail.push_str("\n## Reading the counts\n\nWhat to know before comparing the batches. The counts read again come from what each run recorded, without changing it.\n\n");
        detail.push_str(&notes);
    }
    let marked: Vec<&RunRow> = rows.iter().filter(|r| !r.excluded.is_empty()).collect();
    if !marked.is_empty() {
        detail.push_str("\n## Runs with a mark\n\nKept as they were written, with the mark each one carries. The smoke runs are not a batch; the runs of batch 1 are shown in their column.\n\n");
        for r in &marked {
            detail.push_str(&format!("- [{}]({}): {}, batch {}: {}\n", r.file, r.file, r.outcome, r.batch, r.excluded));
        }
    }
    if kept {
        detail.push_str("\n## Commit ids\n\nEach run keeps the commit id it was written with (`convention: <version> at <id>`). The smoke runs and batches 1 to 3 cite commits of the history written before publication, which the founder keeps; they are not in the public history, which starts at Convention 0.3, draft. Batch 3 ran against the same text (`convention/`, `setup/`, `models/`, `AGENTS.md`) as the first public commit, apart from three lines of `convention/README.md` that drop the earlier name.\n");
    }
    Ok((readme, detail))
}

/// Marks run objects as not counted, with the reason, without changing anything else in them.
pub fn exclude(repo: &Path, reason: &str, files: &[String]) -> Res<usize> {
    let mut n = 0;
    for f in files {
        let p = repo.join(f);
        let text = read(&p);
        if text.is_empty() || text.contains("\nexcluded: ") {
            continue;
        }
        let Some(i) = text.find("\noutcome: ") else { continue };
        let j = text[i + 1..].find('\n').map(|x| x + i + 1).unwrap_or(text.len());
        let updated = format!("{}\nexcluded: {}{}", &text[..j], reason, &text[j..]);
        write(&p, &updated)?;
        n += 1;
    }
    Ok(n)
}

pub fn replace_between(text: &str, begin: &str, end: &str, inner: &str) -> Res<String> {
    let a = text.find(begin).ok_or(format!("no marker {begin}"))? + begin.len();
    let b = text.find(end).ok_or(format!("no marker {end}"))?;
    Ok(format!("{}\n{}{}", &text[..a], inner, &text[b..]))
}

// ---------------------------------------------------------------- links

/// GitHub's anchor for a heading: lowercase, punctuation dropped, spaces as hyphens.
fn slug(h: &str) -> String {
    let mut s = String::new();
    for c in h.trim().chars() {
        if c.is_alphanumeric() {
            s.extend(c.to_lowercase());
        } else if c == ' ' || c == '-' {
            s.push('-');
        } else if c == '_' {
            s.push('_');
        }
    }
    s
}

pub fn anchors(md: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_code = false;
    for line in md.lines() {
        if line.starts_with("```") {
            in_code = !in_code;
        }
        if in_code {
            continue;
        }
        if line.starts_with('#') {
            let h = line.trim_start_matches('#');
            let base = slug(&h.replace('`', ""));
            let mut a = base.clone();
            let mut i = 1;
            while out.contains(&a) {
                a = format!("{base}-{i}");
                i += 1;
            }
            out.push(a);
        }
    }
    out
}

/// Every relative link of every Markdown file tracked or about to be: does its file exist, and
/// its anchor? Returns the broken ones.
pub fn check_links(repo: &Path) -> Vec<String> {
    let mut broken = Vec::new();
    let files: Vec<String> = walk(repo, repo).into_iter().filter(|f| f.ends_with(".md") && !f.starts_with(".local/") && !f.starts_with("tests/runner/target")).collect();
    for f in &files {
        let text = read(&repo.join(f));
        let dir = Path::new(f).parent().unwrap_or(Path::new("")).to_path_buf();
        let mut in_code = false;
        for line in text.lines() {
            if line.trim_start().starts_with("```") {
                in_code = !in_code;
            }
            if in_code {
                continue;
            }
            let mut rest = line;
            while let Some(i) = rest.find("](") {
                let after = &rest[i + 2..];
                let Some(j) = after.find(')') else { break };
                let target = after[..j].trim();
                rest = &after[j + 1..];
                if target.is_empty() || target.contains("://") || target.starts_with("mailto:") || target.contains(' ') {
                    continue;
                }
                let (file, anchor) = match target.split_once('#') {
                    Some((a, b)) => (a, Some(b)),
                    None => (target, None),
                };
                let path = if file.is_empty() { PathBuf::from(f) } else { normalize(&dir.join(file)) };
                let full = repo.join(&path);
                if !full.exists() {
                    broken.push(format!("{f}: {target} (no such file)"));
                    continue;
                }
                if let Some(a) = anchor {
                    if full.is_file() && path.extension().map_or(false, |e| e == "md") && !anchors(&read(&full)).iter().any(|x| x == a) {
                        broken.push(format!("{f}: {target} (no such anchor)"));
                    }
                }
            }
        }
    }
    broken
}

fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_follow_github() {
        assert_eq!(slug(" The axes as state machines (proposed)"), "the-axes-as-state-machines-proposed");
        assert_eq!(slug(" Routines: the loop that runs alone (candidate)"), "routines-the-loop-that-runs-alone-candidate");
        assert_eq!(slug(" Section 5. Between us"), "section-5-between-us");
    }

    #[test]
    fn scrub_replaces_paths_and_terms() {
        let root = Path::new("C:\\tmp\\run-1");
        let t = scrub("cwd C:\\tmp\\run-1\\home and C:/tmp/run-1/home by Someone", root, &["someone".into()]);
        assert_eq!(t, "cwd <fixture>\\home and <fixture>/home by <redacted>");
        let t = scrub("Glob in C:\\tmp\\convention-ref, beside C:\\tmp\\run-1", root, &[]);
        assert_eq!(t, "Glob in <scratch>\\convention-ref, beside <fixture>");
    }
}

#[cfg(test)]
mod path_tests {
    use super::*;

    #[test]
    fn a_path_ending_in_the_run_folder_is_the_fixture() {
        let s = "Initialized in X:/Some/Other/Prefix/convention-trials/30-setup-2026-11-17-06-93080/home/.git/ ok";
        assert_eq!(replace_path_ending_in(s, "30-setup-2026-11-17-06-93080"), "Initialized in <fixture>/home/.git/ ok");
    }
}

/// `check_row`, for the self-tests.
#[cfg(test)]
pub fn check_row_for_test(raw: &str, id: &str) -> Option<(String, String)> {
    check_row(raw, id)
}
