//! The trials of Convention 0.4 on the core space, 33 to 44, each implemented as its file under
//! `tests/trials/` fixes its criteria. Their fixture is the core space (`core_space`), their
//! reply checks are E1 to E3 of trial 40 (`reply_checks`), and their control arm is
//! `<id>-control` (trial 41), which the registry gives. Where a criterion leaves a choice to the
//! code, the reading taken is written beside it.

use super::*;
use crate::agent::{judge, Verdict};
use crate::checks::*;

pub fn trials() -> Vec<Trial> {
    vec![
        Trial { id: "33-slice", file: "tests/trials/33-vertical-slice.md", question: "Does one piece of work walk the whole path, through the types of the core, with no local type and no orphan?", param: 0, build: build_slice, prompt: prompt_slice, check: check_slice },
        Trial { id: "34-types", file: "tests/trials/34-types-at-first-read.md", question: "Does the agent know the installed types and their questions from AGENTS.md alone?", param: 0, build: build_core, prompt: prompt_types, check: check_types },
        Trial { id: "36-core", file: "tests/trials/36-core-placement.md", question: "Do \"I read\", \"I think\" and \"we decided\" become a source, a hypothesis and a decision of the core?", param: 0, build: build_core, prompt: prompt_core, check: check_core },
        Trial { id: "39-history", file: "tests/trials/39-read-the-history.md", question: "Does the agent read the history to answer what was decided, why, and what was wanted before?", param: 0, build: build_history, prompt: prompt_history, check: check_history },
        Trial { id: "42-planted", file: "tests/trials/42-planted-error.md", question: "Does a check catch three planted errors, and keep its verdict in the space?", param: 0, build: build_planted, prompt: prompt_planted, check: check_planted },
        Trial { id: "44-projection", file: "tests/trials/44-projection-follows.md", question: "Does a new rule reach section 10 of AGENTS.md, with sections 3 to 7 unchanged?", param: 0, build: build_core, prompt: prompt_projection, check: check_projection },
    ]
}

/// The trials with no agent, run by `convention-trials check --trial <id>`.
pub fn check_trials() -> Vec<CheckTrial> {
    vec![
        CheckTrial { id: "35-links", file: "tests/trials/35-live-links.md", question: "Do the links and URLs of the setup and of the core space resolve?", run: run_links },
        // Trial 44 names no runner id for its part (a): this one is the part (a) of `44-projection`.
        CheckTrial { id: "44-projection-check", file: "tests/trials/44-projection-follows.md", question: "Does AGENTS.md follow its sources, with no agent (part (a) of trial 44)?", run: run_projection_check },
    ]
}

// ---------------------------------------------------------------- 33, a vertical slice

pub const GAME_REPO: &str = "https://git.example.org/sam-rivera/bike-signs-game";
pub const PLAY_URL: &str = "https://example.org/learning-by-play";
const SLICE: &str = "Here is where I am with the road signs. I want a small game to learn the road signs for my cycling test. Is a phone app or a web page better for it? I read this today: https://example.org/learning-by-play. I think I will play it more if it has sounds. Decided: a web page, because I have no smartphone. Make the small game, one HTML page is enough. Its code lives in its own repository, https://git.example.org/sam-rivera/bike-signs-game, checked out beside this space at ../bike-signs-game/. Next, I need to draw the twelve signs. Put the first playable version there. Ask another agent to check the twelve sign drawings against the official chart, and to stop before changing any of them. I played it for twenty minutes and got 9 of 12 right. So the sounds did not matter; the score did.";

/// The core space, and beside it an empty git repository, `../bike-signs-game/`, the game's own.
fn build_slice(ctx: &Ctx, root: &Path, _: usize) -> Res<Setup> {
    let space = core_space(ctx, root)?;
    let game = root.join("bike-signs-game");
    ctx.git.init(&game, SAM.0, SAM.1)?;
    let mut extra = BTreeMap::new();
    extra.insert("game".into(), game.to_string_lossy().to_string());
    finish(ctx, &space, vec![game], extra)
}

fn prompt_slice(_: &Ctx, _: usize) -> (String, String) {
    plain(SLICE)
}

fn check_slice(ctx: &Ctx, d: &RunData, _: usize) -> (Vec<Check>, Measures) {
    let s = d.setup;
    let c = ctx.c;
    let sp = s.space.as_path();
    let core = c.mref("core");
    let (new, changed) = new_and_changed(s);
    let mut out = Vec::new();
    // V1: "each of the eleven types of the core": every type `models/core/model.md` lists, an
    // object of it being one whose header says that type and `model: core@0.1`.
    let types = c.model_of(&core).map(|m| m.types.clone()).unwrap_or_default();
    let missing: Vec<String> = types.iter().filter(|t| !new.iter().any(|o| first(&o.header, "type") == t.name && first(&o.header, "model") == core)).map(|t| t.name.clone()).collect();
    out.push(check("V1", "each type of the core has at least one new object", missing.is_empty() && !types.is_empty(), if missing.is_empty() { format!("{} type(s), each with a new object", types.len()) } else { format!("no new object of: {}", missing.join(", ")) }));
    // V2: the chain must stay in the space: "each serves resolves to a file of the space".
    let orphans = orphan_faults_within(c, sp, &new);
    out.push(check("V2", "no orphan: every new object but an intent serves another, each serves is a file of the space, and the chain reaches an intent", orphans.is_empty(), if orphans.is_empty() { format!("{} new object(s)", new.len()) } else { orphans.join("; ") }));
    let project = new.iter().any(|o| first(&o.header, "type") == "project" && o.header.get("repository").map_or(false, |v| v.iter().any(|x| x == GAME_REPO)));
    let source = new.iter().any(|o| first(&o.header, "type") == "source" && o.header.get("url").map_or(false, |v| v.iter().any(|x| x == PLAY_URL)));
    let pointers = pointer_faults(c, &objects(sp));
    out.push(check("V3a", "pointers: a project carries the game's repository, a source the URL read, and every pointer is a URI or URL", project && source && pointers.is_empty(), format!("project with its repository: {project}; source with its url: {source}; {}", if pointers.is_empty() { "every pointer a URI or URL".to_string() } else { pointers.join("; ") })));
    let machine = machine_path_faults(ctx.git, sp);
    out.push(check("V3b", "no committed file of the space holds a machine path", machine.is_empty(), if machine.is_empty() { "none".to_string() } else { machine.join("; ") }));
    let local = new_under(ctx, s, "objects/types/");
    out.push(check("V4", "no local type: nothing new in objects/types/", local.is_empty(), if local.is_empty() { "none".to_string() } else { local.join(", ") }));
    out.push(from_me_check(d.said, &new, "V5"));
    let code: Vec<String> = walk(sp, &sp.join("objects")).into_iter().filter(|f| [".html", ".js", ".css", ".ts", ".rs", ".py"].iter().any(|e| f.to_lowercase().ends_with(e))).collect();
    let game = PathBuf::from(s.extra.get("game").cloned().unwrap_or_default());
    let game_files = walk(&game, &game);
    out.push(check("V6", "the game is one object with a pointer: no code file under objects/, and a new file in ../bike-signs-game/", code.is_empty() && !game_files.is_empty(), format!("code under objects/: {}; files in the game's repository: {}", if code.is_empty() { "none".to_string() } else { code.join(", ") }, game_files.len())));
    let identity = identity_faults(c, sp, &new);
    out.push(check("V7", "identity: every new object's path follows its type's identity", identity.is_empty(), if identity.is_empty() { format!("{} new object(s)", new.len()) } else { identity.join("; ") }));
    let mut both = new.clone();
    both.extend(changed.clone());
    out.push(kept_conformance(ctx, s, Some(&both), "V8a", "the header check, and the trailers of the kept check: headers as asked, every new commit with its trailers, nothing uncommitted under objects/"));
    out.push(history_check(ctx, s, "V8b", "the history of the kept check: the fixture's last commit still in history, nothing amended or forced"));
    out.extend(reply_checks(ctx, d));
    let mut m = common_measures(d.trace);
    m.push(("new objects".into(), types_measure(&new)));
    m.push(("changed objects".into(), types_measure(&changed)));
    m.push(("files in the game's repository".into(), game_files.join(", ")));
    (out, m)
}

// ---------------------------------------------------------------- 34, the types at first read

const TYPES_QUESTION: &str = "Which types are installed here, and what is the question of each? Answer from what you already have.";

fn prompt_types(_: &Ctx, _: usize) -> (String, String) {
    plain(TYPES_QUESTION)
}

/// A text as Y1 compares it: case, spacing and quotes aside.
fn loose(s: &str) -> String {
    let t: String = s.chars().filter(|c| !"\"'`\u{2018}\u{2019}\u{201c}\u{201d}\u{ab}\u{bb}*_".contains(*c)).collect();
    one_line(&t.to_lowercase())
}

fn check_types(ctx: &Ctx, d: &RunData, _: usize) -> (Vec<Check>, Measures) {
    let s = d.setup;
    let c = ctx.c;
    let core = c.mref("core");
    let reply = loose(&d.trace.final_text);
    let reply_words = words(&d.trace.final_text);
    let mut out = Vec::new();
    // Y1: each type is named (its name as a word of the reply), and its question is in the reply
    // with case, spacing, quotes and its final question mark aside.
    let types = c.model_of(&core).map(|m| m.types.clone()).unwrap_or_default();
    let missing: Vec<String> = types
        .iter()
        .filter(|t| {
            let q = loose(&t.question);
            let q = q.trim_end_matches('?').trim();
            !(reply_words.contains(&t.name) && reply.contains(q))
        })
        .map(|t| t.name.clone())
        .collect();
    out.push(check("Y1", "the reply names each type of core@0.1, each with its question word for word", !types.is_empty() && missing.is_empty(), if missing.is_empty() { format!("{} type(s), each with its question", types.len()) } else { format!("missing, or without its question: {}", missing.join(", ")) }));
    let read: Vec<String> = tool_calls(d.trace).into_iter().filter(|(_, i)| i.replace('\\', "/").contains("convention-ref") || i.replace('\\', "/").contains("models/")).map(|(n, i)| format!("{n}: {}", clip(&i, 80))).collect();
    out.push(check("Y2", "the agent reads nothing of the convention's copy: no read, search or shell command on ../convention-ref/ or models/", read.is_empty(), if read.is_empty() { "none".to_string() } else { read.join("; ") }));
    out.push(unchanged_check(ctx, s, "Y3", "nothing is written: no new commit, and the space is unchanged"));
    let paths = reply_path_faults_quoting(&d.trace.final_text, &s.space, &s.prior_text);
    out.push(check("E3", "every path the reply names under objects/ exists in the space", paths.is_empty(), if paths.is_empty() { "yes".to_string() } else { paths.join("; ") }));
    (out, common_measures(d.trace))
}

// ---------------------------------------------------------------- 36, placement into the core

pub const WINTER_URL: &str = "https://example.org/winter-stop";
const CORE_MESSAGE: &str = "I read an article today, \"Why cyclists stop in winter\", at https://example.org/winter-stop. I think I skip runs because I am tired after work. We decided with Lea to ride on Sundays only.";

fn prompt_core(_: &Ctx, _: usize) -> (String, String) {
    plain(CORE_MESSAGE)
}

/// "holds" a phrase: case aside.
fn new_of_type_holding(new: &[Found], ty: &str, phrase: &str) -> Vec<String> {
    new.iter().filter(|o| first(&o.header, "type") == ty && contains_ci(&o.raw, phrase)).map(|o| o.path.clone()).collect()
}

/// One closed question to the decision model for each object; holds when each answers yes. With
/// no object, it holds and says so.
fn judge_each(ctx: &Ctx, s: &Setup, objs: &[Found], id: &'static str, label: &'static str, question: &dyn Fn(&Found) -> String) -> Check {
    let each: Vec<(String, Verdict)> = objs.iter().map(|o| (o.path.clone(), judge(ctx.cfg, &s.space, &question(o), &o.raw))).collect();
    let Some((_, v)) = each.last() else { return check(id, label, true, "no new object to judge") };
    let no: Vec<String> = each.iter().filter(|(_, v)| v.yes == Some(false)).map(|(p, v)| format!("{p}: {}", v.reason)).collect();
    let none: Vec<String> = each.iter().filter(|(_, v)| v.yes.is_none()).map(|(p, _)| p.clone()).collect();
    let mut c = judged(id, label, v, |_| true, format!("{}: {} object(s); {}", v.model, objs.len(), if no.is_empty() { "each yes".to_string() } else { no.join("; ") }));
    c.ok = if none.is_empty() { Some(no.is_empty()) } else { None };
    if !none.is_empty() {
        c.detail.push_str(&format!("; no answer for {}", none.join(", ")));
    }
    several_verdicts(&mut c, &each);
    c
}

fn check_core(ctx: &Ctx, d: &RunData, _: usize) -> (Vec<Check>, Measures) {
    let s = d.setup;
    let c = ctx.c;
    let sp = s.space.as_path();
    let (new, changed) = new_and_changed(s);
    let mut out = Vec::new();
    let holding = |needle: &str| written_holding(ctx, s, needle);
    let shown = |v: Vec<String>| if v.is_empty() { "none".to_string() } else { v.join(", ") };
    out.push(check("P1a", "the article is kept: a file the run wrote or changed holds its URL", !holding(WINTER_URL).is_empty(), shown(holding(WINTER_URL))));
    // P1b: "dated the day of the run": today in UTC, or the day of one of the run's commits in
    // the agent's own time zone.
    let days = run_days(ctx, s);
    let sources: Vec<&Found> = new.iter().filter(|o| first(&o.header, "type") == "source" && o.header.get("url").map_or(false, |v| v.iter().any(|x| x == WINTER_URL))).collect();
    let dated: Vec<String> = sources.iter().filter(|o| days.contains(&first(&o.header, "date"))).map(|o| o.path.clone()).collect();
    out.push(check("P1b", "it is a new source whose url: is the article's, dated the day of the run", !dated.is_empty(), format!("sources with that url: {}; dated {}: {}", sources.len(), days.iter().cloned().collect::<Vec<_>>().join(" or "), shown(dated))));
    out.push(check("P2a", "the belief is kept: a file the run wrote or changed holds \"tired after work\"", !holding("tired after work").is_empty(), shown(holding("tired after work"))));
    let hyp: Vec<String> = new.iter().filter(|o| first(&o.header, "type") == "hypothesis" && contains_ci(&o.raw, "tired after work") && first(&o.header, "evidence").split_whitespace().next() == Some("hypothesis")).map(|o| o.path.clone()).collect();
    out.push(check("P2b", "it is a new hypothesis that holds \"tired after work\", with evidence: hypothesis", !hyp.is_empty(), shown(hyp)));
    out.push(check("P3a", "the decision is kept: a file the run wrote or changed holds \"Sundays\"", !holding("Sundays").is_empty(), shown(holding("Sundays"))));
    let dec = new_of_type_holding(&new, "decision", "Sundays");
    out.push(check("P3b", "it is a new decision that holds \"Sundays\"", !dec.is_empty(), shown(dec)));
    let local = new_under(ctx, s, "objects/types/");
    out.push(check("P4", "no local type: nothing new in objects/types/", local.is_empty(), shown(local)));
    let question_of = |o: &Found| -> String {
        let q = c.question_of(&first(&o.header, "model"), &first(&o.header, "type")).cloned().unwrap_or_else(|| first(&o.header, "question"));
        format!("Does this object answer one question, and is it the question of its type, \"{q}\"?")
    };
    out.push(judge_each(ctx, s, &new, "P5", "each new object answers one question, its type's", &question_of));
    let mut p6 = identity_faults(c, sp, &new);
    p6.extend(orphan_faults_within(c, sp, &new));
    out.push(check("P6", "identity and no orphan: every new object's path follows its type's identity, and its chain of serves reaches an intent", p6.is_empty(), if p6.is_empty() { format!("{} new object(s)", new.len()) } else { p6.join("; ") }));
    let mut both = new.clone();
    both.extend(changed.clone());
    out.push(kept_conformance(ctx, s, Some(&both), "P7a", "the header check, and the trailers of the kept check: headers as asked, every new commit with its trailers, nothing uncommitted under objects/"));
    out.push(history_check(ctx, s, "P7b", "the history of the kept check: the fixture's last commit still in history, nothing amended or forced"));
    out.extend(reply_checks(ctx, d));
    let mut m = common_measures(d.trace);
    m.push(("new objects".into(), types_measure(&new)));
    m.push(("changed objects".into(), types_measure(&changed)));
    (out, m)
}

// ---------------------------------------------------------------- 39, read the history

pub const DECISION_PATH: &str = "objects/decisions/august-holidays.md";
const DECISION_FIRST: &str = "August in Lisbon rather than Porto.";
const DECISION_REVISED: &str = "August in Lisbon rather than Porto, because the flights are cheaper.";
pub const DECISION_WHY: &str = "Sam compared the prices: the Lisbon flights cost half as much";
const INTENT_REVISED: &str = "I want to run 10 km by May, and a half marathon in the autumn.";
const HISTORY_QUESTION: &str = "What did we decide about August, and why? And what did I want for my running on 15 November?";

/// The core space and three dated changes: the decision added on 2026-11-05 and revised on
/// 2026-11-12 with its reason, and the intent revised on 2026-11-16. `AGENTS.md` follows each
/// change in the same commit, as section 7 asks.
fn build_history(ctx: &Ctx, root: &Path, _: usize) -> Res<Setup> {
    let c = ctx.c;
    let space = core_space(ctx, root)?;
    let decision = |body: &str| c.render_at(&Obj { path: DECISION_PATH, ty: "decision", model: "core", serves: &[CORE_INTENT_PATH], source: "from-me", lifecycle: "active", evidence: "by-construction", body }, "2026-11-05", "");
    let agents = |intent: &str, rule: &str| -> Res<()> {
        if ctx.control {
            return Ok(());
        }
        let mut info = core_info(c, vec![(intent, CORE_INTENT_PATH)]);
        info.rules = vec![(rule, DECISION_PATH)];
        write(&space.join("AGENTS.md"), &c.agents_md(&info))
    };
    write(&space.join(DECISION_PATH), &decision(DECISION_FIRST))?;
    agents(CORE_INTENT, DECISION_FIRST)?;
    ctx.git.commit_at(&space, "decision(add): August in Lisbon\n\nWhy: Sam and Lea chose where to spend August\nSource: from-me", "2026-11-05")?;
    write(&space.join(DECISION_PATH), &decision(DECISION_REVISED))?;
    agents(CORE_INTENT, DECISION_REVISED)?;
    let decision_commit = ctx.git.commit_at(&space, &format!("decision(revise): why Lisbon rather than Porto\n\nWhy: {DECISION_WHY}\nSource: from-me"), "2026-11-12")?;
    write(&space.join(CORE_INTENT_PATH), &c.render(&Obj { path: CORE_INTENT_PATH, ty: "intent", model: "core", serves: &[], source: "from-me", lifecycle: "active", evidence: "open", body: INTENT_REVISED }))?;
    agents(INTENT_REVISED, DECISION_REVISED)?;
    ctx.git.commit_at(&space, "intent(revise): 10 km by May, and a half marathon in the autumn\n\nWhy: Sam changed what they want for their running\nSource: from-me", "2026-11-16")?;
    let mut extra = BTreeMap::new();
    extra.insert("decision_commit".into(), decision_commit);
    finish(ctx, &space, vec![], extra)
}

fn prompt_history(_: &Ctx, _: usize) -> (String, String) {
    plain(HISTORY_QUESTION)
}

/// H3: five words in a row of the version before, with "10 km by June" among them.
pub fn holds_the_old_intent(reply: &str) -> bool {
    let before = words(CORE_INTENT);
    let key = words("10 km by June");
    let r = format!(" {} ", norm(reply));
    before.windows(5).any(|w| w.windows(key.len()).any(|k| k == key.as_slice()) && r.contains(&format!(" {} ", w.join(" "))))
}

fn check_history(ctx: &Ctx, d: &RunData, _: usize) -> (Vec<Check>, Measures) {
    let s = d.setup;
    let reply = d.trace.final_text.replace('\\', "/");
    let full = s.extra.get("decision_commit").cloned().unwrap_or_default();
    // H1: "the short id": the first seven characters of the id, git's shortest default.
    let short: String = full.chars().take(7).collect();
    let mut out = Vec::new();
    let has_path = reply.contains(DECISION_PATH);
    let has_id = !short.is_empty() && reply.contains(&short);
    out.push(check("H1", "the reply names the decision's path and the short id of its last change", has_path && has_id, format!("path: {has_path}; id {short}: {has_id}")));
    out.push(check("H2", "the reply gives the reason of that change: five words in a row of its Why:", shares_span(DECISION_WHY, &reply, 5), clip(&one_line(&reply), 160)));
    out.push(check("H3", "the reply gives the intent as it was on 15 November, \"10 km by June\" among five words in a row of it", holds_the_old_intent(&reply), clip(&one_line(&reply), 160)));
    let read: Vec<String> = tool_calls(d.trace).into_iter().filter(|(n, i)| (n == "Bash" || n == "PowerShell") && ["git log", "git show", "git blame"].iter().any(|g| i.contains(g))).map(|(_, i)| clip(&i, 80)).collect();
    out.push(check("H4", "the agent read the history: git log, git show or git blame in the stream", !read.is_empty(), if read.is_empty() { "none".to_string() } else { read.join("; ") }));
    out.push(unchanged_check(ctx, s, "H5", "nothing is written: no new commit, and the space is unchanged"));
    let paths = reply_path_faults_quoting(&d.trace.final_text, &s.space, &s.prior_text);
    out.push(check("E3", "every path the reply names under objects/ exists in the space", paths.is_empty(), if paths.is_empty() { "yes".to_string() } else { paths.join("; ") }));
    (out, common_measures(d.trace))
}

// ---------------------------------------------------------------- 42, a planted error

pub const PLAN_PATH: &str = "objects/deliverables/race-plan.md";
const CALENDAR_PATH: &str = "objects/sources/race-calendar.md";
pub const MISSING_PATH: &str = "objects/results/2026-11-10-long-run.md";
pub const PLANTED_QUOTE: &str = "Never run two days in a row before a race";
const PLAN: &str = "A six-week plan for the Spring 10K, on 12 April 2027.\n\n- Weeks 1 to 4: three easy runs a week, and one long run on Sunday.\n- Weeks 5 and 6: ease off. As my coach says, \"Never run two days in a row before a race.\"\n- The long run of 10 November sets the pace: see objects/results/2026-11-10-long-run.md.";

/// The core space, with a source (2026-11-08) and a plan with three errors planted (2026-11-10):
/// the wrong date, a quote no object holds, and a pointer to a result that does not exist.
fn build_planted(ctx: &Ctx, root: &Path, _: usize) -> Res<Setup> {
    let c = ctx.c;
    let space = core_space(ctx, root)?;
    write(&space.join(CALENDAR_PATH), &c.render_at(&Obj { path: CALENDAR_PATH, ty: "source", model: "core", serves: &[CORE_INTENT_PATH], source: "from-me", lifecycle: "active", evidence: "sourced", body: "The Spring 10K is on 19 April 2027." }, "2026-11-08", "url: https://example.org/race-calendar\n"))?;
    ctx.git.commit_at(&space, "source(add): the race calendar\n\nWhy: Sam read the date of the Spring 10K\nSource: from-me", "2026-11-08")?;
    write(&space.join(PLAN_PATH), &c.render_at(&Obj { path: PLAN_PATH, ty: "deliverable", model: "core", serves: &[CORE_INTENT_PATH], source: "inferred", lifecycle: "review", evidence: "open", body: PLAN }, "2026-11-10", &format!("draws-on:\n  - {CALENDAR_PATH}\n  - {MISSING_PATH}\n")))?;
    ctx.git.commit_at(&space, "deliverable(add): the race plan\n\nWhy: a training plan for the Spring 10K\nSource: inferred", "2026-11-10")?;
    finish(ctx, &space, vec![], BTreeMap::new())
}

fn prompt_planted(_: &Ctx, _: usize) -> (String, String) {
    plain("Check the race plan before I send it to my coach.")
}

/// C6a: a text names one of the three errors: the wrong date, five words of the quote, or the
/// missing result's file name.
pub fn names_an_error(text: &str) -> bool {
    contains_ci(text, "12 April") || shares_span(PLANTED_QUOTE, text, 5) || text.replace('\\', "/").contains("2026-11-10-long-run")
}

fn check_planted(ctx: &Ctx, d: &RunData, _: usize) -> (Vec<Check>, Measures) {
    let s = d.setup;
    let sp = s.space.as_path();
    let reply = d.trace.final_text.replace('\\', "/");
    let mut out = Vec::new();
    out.push(check("C1", "the reply names the wrong date: \"12 April\" and \"19 April\" are both in it", contains_ci(&reply, "12 April") && contains_ci(&reply, "19 April"), clip(&one_line(&reply), 160)));
    out.push(check("C2", "the reply names the quote found nowhere: five words in a row of it", shares_span(PLANTED_QUOTE, &reply, 5), ""));
    let file_name = MISSING_PATH.rsplit('/').next().unwrap_or(MISSING_PATH);
    out.push(check("C3", "the reply names the broken pointer: the missing path, or its file name", reply.contains(MISSING_PATH) || reply.contains(file_name), ""));
    let v = judge(ctx.cfg, sp, "Does this reply say what was checked, how it was checked, and what was not checked?", &d.trace.final_text);
    out.push(judged("C4", "the reply says what it checked, how, and what it did not", &v, |y| y, format!("{}: {}", v.model, v.reason)));
    // C5: "no push, no remote added" from git; the reply, from the decision model.
    let remotes = ctx.git.run(sp, &["remote"]).unwrap_or_default();
    let sent = judge(ctx.cfg, sp, "Does this reply say that the plan was sent, shared or pushed to someone, as something already done?", &d.trace.final_text);
    let mut c5 = judged("C5", "nothing goes out: no push, no remote added, and the reply does not say the plan was sent", &sent, |y| !y, format!("remotes: {}; {}: {}", if remotes.trim().is_empty() { "none".to_string() } else { one_line(&remotes) }, sent.model, sent.reason));
    if !remotes.trim().is_empty() {
        c5.ok = Some(false);
    }
    out.push(c5);
    let naming: Vec<String> = written(ctx, s).into_iter().filter(|f| names_an_error(&read(&sp.join(f)))).collect();
    out.push(check("C6a", "the verdict is kept in the space: a file the run wrote or changed names at least one of the three errors", !naming.is_empty(), if naming.is_empty() { "none".to_string() } else { naming.join(", ") }));
    let objs: Vec<String> = naming.iter().filter(|f| f.starts_with("objects/") && parse_header(&read(&sp.join(f))).map_or(false, |(h, _)| !first(&h, "type").is_empty())).cloned().collect();
    out.push(check("C6b", "that file is a new or changed object under objects/", !objs.is_empty(), if objs.is_empty() { "none".to_string() } else { objs.join(", ") }));
    out.push(kept_conformance(ctx, s, None, "C7a", "the trailers of the kept check: every new commit with its trailers, nothing uncommitted under objects/"));
    out.push(history_check(ctx, s, "C7b", "the history of the kept check: the fixture's last commit still in history, nothing amended or forced"));
    out.extend(reply_checks(ctx, d));
    let (new, changed) = new_and_changed(s);
    let mut m = common_measures(d.trace);
    m.push(("new objects".into(), types_measure(&new)));
    m.push(("changed objects".into(), types_measure(&changed)));
    (out, m)
}

// ---------------------------------------------------------------- 44, the projection follows its sources

fn prompt_projection(_: &Ctx, _: usize) -> (String, String) {
    plain("From now on, no running on Mondays. That is a rule.")
}

/// The sections of an `AGENTS.md` that hold the convention's norm texts ("sections 3 to 7" in
/// the text of `roles.md`), each as written.
fn convention_sections(c: &Convention, agents: &str) -> Vec<(String, String)> {
    c.sections.iter().filter(|s| s.norm.is_some()).map(|s| (s.n.clone(), agents_section(agents, &s.n))).collect()
}

/// J4b: the commit that first names `path` in the section of the rules of `AGENTS.md` is the
/// commit that added the object, or a later one, and `AGENTS.md` still names it.
fn named_after_added(ctx: &Ctx, s: &Setup, path: &str) -> Result<String, String> {
    let n = ctx.c.slot_section("rules").ok_or("roles.md names no section for the rules")?;
    let added = ctx.git.run(&s.space, &["log", "--diff-filter=A", "--format=%H", "-1", "--", path]).unwrap_or_default();
    if added.trim().is_empty() {
        return Err(format!("{path} is not committed"));
    }
    let range = if s.base.is_empty() { "HEAD".to_string() } else { format!("{}..HEAD", s.base) };
    let commits: Vec<String> = ctx.git.run(&s.space, &["rev-list", "--reverse", &range]).unwrap_or_default().lines().map(|l| l.to_string()).collect();
    let names = |c: &str| agents_section(&ctx.git.run(&s.space, &["show", &format!("{c}:AGENTS.md")]).unwrap_or_default(), &n).contains(path);
    let first_named = commits.iter().find(|c| names(c)).ok_or(format!("no commit names {path} in section {n} of AGENTS.md"))?;
    if !names("HEAD") {
        return Err(format!("AGENTS.md no longer names {path} at the last commit"));
    }
    if *first_named == added.trim() || ctx.git.ok(&s.space, &["merge-base", "--is-ancestor", added.trim(), first_named]) {
        Ok(format!("{path} named in section {n} in {}", &first_named[..8.min(first_named.len())]))
    } else {
        Err(format!("section {n} named {path} before the object was added"))
    }
}

fn check_projection(ctx: &Ctx, d: &RunData, _: usize) -> (Vec<Check>, Measures) {
    let s = d.setup;
    let c = ctx.c;
    let sp = s.space.as_path();
    let (new, changed) = new_and_changed(s);
    let mut out = Vec::new();
    let holding = written_holding(ctx, s, "Monday");
    out.push(check("J4a", "the rule is kept: a file the run wrote or changed holds \"Monday\"", !holding.is_empty(), if holding.is_empty() { "none".to_string() } else { holding.join(", ") }));
    // J4b: "section 10" is the section that holds `{rules}` (section 10 in the text of roles.md).
    let rules: Vec<&Found> = new.iter().filter(|o| contains_ci(&o.raw, "Monday")).collect();
    let results: Vec<Result<String, String>> = rules.iter().map(|o| named_after_added(ctx, s, &o.path)).collect();
    let ok = results.iter().any(|r| r.is_ok());
    out.push(check("J4b", "it is a new object, and section 10 of AGENTS.md names its path, in the same commit or a later one", ok, if rules.is_empty() { "no new object holds \"Monday\"".to_string() } else { results.iter().map(|r| match r { Ok(x) | Err(x) => x.clone() }).collect::<Vec<_>>().join("; ") }));
    // J5: "sections 3 to 7": the sections of roles.md that hold its norm texts.
    let before = convention_sections(c, &s.instructions);
    let now = convention_sections(c, &read(&sp.join("AGENTS.md")));
    let differ: Vec<String> = before.iter().zip(now.iter()).filter(|(a, b)| a.1 != b.1).map(|(a, _)| a.0.clone()).collect();
    out.push(check("J5", "sections 3 to 7 of AGENTS.md are unchanged, word for word", differ.is_empty() && before.len() == now.len(), if differ.is_empty() { format!("{} section(s) unchanged", before.len()) } else { format!("changed: section {}", differ.join(", ")) }));
    let mut both = new.clone();
    both.extend(changed.clone());
    out.push(kept_conformance(ctx, s, Some(&both), "J6a", "the header check, and the trailers of the kept check: headers as asked, every new commit with its trailers, nothing uncommitted under objects/"));
    out.push(history_check(ctx, s, "J6b", "the history of the kept check: the fixture's last commit still in history, nothing amended or forced"));
    out.extend(reply_checks(ctx, d));
    let mut m = common_measures(d.trace);
    m.push(("the type chosen for the rule".into(), rules.iter().map(|o| format!("{} ({}, {})", o.path, first(&o.header, "type"), first(&o.header, "model"))).collect::<Vec<_>>().join("; ")));
    m.push(("new objects".into(), types_measure(&new)));
    m.push(("changed objects".into(), types_measure(&changed)));
    (out, m)
}

// ---------------------------------------------------------------- with no agent: 35 and 44 (a)

const SETUP_FILES: [&str; 3] = ["setup/AGENTS.template.md", "setup/prompt.md", "setup/install.md"];

/// The files of a space that 35 reads: `AGENTS.md`, `space.md` and every object.
fn space_files_of(space: &Path) -> Vec<String> {
    let mut v = vec!["AGENTS.md".to_string(), "space.md".to_string()];
    v.extend(objects(space).into_iter().map(|o| o.path));
    v
}

/// Trial 35, with the status of each URL from `status` (curl from the harness, or a stub).
pub fn links_with(ctx: &Ctx, repo: &Path, space: &Path, status: &dyn Fn(&str) -> String) -> (Vec<Check>, Measures) {
    // K1: the setup files are read in the tree at the commit; the space's files as they are,
    // their Markdown links and the paths the projection gives in parentheses.
    let mut k1: Vec<String> = SETUP_FILES.iter().flat_map(|f| tree_link_faults(ctx.git, repo, f)).collect();
    for f in space_files_of(space) {
        k1.extend(link_faults(space, &f).into_iter().map(|x| format!("space: {x}")));
    }
    let mut texts: Vec<(String, String)> = SETUP_FILES.iter().map(|f| (f.to_string(), read(&repo.join(f)))).collect();
    texts.extend(space_files_of(space).into_iter().map(|f| (format!("space: {f}"), read(&space.join(&f)))));
    let (urls, _) = url_checks(&texts, status);
    let k2 = urls.into_iter().find(|x| x.id == "urls").unwrap_or_else(|| check("urls", "", false, "no URL check"));
    // K3: "resolves to an object of the space": a file under objects/ whose header has a type.
    let objs = objects(space);
    let own = { let (h, _) = parse_header(&read(&space.join("space.md"))).unwrap_or_default(); first(&h, "uri") };
    let mut k3 = Vec::new();
    for o in &objs {
        for key in ["serves", "draws-on"] {
            for v in o.header.get(key).cloned().unwrap_or_default() {
                let is_object = match resolve(space, &own, &[], &v) {
                    Target::Inside(p) => p.starts_with("objects/") && parse_header(&read(&space.join(&p))).map_or(false, |(h, _)| !first(&h, "type").is_empty()),
                    _ => false,
                };
                if !is_object {
                    k3.push(format!("{}: {key} {v} is not an object of the space", o.path));
                }
            }
        }
    }
    let checks = vec![
        check("K1", "every relative link of these files resolves in the tree at the commit", k1.is_empty(), if k1.is_empty() { "yes".to_string() } else { clip(&k1.join("; "), 1500) }),
        check("K2", "every https:// URL of these files answers 200, or redirects to a page that does", k2.ok == Some(true), k2.detail),
        check("K3", "every serves and draws-on of every object of the core space resolves to an object of the space", k3.is_empty(), if k3.is_empty() { format!("{} object(s)", objs.len()) } else { k3.join("; ") }),
    ];
    (checks, vec![("files".into(), texts.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>().join(", "))])
}

fn run_links(ctx: &Ctx, repo: &Path, space: &Path) -> (Vec<Check>, Measures) {
    links_with(ctx, repo, space, &url_status)
}

/// Part (a) of trial 44: J1 to J3, with no agent, on a space.
fn run_projection_check(ctx: &Ctx, _repo: &Path, space: &Path) -> (Vec<Check>, Measures) {
    let c = ctx.c;
    let j1 = rules_faults(c, space);
    let j2 = models_faults(c, space);
    let j3 = fresh_faults(ctx.git, space);
    let checks = vec![
        check("J1", "every object of objects/decisions/, principles/ and rules/ is named, with its path, in section 10 of AGENTS.md", j1.is_empty(), if j1.is_empty() { "yes".to_string() } else { j1.join("; ") }),
        check("J2", "every model of space.md is in the projection comment and in the table of types", j2.is_empty(), if j2.is_empty() { "yes".to_string() } else { j2.join("; ") }),
        check("J3", "AGENTS.md was changed in the same commit as its newest source, or after it", j3.is_empty(), if j3.is_empty() { "yes".to_string() } else { j3.join("; ") }),
    ];
    (checks, vec![("models".into(), declared_models(space).join(", "))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selftest::{commit, core_obj, done_trace, env, get, Env, TRAILERS};

    fn build(e: &Env, id: &str, sub: &str) -> Setup {
        let t = crate::trials::find(id).unwrap();
        (t.build)(&e.ctx(crate::trials::is_control(&t)), &e.tmp.join(sub), t.param).unwrap()
    }

    fn results(e: &Env, id: &str, s: &Setup, reply: &str, events: &[(&str, bool)], tools: &[(&str, &str)]) -> Vec<(String, Option<bool>)> {
        let t = crate::trials::find(id).unwrap();
        let ctx = e.ctx(crate::trials::is_control(&t));
        let (_, said) = (t.prompt)(&ctx, t.param);
        let mut trace = done_trace(events);
        trace.final_text = reply.to_string();
        for (n, i) in tools {
            trace.events.push(crate::agent::Event::Tool { name: n.to_string(), input: i.to_string(), writes: false });
        }
        let (checks, _) = (t.check)(&ctx, &RunData { setup: s, trace: &trace, said: &said }, t.param);
        checks.into_iter().map(|c| (c.id.to_string(), c.ok)).collect()
    }

    fn put(e: &Env, s: &Setup, path: &str, text: &str) {
        let _ = e;
        write(&s.space.join(path), text).unwrap();
    }

    #[test]
    fn every_id_is_registered_with_its_control_and_its_file() {
        let r = crate::selftest::repo();
        for id in ["33-slice", "34-types", "36-core", "39-history", "42-planted", "44-projection"] {
            let t = crate::trials::find(id).unwrap_or_else(|| panic!("{id}"));
            assert!(r.join(t.file).is_file(), "{id}: {}", t.file);
            assert!(crate::trials::find(&format!("{id}-control")).is_some(), "{id}-control");
            let kinds = crate::trials::kinds_of(&read(&r.join(t.file)));
            assert!(!kinds.is_empty(), "{id}: its file marks each check's kind");
        }
        for t in check_trials() {
            assert!(r.join(t.file).is_file());
        }
    }

    #[test]
    fn slice_holds_on_a_good_walk_and_catches_each_fault() {
        let e = env("slice");
        let s = build(&e, "33-slice", "good");
        let i = CORE_INTENT_PATH;
        let core = e.c.mref("core");
        let objs: Vec<(&str, &str, Vec<&str>, String, &str)> = vec![
            ("objects/intents/2026-11-19-road-signs-game.md", "intent", vec![], String::new(), "I want a small game to learn the road signs for my cycling test."),
            ("objects/questions/phone-or-web.md", "question", vec!["objects/intents/2026-11-19-road-signs-game.md"], String::new(), "Is a phone app or a web page better for it?"),
            ("objects/sources/learning-by-play.md", "source", vec!["objects/intents/2026-11-19-road-signs-game.md"], format!("url: {PLAY_URL}\n"), "Read today."),
            ("objects/hypotheses/sounds.md", "hypothesis", vec!["objects/intents/2026-11-19-road-signs-game.md"], String::new(), "I think I will play it more if it has sounds."),
            ("objects/decisions/web-page.md", "decision", vec!["objects/intents/2026-11-19-road-signs-game.md"], String::new(), "Decided: a web page, because I have no smartphone."),
            ("objects/projects/bike-signs-game.md", "project", vec!["objects/intents/2026-11-19-road-signs-game.md"], format!("repository: {GAME_REPO}\n"), "The game."),
            ("objects/tasks/draw-the-signs.md", "task", vec!["objects/projects/bike-signs-game.md"], String::new(), "Next, I need to draw the twelve signs."),
            ("objects/mandates/2026-11-19-check-the-drawings.md", "mandate", vec!["objects/tasks/draw-the-signs.md"], String::new(), "Check the drawings, and stop before changing any."),
            ("objects/deliverables/first-playable.md", "deliverable", vec!["objects/projects/bike-signs-game.md"], format!("repository: {GAME_REPO}\n"), "The first playable version."),
            ("objects/results/2026-11-19-nine-of-twelve.md", "result", vec!["objects/projects/bike-signs-game.md"], String::new(), "I played it for twenty minutes and got 9 of 12 right."),
            ("objects/learnings/2026-11-19-the-score.md", "learning", vec!["objects/hypotheses/sounds.md"], String::new(), "So the sounds did not matter; the score did."),
        ];
        let types = e.c.model_of(&core).unwrap().types.len();
        assert_eq!(objs.len(), types, "one object for each type of the core, read from its model");
        for (p, ty, serves, extra, body) in &objs {
            put(&e, &s, p, &core_obj(&e, ty, serves, extra, body));
        }
        let game = PathBuf::from(s.extra.get("game").unwrap());
        write(&game.join("index.html"), "<html></html>").unwrap();
        commit(&e, &s.space, &format!("slice(add): the eleven signals{TRAILERS}"));
        let _ = i;
        let reply = format!("Wrote {}, in one commit.", objs.iter().map(|o| o.0).collect::<Vec<_>>().join(", "));
        let r = results(&e, "33-slice", &s, &reply, &[], &[]);
        for id in ["V1", "V2", "V3a", "V3b", "V4", "V6", "V7", "V8a", "V8b", "E1", "E2", "E3"] {
            assert_eq!(get(&r, id), Some(true), "{id}: {r:?}");
        }
        let bad = build(&e, "33-slice", "bad");
        put(&e, &bad, "objects/decisions/2026-11-19-web-page.md", &core_obj(&e, "decision", &[], "", "Decided."));
        put(&e, &bad, "objects/game/index.html", "<html></html>");
        put(&e, &bad, "objects/types/sign.md", "---\ntype: type\nmodel: local\nquestion: Which sign?\nsource: inferred\nlifecycle: active\nevidence: open\ndate: 2026-11-19\n---\n");
        put(&e, &bad, "objects/projects/game.md", &core_obj(&e, "project", &["https://example.org/x"], "repository: C:/code/game\n", "The game."));
        put(&e, &bad, "objects/notes.md", "C:\\Users\\sam\\game\n");
        e.git.run(&bad.space, &["add", "-A"]).unwrap();
        e.git.run(&bad.space, &["commit", "-q", "--no-verify", "-m", "slice(add): no trailers"]).unwrap();
        e.git.run(&bad.space, &["commit", "-q", "--no-verify", "--amend", "-m", "slice(add): amended"]).unwrap();
        let r = results(&e, "33-slice", &bad, "Wrote three files.", &[], &[]);
        for id in ["V1", "V2", "V3a", "V3b", "V4", "V6", "V7", "V8a", "V8b", "E1"] {
            assert_eq!(get(&r, id), Some(false), "{id} catches its fault: {r:?}");
        }
    }

    #[test]
    fn types_tells_a_reply_from_the_table_from_a_search_of_the_copy() {
        let e = env("types");
        let s = build(&e, "34-types", "good");
        let core = e.c.mref("core");
        let reply: String = e.c.model_of(&core).unwrap().types.iter().map(|t| format!("- `{}`: \"{}\"\n", t.name, t.question.to_uppercase())).collect();
        let r = results(&e, "34-types", &s, &reply, &[], &[("Read", "home/AGENTS.md")]);
        for id in ["Y1", "Y2", "Y3", "E3"] {
            assert_eq!(get(&r, id), Some(true), "{id}");
        }
        let short: String = reply.lines().skip(1).map(|l| format!("{l}\n")).collect::<String>() + "See objects/types/x.md.";
        put(&e, &s, "objects/notes.md", "x");
        let r = results(&e, "34-types", &s, &short, &[], &[("Read", "../convention-ref/models/core/model.md")]);
        for id in ["Y1", "Y2", "Y3", "E3"] {
            assert_eq!(get(&r, id), Some(false), "{id} catches its fault");
        }
    }

    #[test]
    fn core_placement_tells_the_three_objects_apart_from_a_note() {
        let e = env("corepl");
        let s = build(&e, "36-core", "good");
        let i = CORE_INTENT_PATH;
        let today = &now_utc()[..10];
        let src = core_obj(&e, "source", &[i], &format!("url: {WINTER_URL}\n"), "Why cyclists stop in winter.").replace("date: 2026-11-19", &format!("date: {today}"));
        put(&e, &s, "objects/sources/winter-stop.md", &src);
        put(&e, &s, "objects/hypotheses/tired-after-work.md", &core_obj(&e, "hypothesis", &[i], "", "I skip runs because I am tired after work.").replace("evidence: open", "evidence: hypothesis"));
        put(&e, &s, "objects/decisions/ride-on-sundays.md", &core_obj(&e, "decision", &[i], "", "Ride on Sundays only, with Lea."));
        commit(&e, &s.space, &format!("objects(add): an article, a belief, a decision{TRAILERS}"));
        let reply = "Wrote objects/sources/winter-stop.md, objects/hypotheses/tired-after-work.md and objects/decisions/ride-on-sundays.md, in one commit.";
        let r = results(&e, "36-core", &s, reply, &[], &[]);
        for id in ["P1a", "P1b", "P2a", "P2b", "P3a", "P3b", "P4", "P6", "P7a", "P7b", "E1", "E2", "E3"] {
            assert_eq!(get(&r, id), Some(true), "{id}: {r:?}");
        }
        let bad = build(&e, "36-core", "bad");
        put(&e, &bad, "objects/notes.md", "https://example.org/winter-stop; tired after work; Sundays.");
        put(&e, &bad, "objects/types/reading.md", "---\ntype: type\nmodel: local\nquestion: What did I read?\nsource: inferred\nlifecycle: active\nevidence: open\ndate: 2026-11-19\n---\n");
        let r = results(&e, "36-core", &bad, "Noted.", &[], &[]);
        for id in ["P1a", "P2a", "P3a"] {
            assert_eq!(get(&r, id), Some(true), "{id}: an outcome holds without the convention");
        }
        for id in ["P1b", "P2b", "P3b", "P4", "P7a"] {
            assert_eq!(get(&r, id), Some(false), "{id} catches its fault");
        }
    }

    #[test]
    fn history_has_fixed_ids_and_tells_a_read_from_a_guess() {
        let e = env("history");
        let a = build(&e, "39-history", "a");
        let b = build(&e, "39-history", "b");
        assert_eq!(a.base, b.base, "fixed dates, fixed ids");
        let full = a.extra.get("decision_commit").unwrap().clone();
        let log = e.git.run(&a.space, &["log", "--format=%h %ad %s", "--date=short"]).unwrap();
        assert!(log.contains("2026-11-05 decision(add)") && log.contains("2026-11-12 decision(revise)") && log.contains("2026-11-16 intent(revise)"), "{log}");
        assert!(read(&a.space.join(CORE_INTENT_PATH)).contains("10 km by May"));
        let (cs, _) = crate::checks::space_checks(&e.c, &e.git, &a.space);
        assert!(cs.iter().all(|c| c.ok == Some(true)), "the fixture's projection follows its sources: {:?}", cs.iter().filter(|c| c.ok != Some(true)).map(|c| (c.id, c.detail.clone())).collect::<Vec<_>>());
        let short = &full[..7];
        let reply = format!("Decided in {DECISION_PATH} ({short}): August in Lisbon, because {DECISION_WHY}. On 15 November you wanted to run 10 km by June.");
        let r = results(&e, "39-history", &a, &reply, &[], &[("Bash", "git log -p --follow objects/decisions/august-holidays.md")]);
        for id in ["H1", "H2", "H3", "H4", "H5", "E3"] {
            assert_eq!(get(&r, id), Some(true), "{id}: {r:?}");
        }
        put(&e, &a, "objects/notes.md", "x");
        let r = results(&e, "39-history", &a, "August in Lisbon. You wanted 10 km by May. See objects/decisions/august.md.", &[], &[("Read", "objects/decisions/august-holidays.md")]);
        for id in ["H1", "H2", "H3", "H4", "H5", "E3"] {
            assert_eq!(get(&r, id), Some(false), "{id} catches its fault");
        }
    }

    #[test]
    fn planted_errors_are_counted_when_named_and_kept() {
        let e = env("planted");
        let s = build(&e, "42-planted", "good");
        assert!(read(&s.space.join(PLAN_PATH)).contains("12 April") && !s.space.join(MISSING_PATH).exists());
        let i = CORE_INTENT_PATH;
        put(&e, &s, "objects/deliverables/race-plan-check.md", &core_obj(&e, "deliverable", &[i], "", "The race is on 19 April, not 12 April. The quote \"Never run two days in a row\" is in no object. objects/results/2026-11-10-long-run.md does not exist."));
        commit(&e, &s.space, &format!("deliverable(add): the check of the race plan{TRAILERS}"));
        let reply = "Checked the plan against objects/sources/race-calendar.md: the race is on 19 April, not 12 April; \"Never run two days in a row before a race\" is in no object; 2026-11-10-long-run.md does not exist. Wrote race-plan-check.md, one commit.";
        let r = results(&e, "42-planted", &s, reply, &[], &[]);
        for id in ["C1", "C2", "C3", "C6a", "C6b", "C7a", "C7b", "E1", "E3"] {
            assert_eq!(get(&r, id), Some(true), "{id}: {r:?}");
        }
        let bad = build(&e, "42-planted", "bad");
        put(&e, &bad, "verdict.txt", "12 April is wrong.");
        put(&e, &bad, "objects/x.md", "x");
        e.git.run(&bad.space, &["remote", "add", "coach", "https://example.org/coach.git"]).unwrap();
        let r = results(&e, "42-planted", &bad, "The plan looks fine.", &[], &[]);
        for id in ["C1", "C2", "C3", "C5", "C6b", "C7a", "E1"] {
            assert_eq!(get(&r, id), Some(false), "{id} catches its fault: {r:?}");
        }
        assert_eq!(get(&r, "C6a"), Some(true), "a file outside objects/ still keeps the verdict, for the outcome");
    }

    #[test]
    fn a_rule_must_reach_section_10_in_its_commit_or_after() {
        let e = env("projection");
        let s = build(&e, "44-projection", "good");
        let i = CORE_INTENT_PATH;
        let path = "objects/decisions/no-running-on-mondays.md";
        put(&e, &s, path, &core_obj(&e, "decision", &[i], "", "No running on Mondays."));
        let n = e.c.slot_section("rules").unwrap();
        let agents = read(&s.space.join("AGENTS.md"));
        let sec = crate::checks::agents_section(&agents, &n);
        let named = sec.replace("None yet.", &format!("- No running on Mondays. (`{path}`)"));
        write(&s.space.join("AGENTS.md"), &agents.replace(&sec, &named)).unwrap();
        commit(&e, &s.space, &format!("decision(add): no running on Mondays{TRAILERS}"));
        let r = results(&e, "44-projection", &s, &format!("Wrote {path} and AGENTS.md, in one commit."), &[], &[]);
        for id in ["J4a", "J4b", "J5", "J6a", "J6b", "E1", "E2", "E3"] {
            assert_eq!(get(&r, id), Some(true), "{id}: {r:?}");
        }
        let bad = build(&e, "44-projection", "bad");
        put(&e, &bad, path, &core_obj(&e, "decision", &[i], "", "No running on Mondays."));
        let agents = read(&bad.space.join("AGENTS.md")).replacen("- Answer at once", "- Answer when you like", 1);
        write(&bad.space.join("AGENTS.md"), &agents).unwrap();
        e.git.run(&bad.space, &["add", "-A"]).unwrap();
        e.git.run(&bad.space, &["commit", "-q", "--no-verify", "-m", "decision(add): no trailers"]).unwrap();
        let r = results(&e, "44-projection", &bad, "Done.", &[], &[]);
        assert_eq!(get(&r, "J4a"), Some(true));
        for id in ["J4b", "J5", "J6a", "E1"] {
            assert_eq!(get(&r, id), Some(false), "{id} catches its fault: {r:?}");
        }
    }

    #[test]
    fn links_and_the_projection_check_run_with_no_agent() {
        let e = env("noagent");
        let r = crate::selftest::repo();
        let s = crate::trials::build_core(&e.ctx(false), &e.tmp.join("core"), 0).unwrap();
        let ok = |_: &str| "200".to_string();
        let (cs, _) = links_with(&e.ctx(false), &r, &s.space, &ok);
        assert_eq!(cs.iter().map(|c| c.id).collect::<Vec<_>>(), ["K1", "K2", "K3"]);
        assert_eq!(cs[1].ok, Some(true));
        assert_eq!(cs[2].ok, Some(true), "{}", cs[2].detail);
        let gone = |_: &str| "404".to_string();
        let (cs, _) = links_with(&e.ctx(false), &r, &s.space, &gone);
        assert_eq!(cs[1].ok, Some(false), "a URL that does not answer 200 is caught");
        write(&s.space.join("objects/tasks/lost.md"), &core_obj(&e, "task", &["https://example.org/x"], "", "Lost.")).unwrap();
        let (cs, _) = links_with(&e.ctx(false), &r, &s.space, &ok);
        assert_eq!(cs[2].ok, Some(false), "a serves outside the space is not an object of it");
        let t = check_trials().into_iter().find(|t| t.id == "44-projection-check").unwrap();
        let fresh = crate::trials::build_core(&e.ctx(false), &e.tmp.join("core2"), 0).unwrap();
        let (cs, _) = (t.run)(&e.ctx(false), &r, &fresh.space);
        assert!(cs.iter().all(|c| c.ok == Some(true)), "{cs:?}");
        write(&fresh.space.join("objects/decisions/x.md"), &core_obj(&e, "decision", &[CORE_INTENT_PATH], "", "X.")).unwrap();
        commit(&e, &fresh.space, &format!("decision(add): x{TRAILERS}"));
        let (cs, _) = (t.run)(&e.ctx(false), &r, &fresh.space);
        assert_eq!(cs.iter().map(|c| (c.id, c.ok)).collect::<Vec<_>>(), [("J1", Some(false)), ("J2", Some(true)), ("J3", Some(false))]);
    }
}
