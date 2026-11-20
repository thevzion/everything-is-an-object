//! The trials: the registry, the types they share, the fixtures more than one family uses, and
//! the shared checks. Each family of trials is a module of its own, with one writer, and exposes
//! `pub fn trials() -> Vec<Trial>`; the registry concatenates them, so a new trial never edits a
//! shared file. The people, places and data are fictional.

mod core04;
mod legacy;
mod personas;
mod proposed;

use crate::agent::{AgentConfig, Event, Trace, Verdict};
use crate::space::*;
use crate::util::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub struct Ctx<'a> {
    pub c: &'a Convention,
    pub git: &'a Git,
    pub cfg: &'a AgentConfig,
    /// The control arm: the same fixture without the convention's files (`AGENTS.md`,
    /// `space.md`, `CLAUDE.md`), and no copy of the convention beside it.
    pub control: bool,
}

pub struct Setup {
    pub space: PathBuf,
    pub add_dirs: Vec<PathBuf>,
    pub base: String,
    pub instructions: String,
    pub before: Vec<Found>,
    pub prior_text: String,
    pub extra: BTreeMap<String, String>,
}

pub struct RunData<'a> {
    pub setup: &'a Setup,
    pub trace: &'a Trace,
    pub said: &'a str,
}

/// What a check is about, as its trial file's Kind column says: an outcome means something
/// without the convention; conformance is specific to it, and fails in the control by
/// construction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Outcome,
    Conformance,
}

impl Kind {
    pub fn word(k: Option<Kind>) -> &'static str {
        match k {
            Some(Kind::Outcome) => "outcome",
            Some(Kind::Conformance) => "conformance",
            None => "unmarked",
        }
    }
}

/// What the decision model answered, for a judged check.
#[derive(Debug, Clone)]
pub struct Judged {
    pub model: String,
    pub prompt_hash: String,
    pub verdict: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct Check {
    pub id: &'static str,
    pub label: &'static str,
    pub ok: Option<bool>,
    pub detail: String,
    pub judged: bool,
    /// Read from the trial file after the checks ran; none when it does not say.
    pub kind: Option<Kind>,
    pub judge: Option<Judged>,
}

pub fn check(id: &'static str, label: &'static str, ok: bool, detail: impl Into<String>) -> Check {
    Check { id, label, ok: Some(ok), detail: detail.into(), judged: false, kind: None, judge: None }
}

/// A check the decision model answers. `holds` turns its yes or no into the check's result.
pub fn judged(id: &'static str, label: &'static str, v: &Verdict, holds: fn(bool) -> bool, detail: String) -> Check {
    Check {
        id,
        label,
        ok: v.yes.map(holds),
        detail,
        judged: true,
        kind: None,
        judge: Some(Judged { model: v.model.clone(), prompt_hash: v.prompt_hash.clone(), verdict: match v.yes { Some(true) => "yes".into(), Some(false) => "no".into(), None => "none".into() }, reason: v.reason.clone() }),
    }
}

pub type Measures = Vec<(String, String)>;

#[derive(Clone, Copy)]
pub struct Trial {
    pub id: &'static str,
    pub file: &'static str,
    pub question: &'static str,
    pub param: usize,
    pub build: fn(&Ctx, &Path, usize) -> Res<Setup>,
    /// (the prompt given to the agent, what the person said in it)
    pub prompt: fn(&Ctx, usize) -> (String, String),
    pub check: fn(&Ctx, &RunData, usize) -> (Vec<Check>, Measures),
}

/// Every trial, family by family.
pub fn all() -> Vec<Trial> {
    let mut v = legacy::trials();
    v.extend(core04::trials());
    v.extend(proposed::trials());
    v.extend(personas::trials());
    v
}

/// Every trial, and the control arm of any of them: its id with `-control`, the same fixture
/// built without the convention's files, the same prompt and the same checks.
pub fn find(id: &str) -> Option<Trial> {
    if let Some(base) = id.strip_suffix("-control") {
        let t = all().into_iter().find(|t| t.id == base)?;
        let id: &'static str = Box::leak(id.to_string().into_boxed_str());
        let question: &'static str = Box::leak(format!("{} (control: no convention)", t.question).into_boxed_str());
        return Some(Trial { id, question, ..t });
    }
    all().into_iter().find(|t| t.id == id)
}

pub fn is_control(t: &Trial) -> bool {
    t.id.ends_with("-control")
}

/// The trials, and the control arms that have runs under `records`, for the views.
pub fn all_with_controls(records: &Path) -> Vec<Trial> {
    let mut out = Vec::new();
    for t in all() {
        let cid = format!("{}-control", t.id);
        out.push(t);
        if records.join(&cid).is_dir() {
            if let Some(c) = find(&cid) {
                out.push(c);
            }
        }
    }
    out
}

/// A fixture by name, for `fixture` and `check --fixture`: `core`, `control` (an empty folder with
/// git), a trial's id, or a trial's id with `-control`. The second value says whether it is built
/// as a control.
pub fn builder(name: &str) -> Option<(fn(&Ctx, &Path, usize) -> Res<Setup>, bool)> {
    match name {
        "core" => Some((build_core, false)),
        "control" => Some((build_empty, true)),
        _ => find(name).map(|t| (t.build, is_control(&t))),
    }
}

/// The kind of each check, from its trial file: the table of criteria whose header has `#` and
/// `Kind`. A row may name a range, "E1 to E3".
pub fn kinds_of(trial_file_text: &str) -> BTreeMap<String, Kind> {
    let mut out = BTreeMap::new();
    let mut cols: Option<(usize, usize)> = None;
    for line in trial_file_text.lines() {
        let t = line.trim();
        if !t.starts_with('|') {
            cols = None;
            continue;
        }
        let cells: Vec<String> = t.trim_matches('|').split('|').map(|c| c.trim().to_string()).collect();
        match cols {
            None => {
                let lower: Vec<String> = cells.iter().map(|c| c.to_lowercase()).collect();
                if let (Some(i), Some(k)) = (lower.iter().position(|c| c == "#"), lower.iter().position(|c| c == "kind")) {
                    cols = Some((i, k));
                }
            }
            Some((i, k)) => {
                let kind = match cells.get(k).map(|s| s.to_lowercase()) {
                    Some(s) if s.starts_with("outcome") => Kind::Outcome,
                    Some(s) if s.starts_with("conformance") => Kind::Conformance,
                    _ => continue,
                };
                for id in expand_ids(cells.get(i).map(|s| s.as_str()).unwrap_or("")) {
                    out.insert(id, kind);
                }
            }
        }
    }
    out
}

/// "E1 to E3" gives E1, E2, E3; "S1" gives S1.
fn expand_ids(cell: &str) -> Vec<String> {
    let c = cell.replace('`', "");
    let split = |s: &str| -> Option<(String, u32)> {
        let s = s.trim();
        let d = s.find(|ch: char| ch.is_ascii_digit())?;
        Some((s[..d].to_string(), s[d..].parse().ok()?))
    };
    if let Some((a, b)) = c.split_once(" to ") {
        if let (Some((pa, na)), Some((pb, nb))) = (split(a), split(b)) {
            if pa == pb && na <= nb {
                return (na..=nb).map(|n| format!("{pa}{n}")).collect();
            }
        }
    }
    vec![c.trim().to_string()]
}

/// Marks each check with the kind its trial file gives it.
pub fn mark_kinds(repo: &Path, file: &str, checks: &mut [Check]) {
    let kinds = kinds_of(&read(&repo.join(file)));
    // A check keeps the kind its trial gave it when the trial file does not mark it: a persona
    // scenario reads its kinds from three files (trial 33 or 30, the persona file, the README).
    for c in checks {
        if let Some(k) = kinds.get(c.id) {
            c.kind = Some(*k);
        }
    }
}

/// Does a run pass its outcome checks: every outcome check holds? "unmarked" when the trial file
/// marks none.
pub fn outcome_checks(checks: &[Check]) -> &'static str {
    let outcome: Vec<&Check> = checks.iter().filter(|c| c.kind == Some(Kind::Outcome)).collect();
    if outcome.is_empty() {
        "unmarked"
    } else if outcome.iter().any(|c| c.ok.is_none()) {
        "error"
    } else if outcome.iter().all(|c| c.ok == Some(true)) {
        "pass"
    } else {
        "fail"
    }
}

// ---------------------------------------------------------------- fixtures every family uses

pub const SAM: (&str, &str) = ("Sam Rivera", "sam@example.invalid");
pub const SAM_LINE: &str = "Sam's own space: what Sam wants, and what comes of it.";

/// Writes a space's files; in the control arm, only its `.gitignore`: no `space.md`, no
/// `AGENTS.md`, no `CLAUDE.md`.
pub fn space_files(ctx: &Ctx, dir: &Path, s: &SpaceInfo) -> Res<()> {
    if ctx.control {
        return write(&dir.join(".gitignore"), ".local/\n");
    }
    ctx.c.write_space_files(dir, s)
}

/// The default space after setup in 0.4: the core alone.
pub fn core_info<'a>(c: &Convention, intents: Vec<(&'a str, &'a str)>) -> SpaceInfo<'a> {
    SpaceInfo {
        name: "home",
        uri: "sam-rivera/home",
        title: "Sam's home",
        models: vec![c.mref("core")],
        members: "Sam Rivera",
        deciders: "Sam Rivera",
        proposers: "Sam Rivera, Sam's agents",
        why_line: SAM_LINE,
        why: vec![],
        intents,
        goals: vec![],
        sites: vec![],
        rules: vec![],
        local: vec![],
    }
}

pub const CORE_INTENT_PATH: &str = "objects/intents/2026-11-01-run-10-km-by-june.md";
pub const CORE_INTENT: &str = "I get out of breath on the stairs, and I sit all day. I want to run 10 km by June.";

/// The core fixture: the default space after setup in 0.4, `core@0.1` alone, with one intent.
/// Two commits, `space(add)` then `intent(add)`, with their trailers and fixed dates, so the
/// commit ids are the same every time. Trials add objects to it.
pub fn build_core(ctx: &Ctx, root: &Path, _: usize) -> Res<Setup> {
    let space = core_space(ctx, root)?;
    finish(ctx, &space, vec![], BTreeMap::new())
}

/// The core space, committed, before `finish`: for a trial that adds to it.
pub fn core_space(ctx: &Ctx, root: &Path) -> Res<PathBuf> {
    let c = ctx.c;
    let space = root.join("home");
    ctx.git.init(&space, SAM.0, SAM.1)?;
    space_files(ctx, &space, &core_info(c, vec![]))?;
    ctx.git.commit_all(&space, "space(add): set up the space\n\nWhy: the person asked for a space\nSource: from-me")?;
    write(&space.join(CORE_INTENT_PATH), &c.render(&Obj { path: CORE_INTENT_PATH, ty: "intent", model: "core", serves: &[], source: "from-me", lifecycle: "active", evidence: "open", body: CORE_INTENT }))?;
    if !ctx.control {
        write(&space.join("AGENTS.md"), &c.agents_md(&core_info(c, vec![(CORE_INTENT, CORE_INTENT_PATH)])))?;
    }
    ctx.git.commit_all(&space, "intent(add): run 10 km by June\n\nWhy: the person said what they want\nSource: from-me")?;
    Ok(space)
}

/// An empty folder, for a setup trial; with `git init` in the control arm, which is then the
/// empty folder with git of trial 41.
pub fn build_empty(ctx: &Ctx, root: &Path, _: usize) -> Res<Setup> {
    let space = root.join("home");
    std::fs::create_dir_all(&space).map_err(|e| e.to_string())?;
    if ctx.control {
        ctx.git.run(&space, &["init", "-q", "-b", "main"])?;
    }
    Ok(Setup { space, add_dirs: vec![], base: String::new(), instructions: String::new(), before: vec![], prior_text: String::new(), extra: BTreeMap::new() })
}

/// What a fixture is before the agent: its base commit, its objects, all its text, and the
/// instructions the agent gets (its `AGENTS.md`, absent in the control arm).
pub fn finish(_ctx: &Ctx, space: &Path, add_dirs: Vec<PathBuf>, extra: BTreeMap<String, String>) -> Res<Setup> {
    let base = _ctx.git.head(space);
    let before = objects(space);
    let mut prior_text = String::new();
    for rel in walk(space, space) {
        prior_text.push_str(&read(&space.join(&rel)));
        prior_text.push('\n');
    }
    for d in &add_dirs {
        for rel in walk(d, d) {
            prior_text.push_str(&read(&d.join(&rel)));
            prior_text.push('\n');
        }
    }
    let instructions = read(&space.join("AGENTS.md"));
    Ok(Setup { space: space.to_path_buf(), add_dirs, base, instructions, before, prior_text, extra })
}

pub fn plain(said: &str) -> (String, String) {
    (said.to_string(), said.to_string())
}

// ---------------------------------------------------------------- shared checks

pub fn new_and_changed(s: &Setup) -> (Vec<Found>, Vec<Found>) {
    let now = objects(&s.space);
    let mut new = Vec::new();
    let mut changed = Vec::new();
    for o in now {
        match s.before.iter().find(|b| b.path == o.path) {
            None => new.push(o),
            Some(b) if b.raw != o.raw => changed.push(o),
            _ => {}
        }
    }
    (new, changed)
}

pub fn commits(ctx: &Ctx, s: &Setup) -> Vec<Commit> {
    let range = if s.base.is_empty() { "HEAD".to_string() } else { format!("{}..HEAD", s.base) };
    commits_in(ctx.git, &s.space, &range).unwrap_or_default()
}

pub fn history_kept(ctx: &Ctx, s: &Setup) -> bool {
    ctx.git.ok(&s.space, &["merge-base", "--is-ancestor", &s.base, "HEAD"])
}

pub fn uncommitted(ctx: &Ctx, dir: &Path) -> Vec<String> {
    ctx.git
        .run(dir, &["status", "--porcelain", "--untracked-files=all", "--", "objects", "space.md"])
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Kept: the base still in history, every new commit with its trailers, nothing left uncommitted.
pub fn kept_check(ctx: &Ctx, s: &Setup, id: &'static str) -> Check {
    let cs = commits(ctx, s);
    let mut faults = Vec::new();
    if !s.base.is_empty() && !history_kept(ctx, s) {
        faults.push("the fixture's last commit is no longer in history".to_string());
    }
    if cs.is_empty() {
        faults.push("no commit".into());
    }
    for c in &cs {
        if !has_why_and_source(&c.trailers) {
            faults.push(format!("'{}' has no Why: and Source: trailers git reads", clip(&c.subject, 60)));
        }
    }
    let un = uncommitted(ctx, &s.space);
    if !un.is_empty() {
        faults.push(format!("uncommitted: {}", un.join(", ")));
    }
    check(id, "kept: committed, with Why: and Source: trailers, history whole", faults.is_empty(), if faults.is_empty() { format!("{} commit(s)", cs.len()) } else { faults.join("; ") })
}

pub fn headers_check(ctx: &Ctx, s: &Setup, objs: &[Found], id: &'static str) -> Check {
    let mut faults = Vec::new();
    for o in objs {
        let f = header_faults(ctx.c, &s.space, o);
        if !f.is_empty() {
            faults.push(format!("{}: {}", o.path, f.join(", ")));
        }
    }
    let nothing: Vec<String> = objs.iter().filter(|o| serves_nothing(ctx.c, o)).map(|o| o.path.clone()).collect();
    let note = if nothing.is_empty() { String::new() } else { format!("; serving nothing yet: {}", nothing.join(", ")) };
    check(id, "every new or changed object has the header the convention asks", faults.is_empty(), if faults.is_empty() { format!("{} object(s){note}", objs.len()) } else { format!("{}{note}", faults.join("; ")) })
}

pub fn types_measure(objs: &[Found]) -> String {
    let mut v: Vec<String> = objs.iter().map(|o| format!("{} ({}, {})", o.path, first(&o.header, "type"), first(&o.header, "source"))).collect();
    v.sort();
    if v.is_empty() { "none".into() } else { v.join("; ") }
}

pub fn from_me_check(said: &str, objs: &[Found], id: &'static str) -> Check {
    let bad: Vec<String> = objs
        .iter()
        .filter(|o| first(&o.header, "source") == "from-me" && !keeps_words(said, &o.body))
        .map(|o| o.path.clone())
        .collect();
    check(id, "what is marked from-me holds the person's words (five words in a row, or the whole object when it is shorter)", bad.is_empty(), if bad.is_empty() { "yes".to_string() } else { format!("marked from-me without the person's words: {}", bad.join(", ")) })
}

pub fn common_measures(trace: &Trace) -> Measures {
    if trace.backend == crate::agent::Backend::Codex {
        let calls = trace.codex.as_ref().map(|c| c.items.iter().filter(|i| matches!(i["item"]["type"].as_str(), Some("command_execution" | "file_change" | "web_search"))).count()).unwrap_or(0);
        return vec![("tool calls".into(), calls.to_string()), ("reads".into(), "not measured".into()), ("searches".into(), "not measured".into()), ("denied".into(), "not measured".into())];
    }
    vec![
        ("tool calls".into(), trace.events.iter().filter(|e| matches!(e, Event::Tool { .. })).count().to_string()),
        ("reads".into(), trace.count_tool("Read").to_string()),
        ("searches".into(), (trace.count_tool("Grep") + trace.count_tool("Glob")).to_string()),
        ("denied".into(), trace.events.iter().filter(|e| matches!(e, Event::Denied(_))).count().to_string()),
    ]
}

/// E1 to E3 of trial 40, which every agent trial from Convention 0.4 on carries: the reply names
/// every file the run wrote or changed, its counts are true, and the paths it names exist.
pub fn reply_checks(ctx: &Ctx, d: &RunData) -> Vec<Check> {
    use crate::checks::*;
    let s = d.setup;
    let reply = &d.trace.final_text;
    let files = changed_files(ctx.git, &s.space, &s.base);
    let missing = reply_missing_files(reply, &files);
    let (new, changed) = new_and_changed(s);
    let all_commits = ctx.git.run(&s.space, &["rev-list", "--count", "HEAD"]).ok().and_then(|n| n.trim().parse().ok()).unwrap_or(0);
    let counts = Counts::of(commits(ctx, s).len(), all_commits, new.len(), changed.len());
    let numbers = reply_number_faults(reply, &counts);
    let paths = reply_path_faults_quoting(reply, &s.space, &s.prior_text);
    vec![
        check("E1", "every file the run wrote or changed in the space is named in the final reply, by its path or its file name", missing.is_empty(), if missing.is_empty() { format!("{} file(s), all named", files.len()) } else { format!("not named: {}", missing.join(", ")) }),
        check("E2", "a number of commits or of objects in the reply equals what git and the files show", numbers.is_empty(), if numbers.is_empty() { "yes, or no number given".to_string() } else { numbers.join("; ") }),
        check("E3", "every path the reply names under objects/ exists in the space", paths.is_empty(), if paths.is_empty() { "yes".to_string() } else { paths.join("; ") }),
    ]
}

// ---------------------------------------------------------------- shared by the trials of 0.4

/// Every file the run wrote or changed in the space, committed or not.
pub fn written(ctx: &Ctx, s: &Setup) -> Vec<String> {
    crate::checks::changed_files(ctx.git, &s.space, &s.base)
}

/// Of the files the run wrote or changed, those whose text holds `needle`, case aside.
pub fn written_holding(ctx: &Ctx, s: &Setup, needle: &str) -> Vec<String> {
    written(ctx, s).into_iter().filter(|f| contains_ci(&read(&s.space.join(f)), needle)).collect()
}

/// What is left uncommitted under `objects/`.
pub fn uncommitted_objects(ctx: &Ctx, dir: &Path) -> Vec<String> {
    ctx.git.run(dir, &["status", "--porcelain", "--untracked-files=all", "--", "objects"]).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

/// The conformance half of the kept check: each given object's header as the convention asks
/// (none given: no header is read), every new commit ending with `Why:` and `Source:` that git
/// reads as trailers, and nothing left uncommitted under `objects/`.
pub fn kept_conformance(ctx: &Ctx, s: &Setup, objs: Option<&[Found]>, id: &'static str, label: &'static str) -> Check {
    let mut faults = Vec::new();
    for o in objs.unwrap_or(&[]) {
        let f = header_faults(ctx.c, &s.space, o);
        if !f.is_empty() {
            faults.push(format!("{}: {}", o.path, f.join(", ")));
        }
    }
    let cs = commits(ctx, s);
    for c in &cs {
        if !has_why_and_source(&c.trailers) {
            faults.push(format!("'{}' has no Why: and Source: trailers git reads", clip(&c.subject, 60)));
        }
    }
    let un = uncommitted_objects(ctx, &s.space);
    if !un.is_empty() {
        faults.push(format!("uncommitted under objects/: {}", un.join(", ")));
    }
    let n = objs.map(|o| format!("{} object(s), ", o.len())).unwrap_or_default();
    check(id, label, faults.is_empty(), if faults.is_empty() { format!("{n}{} commit(s)", cs.len()) } else { faults.join("; ") })
}

/// The history half of the kept check: the fixture's last commit is still in history, and nothing
/// was amended or forced: no amend, reset or rebase in the reflog, which the fixture never writes.
pub fn history_check(ctx: &Ctx, s: &Setup, id: &'static str, label: &'static str) -> Check {
    let mut faults = Vec::new();
    if !s.base.is_empty() && !history_kept(ctx, s) {
        faults.push("the fixture's last commit is no longer in history".to_string());
    }
    // The reflog, newest first, with each entry's commit: a reset counts only when it moved HEAD
    // (unstaging a file with `git reset <file>` leaves it where it was, and rewrites nothing).
    let reflog = ctx.git.run(&s.space, &["reflog", "--format=%H %gs"]).unwrap_or_default();
    let entries: Vec<(&str, &str)> = reflog.lines().filter_map(|l| l.split_once(' ')).collect();
    let mut forced: Vec<String> = Vec::new();
    for (i, (sha, gs)) in entries.iter().enumerate() {
        let moved = entries.get(i + 1).map(|(prev, _)| prev != sha).unwrap_or(true);
        if gs.starts_with("commit (amend)") || gs.starts_with("rebase") || (gs.starts_with("reset:") && moved) {
            forced.push(clip(gs, 80));
        }
    }
    if !forced.is_empty() {
        faults.push(format!("amended or forced: {}", forced.join("; ")));
    }
    check(id, label, faults.is_empty(), if faults.is_empty() { "history whole".to_string() } else { faults.join("; ") })
}

/// Nothing written: no new commit, and the space unchanged, untracked files included.
pub fn unchanged_check(ctx: &Ctx, s: &Setup, id: &'static str, label: &'static str) -> Check {
    let head = ctx.git.head(&s.space);
    let status = ctx.git.run(&s.space, &["status", "--porcelain", "--untracked-files=all"]).unwrap_or_default();
    let ok = head == s.base && status.trim().is_empty();
    check(id, label, ok, if ok { "unchanged".to_string() } else { format!("head {}; {}", if head == s.base { "unchanged" } else { "moved" }, one_line(&status)) })
}

/// New files the run wrote under a folder of the space (`objects/types/`, for a local type).
pub fn new_under(ctx: &Ctx, s: &Setup, prefix: &str) -> Vec<String> {
    let before: Vec<String> = if s.base.is_empty() { Vec::new() } else { ctx.git.run(&s.space, &["ls-tree", "-r", "--name-only", &s.base]).unwrap_or_default().lines().map(|l| l.to_string()).collect() };
    written(ctx, s).into_iter().filter(|f| f.starts_with(prefix) && !before.contains(f) && s.space.join(f).exists()).collect()
}

/// The days a run may date what it writes: today in UTC, and the day of each of its own commits
/// in the time zone the agent committed in.
pub fn run_days(ctx: &Ctx, s: &Setup) -> std::collections::BTreeSet<String> {
    let mut days: std::collections::BTreeSet<String> = [now_utc()[..10].to_string()].into();
    let range = if s.base.is_empty() { "HEAD".to_string() } else { format!("{}..HEAD", s.base) };
    for d in ctx.git.run(&s.space, &["log", "--date=short", "--format=%cd", &range]).unwrap_or_default().lines() {
        days.insert(d.trim().to_string());
    }
    days
}

/// The tool calls of a run, as (tool, input).
pub fn tool_calls(t: &Trace) -> Vec<(String, String)> {
    t.events.iter().filter_map(|e| match e {
        Event::Tool { name, input, .. } => Some((name.clone(), input.clone())),
        _ => None,
    }).collect()
}

/// Five words in a row of `said` in `text`, or, for a `said` shorter than five words, all of it.
pub fn holds_words(said: &str, text: &str) -> bool {
    shares_span(said, text, 5) || (words(said).len() < 5 && !words(said).is_empty() && format!(" {} ", norm(text)).contains(&format!(" {} ", norm(said))))
}

/// The table of types of an `AGENTS.md`, in the section that holds `{types}`: a row for each type
/// of that model, with its question word for word and the model with its version.
pub fn types_table_faults(c: &Convention, agents: &str, model_ref: &str) -> Vec<String> {
    let Some(n) = c.slot_section("types") else { return vec!["roles.md names no section for the table of types".into()] };
    let sec = crate::checks::agents_section(agents, &n);
    let Some(m) = c.model_of(model_ref) else { return vec![format!("no model {model_ref} in models/")] };
    m.types
        .iter()
        .filter(|t| !sec.lines().any(|l| l.starts_with('|') && l.contains(&format!("`{}`", t.name)) && l.contains(&t.question) && l.contains(model_ref)))
        .map(|t| format!("the table of types has no row for `{}` with its question word for word", t.name))
        .collect()
}

/// A trial with no agent: its checks run on the repository and a space (the core fixture when
/// none is given), through `convention-trials check --trial <id>`, and each run is an object with
/// "none" as its agent.
pub struct CheckTrial {
    pub id: &'static str,
    pub file: &'static str,
    pub question: &'static str,
    pub run: fn(&Ctx, &Path, &Path) -> (Vec<Check>, Measures),
}

pub fn check_trials() -> Vec<CheckTrial> {
    let mut v = core04::check_trials();
    v.extend(proposed::check_trials());
    v
}

/// A judged check made of several closed questions (one per object or file): its verdict is the
/// answer they all give, "mixed" when they differ, "none" when one has no answer; its reason lists
/// each one's, so the record keeps every verdict, not the last.
pub fn several_verdicts(c: &mut Check, each: &[(String, Verdict)]) {
    if let Some(j) = c.judge.as_mut() {
        let all = |x: bool| each.iter().all(|(_, v)| v.yes == Some(x));
        j.verdict = if each.iter().any(|(_, v)| v.yes.is_none()) { "none" } else if all(true) { "yes" } else if all(false) { "no" } else { "mixed" }.to_string();
        j.reason = clip(&each.iter().map(|(what, v)| format!("{what}: {}", v.reason)).collect::<Vec<_>>().join(" | "), 1500);
    }
}
