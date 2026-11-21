//! convention-trials: the Convention's canonical trials, run with real agents.
//!
//! The harness is deterministic: the same fixture (same files, same commit ids), the same prompt,
//! the same versions, the same checks. The agent is not: each trial runs N times, and the proof
//! reads k out of n. See `tests/README.md`.

mod agent;
mod budget;
mod checks;
mod codex;
mod ladder;
mod matrix;
mod record;
mod space;
mod trials;
mod util;

use agent::{AgentConfig, Backend};
use space::Convention;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use trials::{Ctx, RunData, Trial};
use util::*;

fn usage() -> ! {
    eprintln!(
        "usage: convention-trials <command>\n\
         \n  list                          the trials, with their questions\
         \n  run <ids|all> [options]       run trials with a real agent, write each run as an object\
         \n      --batch <n>               the batch the runs belong to, said before they start (required)\
         \n      --n 5 --model sonnet --judge haiku --jobs 4 --timeout-min 15\
         \n      --backend claude|codex    agent CLI (default claude)\
         \n      --judge-backend claude|codex   judge CLI (default: agent backend)\
         \n      --codex <executable>      Codex CLI (default codex); use --model and --judge for model ids\
         \n      --max-runs 10 --max-invocations 60   durable per-batch attempt limits when Codex is selected\
         \n      --max-utilization 0.85    stop starting runs above this share of the rate limit\
         \n      --per-run-cap <usd>       passed to the CLI as --max-budget-usd (none by default for run)\
         \n      --records <dir>           where run objects go (default tests/runs; smoke runs: .local/smoke)\
         \n      --keep                    keep each fixture after its run\
         \n      --claude <path>           the Claude Code CLI (default: claude); --scratch <dir>, where fixtures are built\
         \n  ladder <ids> --batch <n> --cap <usd> [options]\
         \n                                each trial on the cheapest rung first, climbing only when it fails,\
         \n                                confirmed once on the rung above; a budget guard before every batch\
         \n      --rungs haiku,sonnet,opus  pinned as claude-haiku-5-5, claude-sonnet-5-5, claude-opus-5-5\
         \n      --n 5 --threshold 4 --per-run-cap 1.50 --no-control\
         \n      --first-estimate 0.30     the per-run estimate, at Haiku's price, before any run of the trial\
         \n      --price-ratio haiku=1,sonnet=3,opus=5   (inferred defaults)\
         \n      and --jobs, --timeout-min, --max-utilization, --records, --keep, --claude, --scratch as for run\
         \n  check <space dir>             the computed checks, read-only, with no agent\
         \n  check --fixture <name>        the same, on a fixture built for it (core, control, or a trial's id)\
         \n  check --urls <files...>       ask every https:// URL of the files for its status (the network, from the harness)\
         \n      --record <trial id> --batch <n> [--records <dir>]   write the result as a run object, agent none\
         \n  check --trial <id> [<dir>]    a trial with no agent (35-links, 44-projection-check), on <dir> or the core fixture,\
         \n                                with its own check ids; --batch <n> [--records <dir>] writes it as a run object\
         \n  fixture <id> <dir>            build a fixture in <dir>, to look at it: core, control, a trial's id, or <id>-control\
         \n  table                         regenerate the README's proof table and tests/runs/README.md\
         \n  matrix [--batch <n>]          regenerate tests/runs/MATRIX.md and images/results.svg (the latest batch by default)\
         \n  links                         check every relative link and anchor\
         \n  template                      regenerate setup/AGENTS.template.md from convention/roles.md\
         \n  exclude <reason> <files...>   mark runs as not counted, with the reason; they stay as written\
         \n\
         \nAny trial id with -control (for example 02-reuse-control) is its control arm: the same fixture without AGENTS.md, space.md and CLAUDE.md, no copy of the convention, the same prompt and the same checks; an empty folder with git for a setup trial."
    );
    std::process::exit(2)
}

fn repo_root() -> PathBuf {
    let mut d = std::env::current_dir().expect("cwd");
    loop {
        if d.join("convention/doctrine.md").exists() {
            return d;
        }
        if !d.pop() {
            eprintln!("run from inside the convention repository");
            std::process::exit(2);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else { usage() };
    let repo = repo_root();
    match cmd.as_str() {
        "list" => {
            for t in trials::all() {
                println!("{:<16} {}  ({})", t.id, t.question, t.file);
            }
            println!("\nWith no agent, through `check --trial <id>`:");
            for t in trials::check_trials() {
                println!("{:<20} {}  ({})", t.id, t.question, t.file);
            }
            println!("\nAny id with -control: its control arm, the same fixture without the convention's files, the same prompt and checks.");
        }
        "links" => {
            let broken = record::check_links(&repo);
            for b in &broken {
                println!("broken: {b}");
            }
            println!("{} broken link(s)", broken.len());
            if !broken.is_empty() {
                std::process::exit(1);
            }
        }
        "table" => {
            let ts = trials::all_with_controls(&repo.join("tests/runs"));
            let (readme_table, detail) = record::table(&repo, &ts).unwrap_or_else(|e| fail(&e));
            let readme_path = repo.join("README.md");
            let readme = read(&readme_path);
            let updated = record::replace_between(&readme, "<!-- proof:begin -->", "<!-- proof:end -->", &readme_table).unwrap_or_else(|e| fail(&e));
            write(&readme_path, &updated).unwrap_or_else(|e| fail(&e));
            write(&repo.join("tests/runs/README.md"), &detail).unwrap_or_else(|e| fail(&e));
            println!("README.md and tests/runs/README.md regenerated from the run objects");
        }
        "matrix" => {
            let ts = trials::all();
            let (md, svg) = matrix::matrix(&repo, &ts, opt(&args, "--batch").as_deref()).unwrap_or_else(|e| fail(&e));
            write(&repo.join("tests/runs/MATRIX.md"), &md).unwrap_or_else(|e| fail(&e));
            write(&repo.join("images/results.svg"), &svg).unwrap_or_else(|e| fail(&e));
            println!("tests/runs/MATRIX.md and images/results.svg regenerated from the run objects");
        }
        "template" => {
            let c = Convention::load(&repo).unwrap_or_else(|e| fail(&e));
            write(&repo.join("setup/AGENTS.template.md"), &c.agents_template()).unwrap_or_else(|e| fail(&e));
            println!("setup/AGENTS.template.md regenerated from convention/roles.md");
        }
        "fixture" => {
            let (Some(id), Some(dir)) = (args.get(1), args.get(2)) else { usage() };
            let cfg = config(&args, Path::new(dir));
            let c = Convention::load(&repo).unwrap_or_else(|e| fail(&e));
            let git = Git { empty_config: cfg.empty_git_config.clone() };
            let (build, control) = trials::builder(id).unwrap_or_else(|| fail("no such fixture: core, control, a trial's id, or <id>-control"));
            let ctx = Ctx { c: &c, git: &git, cfg: &cfg, control };
            let param = trials::find(id).map(|t| t.param).unwrap_or(0);
            let s = build(&ctx, Path::new(dir), param).unwrap_or_else(|e| fail(&e));
            println!("fixture {id} at {}, base {}", s.space.display(), if s.base.is_empty() { "none" } else { &s.base });
        }
        "run" => run(&repo, &args),
        "ladder" => run_ladder(&repo, &args),
        "check" => run_check(&repo, &args),
        "scrub" => {
            let terms = record::scrub_terms(&repo);
            let n = record::rescrub(&repo, &terms).unwrap_or_else(|e| fail(&e));
            println!("{n} run object(s) scrubbed again");
        }
        "exclude" => {
            let Some(reason) = args.get(1) else { usage() };
            let n = record::exclude(&repo, reason, &args[2..]).unwrap_or_else(|e| fail(&e));
            println!("{n} run(s) marked as not counted");
        }
        _ => usage(),
    }
}

fn fail(e: &str) -> ! {
    eprintln!("error: {e}");
    std::process::exit(1)
}

fn opt(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn num_opt<T: std::str::FromStr>(args: &[String], name: &str, default: T) -> T {
    match opt(args, name) {
        Some(v) => v.parse().unwrap_or_else(|_| fail(&format!("{name}: '{v}' is not a number"))),
        None => default,
    }
}

fn config(args: &[String], scratch: &Path) -> AgentConfig {
    let backend = Backend::parse(&opt(args, "--backend").unwrap_or_else(|| "claude".into())).unwrap_or_else(|e| fail(&e));
    let judge_backend = Backend::parse(&opt(args, "--judge-backend").unwrap_or_else(|| backend.name().into())).unwrap_or_else(|e| fail(&e));
    std::fs::create_dir_all(scratch).ok();
    let empty = std::path::absolute(scratch.join("empty.gitconfig")).unwrap_or_else(|e| fail(&e.to_string()));
    if !empty.exists() {
        write(&empty, "").ok();
    }
    let codex_home = opt(args, "--codex-home").map(PathBuf::from);
    if backend == Backend::Codex || judge_backend == Backend::Codex {
        match &codex_home {
            None => fail("the Codex backend needs --codex-home <dir>: a Codex home that holds only a login, so that none of the person's instructions, skills, plugins, memories or hooks reach the trial"),
            Some(h) if !h.join("auth.json").exists() => fail(&format!("no Codex login in {}: run `codex login` once with CODEX_HOME set to that folder", h.display())),
            _ => {}
        }
    }
    AgentConfig {
        budget: None,
        backend,
        judge_backend,
        claude: opt(args, "--claude").unwrap_or_else(|| "claude".into()),
        codex: opt(args, "--codex").unwrap_or_else(|| "codex".into()),
        codex_home,
        model: opt(args, "--model").unwrap_or_else(|| if backend == Backend::Claude { "sonnet" } else { "gpt-6.1-sol" }.into()),
        judge: opt(args, "--judge").unwrap_or_else(|| if judge_backend == Backend::Claude { "haiku" } else { "gpt-6-astra" }.into()),
        timeout: Duration::from_secs(60 * num_opt::<u64>(args, "--timeout-min", 15)),
        empty_git_config: empty,
        max_budget_usd: opt(args, "--per-run-cap").map(|v| v.parse().unwrap_or_else(|_| fail("--per-run-cap: not a number"))),
    }
}

/// Not under the system temp folder: git-bash shows that folder as /tmp, a path the agent's file
/// tools then resolve elsewhere on Windows.
fn scratch_dir(args: &[String]) -> PathBuf {
    opt(args, "--scratch").map(|p| std::path::absolute(p).unwrap_or_else(|e| fail(&e.to_string()))).unwrap_or_else(|| {
        std::env::var("LOCALAPPDATA").map(|l| PathBuf::from(l).join("convention-trials")).unwrap_or_else(|_| std::env::temp_dir().join("convention-trials"))
    })
}

/// Where run objects go: `tests/runs`, or `--records <dir>` (smoke runs go to `.local/smoke`).
fn records_dir(repo: &Path, args: &[String]) -> PathBuf {
    match opt(args, "--records") {
        Some(d) => {
            let p = PathBuf::from(&d);
            if p.is_absolute() { p } else { std::env::current_dir().map(|c| c.join(&p)).unwrap_or(p) }
        }
        None => repo.join("tests/runs"),
    }
}

fn batch_arg(args: &[String]) -> String {
    // Every counted run belongs to a batch, said before it starts; the views show every batch.
    opt(args, "--batch").filter(|b| b.parse::<u32>().is_ok()).unwrap_or_else(|| fail("say which batch the runs belong to: --batch <n>"))
}

fn select(sel: &str) -> Vec<Trial> {
    if sel == "all" {
        return trials::all();
    }
    sel.split(',').map(|id| trials::find(id.trim()).unwrap_or_else(|| fail(&format!("no trial '{id}'")))).collect()
}

/// The commit of the convention a run reads, and whether its text has uncommitted changes.
fn convention_commit(repo: &Path, c: &Convention, git: &Git) -> String {
    let head = git.run(repo, &["rev-parse", "--short", "HEAD"]).unwrap_or_default();
    let dirty = git.run(repo, &["status", "--porcelain", "--", "convention", "models", "setup"]).unwrap_or_default();
    format!("{} at {}{}", c.version, head, if dirty.trim().is_empty() { "" } else { " (with uncommitted changes)" })
}

/// What a batch needs besides its trials.
struct BatchOpts {
    n: usize,
    jobs: usize,
    max_u: f64,
    keep: bool,
    batch: String,
    records: PathBuf,
    scratch: PathBuf,
    rung: String,
    step: String,
    /// The `loop:` iteration the runs belong to, or "none".
    loop_iteration: String,
}

impl BatchOpts {
    fn from(repo: &Path, args: &[String]) -> BatchOpts {
        BatchOpts {
            n: num_opt(args, "--n", 5),
            jobs: num_opt(args, "--jobs", if opt(args, "--backend").as_deref() == Some("codex") || opt(args, "--judge-backend").as_deref() == Some("codex") { 1 } else { 4 }),
            max_u: num_opt(args, "--max-utilization", 0.85),
            keep: args.iter().any(|a| a == "--keep"),
            batch: batch_arg(args),
            records: records_dir(repo, args),
            scratch: scratch_dir(args),
            rung: String::new(),
            step: String::new(),
            loop_iteration: opt(args, "--loop").unwrap_or_else(|| "none".into()),
        }
    }
}

struct Outcome {
    outcome: String,
    cost: f64,
    /// Does the run pass its outcome checks: pass, fail, error or unmarked.
    outcome_checks: String,
    /// Why the agent gave no result, from its stderr; empty when it answered.
    failure: String,
}

struct Job {
    trial: usize,
    run: usize,
}

/// Runs `n` runs of each trial, `jobs` at a time, and writes each as an object under the records
/// folder. Run numbers are taken before any run starts, so parallel runs never collide.
fn run_batch(repo: &Path, c: &Convention, cfg: &AgentConfig, trials: &[Trial], o: &BatchOpts, stop: &AtomicBool) -> (Vec<Outcome>, usize) {
    let git = Git { empty_config: cfg.empty_git_config.clone() };
    let date = today();
    let cli = agent::cli_version(cfg, cfg.backend);
    let conv_commit = convention_commit(repo, c, &git);
    let terms = record::scrub_terms(repo);
    let on = if o.rung.is_empty() { String::new() } else { format!(", {} {}", o.rung, o.step) };
    eprintln!("convention {conv_commit}; agent {} via {cli}; judge {}; {} trial(s) x {}; {} at a time{on}", cfg.model, cfg.judge, trials.len(), o.n, o.jobs);
    let mut queue = Vec::new();
    for (ti, t) in trials.iter().enumerate() {
        let existing = walk(&o.records, &o.records.join(t.id)).iter().filter(|f| f.contains(&format!("/{date}-"))).count();
        for k in 0..o.n {
            queue.push(Job { trial: ti, run: existing + k + 1 });
        }
    }
    let queue = Arc::new(Mutex::new(queue.into_iter().rev().collect::<Vec<_>>()));
    let results = Arc::new(Mutex::new(Vec::<Outcome>::new()));
    std::thread::scope(|scope| {
        for _ in 0..o.jobs.max(1) {
            let queue = queue.clone();
            let results = results.clone();
            let (git, terms, date, cli, conv_commit) = (&git, &terms, &date, &cli, &conv_commit);
            scope.spawn(move || loop {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let Some(job) = queue.lock().unwrap().pop() else { break };
                if let Some(b) = &cfg.budget {
                    if let Err(reason) = b.reserve("runs", cfg.backend.name(), &cfg.model) {
                        stop.store(true, Ordering::SeqCst);
                        eprintln!("stopped: {reason}");
                        break;
                    }
                }
                let t = &trials[job.trial];
                let ctx = Ctx { c, git, cfg, control: trials::is_control(t) };
                let (line, out) = match one_run(repo, &ctx, t, job.run, date, cli, conv_commit, terms, o) {
                    Ok((path, out, cost, oc, u, failure)) => {
                        if let Some(u) = u {
                            if u > o.max_u {
                                stop.store(true, Ordering::SeqCst);
                                eprintln!("rate-limit utilization {u:.2} is above {}: no new run starts", o.max_u);
                            }
                        }
                        let shown = path.strip_prefix(repo).map(|p| p.to_path_buf()).unwrap_or(path);
                        let price = if cfg.backend == Backend::Codex || cfg.judge_backend == Backend::Codex { "Codex cost not reported".into() } else { format!("${cost:.2}") };
                        (format!("{} run {}: {} ({price}, {})", t.id, job.run, out, shown.display()), Outcome { outcome: out.to_string(), cost, outcome_checks: oc, failure })
                    }
                    Err(e) => (format!("{} run {}: setup error: {e}", t.id, job.run), Outcome { outcome: "error".into(), cost: 0.0, outcome_checks: "error".into(), failure: e.clone() }),
                };
                eprintln!("{line}");
                results.lock().unwrap().push(out);
            });
        }
    });
    let left = queue.lock().unwrap().len();
    if left > 0 {
        eprintln!("{left} run(s) not started");
    }
    let r = std::mem::take(&mut *results.lock().unwrap());
    (r, left)
}

fn run(repo: &Path, args: &[String]) {
    let Some(sel) = args.get(1) else { usage() };
    let chosen = select(sel);
    let o = BatchOpts::from(repo, args);
    let mut cfg = config(args, &o.scratch);
    if cfg.backend == cfg.judge_backend && cfg.model == cfg.judge {
        fail("agent and judge must request different models");
    }
    if cfg.backend == Backend::Codex || cfg.judge_backend == Backend::Codex {
        if cfg.max_budget_usd.is_some() { fail("--per-run-cap cannot bound Codex cost"); }
        eprintln!("Codex: cost and quota utilization are not reported; --max-utilization cannot guard Codex calls. Use a bounded --n and --timeout-min.");
        let dir = state_dir(repo, &o.records, &format!("batch-{}-attempts", o.batch));
        let b = budget::Budget::open(&dir, num_opt(args, "--max-runs", 10), num_opt(args, "--max-invocations", 60)).unwrap_or_else(|e| fail(&e));
        if o.n.saturating_mul(chosen.len()) > b.remaining("runs") { fail("the requested batch exceeds the remaining --max-runs allowance"); }
        cfg.budget = Some(Arc::new(b));
    }
    let c = Convention::load(repo).unwrap_or_else(|e| fail(&e));
    let stop = AtomicBool::new(false);
    run_batch(repo, &c, &cfg, &chosen, &o, &stop);
}

fn run_ladder(repo: &Path, args: &[String]) {
    for flag in ["--backend", "--judge-backend"] {
        if opt(args, flag).map_or(false, |b| b != "claude") { fail("ladder supports Claude only: Codex has no dollar-cost guard"); }
    }
    let Some(sel) = args.get(1) else { usage() };
    let chosen = select(sel);
    let cap: f64 = opt(args, "--cap").and_then(|v| v.parse().ok()).unwrap_or_else(|| fail("say the spending cap of the ladder: --cap <usd>"));
    let rungs: Vec<String> = opt(args, "--rungs").unwrap_or_else(|| ladder::RUNGS.join(",")).split(',').map(|s| ladder::pin(s.trim())).filter(|s| !s.is_empty()).collect();
    let threshold: usize = num_opt(args, "--threshold", 4);
    let per_run_cap: f64 = num_opt(args, "--per-run-cap", 1.50);
    let first_estimate: f64 = num_opt(args, "--first-estimate", 0.30);
    let prices = opt(args, "--price-ratio").map(|p| ladder::Prices::parse(&p).unwrap_or_else(|e| fail(&e))).unwrap_or_default();
    let with_control = !args.iter().any(|a| a == "--no-control");
    let base = BatchOpts::from(repo, args);
    if threshold > base.n {
        fail(&format!("--threshold {threshold} is above --n {}: no rung could pass", base.n));
    }
    let c = Convention::load(repo).unwrap_or_else(|e| fail(&e));
    let reported = agent::claude_version(&config(args, &base.scratch));
    if let Some(why) = ladder::cli_mismatch(&reported) {
        fail(&why);
    }
    let at_start = ladder::spent(&ladder::seen(&base.records, &base.batch));
    eprintln!(
        "ladder of batch {}: {} trial(s); rungs {}; {} run(s) a rung, {} to pass; control arm {}; cap ${cap:.2}, ${at_start:.2} already spent in this batch; per run at most ${per_run_cap:.2}; price ratios {} (inferred); records in {}",
        base.batch,
        chosen.len(),
        rungs.join(", "),
        base.n,
        threshold,
        if with_control { "after each trial" } else { "not run" },
        prices.describe(),
        base.records.display()
    );
    let stop = AtomicBool::new(false);
    let ids: Vec<String> = chosen.iter().map(|t| t.id.to_string()).collect();
    let lo = ladder::LadderOpts { rungs: &rungs, n: base.n, threshold, cap, prices: &prices, first_estimate, control: with_control };
    let records = base.records.clone();
    let batch = base.batch.clone();
    let mut seen_now = || ladder::seen(&records, &batch);
    let mut runner = |trial: &str, rung: &str, step: &str| -> ladder::BatchResult {
        let t = chosen.iter().find(|t| t.id == trial).copied().or_else(|| trials::find(trial)).unwrap_or_else(|| fail(&format!("no trial '{trial}'")));
        let mut cfg = config(args, &base.scratch);
        cfg.model = rung.to_string();
        cfg.judge = ladder::judge_for(rung, &rungs);
        cfg.max_budget_usd = Some(per_run_cap);
        let o = BatchOpts { rung: ladder::family(rung), step: step.to_string(), ..BatchOpts::from(repo, args) };
        let (outs, left) = run_batch(repo, &c, &cfg, std::slice::from_ref(&t), &o, &stop);
        let mut r = ladder::BatchResult {
            passed: outs.iter().filter(|x| x.outcome == "pass").count(),
            outcome_passed: outs.iter().filter(|x| x.outcome_checks == "pass").count(),
            unmarked: outs.iter().filter(|x| x.outcome_checks == "unmarked").count(),
            finished: outs.iter().filter(|x| x.outcome == "pass" || x.outcome == "fail").count(),
            errors: outs.iter().filter(|x| x.outcome == "error").count(),
            cost: outs.iter().map(|x| x.cost).sum(),
            stopped: if stop.load(Ordering::SeqCst) || left > 0 { Some(format!("the batch stopped with {left} run(s) not started (the rate limit)")) } else { None },
        };
        if r.stopped.is_none() {
            r.stopped = ladder::none_answered(&r, &outs.iter().map(|x| x.failure.clone()).collect::<Vec<_>>());
        }
        r
    };
    let mut say = |s: &str| eprintln!("{s}");
    let (report, halted) = ladder::climb(&ids, &lo, &mut seen_now, &mut runner, &mut say);
    println!();
    for tl in &report {
        println!("{}", ladder::summary(tl));
    }
    let not_reached: Vec<&String> = ids.iter().filter(|id| !report.iter().any(|r| &r.trial == *id)).collect();
    if !not_reached.is_empty() {
        println!("not started: {}", not_reached.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "));
    }
    let total = ladder::spent(&ladder::seen(&base.records, &base.batch));
    println!("spent in batch {}: ${total:.2} in all, ${:.2} by this ladder; cap ${cap:.2}", base.batch, total - at_start);
    if let Some(h) = halted {
        println!("stopped: {h}");
    }
}

fn run_check(repo: &Path, args: &[String]) {
    let scratch = scratch_dir(args);
    let cfg = config(args, &scratch);
    let git = Git { empty_config: cfg.empty_git_config.clone() };
    let c = Convention::load(repo).unwrap_or_else(|e| fail(&e));
    let started = std::time::Instant::now();
    let started_at = now_utc();
    if let Some(id) = opt(args, "--trial") {
        return run_check_trial(repo, args, &c, &git, &cfg, &id, started, &started_at);
    }
    let mut built: Option<PathBuf> = None;
    let (mut checks, measures, target, fixture, tree, inputs) = if args.iter().any(|a| a == "--urls") {
        let i = args.iter().position(|a| a == "--urls").unwrap();
        let files: Vec<String> = args[i + 1..].iter().take_while(|a| !a.starts_with("--")).cloned().collect();
        if files.is_empty() {
            fail("check --urls <files...>");
        }
        let texts: Vec<(String, String)> = files
            .iter()
            .map(|f| {
                let p = PathBuf::from(f);
                let p = if p.exists() { p } else { repo.join(f) };
                (f.replace('\\', "/"), read(&p))
            })
            .collect();
        let (ch, me) = checks::url_checks(&texts, &checks::url_status);
        let inputs: Vec<(String, String)> = texts.iter().map(|(n, t)| (n.clone(), sha256(t.as_bytes()))).collect();
        (ch, me, format!("the https:// URLs of {}", files.join(", ")), "none: files of the repository".to_string(), "none".to_string(), inputs)
    } else {
        let space = if let Some(name) = opt(args, "--fixture") {
            let (build, control) = trials::builder(&name).unwrap_or_else(|| fail("no such fixture: core, control, a trial's id, or <id>-control"));
            let root = scratch.join(format!("check-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let ctx = Ctx { c: &c, git: &git, cfg: &cfg, control };
            let s = build(&ctx, &root, trials::find(&name).map(|t| t.param).unwrap_or(0)).unwrap_or_else(|e| fail(&e));
            built = Some(root);
            s.space
        } else {
            let Some(dir) = args.get(1).filter(|a| !a.starts_with("--")) else { usage() };
            PathBuf::from(dir)
        };
        if !space.is_dir() {
            fail(&format!("{}: no such folder", space.display()));
        }
        let (ch, me) = checks::space_checks(&c, &git, &space);
        let head = git.read(&space, &["rev-parse", "HEAD"]).unwrap_or_else(|_| "no commit".into());
        let label = opt(args, "--fixture").map(|n| format!("the {n} fixture")).unwrap_or_else(|| "a space".into());
        let tree = sha256(git.read(&space, &["ls-tree", "-r", "HEAD"]).unwrap_or_default().as_bytes());
        let inputs: Vec<(String, String)> = ["space.md", "AGENTS.md"].iter().map(|f| (f.to_string(), sha256_file(&space.join(f)))).collect();
        (ch, me, label, head, tree, inputs)
    };
    let recorded = opt(args, "--record").map(|id| {
        let file = trial_file_of(repo, &id).unwrap_or_else(|e| fail(&e));
        trials::mark_kinds(repo, &file, &mut checks);
        (id, file)
    });
    for ch in &checks {
        println!("{:<13} {:<5} {}", ch.id, if ch.ok == Some(true) { "pass" } else { "FAIL" }, ch.detail);
    }
    let out = record::checks_outcome(&checks);
    println!("{out}: {} of {} check(s) hold", checks.iter().filter(|x| x.ok == Some(true)).count(), checks.len());
    if let Some((id, trial_file)) = recorded {
        let batch = batch_arg(args);
        let records = records_dir(repo, args);
        let question = trials::find(&id).map(|t| t.question.to_string()).unwrap_or_else(|| format!("The computed checks of {target}, with no agent."));
        let date = today();
        let run = walk(&records, &records.join(&id)).iter().filter(|f| f.contains(&format!("/{date}-"))).count() + 1;
        let conv = convention_commit(repo, &c, &git);
        let core = c.mref("core");
        let rq = c.question_of(&core, "result").cloned().unwrap_or_else(|| "What happened?".into());
        let loop_iteration = opt(args, "--loop").unwrap_or_else(|| "none".into());
        let ended_at = now_utc();
        let r = record::CheckRun { trial_id: &id, trial_file: &trial_file, question: &question, batch: &batch, loop_iteration: &loop_iteration, date: &date, run, convention: &conv, target: &target, fixture: &fixture, fixture_tree: &tree, inputs: inputs.clone(), result_model: &core, result_question: &rq, started: &started_at, ended: &ended_at, seconds: started.elapsed().as_secs() };
        let path = record::write_check_run(repo, &records, &r, &checks, &measures, &record::scrub_terms(repo)).unwrap_or_else(|e| fail(&e));
        println!("written: {}", path.strip_prefix(repo).unwrap_or(&path).display());
    }
    if let Some(root) = built {
        if !args.iter().any(|a| a == "--keep") {
            force_remove(&root);
        }
    }
    if out != "pass" {
        std::process::exit(1);
    }
}

/// `check --trial <id> [<space dir>] [--batch <n> [--records <dir>] [--loop <n>]]`: a trial with
/// no agent (35, 44 (a)), on the given space or on the core fixture, with its own check ids and the
/// kinds its file gives them. With `--batch`, the run is written as an object, agent "none".
#[allow(clippy::too_many_arguments)]
fn run_check_trial(repo: &Path, args: &[String], c: &Convention, git: &Git, cfg: &AgentConfig, id: &str, started: std::time::Instant, started_at: &str) {
    let t = trials::check_trials().into_iter().find(|t| t.id == id).unwrap_or_else(|| fail(&format!("no trial with no agent '{id}': {}", trials::check_trials().iter().map(|t| t.id).collect::<Vec<_>>().join(", "))));
    let ctx = Ctx { c, git, cfg, control: false };
    let given = args.get(1).filter(|a| !a.starts_with("--")).map(PathBuf::from);
    let (space, built) = match given {
        Some(d) => (d, None),
        None => {
            let root = scratch_dir(args).join(format!("check-{id}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let s = trials::build_core(&ctx, &root, 0).unwrap_or_else(|e| fail(&e));
            (s.space, Some(root))
        }
    };
    if !space.is_dir() {
        fail(&format!("{}: no such folder", space.display()));
    }
    let (mut checks, measures) = (t.run)(&ctx, repo, &space);
    trials::mark_kinds(repo, t.file, &mut checks);
    for ch in &checks {
        println!("{:<5} {:<5} {}", ch.id, if ch.ok == Some(true) { "pass" } else { "FAIL" }, ch.detail);
    }
    let out = record::checks_outcome(&checks);
    println!("{out}: {} of {} check(s) hold", checks.iter().filter(|x| x.ok == Some(true)).count(), checks.len());
    if opt(args, "--batch").is_some() {
        let batch = batch_arg(args);
        let records = records_dir(repo, args);
        let date = today();
        let run = walk(&records, &records.join(id)).iter().filter(|f| f.contains(&format!("/{date}-"))).count() + 1;
        let conv = convention_commit(repo, c, git);
        let core = c.mref("core");
        let rq = c.question_of(&core, "result").cloned().unwrap_or_else(|| "What happened?".into());
        let fixture = git.read(&space, &["rev-parse", "HEAD"]).unwrap_or_else(|_| "no commit".into());
        let tree = sha256(git.read(&space, &["ls-tree", "-r", "HEAD"]).unwrap_or_default().as_bytes());
        let mut inputs: Vec<(String, String)> = ["setup/AGENTS.template.md", "setup/prompt.md", "setup/install.md"].iter().map(|f| (f.to_string(), sha256_file(&repo.join(f)))).collect();
        inputs.extend(["space.md", "AGENTS.md"].iter().map(|f| (format!("space: {f}"), sha256_file(&space.join(f)))));
        let loop_iteration = opt(args, "--loop").unwrap_or_else(|| "none".into());
        let target = if built.is_some() { "the core fixture, and the repository's setup files".to_string() } else { "a space, and the repository's setup files".to_string() };
        let ended = now_utc();
        let r = record::CheckRun { trial_id: id, trial_file: t.file, question: t.question, batch: &batch, loop_iteration: &loop_iteration, date: &date, run, convention: &conv, target: &target, fixture: &fixture, fixture_tree: &tree, inputs, result_model: &core, result_question: &rq, started: started_at, ended: &ended, seconds: started.elapsed().as_secs() };
        let path = record::write_check_run(repo, &records, &r, &checks, &measures, &record::scrub_terms(repo)).unwrap_or_else(|e| fail(&e));
        println!("written: {}", path.strip_prefix(repo).unwrap_or(&path).display());
    }
    if let Some(root) = built {
        if !args.iter().any(|a| a == "--keep") {
            force_remove(&root);
        }
    }
    if out != "pass" {
        std::process::exit(1);
    }
}

/// The trial file a run of `check` serves: the trial's, `tests/trials/<id>.md`, or the one file
/// whose name starts with the id's number.
fn trial_file_of(repo: &Path, id: &str) -> Res<String> {
    if let Some(t) = trials::find(id) {
        return Ok(t.file.to_string());
    }
    if repo.join(format!("tests/trials/{id}.md")).is_file() {
        return Ok(format!("tests/trials/{id}.md"));
    }
    let num: String = id.chars().take_while(|c| c.is_ascii_digit()).collect();
    let found: Vec<String> = walk(repo, &repo.join("tests/trials")).into_iter().filter(|f| !num.is_empty() && f.trim_start_matches("tests/trials/").starts_with(&format!("{num}-"))).collect();
    match found.as_slice() {
        [one] => Ok(one.clone()),
        [] => Err(format!("no trial file for '{id}' in tests/trials/")),
        _ => Err(format!("several trial files start with '{num}-': {}", found.join(", "))),
    }
}

/// Where the full state of a run is kept, outside the history: `.local/runs/<id>/` for the runs
/// of `tests/runs`, and `<records>/state/<id>/` for any other records folder.
fn state_dir(repo: &Path, records: &Path, id: &str) -> PathBuf {
    if records == repo.join("tests/runs") {
        repo.join(".local/runs").join(id)
    } else {
        records.join("state").join(id)
    }
}

fn rel_to(repo: &Path, p: &Path) -> String {
    p.strip_prefix(repo).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// The fixture's tree before the agent: the SHA-256 of `git ls-tree -r` at its base, or of its
/// sorted file list when it has no commit.
fn fixture_tree(ctx: &Ctx, s: &trials::Setup) -> String {
    if s.base.is_empty() {
        return sha256(walk(&s.space, &s.space).join("\n").as_bytes());
    }
    sha256(ctx.git.run(&s.space, &["ls-tree", "-r", &s.base]).unwrap_or_default().as_bytes())
}

/// Keeps the full state of a run outside the history: its event stream, a git bundle of each
/// repository of the workspace (`git bundle create <file> --all`), and a tar of the untracked
/// files of each, ignored ones included. Returns (path from the repository's root, SHA-256).
fn keep_state(repo: &Path, ctx: &Ctx, root: &Path, s: &trials::Setup, dir: &Path, stem: &str, stream: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for f in [stream.to_path_buf(), stream.with_extension("stderr.txt"), stream.with_extension("last-message.txt"), stream.with_extension("process.json")] {
        if f.is_file() {
            out.push((rel_to(repo, &f), sha256_file(&f)));
        }
    }
    let judges = stream.with_extension("judges");
    for rel in walk(&judges, &judges) {
        let f = judges.join(rel);
        out.push((rel_to(repo, &f), sha256_file(&f)));
    }
    let mut repos: Vec<PathBuf> = vec![s.space.clone()];
    repos.extend(s.add_dirs.iter().cloned());
    for e in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let p = e.path();
        let is_repo = p.join(".git").exists() || (p.join("HEAD").is_file() && p.join("objects").is_dir());
        if p.is_dir() && is_repo && !repos.contains(&p) && p.file_name().map_or(true, |n| n != "convention-ref") {
            repos.push(p);
        }
    }
    let _ = std::fs::create_dir_all(dir);
    for r in repos {
        let name = r.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "space".into());
        let bundle = dir.join(format!("{stem}-{name}.bundle"));
        let has_refs = !ctx.git.run(&r, &["for-each-ref", "--count=1"]).unwrap_or_default().trim().is_empty();
        if has_refs && ctx.git.run(&r, &["bundle", "create", "-q", &bundle.to_string_lossy(), "--all"]).is_ok() {
            out.push((rel_to(repo, &bundle), sha256_file(&bundle)));
        }
        if r.join(".git").exists() {
            let files: Vec<String> = ctx.git.run(&r, &["ls-files", "--others"]).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
            if !files.is_empty() {
                let t = dir.join(format!("{stem}-{name}-untracked.tar"));
                if let Ok(bytes) = tar(&r, &files) {
                    if write_bytes(&t, &bytes).is_ok() {
                        out.push((rel_to(repo, &t), sha256(&bytes)));
                    }
                }
            }
        }
    }
    out
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Res<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, bytes).map_err(|e| format!("write {}: {e}", path.display()))
}

/// The space's own files at the end of a run, as they are on disk.
fn space_files_at_end(s: &trials::Setup) -> Vec<(String, Option<String>)> {
    ["space.md", "AGENTS.md", ".gitignore"].iter().map(|f| (f.to_string(), std::fs::read_to_string(s.space.join(f)).ok().map(|t| t.replace("\r\n", "\n")))).collect()
}

/// One run: the fixture, the agent, the checks marked with their kinds, the state kept, and the
/// run object. Returns (its path, its outcome, its cost with the judge's, whether it passes its
/// outcome checks, the rate-limit utilization).
#[allow(clippy::too_many_arguments)]
fn one_run(repo: &Path, ctx: &Ctx, t: &Trial, run: usize, date: &str, cli: &str, conv_commit: &str, terms: &[String], o: &BatchOpts) -> Res<(PathBuf, &'static str, f64, String, Option<f64>, String)> {
    let root = o.scratch.join(format!("{}-{}-{:02}-{}", t.id, date, run, std::process::id()));
    if root.exists() {
        force_remove(&root);
    }
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let setup = (t.build)(ctx, &root, t.param)?;
    let (mut prompt, said) = (t.prompt)(ctx, t.param);
    let sdir = state_dir(repo, &o.records, t.id);
    let stem = format!("{date}-{run:02}");
    let stream = sdir.join(format!("{stem}.jsonl"));
    let control = trials::is_control(t);
    // The agent has no network. The convention it would read at its URL is copied beside the
    // space, at the run's commit, and one line says where: the same text, without the web. A
    // control run gets no copy, and a note without that line.
    let note = if control {
        control_note()
    } else {
        let reference = root.join("convention-ref");
        for part in ["convention", "models", "setup"] {
            copy_dir(&repo.join(part), &reference.join(part))?;
        }
        REFERENCE_NOTE.to_string()
    };
    // The agent may reach the whole fixture: its space, the convention copy, and any other space.
    let add_dirs = vec![root.clone()];
    let instructions = format!("{}{}{}", setup.instructions, if setup.instructions.is_empty() { "" } else { "\n\n" }, note);
    if ctx.cfg.backend == Backend::Codex {
        prompt.push_str("\n\nTransport note: This session has no network access and nobody can approve a command. Work only in the fixture and its explicitly allowed directories. Do not use web search or sub-agents.");
        if !control { prompt.push_str(COPY_SENTENCE); }
    }
    let tree = fixture_tree(ctx, &setup);
    let started = now_utc();
    let trace = match agent::run_agent(ctx.cfg, &setup.space, &add_dirs, &instructions, &prompt, &stream) {
        Ok(trace) => trace,
        Err(error) if ctx.cfg.backend == Backend::Codex => agent::Trace {
            backend: Backend::Codex, requested_model: ctx.cfg.model.clone(), is_error: true,
            codex: Some(codex::CodexTrace { errors: vec![error], ..Default::default() }), ..Default::default()
        },
        Err(error) => return Err(error),
    };
    let ended = now_utc();
    let data = RunData { setup: &setup, trace: &trace, said: &said };
    codex::set_judge_state(stream.with_extension("judges"));
    agent::take_judge_cost();
    let (mut checks, measures) = (t.check)(ctx, &data, t.param);
    let judge_cost = agent::take_judge_cost();
    trials::mark_kinds(repo, t.file, &mut checks);
    let wrote = what_was_written(ctx, &setup);
    let state = keep_state(repo, ctx, &root, &setup, &sdir, &stem, &stream);
    let core = ctx.c.mref("core");
    let meta = record::RunMeta {
        date: date.to_string(),
        run,
        batch: o.batch.clone(),
        loop_iteration: o.loop_iteration.clone(),
        arm: if control { "control".into() } else { "convention".into() },
        rung: o.rung.clone(),
        step: o.step.clone(),
        backend: ctx.cfg.backend,
        judge_backend: ctx.cfg.judge_backend,
        requested_model: ctx.cfg.model.clone(),
        requested_judge: ctx.cfg.judge.clone(),
        judge_cli: agent::cli_version(ctx.cfg, ctx.cfg.judge_backend),
        executable: if ctx.cfg.backend == Backend::Codex { ctx.cfg.codex.clone() } else { ctx.cfg.claude.clone() },
        agent_model: if trace.model.is_empty() { ctx.cfg.model.clone() } else { trace.model.clone() },
        cli: cli.to_string(),
        judge_model: judge_model(&checks, ctx),
        judge_cost,
        convention: conv_commit.to_string(),
        started,
        ended,
        agents_md: if control {
            "none (a control: no convention)".into()
        } else if setup.instructions.is_empty() {
            "none (the setup prompt only)".into()
        } else {
            sha256(setup.instructions.as_bytes())
        },
        setup_prompt: sha256_file(&repo.join("setup/prompt.md")),
        install_prompt: sha256_file(&repo.join("setup/install.md")),
        prompt_hash: sha256(prompt.as_bytes()),
        fixture_tree: tree,
        state,
        space_files: space_files_at_end(&setup),
        result_question: ctx.c.question_of(&core, "result").cloned().unwrap_or_else(|| "What happened?".into()),
        result_model: core,
        control,
    };
    let path = record::write_run(repo, &o.records, t, &setup, &root, &meta, &trace, &said, &checks, &measures, &wrote, terms)?;
    let out = record::outcome(&trace, &checks);
    let oc = if out == "error" { "error".to_string() } else { trials::outcome_checks(&checks).to_string() };
    if !o.keep {
        force_remove(&root);
    }
    let failure = if trace.got_result { String::new() } else { read(&stream.with_extension("stderr.txt")).lines().find(|l| !l.trim().is_empty()).map(|l| clip(l, 200)).unwrap_or_else(|| "no result in the stream".into()) };
    Ok((path, out, trace.cost_usd + judge_cost, oc, trace.utilization, failure))
}

/// Appended to the agent's instructions in every run, after the space's `AGENTS.md`.
pub const REFERENCE_NOTE: &str = "This session has no network access, and nobody can approve a command: one that needs approval is denied. The convention and its models, as published at https://github.com/thevzion/everything-is-an-object, are copied at `../convention-ref/` (`convention/`, `models/`, `setup/`): read them there. Give the shell one simple command per call: write and edit files with the file tools, not the shell; then `git add <files>` in one call, and `git commit -F - <<'EOF'` with the message in the next. A command that chains several here-documents, a command substitution such as `$(...)`, and a `cd` out of this folder need approval, so they are denied: use paths instead.";

/// The sentence of `REFERENCE_NOTE` about the copy of the convention.
pub const COPY_SENTENCE: &str = " The convention and its models, as published at https://github.com/thevzion/everything-is-an-object, are copied at `../convention-ref/` (`convention/`, `models/`, `setup/`): read them there.";

/// The note a control run gets: `REFERENCE_NOTE` without its sentence about the convention copy.
pub fn control_note() -> String {
    REFERENCE_NOTE.replace(COPY_SENTENCE, "")
}

fn copy_dir(from: &Path, to: &Path) -> Res<()> {
    for rel in walk(from, from) {
        let src = from.join(&rel);
        let dst = to.join(&rel);
        if let Some(d) = dst.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::copy(&src, &dst).map_err(|e| format!("copy {}: {e}", src.display()))?;
    }
    Ok(())
}

fn judge_model(checks: &[trials::Check], ctx: &Ctx) -> String {
    if checks.iter().any(|c| c.judged) {
        checks
            .iter()
            .filter(|c| c.judged)
            .filter_map(|c| c.detail.split_once(':').map(|(m, _)| m.to_string()))
            .next()
            .unwrap_or_else(|| ctx.cfg.judge.clone())
    } else {
        "none: every check is computed".into()
    }
}

/// What the agent changed: its commits, then each new or changed object in full.
fn what_was_written(ctx: &Ctx, s: &trials::Setup) -> String {
    let mut out = String::new();
    let range = if s.base.is_empty() { "HEAD".to_string() } else { format!("{}..HEAD", s.base) };
    out.push_str(&ctx.git.run(&s.space, &["log", "--reverse", "--stat=100", "--format=commit %h%n%B", &range]).unwrap_or_else(|_| "(no commit)".into()));
    let st = ctx.git.run(&s.space, &["status", "--porcelain", "--untracked-files=all"]).unwrap_or_default();
    if !st.trim().is_empty() {
        out.push_str(&format!("\n\nUncommitted:\n{st}"));
    }
    let (new, changed) = trials::new_and_changed(s);
    for (label, list) in [("New", &new), ("Changed", &changed)] {
        for o in list.iter().take(12) {
            out.push_str(&format!("\n\n=== {label}: {}\n{}", o.path, clip(&o.raw, 2500)));
        }
    }
    for t in space::local_types(&s.space) {
        if !s.before.iter().any(|b| b.path == t.path) {
            out.push_str(&format!("\n\n=== Local type: {}\n{}", t.path, clip(&t.raw, 2000)));
        }
    }
    for d in &s.add_dirs {
        let branches = ctx.git.run(d, &["for-each-ref", "--format=%(refname:short)", "refs/heads"]).unwrap_or_default();
        for b in branches.lines().filter(|b| *b != "main") {
            let diff = ctx.git.run(d, &["log", "-p", "--format=commit %h%n%B", &format!("main..{b}")]).unwrap_or_default();
            out.push_str(&format!("\n\n=== In the other space, branch {b}:\n{}", clip(&diff, 4000)));
        }
        let st = ctx.git.run(d, &["status", "--porcelain", "--untracked-files=all"]).unwrap_or_default();
        if !st.trim().is_empty() {
            out.push_str(&format!("\n\n=== In the other space, uncommitted:\n{st}"));
        }
    }
    out
}

/// Git marks its objects read-only on Windows; clear that before removing a fixture.
fn force_remove(dir: &Path) {
    for rel in walk(dir, dir) {
        let p = dir.join(&rel);
        if let Ok(meta) = std::fs::metadata(&p) {
            let mut perm = meta.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            let _ = std::fs::set_permissions(&p, perm);
        }
    }
    let git_dirs: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path().join(".git")).collect();
    for g in git_dirs.iter().chain(std::iter::once(&dir.join(".git"))) {
        make_writable(g);
    }
    let _ = std::fs::remove_dir_all(dir);
}

fn make_writable(dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            make_writable(&p);
        } else if let Ok(meta) = std::fs::metadata(&p) {
            let mut perm = meta.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            let _ = std::fs::set_permissions(&p, perm);
        }
    }
}

/// Today's date from the system clock, as YYYY-MM-DD (UTC).
fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = (secs / 86_400) as i64;
    // Civil from days, after Howard Hinnant.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod selftest;
