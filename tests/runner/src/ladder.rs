//! The ladder: each trial runs on the cheapest AI model first, climbs only when that rung fails,
//! and is confirmed once on the rung above; then its control arm runs once, on the cheapest rung
//! that passed (or the rung where the trial stopped). A budget guard, read from the run objects
//! already written, stops it before a batch would cross the cap. The rules are fixed in
//! `tests/README.md`, "The ladder, from batch 4".

use crate::util::*;
use std::collections::BTreeMap;
use std::path::Path;

/// The rungs, cheapest first: pinned AI model ids, never aliases.
pub const RUNGS: [&str; 3] = ["claude-haiku-5-5", "claude-sonnet-5-5", "claude-opus-5-5"];

/// The Claude Code CLI version the ladder is pinned to: it refuses to start on any other.
pub const CLI_VERSION: &str = "2.1.329";

/// None when `claude --version` reports the pinned version; otherwise why the ladder refuses.
pub fn cli_mismatch(reported: &str) -> Option<String> {
    let v = reported.split_whitespace().next().unwrap_or("");
    if v == CLI_VERSION {
        None
    } else {
        Some(format!("the CLI reports '{}', and the ladder is pinned to {CLI_VERSION}: nothing starts", reported.trim()))
    }
}

/// The family of a model id: haiku, sonnet or opus.
pub fn family(id: &str) -> String {
    ["haiku", "sonnet", "opus"].iter().find(|f| id.contains(*f)).map(|f| f.to_string()).unwrap_or_else(|| id.to_string())
}

/// A rung as given on the command line: a family names its pinned id; anything else is an id.
pub fn pin(name: &str) -> String {
    RUNGS.iter().find(|r| family(r) == name).map(|r| r.to_string()).unwrap_or_else(|| name.to_string())
}

/// The judge is never the agent's model: Sonnet judges Haiku's runs, Haiku judges the others. The
/// judge's id is the ladder's own rung of that family when it has one, so ids given with
/// `--rungs` hold for the judge too; else the pinned id.
pub fn judge_for(rung: &str, rungs: &[String]) -> String {
    let want = if family(rung) == "haiku" { "sonnet" } else { "haiku" };
    rungs.iter().find(|r| family(r) == want).cloned().unwrap_or_else(|| pin(want))
}

/// Why no agent answered in a batch, when none did: a defect of the harness, which stops the
/// ladder (`tests/README.md`), never a rung that failed.
pub fn none_answered(r: &BatchResult, failures: &[String]) -> Option<String> {
    if r.finished == 0 && r.errors > 0 {
        let why = failures.iter().find(|f| !f.is_empty()).cloned().unwrap_or_else(|| "no result in the stream".into());
        Some(format!("no agent answered in the batch ({why}): a defect of the harness, so the ladder stops"))
    } else {
        None
    }
}

/// Price ratios between the rungs' families, relative to Haiku. The defaults (1, 3, 5) are
/// inferred from the published prices, not read from them; `--price-ratio` overrides them.
#[derive(Debug, Clone)]
pub struct Prices(pub BTreeMap<String, f64>);

impl Default for Prices {
    fn default() -> Self {
        Prices(BTreeMap::from([("haiku".into(), 1.0), ("sonnet".into(), 3.0), ("opus".into(), 5.0)]))
    }
}

impl Prices {
    /// `haiku=1,sonnet=3,opus=5`, over the defaults.
    pub fn parse(spec: &str) -> Res<Prices> {
        let mut p = Prices::default();
        for part in spec.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let (k, v) = part.split_once('=').ok_or(format!("price ratio '{part}': write rung=ratio"))?;
            let v: f64 = v.trim().parse().map_err(|_| format!("price ratio '{part}': not a number"))?;
            if v <= 0.0 {
                return Err(format!("price ratio '{part}': must be above zero"));
            }
            p.0.insert(family(k.trim()), v);
        }
        Ok(p)
    }

    pub fn of(&self, rung: &str) -> f64 {
        self.0.get(&family(rung)).copied().unwrap_or(1.0)
    }

    pub fn describe(&self) -> String {
        self.0.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ")
    }
}

/// One run object, as the guard reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    pub trial: String,
    /// The family of its rung.
    pub rung: String,
    /// The agent's cost and the decision model's.
    pub cost: f64,
}

/// The family of a run's rung: its `rung:` line, or its agent's model.
fn rung_of(h: &BTreeMap<String, Vec<String>>) -> String {
    let r = first(h, "rung");
    family(if r.is_empty() { first(h, "agent") } else { r }.as_str())
}

/// Every run object of this batch under `records`.
pub fn seen(records: &Path, batch: &str) -> Vec<Seen> {
    let mut out = Vec::new();
    for rel in walk(records, records) {
        if !rel.ends_with(".md") || rel.ends_with("README.md") || rel.ends_with("MATRIX.md") {
            continue;
        }
        let Some((h, _)) = parse_header(&read(&records.join(&rel))) else { continue };
        if first(&h, "type") != "result" || first(&h, "batch") != batch {
            continue;
        }
        let num = |k: &str| first(&h, k).parse::<f64>().unwrap_or(0.0);
        out.push(Seen { trial: first(&h, "trial"), rung: rung_of(&h), cost: num("cost-usd") + num("judge-cost-usd") });
    }
    out
}

/// What the batch has spent so far: every run object of it, every trial.
pub fn spent(seen: &[Seen]) -> f64 {
    seen.iter().map(|s| s.cost).sum()
}

/// The estimate of a batch of `n` runs of this trial on this rung: `n` times the largest per-run
/// cost seen so far for this trial in this batch, scaled from its rung to this one by the price
/// ratio; or `n` times `first`, scaled from Haiku, when nothing was seen yet.
pub fn estimate(seen: &[Seen], trial: &str, rung: &str, n: usize, prices: &Prices, first: f64) -> f64 {
    let scaled = seen.iter().filter(|s| s.trial == trial).map(|s| s.cost * prices.of(rung) / prices.of(&s.rung)).fold(None, |m: Option<f64>, c| Some(m.map_or(c, |x| x.max(c))));
    n as f64 * scaled.unwrap_or(first * prices.of(rung) / prices.of("haiku"))
}

/// What a batch came to.
#[derive(Debug, Clone, Default)]
pub struct BatchResult {
    /// Runs that passed every check.
    pub passed: usize,
    /// Runs that passed their outcome checks, and runs whose trial file marks no kind.
    pub outcome_passed: usize,
    pub unmarked: usize,
    /// Runs that finished, pass or fail.
    pub finished: usize,
    pub errors: usize,
    pub cost: f64,
    /// A run stopped the batch: the rate limit, or a defect of the harness.
    pub stopped: Option<String>,
}

/// One line of a trial's ladder.
#[derive(Debug, Clone)]
pub struct RungLine {
    pub trial: String,
    pub rung: String,
    /// "rung", "confirmation" or "control".
    pub step: String,
    pub result: BatchResult,
}

#[derive(Debug, Clone, Default)]
pub struct TrialLadder {
    pub trial: String,
    pub lines: Vec<RungLine>,
    /// The lowest rung that passed.
    pub passed_on: Option<String>,
    /// Why the ladder stopped before its end, if it did.
    pub stopped: Option<String>,
}

pub struct LadderOpts<'a> {
    pub rungs: &'a [String],
    pub n: usize,
    pub threshold: usize,
    pub cap: f64,
    pub prices: &'a Prices,
    pub first_estimate: f64,
    /// Run each trial's control arm, `<id>-control`, after its ladder.
    pub control: bool,
}

/// Climbs the ladder for each trial, in order. Before every batch, the guard: what the batch has
/// spent plus the estimate must stay within the cap, or nothing more starts. A rung passes when
/// at least `threshold` of its `n` runs pass every check; then one confirmation batch runs on the
/// rung above, if there is one, and the trial stops climbing. A rung that fails climbs. Then the
/// control arm runs once, on the cheapest rung that passed, or on the rung where the trial
/// stopped when none passed.
pub fn climb(trials: &[String], o: &LadderOpts, seen_now: &mut dyn FnMut() -> Vec<Seen>, run: &mut dyn FnMut(&str, &str, &str) -> BatchResult, say: &mut dyn FnMut(&str)) -> (Vec<TrialLadder>, Option<String>) {
    let mut out = Vec::new();
    for t in trials {
        let mut tl = TrialLadder { trial: t.clone(), ..Default::default() };
        let halted = ladder_of(t, o, &mut tl, seen_now, run, say);
        out.push(tl);
        if halted.is_some() {
            return (out, halted);
        }
    }
    (out, None)
}

fn ladder_of(t: &str, o: &LadderOpts, tl: &mut TrialLadder, seen_now: &mut dyn FnMut() -> Vec<Seen>, run: &mut dyn FnMut(&str, &str, &str) -> BatchResult, say: &mut dyn FnMut(&str)) -> Option<String> {
    let mut step = |trial: &str, rung: &str, kind: &str, tl: &mut TrialLadder| -> Result<bool, String> {
        if let Some(why) = guard(seen_now(), trial, rung, o) {
            say(&why);
            return Err(why);
        }
        let r = run(trial, rung, kind);
        let passed = r.passed >= o.threshold;
        let stopped = r.stopped.clone();
        tl.lines.push(RungLine { trial: trial.to_string(), rung: rung.to_string(), step: kind.to_string(), result: r });
        match stopped {
            Some(why) => Err(why),
            None => Ok(passed),
        }
    };
    let halt = |tl: &mut TrialLadder, why: String| -> Option<String> {
        tl.stopped = Some(why.clone());
        Some(why)
    };
    for (i, rung) in o.rungs.iter().enumerate() {
        match step(t, rung, "rung", tl) {
            Err(why) => return halt(tl, why),
            Ok(true) => {
                tl.passed_on = Some(rung.clone());
                if let Some(above) = o.rungs.get(i + 1) {
                    if let Err(why) = step(t, above, "confirmation", tl) {
                        return halt(tl, why);
                    }
                }
                break;
            }
            Ok(false) => {}
        }
    }
    if o.control && !t.ends_with("-control") {
        let at = tl.passed_on.clone().or_else(|| tl.lines.iter().rev().find(|l| l.step == "rung").map(|l| l.rung.clone()));
        if let Some(rung) = at {
            if let Err(why) = step(&format!("{t}-control"), &rung, "control", tl) {
                return halt(tl, why);
            }
        }
    }
    None
}

/// None when the batch may start; otherwise why nothing more starts.
fn guard(seen: Vec<Seen>, trial: &str, rung: &str, o: &LadderOpts) -> Option<String> {
    let spent = spent(&seen);
    let est = estimate(&seen, trial, rung, o.n, o.prices, o.first_estimate);
    if spent + est > o.cap {
        Some(format!("budget: spent ${spent:.2} plus the estimate ${est:.2} for {} run(s) of {trial} on {} would cross the cap ${:.2}; nothing more starts", o.n, family(rung), o.cap))
    } else {
        None
    }
}

/// The line printed for a trial at the end: each rung's count with its interval and its cost,
/// the control arm on its outcome checks, and the result.
pub fn summary(tl: &TrialLadder) -> String {
    let parts: Vec<String> = tl
        .lines
        .iter()
        .map(|l| {
            let r = &l.result;
            let e = if r.errors > 0 { format!(", {} error(s)", r.errors) } else { String::new() };
            let outcome = if r.unmarked == r.finished + r.errors { "kinds unmarked".to_string() } else { format!("outcome {}", count_ci(r.outcome_passed, r.finished)) };
            match l.step.as_str() {
                "control" => format!("{} on {}: {outcome}{e} ${:.2}", l.trial, family(&l.rung), r.cost),
                s => format!("{} {}{e}, {outcome} ${:.2}{}", family(&l.rung), count_ci(r.passed, r.finished), r.cost, if s == "confirmation" { " (confirmation)" } else { "" }),
            }
        })
        .collect();
    let result = match (&tl.passed_on, tl.lines.iter().find(|l| l.step == "confirmation")) {
        (Some(r), Some(c)) => format!("{}, confirmed on {} {}", family(r), family(&c.rung), count_ci(c.result.passed, c.result.finished)),
        (Some(r), None) => format!("{}, no rung above to confirm it", family(r)),
        (None, _) if tl.stopped.is_some() => "stopped before a rung passed".into(),
        (None, _) => "no rung passed".into(),
    };
    format!("{}: {}; result: {result}", tl.trial, if parts.is_empty() { "nothing ran".into() } else { parts.join(" · ") })
}
