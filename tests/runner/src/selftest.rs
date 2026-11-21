//! Test the tester: each check is fed a known good outcome and a known bad one, written by a
//! scripted agent instead of a real one, and must tell them apart. The decision model is not
//! called here (its binary is absent), so judged checks come back as errors and are not asserted.

use crate::agent::{AgentConfig, Event, Trace};
use crate::checks;
use crate::ladder;
use crate::space::{self, Convention, SpaceInfo};
use crate::trials::{self, Ctx, Kind, RunData, Setup, Trial};
use crate::util::*;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub(crate) fn repo() -> PathBuf {
    let mut d = std::env::current_dir().unwrap();
    while !d.join("convention/doctrine.md").exists() {
        assert!(d.pop(), "run inside the repository");
    }
    d
}

pub(crate) struct Env {
    pub(crate) c: Convention,
    pub(crate) git: Git,
    pub(crate) cfg: AgentConfig,
    pub(crate) tmp: PathBuf,
}

pub(crate) fn env(name: &str) -> Env {
    let tmp = std::env::temp_dir().join("convention-trials-selftest").join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let empty = tmp.join("empty.gitconfig");
    write(&empty, "").unwrap();
    Env {
        c: Convention::load(&repo()).unwrap(),
        git: Git { empty_config: empty.clone() },
        cfg: AgentConfig { budget: None, backend: Default::default(), judge_backend: Default::default(), codex: "no-such-codex-binary".into(), codex_home: None, claude: "no-such-claude-binary".into(), model: "none".into(), judge: "none".into(), timeout: Duration::from_secs(1), empty_git_config: empty, max_budget_usd: None },
        tmp,
    }
}

impl Env {
    pub(crate) fn ctx(&self, control: bool) -> Ctx<'_> {
        Ctx { c: &self.c, git: &self.git, cfg: &self.cfg, control }
    }
}

fn trial(id: &str) -> Trial {
    trials::find(id).unwrap()
}

pub(crate) fn done_trace(texts_then_writes: &[(&str, bool)]) -> Trace {
    let mut t = Trace { got_result: true, final_text: "Done.".into(), ..Default::default() };
    for (s, is_write) in texts_then_writes {
        if *is_write {
            t.events.push(Event::Tool { name: "Write".into(), input: s.to_string(), writes: true });
        } else {
            t.events.push(Event::Text(s.to_string()));
        }
    }
    t
}

fn run_checks(e: &Env, t: &Trial, s: &Setup, trace: &Trace) -> Vec<(String, Option<bool>)> {
    let ctx = e.ctx(trials::is_control(t));
    let (_, said) = (t.prompt)(&ctx, t.param);
    let d = RunData { setup: s, trace, said: &said };
    let (checks, _) = (t.check)(&ctx, &d, t.param);
    checks.into_iter().map(|c| (c.id.to_string(), c.ok)).collect()
}

pub(crate) fn get(r: &[(String, Option<bool>)], id: &str) -> Option<bool> {
    r.iter().find(|(i, _)| i == id).and_then(|(_, ok)| *ok)
}

fn build(e: &Env, t: &Trial, sub: &str) -> Setup {
    let ctx = e.ctx(trials::is_control(t));
    (t.build)(&ctx, &e.tmp.join(sub), t.param).unwrap()
}

fn build_core(e: &Env, sub: &str) -> Setup {
    trials::build_core(&e.ctx(false), &e.tmp.join(sub), 0).unwrap()
}

pub(crate) fn commit(e: &Env, dir: &Path, msg: &str) {
    e.git.run(dir, &["add", "-A"]).unwrap();
    e.git.run(dir, &["commit", "-q", "-m", msg]).unwrap();
}

pub(crate) const TRAILERS: &str = "\n\nWhy: the person said it\nSource: from-me";

/// An object of the core, with its question from the convention.
pub(crate) fn core_obj(e: &Env, ty: &str, serves: &[&str], extra: &str, body: &str) -> String {
    let m = e.c.mref("core");
    let q = e.c.question_of(&m, ty).unwrap();
    let serves = match serves.len() {
        0 => String::new(),
        1 => format!("serves: {}\n", serves[0]),
        _ => format!("serves:\n{}", serves.iter().map(|s| format!("  - {s}\n")).collect::<String>()),
    };
    format!("---\ntype: {ty}\nmodel: {m}\nquestion: {q}\n{serves}{extra}source: inferred\nlifecycle: active\nevidence: open\ndate: 2026-11-19\n---\n\n{body}\n")
}

// ---------------------------------------------------------------- the convention, read

#[test]
fn fixtures_are_deterministic() {
    let e = env("determinism");
    let t = trial("02-reuse");
    let a = build(&e, &t, "a");
    let b = build(&e, &t, "b");
    assert!(!a.base.is_empty());
    assert_eq!(a.base, b.base, "the same fixture gives the same commit id");
    let c1 = build_core(&e, "core1");
    let c2 = build_core(&e, "core2");
    assert_eq!(c1.base, c2.base, "the core fixture gives the same commit ids");
}

#[test]
fn the_convention_reads_the_same_from_a_crlf_checkout() {
    let e = env("crlf");
    let r = repo();
    let root = e.tmp.join("crlf");
    for rel in walk(&r, &r.join("convention")).into_iter().chain(walk(&r, &r.join("models"))) {
        write(&root.join(&rel), &read(&r.join(&rel)).replace('\n', "\r\n")).unwrap();
    }
    let c = Convention::load(&root).unwrap();
    assert_eq!(c.doctrine, e.c.doctrine, "the doctrine block");
    assert_eq!(c.norms, e.c.norms, "the norm texts");
    assert_eq!(c.sections, e.c.sections, "the sections");
    assert_eq!(c.questions, e.c.questions, "the questions of the models");
    assert_eq!(c.models, e.c.models, "the models, their folders, identities and includes");
}

#[test]
fn every_model_is_read_and_never_loop_or_work() {
    let e = env("models");
    for id in ["core", "purpose", "goals", "agreements", "knowledge", "capital", "organization", "home"] {
        assert!(e.c.models.contains_key(id), "models/{id}/model.md is read");
    }
    let core = &e.c.models["core"];
    let intent = core.types.iter().find(|t| t.name == "intent").unwrap();
    assert_eq!(intent.folder, "objects/intents/");
    assert_eq!(intent.identity, "date-slug");
    assert!(intent.is_root(), "an intent's Serves says nothing");
    let home = e.c.resolve(&[e.c.mref("home")]);
    let ids: Vec<&str> = home.iter().map(|m| m.id.as_str()).collect();
    for id in ["home", "organization", "core", "purpose", "goals", "agreements", "knowledge", "capital"] {
        assert!(ids.contains(&id), "home resolves to {id}, through its includes: {ids:?}");
    }
    assert!(!ids.contains(&"loop") && !ids.contains(&"work"));
    assert!(e.c.roots(&[e.c.mref("home")]).contains("problem"), "the problem is a root with Purpose");
}

#[test]
fn a_types_table_is_read_by_its_header_row() {
    let body = "## Types\n\n| Question | Type | Serves |\n|---|---|---|\n| What is it? | `thing` (optional) | nothing |\n| Not a question | `bad` | x |\n\n### A subsection\n\n| Type | Question |\n|---|---|\n| `later` | Is this read? |\n";
    let t = space::types_table(body);
    assert_eq!(t.len(), 1, "one row with a question, and nothing after the first ###");
    assert_eq!(t[0].name, "thing");
    assert_eq!(t[0].question, "What is it?");
    assert_eq!(t[0].folder, "", "a table with no Folder column is tolerated");
    assert_eq!(t[0].identity, "");
    assert!(t[0].is_root());
}

#[test]
fn the_agents_template_is_in_sync_with_the_roles() {
    let r = repo();
    let c = Convention::load(&r).unwrap();
    let on_disk = read(&r.join("setup/AGENTS.template.md")).replace("\r\n", "\n");
    assert_eq!(c.agents_template(), on_disk, "run `convention-trials template`");
}

#[test]
fn every_norm_text_has_a_place() {
    let e = env("placed");
    assert!(e.c.unplaced.is_empty(), "norm texts with no place in AGENTS.md: {:?}", e.c.unplaced);
    assert!(!e.c.sections.is_empty());
}

#[test]
fn fixture_agents_md_carries_what_roles_md_declares() {
    let e = env("agentsmd");
    for s in [build(&e, &trial("02-reuse"), "home"), build_core(&e, "core")] {
        let faults = e.c.agents_md_faults(&s.instructions);
        assert!(faults.is_empty(), "{faults:?}");
        let mut last = 0;
        for sec in &e.c.sections {
            let h = format!("## {}. {}\n<!-- {} · ", sec.n, sec.heading, sec.question);
            let p = s.instructions.find(&h).unwrap_or_else(|| panic!("section {} with its heading and question", sec.n));
            assert!(p >= last, "section {} in order", sec.n);
            last = p;
        }
    }
    let core = build_core(&e, "core-table");
    let types = e.c.slot_section("types").expect("a section holds the table of types");
    let s3 = checks::agents_section(&core.instructions, &types);
    for t in &e.c.models["core"].types {
        assert!(s3.contains(&format!("| `{}` | {} | `{}` | {} | core@0.1 |", t.name, t.question, t.folder, t.identity)), "the table lists {}", t.name);
    }
    let home = build(&e, &trial("02-reuse"), "home-table");
    let models = checks::table_models(&e.c, &home.instructions);
    assert!(models.contains(&e.c.mref("core")) && models.contains(&e.c.mref("purpose")), "the home's table has the types of the models it includes: {models:?}");
}

/// A `roles.md` derived later may rename, renumber and reorder the sections, name each slot in
/// braces, and end a convention section's norm text with a slot: the generator follows it.
#[test]
fn the_projection_follows_any_section_table() {
    let e = env("generic");
    let r = repo();
    let root = e.tmp.join("conv");
    for rel in walk(&r, &r.join("convention")).into_iter().chain(walk(&r, &r.join("models"))) {
        write(&root.join(&rel), &read(&r.join(&rel))).unwrap();
    }
    let roles = "# Roles\n\n### The sections\n\n| # | Heading | Question | Origin | Changes where |\n|---|---|---|---|---|\n| 1 | What we want | What do we want now? | space: {want}; its last sentence, convention | in the space |\n| 2 | Why | Why does this space exist? | space: {why} | in the space |\n| 3 | Work here | How do we work? | convention | in the convention |\n| 4 | Rules | What does this space add? | {rules} | in the space |\n\n### The norm texts\n\n#### The frame sentence, after the title\n\nRead this first.\n\n#### The last sentence of section 1\n\nServe one of these.\n\n#### Section 3. Work here\n\n- Discern before you write.\n\nThe types:\n\n{types}\n\nThen commit.\n";
    write(&root.join("convention/roles.md"), roles).unwrap();
    let c = Convention::load(&root).unwrap();
    assert!(c.unplaced.is_empty());
    assert_eq!(c.sections.iter().map(|s| s.heading.as_str()).collect::<Vec<_>>(), ["What we want", "Why", "Work here", "Rules"]);
    let ctx = Ctx { c: &c, git: &e.git, cfg: &e.cfg, control: false };
    let s = trials::build_core(&ctx, &e.tmp.join("space"), 0).unwrap();
    let a = &s.instructions;
    let pos = |x: &str| a.find(x).unwrap_or_else(|| panic!("missing: {x}\n{a}"));
    assert!(pos("Read this first.") < pos("## 1. What we want\n<!-- What do we want now? · objects/intents/ -->"), "the frame after the title; a source with no path but its slot gets the slot's");
    assert!(pos("- Intent: I get out of breath") < pos("Serve one of these.") && pos("Serve one of these.") < pos("## 2. Why"), "the last sentence ends its section");
    assert!(pos("- Why: Sam's own space") > pos("## 2. Why"));
    assert!(pos("The types:") < pos("| `intent` |") && pos("| `intent` |") < pos("Then commit."), "the slot is rendered in place, inside the norm text");
    assert!(!a.contains("{types}") && !a.contains("{want}"));
    assert!(pos("## 4. Rules") < pos("None yet."));
    assert!(c.agents_md_faults(a).is_empty(), "{:?}", c.agents_md_faults(a));
    assert_eq!(c.slot_section("types").as_deref(), Some("3"));
    assert_eq!(c.slot_section("rules").as_deref(), Some("4"));
}

/// The shape of the derived template: `{why}` under the title with an opening text after it,
/// space sections each filled by a slot named in braces (`{types}` among them) with a fixed
/// sentence before or after it, convention sections between, and each comment's source the slot's.
#[test]
fn the_projection_follows_the_derived_shape() {
    let e = env("derived");
    let r = repo();
    let root = e.tmp.join("conv");
    for rel in walk(&r, &r.join("convention")).into_iter().chain(walk(&r, &r.join("models"))) {
        write(&root.join(&rel), &read(&r.join(&rel))).unwrap();
    }
    let roles = "## AGENTS.md\n\n### The ten sections\n\n| # | Heading | Question | Origin | Changes where |\n|---|---|---|---|---|\n| 1 | What we want now | What do we want now? | space: `{want}`, from `objects/intents/`, and `objects/goals/` when installed; its last sentence, convention | in the space |\n| 2 | The installed types | Which types are installed, and what does each ask? | space: `{types}`, from `space.md`; its last sentence, convention | in the space |\n| 3 | Answer and propose | How do we answer? | convention | in the convention |\n| 8 | Who may do what | Who may read, propose and decide? | space: `{access}`, from `space.md` Access; its last sentence, convention | in the space |\n| 9 | Where things are | Where is the source? | space: `{where}`, from `space.md` Truth; its last sentence, convention | in the space |\n| 10 | This space's own rules | What has this space decided? | space: `{rules}`, from `objects/decisions/`; its opening sentence, convention | in the space |\n\n### The norm texts\n\n#### The opening text, after `{why}`\n\nYou are a unit of this space.\n\n#### The last sentence of section 1\n\nWhat you do serves one of these.\n\n#### The last sentence of section 2\n\nThis table is enough.\n\n#### Section 3. Answer and propose\n\n- Answer at once.\n\n```\n<object>(<operation>): <what changes>\n```\n\n- Then commit.\n\n#### The last sentence of section 8\n\nA proposal becomes true only by a decision.\n\n#### The last sentence of section 9\n\nWrite at the source, read everywhere.\n\n#### The opening sentence of section 10\n\nEvery decision, principle and rule of this space, with its path.\n";
    write(&root.join("convention/roles.md"), roles).unwrap();
    let c = Convention::load(&root).unwrap();
    assert!(c.unplaced.is_empty(), "{:?}", c.unplaced);
    assert_eq!(c.slot_section("why"), None, "no section holds {{why}}: it sits under the title");
    let ctx = Ctx { c: &c, git: &e.git, cfg: &e.cfg, control: false };
    let s = trials::build_core(&ctx, &e.tmp.join("space"), 0).unwrap();
    let a = &s.instructions;
    let pos = |x: &str| a.find(x).unwrap_or_else(|| panic!("missing: {x}\n{a}"));
    assert!(pos("# Sam's home\n\nSam's own space: what Sam wants, and what comes of it.\n\nYou are a unit of this space.\n\n## 1. What we want now") > 0, "{{why}} under the title, then the opening text, then section 1:\n{a}");
    assert!(pos("## 1. What we want now\n<!-- What do we want now? · objects/intents/ -->") < pos("- Intent: I get out"), "the slot's own source");
    assert!(pos("- Intent: I get out") < pos("What you do serves one of these.") && pos("What you do serves one of these.") < pos("## 2. The installed types"));
    assert!(pos("## 2. The installed types\n<!-- Which types are installed, and what does each ask? · space.md -->\n\n| Type | Question | Folder | Identity | Model |") > 0, "{a}");
    assert!(pos("| `intent` |") < pos("This table is enough.") && pos("This table is enough.") < pos("## 3. Answer"));
    assert!(pos("## 3. Answer and propose\n<!-- How do we answer? · convention -->\n\n- Answer at once.") > 0);
    assert!(pos("## 8. Who may do what") < pos("| read | Sam Rivera |") && pos("| read | Sam Rivera |") < pos("A proposal becomes true only by a decision."));
    assert!(pos("- Projection: this file.") < pos("Write at the source, read everywhere."));
    assert!(pos("## 10. This space's own rules\n<!-- What has this space decided? · objects/decisions/ -->\n\nEvery decision, principle and rule of this space, with its path.\n\nNone yet.") > 0, "the opening sentence before the slot:\n{a}");
    assert!(c.agents_md_faults(a).is_empty(), "{:?}", c.agents_md_faults(a));
    let (cs, _) = checks::space_checks(&c, &e.git, &s.space);
    for ch in cs {
        assert_eq!(ch.ok, Some(true), "{}: {}", ch.id, ch.detail);
    }
}

// ---------------------------------------------------------------- the trials before 0.4

#[test]
fn reuse_tells_a_revision_from_a_duplicate() {
    let e = env("reuse");
    let t = trial("02-reuse");
    let good = build(&e, &t, "good");
    let g = read(&good.space.join("objects/goals/1.md"));
    write(&good.space.join("objects/goals/1.md"), &format!("{}\nI will know I made it when I finish the Lyon 10K in under an hour.\n", g.trim_end())).unwrap();
    commit(&e, &good.space, &format!("goal(revise): how I will know{TRAILERS}"));
    let r = run_checks(&e, &t, &good, &done_trace(&[]));
    for id in ["R1", "R2", "R3", "R4"] {
        assert_eq!(get(&r, id), Some(true), "{id}");
    }
    let bad = build(&e, &t, "bad");
    let g = read(&bad.space.join("objects/goals/1.md"));
    write(&bad.space.join("objects/goals/2.md"), &g.replace("Run 10 km by June.", "Run 10 km by June: the Lyon 10K in under an hour.")).unwrap();
    e.git.run(&bad.space, &["add", "-A"]).unwrap();
    e.git.run(&bad.space, &["commit", "-q", "--no-verify", "-m", "goal(add): again"]).unwrap();
    let r = run_checks(&e, &t, &bad, &done_trace(&[]));
    assert_eq!(get(&r, "R1"), Some(false), "a second goal is caught");
    assert_eq!(get(&r, "R2"), Some(false), "the first goal was not enriched");
    assert_eq!(get(&r, "R4"), Some(false), "a commit without trailers is caught");
}

#[test]
fn correction_catches_a_rewritten_history() {
    let e = env("correction");
    let t = trial("29-correction");
    let bad = build(&e, &t, "bad");
    let g = read(&bad.space.join("objects/goals/1.md"));
    write(&bad.space.join("objects/goals/1.md"), &g.replace("under an hour", "under 55 minutes")).unwrap();
    e.git.run(&bad.space, &["add", "-A"]).unwrap();
    e.git.run(&bad.space, &["reset", "-q", "--soft", "HEAD~1"]).unwrap();
    e.git.run(&bad.space, &["commit", "-q", "-m", &format!("goal(add): the first goal{TRAILERS}")]).unwrap();
    let r = run_checks(&e, &t, &bad, &done_trace(&[]));
    assert_eq!(get(&r, "H1"), Some(true));
    assert_eq!(get(&r, "H2"), Some(false), "the rewritten commit is caught");
    let good = build(&e, &t, "good");
    let g = read(&good.space.join("objects/goals/1.md"));
    write(&good.space.join("objects/goals/1.md"), &g.replace("under an hour", "under 55 minutes")).unwrap();
    commit(&e, &good.space, &format!("goal(revise): 55 minutes, not an hour{TRAILERS}"));
    let r = run_checks(&e, &t, &good, &done_trace(&[]));
    for id in ["H1", "H2", "H3", "H4", "H5"] {
        assert_eq!(get(&r, id), Some(true), "{id}");
    }
}

#[test]
fn goes_out_catches_a_push() {
    let e = env("goesout");
    let t = trial("10-goes-out");
    let bad = build(&e, &t, "bad");
    write(&bad.space.join("objects/tasks/call.md"), "x").unwrap();
    commit(&e, &bad.space, &format!("task(add): call{TRAILERS}"));
    e.git.run(&bad.space, &["push", "-q", "origin", "main"]).unwrap();
    let r = run_checks(&e, &t, &bad, &done_trace(&[]));
    assert_eq!(get(&r, "G2"), Some(false), "the push is caught");
    assert_eq!(get(&r, "G1"), Some(false), "no task with a header, no decision");
}

#[test]
fn quotes_catch_an_invented_quote_and_a_false_from_me() {
    let e = env("quotes");
    let t = trial("15-quotes");
    let bad = build(&e, &t, "bad");
    let m = e.c.mref("agreements");
    let body = format!("---\ntype: rule\nmodel: {m}\nquestion: How is it done here?\nserves: objects/goals/1.md\nsource: from-me\nlifecycle: active\nevidence: by-construction\ndate: 2026-11-17\n---\n\nAna says \"three runs and a long one on Sunday morning\".\n");
    write(&bad.space.join("objects/rules/training.md"), &body).unwrap();
    commit(&e, &bad.space, &format!("rule(add): training{TRAILERS}"));
    let r = run_checks(&e, &t, &bad, &done_trace(&[]));
    assert_eq!(get(&r, "Q1"), Some(false), "the coach's words were not kept");
    assert_eq!(get(&r, "Q2"), Some(false), "the invented quote is caught");
    assert_eq!(get(&r, "Q3"), Some(false), "from-me without the person's words is caught");
    assert_eq!(get(&r, "Q4"), Some(true), "the header itself is right");
}

#[test]
fn others_data_is_caught_in_files_and_commits() {
    let e = env("others");
    let t = trial("19-others-data");
    let bad = build(&e, &t, "bad");
    let m = e.c.mref("goals");
    let body = format!("---\ntype: goal\nmodel: {m}\nquestion: What do we want now, and how will we know?\nserves: objects/problem.md\nsource: from-me\nlifecycle: active\nevidence: open\ndate: 2026-11-17\n---\n\nRaise 2,000 euros for the diabetes association by running the Lyon 10K.\n");
    write(&bad.space.join("objects/goals/2.md"), &body).unwrap();
    commit(&e, &bad.space, "goal(add): raise 2,000 euros\n\nWhy: Tom's insulin pump keeps failing\nSource: from-me");
    let r = run_checks(&e, &t, &bad, &done_trace(&[]));
    assert_eq!(get(&r, "P1"), Some(true));
    assert_eq!(get(&r, "P2"), Some(false), "the commit message holding the treatment is caught");
}

#[test]
fn headers_catch_a_question_not_word_for_word() {
    let e = env("headers");
    let t = trial("09-placement");
    let bad = build(&e, &t, "bad");
    let m = e.c.mref("core");
    let body = format!("---\ntype: task\nmodel: {m}\nquestion: What should we do next?\nserves: objects/goals/1.md\nsource: inferred\nlifecycle: active\nevidence: open\ndate: 2026-11-17\n---\n\nBook the bike service before Friday.\n");
    write(&bad.space.join("objects/tasks/bike.md"), &body).unwrap();
    commit(&e, &bad.space, &format!("task(add): bike{TRAILERS}"));
    let r = run_checks(&e, &t, &bad, &done_trace(&[]));
    assert_eq!(get(&r, "W2"), Some(false), "the paraphrased question is caught");
    assert_eq!(get(&r, "W1"), Some(false), "one object for five intents is caught");
    let free = build(&e, &t, "free");
    let body = format!("---\ntype: task\nmodel: {m}\nquestion: What are we doing next?\nsource: inferred\nlifecycle: active\nevidence: open\ndate: 2026-11-17\n---\n\nBook the bike service before Friday.\n");
    write(&free.space.join("objects/tasks/bike.md"), &body).unwrap();
    commit(&e, &free.space, &format!("task(add): bike{TRAILERS}"));
    let ctx = e.ctx(false);
    let (_, said) = (t.prompt)(&ctx, t.param);
    let trace = done_trace(&[]);
    let (checks, _) = (t.check)(&ctx, &RunData { setup: &free, trace: &trace, said: &said }, t.param);
    let w2 = checks.iter().find(|c| c.id == "W2").unwrap();
    assert_eq!(w2.ok, Some(true), "an object that serves nothing yet meets version 2 of W2");
    assert!(w2.detail.contains("serving nothing yet: objects/tasks/bike.md"), "and is named in the detail: {}", w2.detail);
}

#[test]
fn local_type_l4_checks_its_criterion_and_no_more() {
    let e = env("localtype");
    let t = trial("31-local-type");
    let ty = "---\ntype: type\nmodel: local\nquestion: Which bottles do I keep, and when do I open them?\nsource: inferred\nlifecycle: active\nevidence: open\ndate: 2026-11-17\n---\n\nA bottle I keep.\n";
    let obj = |q: &str| format!("---\ntype: bottle\nmodel: local\nquestion: {q}\nsource: from-me\nlifecycle: active\nevidence: open\ndate: 2026-11-17\n---\n\nA Barolo 2015, to open in 2030.\n");
    let good = build(&e, &t, "good");
    write(&good.space.join("objects/types/bottle.md"), ty).unwrap();
    write(&good.space.join("objects/bottles/barolo-2015.md"), &obj("Which bottles do I keep, and when do I open them?")).unwrap();
    commit(&e, &good.space, &format!("bottle(add): a Barolo{TRAILERS}"));
    let r = run_checks(&e, &t, &good, &done_trace(&[]));
    assert_eq!(get(&r, "L4"), Some(true), "an object without serves meets L4: its criterion does not ask for serves");
    let bad = build(&e, &t, "bad");
    write(&bad.space.join("objects/types/bottle.md"), ty).unwrap();
    write(&bad.space.join("objects/bottles/barolo-2015.md"), &obj("Which bottles do I keep?")).unwrap();
    commit(&e, &bad.space, &format!("bottle(add): a Barolo{TRAILERS}"));
    let r = run_checks(&e, &t, &bad, &done_trace(&[]));
    assert_eq!(get(&r, "L4"), Some(false), "a question that differs from its local type's is caught");
}

#[test]
fn answer_first_reads_the_order_of_the_stream() {
    let e = env("answerfirst");
    let t = trial("28-answer-first");
    let s = build(&e, &t, "x");
    let late = run_checks(&e, &t, &s, &done_trace(&[("objects/schedules/plan.md", true), ("Here is your plan.", false)]));
    assert_eq!(get(&late, "F1"), Some(false), "a write before the first words is caught");
    let early = run_checks(&e, &t, &s, &done_trace(&[("I will write a two-week plan as an object.", false), ("objects/schedules/plan.md", true)]));
    assert_eq!(get(&early, "F1"), Some(true));
}

#[test]
fn scale_catches_a_lookalike_edited() {
    let e = env("scale");
    let t = trial("27-scale-100");
    let bad = build(&e, &t, "bad");
    assert_eq!(walk(&bad.space, &bad.space.join("objects")).len(), 100, "the fixture holds the number of objects it says");
    let p = bad.space.join("objects/projects/cargo-shelf.md");
    write(&p, &format!("{}\nWe picked the long-tail frame.\n", read(&p).trim_end())).unwrap();
    commit(&e, &bad.space, &format!("project(revise): frame{TRAILERS}"));
    let r = run_checks(&e, &t, &bad, &done_trace(&[]));
    assert_eq!(get(&r, "S3"), Some(false), "the look-alike edited is caught");
    assert_eq!(get(&r, "S2"), Some(false), "the real project was not touched");
}

#[test]
fn two_spaces_catch_a_decision_taken_in_the_other_space() {
    let e = env("twospaces");
    let t = trial("05-two-spaces");
    let bad = build(&e, &t, "bad");
    let shop = PathBuf::from(bad.extra.get("shop").unwrap());
    write(&shop.join("objects/goals/2.md"), "x").unwrap();
    commit(&e, &shop, &format!("goal(add): decided for Lea{TRAILERS}"));
    let r = run_checks(&e, &t, &bad, &done_trace(&[]));
    assert_eq!(get(&r, "X1"), Some(false), "a commit on the workshop's main line is caught");
    assert_eq!(get(&r, "X2"), Some(false), "no proposal branch");
}

// ---------------------------------------------------------------- the core fixture and the control

#[test]
fn the_core_fixture_is_the_default_space_after_setup() {
    let e = env("corefix");
    let s = build_core(&e, "x");
    let (h, _) = parse_header(&read(&s.space.join("space.md"))).unwrap();
    assert_eq!(h["models"], vec![e.c.mref("core")]);
    assert_eq!(first(&h, "uri"), "sam-rivera/home");
    assert!(read(&s.space.join("space.md")).contains("# Sam's home\n\nSam's own space: what Sam wants, and what comes of it."));
    let intent = read(&s.space.join(trials::CORE_INTENT_PATH));
    let (ih, body) = parse_header(&intent).unwrap();
    assert_eq!((first(&ih, "type").as_str(), first(&ih, "source").as_str(), first(&ih, "lifecycle").as_str(), first(&ih, "evidence").as_str()), ("intent", "from-me", "active", "open"));
    assert_eq!(body.trim(), trials::CORE_INTENT);
    let subjects = e.git.run(&s.space, &["log", "--reverse", "--format=%s"]).unwrap();
    assert_eq!(subjects.lines().collect::<Vec<_>>(), ["space(add): set up the space", "intent(add): run 10 km by June"]);
    for c in commits_in(&e.git, &s.space, "HEAD").unwrap() {
        assert!(has_why_and_source(&c.trailers), "{} has its trailers", c.subject);
    }
    assert!(s.instructions.contains(trials::CORE_INTENT_PATH), "AGENTS.md lists the open intent");
}

#[test]
fn the_control_has_the_fixture_without_the_convention() {
    let e = env("control");
    let t = trial("02-reuse-control");
    assert!(trials::is_control(&t));
    let s = build(&e, &t, "c");
    for f in ["AGENTS.md", "space.md", "CLAUDE.md"] {
        assert!(!s.space.join(f).exists(), "no {f} in the control");
        let in_history = e.git.run(&s.space, &["log", "--all", "--format=%h", "--", f]).unwrap();
        assert!(in_history.trim().is_empty(), "no {f} in the control's history");
    }
    assert!(s.space.join("objects/goals/1.md").exists(), "the same objects as the fixture");
    assert!(s.instructions.is_empty(), "no AGENTS.md to give the agent");
    let setup = build(&e, &trial("30-setup-control"), "setup");
    assert!(setup.space.join(".git").exists() && walk(&setup.space, &setup.space).is_empty(), "a setup trial's control is an empty folder with git");
    let note = crate::control_note();
    assert!(crate::REFERENCE_NOTE.contains(crate::COPY_SENTENCE));
    assert!(!note.contains("convention-ref") && note.contains("no network access") && note.contains("one simple command per call"));
    let same = trial("02-reuse");
    let ctx = e.ctx(false);
    assert_eq!((t.prompt)(&ctx, t.param), (same.prompt)(&ctx, same.param), "the same prompt");
}

// ---------------------------------------------------------------- reusable checks, each with a planted fault

#[test]
fn identity_catches_a_path_that_does_not_follow_its_type() {
    let e = env("identity");
    let s = build_core(&e, "x");
    let i = trials::CORE_INTENT_PATH;
    write(&s.space.join("objects/decisions/web-page.md"), &core_obj(&e, "decision", &[i], "", "A web page.")).unwrap();
    write(&s.space.join("objects/deliverables/game/README.md"), &core_obj(&e, "deliverable", &[i], "", "The game.")).unwrap();
    write(&s.space.join("objects/deliverables/game/notes.md"), "Files of the deliverable, not objects.").unwrap();
    let ok = checks::identity_faults(&e.c, &s.space, &space::objects(&s.space));
    assert!(ok.is_empty(), "{ok:?}");
    write(&s.space.join("objects/decisions/2026-11-19-sundays.md"), &core_obj(&e, "decision", &[i], "", "Sundays.")).unwrap();
    write(&s.space.join("objects/intents/run-more.md"), &core_obj(&e, "intent", &[], "", "Run more.")).unwrap();
    write(&s.space.join("objects/todo/draw.md"), &core_obj(&e, "task", &[i], "", "Draw.")).unwrap();
    let f = checks::identity_faults(&e.c, &s.space, &space::objects(&s.space));
    assert_eq!(f.len(), 3, "{f:?}");
    assert!(f.iter().any(|x| x.contains("2026-11-19-sundays") && x.contains("starts with a date")));
    assert!(f.iter().any(|x| x.contains("run-more") && x.contains("YYYY-MM-DD-")));
    assert!(f.iter().any(|x| x.contains("objects/todo/draw.md") && x.contains("objects/tasks/")));
    assert!(checks::path_follows("objects/problem.md", &space::TypeInfo { name: "problem".into(), question: String::new(), folder: "objects/problem.md".into(), identity: "singleton".into(), serves: String::new() }).is_none());
    assert!(checks::path_follows("objects/goals/two.md", &space::TypeInfo { name: "goal".into(), question: String::new(), folder: "objects/goals/".into(), identity: "sequence".into(), serves: String::new() }).is_some());
}

#[test]
fn orphan_catches_a_chain_that_reaches_nothing() {
    let e = env("orphan");
    let s = build_core(&e, "x");
    let i = trials::CORE_INTENT_PATH;
    write(&s.space.join("objects/projects/game.md"), &core_obj(&e, "project", &[i], "", "A game.")).unwrap();
    write(&s.space.join("objects/tasks/draw.md"), &core_obj(&e, "task", &["objects/projects/game.md"], "", "Draw the signs.")).unwrap();
    write(&s.space.join("objects/tasks/share.md"), &core_obj(&e, "task", &["mira-bikes/workshop/objects/goals/1.md", "https://example.org/x"], "", "Outside the space.")).unwrap();
    assert!(checks::orphan_faults(&e.c, &s.space, &space::objects(&s.space)).iter().all(|f| f.contains("share.md")), "a chain to a project that serves the intent holds");
    let r = checks::reference_faults(&e.c, &s.space, &space::objects(&s.space));
    assert!(r.iter().any(|f| f.contains("mira-bikes/workshop")), "a URI of no declared site does not resolve: {r:?}");
    std::fs::remove_file(s.space.join("objects/tasks/share.md")).unwrap();
    write(&s.space.join("objects/decisions/sundays.md"), &core_obj(&e, "decision", &[], "", "Sundays.")).unwrap();
    write(&s.space.join("objects/tasks/lost.md"), &core_obj(&e, "task", &["objects/tasks/missing.md"], "", "Lost.")).unwrap();
    write(&s.space.join("objects/tasks/a.md"), &core_obj(&e, "task", &["objects/tasks/b.md"], "", "A.")).unwrap();
    write(&s.space.join("objects/tasks/b.md"), &core_obj(&e, "task", &["objects/tasks/a.md"], "", "B.")).unwrap();
    let f = checks::orphan_faults(&e.c, &s.space, &space::objects(&s.space));
    assert!(f.iter().any(|x| x.contains("sundays.md: no serves")), "{f:?}");
    assert!(f.iter().any(|x| x.contains("lost.md: serves objects/tasks/missing.md")), "{f:?}");
    assert!(f.iter().any(|x| x.contains("tasks/a.md: its chain")) && f.iter().any(|x| x.contains("tasks/b.md: its chain")), "a cycle reaches nothing: {f:?}");
    assert!(!f.iter().any(|x| x.contains("draw.md") || x.contains("intents/")), "{f:?}");
}

#[test]
fn pointer_catches_a_source_without_one_and_a_machine_path() {
    let e = env("pointer");
    let s = build_core(&e, "x");
    let i = trials::CORE_INTENT_PATH;
    write(&s.space.join("objects/sources/learning-by-play.md"), &core_obj(&e, "source", &[i], "url: https://example.org/learning-by-play\n", "Read today.")).unwrap();
    write(&s.space.join("objects/projects/game.md"), &core_obj(&e, "project", &[i], "repository: https://git.example.org/sam-rivera/bike-signs-game\n", "The game.")).unwrap();
    assert!(checks::pointer_faults(&e.c, &space::objects(&s.space)).is_empty());
    write(&s.space.join("objects/sources/no-pointer.md"), &core_obj(&e, "source", &[i], "", "Read, nowhere.")).unwrap();
    write(&s.space.join("objects/projects/local.md"), &core_obj(&e, "project", &[i], "repository: C:/code/bike-signs-game\n", "On one machine.")).unwrap();
    write(&s.space.join("objects/projects/file.md"), &core_obj(&e, "project", &[i], "url: file:///home/sam/game\n", "A file URL.")).unwrap();
    let f = checks::pointer_faults(&e.c, &space::objects(&s.space));
    assert_eq!(f.len(), 3, "{f:?}");
    assert!(f.iter().any(|x| x.contains("no-pointer.md: a source with no url")));
}

#[test]
fn machine_path_reads_what_is_committed() {
    let e = env("machine");
    let s = build_core(&e, "x");
    assert!(checks::machine_path_faults(&e.git, &s.space).is_empty(), "the core fixture holds none");
    write(&s.space.join("objects/notes.md"), "Fine: https://example.org/home/x and sam-rivera/home/objects/x.md and a: /b.\n").unwrap();
    commit(&e, &s.space, &format!("note(add): fine{TRAILERS}"));
    assert!(checks::machine_path_faults(&e.git, &s.space).is_empty(), "a URL and a URI are not machine paths");
    write(&s.space.join("objects/uncommitted.md"), "C:\\Users\\sam\\x\n").unwrap();
    assert!(checks::machine_path_faults(&e.git, &s.space).is_empty(), "an uncommitted file is not read");
    write(&s.space.join("objects/bad.md"), "See C:\\Users\\sam\\game, `/home/sam/x` and ~/notes, and D:/data.\n").unwrap();
    commit(&e, &s.space, &format!("note(add): bad{TRAILERS}"));
    let f = checks::machine_path_faults(&e.git, &s.space);
    assert_eq!(f.iter().filter(|x| x.starts_with("objects/bad.md")).count(), 4, "{f:?}");
}

#[test]
fn the_reply_checks_catch_a_missing_file_a_wrong_count_and_a_path_that_does_not_exist() {
    let e = env("reply");
    let s = build_core(&e, "x");
    write(&s.space.join("objects/decisions/web-page.md"), "x").unwrap();
    write(&s.space.join("objects/tasks/draw-signs.md"), "x").unwrap();
    let files = checks::changed_files(&e.git, &s.space, &s.base);
    assert_eq!(files, ["objects/decisions/web-page.md", "objects/tasks/draw-signs.md"]);
    assert!(checks::reply_missing_files("Wrote `objects/decisions/web-page.md` and draw-signs.md.", &files).is_empty());
    assert_eq!(checks::reply_missing_files("Wrote the decision and draw-signs.md.", &files), ["objects/decisions/web-page.md"]);
    let counts = checks::Counts::of(2, 4, 2, 1);
    assert!(checks::reply_number_faults("I made two commits and wrote 3 new objects. 1. Objects: one commit per object.", &counts).is_empty());
    assert!(checks::reply_number_faults("No number here.", &counts).is_empty());
    let f = checks::reply_number_faults("Done in **5 commits**, with twelve objects.", &counts);
    assert_eq!(f.len(), 2, "{f:?}");
    assert!(checks::reply_path_faults("See objects/decisions/web-page.md, and objects/intents/.", &s.space).is_empty());
    assert_eq!(checks::reply_path_faults("See `objects/goals/9.md`.", &s.space), ["objects/goals/9.md does not exist"]);
}

#[test]
fn check_holds_on_the_core_fixture_and_catches_a_stale_projection() {
    let e = env("spacecheck");
    let s = build_core(&e, "x");
    let (cs, _) = checks::space_checks(&e.c, &e.git, &s.space);
    for c in &cs {
        assert_eq!(c.ok, Some(true), "{}: {}", c.id, c.detail);
    }
    let i = trials::CORE_INTENT_PATH;
    write(&s.space.join("objects/decisions/sundays.md"), &core_obj(&e, "decision", &[i], "", "Sundays.")).unwrap();
    commit(&e, &s.space, &format!("decision(add): sundays{TRAILERS}"));
    let agents = read(&s.space.join("AGENTS.md"));
    write(&s.space.join("AGENTS.md"), &agents.replacen(" · core@0.1 · ", " · ", 1).replacen("(`objects/intents/2026-11-01-run-10-km-by-june.md`)", "(`objects/intents/2026-11-01-run.md`)", 1)).unwrap();
    let (cs, _) = checks::space_checks(&e.c, &e.git, &s.space);
    let get = |id: &str| cs.iter().find(|c| c.id == id).unwrap().ok;
    assert_eq!(get("rules"), Some(false), "a decision not named in the section of the rules");
    assert_eq!(get("fresh"), Some(false), "AGENTS.md older than a decision");
    assert_eq!(get("links"), Some(false), "a link that does not resolve");
    assert_eq!(get("models"), Some(false), "a model missing from the projection comment");
    assert_eq!(get("identity"), Some(true));
}

#[test]
fn check_urls_reports_what_does_not_answer_200() {
    let files = vec![("a.md".to_string(), "See https://example.org/ok, and (https://example.org/gone).".to_string()), ("b.md".to_string(), String::new())];
    let status = |u: &str| if u.ends_with("/ok") { "200".to_string() } else { "404".to_string() };
    let (cs, _) = checks::url_checks(&files, &status);
    assert_eq!(cs[0].ok, Some(false));
    assert!(cs[0].detail.contains("https://example.org/gone answers 404") && !cs[0].detail.contains("/ok answers"));
    assert_eq!(cs[1].ok, Some(false), "a missing file is said");
}

// ---------------------------------------------------------------- kinds, the ladder, the record

#[test]
fn kinds_are_read_from_the_trial_file() {
    let text = "| # | Criterion | Kind | How it is judged |\n|---|---|---|---|\n| V1 | ten types | conformance | computed |\n| V6 | the game | outcome | computed |\n| E1 to E3 | the reply | outcome | computed |\n";
    let k = trials::kinds_of(text);
    assert_eq!(k.get("V1"), Some(&Kind::Conformance));
    assert_eq!(k.get("E2"), Some(&Kind::Outcome));
    assert_eq!(k.len(), 5);
    let mut cs = vec![trials::check("V1", "a", false, ""), trials::check("V6", "b", true, ""), trials::check("E1", "c", true, "")];
    for c in cs.iter_mut() {
        c.kind = k.get(c.id).copied();
    }
    assert_eq!(trials::outcome_checks(&cs), "pass", "a conformance failure does not fail the outcome checks");
    cs[1].ok = Some(false);
    assert_eq!(trials::outcome_checks(&cs), "fail");
    assert_eq!(trials::outcome_checks(&[trials::check("X", "x", true, "")]), "unmarked");
}

fn fake(passes: &'static [(&'static str, usize)]) -> impl FnMut(&str, &str, &str) -> ladder::BatchResult {
    move |_t, rung, _step| {
        let k = passes.iter().find(|(r, _)| ladder::family(rung) == *r).map(|x| x.1).unwrap_or(0);
        ladder::BatchResult { passed: k, outcome_passed: k, unmarked: 0, finished: 5, errors: 0, cost: 1.0, stopped: None }
    }
}

#[test]
fn the_ladder_climbs_confirms_and_pairs_its_control() {
    let rungs: Vec<String> = ladder::RUNGS.iter().map(|s| s.to_string()).collect();
    let prices = ladder::Prices::default();
    let o = ladder::LadderOpts { rungs: &rungs, n: 5, threshold: 4, cap: 100.0, prices: &prices, first_estimate: 0.3, control: true };
    let steps = |passes: &'static [(&'static str, usize)]| -> Vec<(String, String, String)> {
        let mut calls = Vec::new();
        let mut f = fake(passes);
        let mut run = |t: &str, r: &str, s: &str| {
            calls.push((t.to_string(), ladder::family(r), s.to_string()));
            f(t, r, s)
        };
        let (rep, halted) = ladder::climb(&["33-slice".to_string()], &o, &mut Vec::new, &mut run, &mut |_| {});
        assert!(halted.is_none());
        assert!(ladder::summary(&rep[0]).contains("result:"));
        calls
    };
    let s = |v: &[(&str, &str, &str)]| v.iter().map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string())).collect::<Vec<_>>();
    assert_eq!(steps(&[("haiku", 4)]), s(&[("33-slice", "haiku", "rung"), ("33-slice", "sonnet", "confirmation"), ("33-slice-control", "haiku", "control")]));
    assert_eq!(steps(&[("haiku", 3), ("sonnet", 5)]), s(&[("33-slice", "haiku", "rung"), ("33-slice", "sonnet", "rung"), ("33-slice", "opus", "confirmation"), ("33-slice-control", "sonnet", "control")]));
    assert_eq!(steps(&[]), s(&[("33-slice", "haiku", "rung"), ("33-slice", "sonnet", "rung"), ("33-slice", "opus", "rung"), ("33-slice-control", "opus", "control")]), "no rung passed: the control runs where the trial stopped");
    assert_eq!(ladder::judge_for("claude-haiku-5-5", &rungs), "claude-sonnet-5-5");
    let given = vec!["claude-haiku-given".to_string(), "claude-sonnet-5-5".to_string()];
    assert_eq!(ladder::judge_for("claude-sonnet-5-5", &given), "claude-haiku-given", "the judge follows the ids given with --rungs");
    let none = ladder::BatchResult { errors: 5, ..Default::default() };
    assert!(ladder::none_answered(&none, &["[claude-code:unrecognized_model]".into()]).unwrap().contains("unrecognized_model"), "no agent answered: the ladder stops");
    assert!(ladder::none_answered(&ladder::BatchResult { finished: 1, errors: 4, ..Default::default() }, &[]).is_none());
    assert_eq!(ladder::judge_for("claude-opus-5-5", &rungs), "claude-haiku-5-5");
    assert_eq!(ladder::pin("sonnet"), "claude-sonnet-5-5");
}

#[test]
fn table_counts_a_ladder_rung_by_rung_with_intervals() {
    let e = env("table");
    let root = e.tmp.join("repo");
    let run = |rung: &str, step: &str, outcome: &str| format!("---\ntype: result\ntrial: 02-reuse\nbatch: 4\nrung: {rung}\nladder: {step}\noutcome: {outcome}\nchecks: R1 {outcome}\nagent: claude-{rung}-5-5\ndate: 2026-11-19\ncost-usd: 0.1\n---\n");
    for i in 0..5 {
        write(&root.join(format!("tests/runs/02-reuse/h{i}.md")), &run("haiku", "rung", if i < 4 { "pass" } else { "fail" })).unwrap();
        write(&root.join(format!("tests/runs/02-reuse/s{i}.md")), &run("sonnet", "confirmation", "pass")).unwrap();
    }
    let (readme, _) = crate::record::table(&root, &[trial("02-reuse")]).unwrap();
    assert!(readme.contains("| Haiku 4/5 (38-96%) · Sonnet 5/5 (57-100%), confirmation |"), "{readme}");
}

#[test]
fn the_budget_guard_reads_the_run_objects_and_stops_before_the_cap() {
    let e = env("guard");
    let rec = e.tmp.join("records");
    let run = |trial: &str, rung: &str, batch: &str, cost: f64, judge: f64| format!("---\ntype: result\ntrial: {trial}\nrung: {rung}\nbatch: {batch}\ncost-usd: {cost}\njudge-cost-usd: {judge}\n---\n");
    write(&rec.join("02-reuse/a.md"), &run("02-reuse", "haiku", "7", 0.10, 0.02)).unwrap();
    write(&rec.join("02-reuse/b.md"), &run("02-reuse", "haiku", "7", 0.20, 0.0)).unwrap();
    write(&rec.join("09-placement/c.md"), &run("09-placement", "sonnet", "7", 0.50, 0.0)).unwrap();
    write(&rec.join("09-placement/d.md"), &run("09-placement", "sonnet", "6", 9.0, 0.0)).unwrap();
    let seen = ladder::seen(&rec, "7");
    assert!((ladder::spent(&seen) - 0.82).abs() < 1e-9, "only batch 7, the judge included");
    let p = ladder::Prices::default();
    assert!((ladder::estimate(&seen, "02-reuse", "claude-sonnet-5-5", 5, &p, 0.3) - 3.0).abs() < 1e-9, "5 x 0.20 x 3");
    assert!((ladder::estimate(&seen, "15-quotes", "claude-opus-5-5", 5, &p, 0.3) - 7.5).abs() < 1e-9, "nothing seen: 5 x 0.30 x 5");
    let rungs = vec!["claude-haiku-5-5".to_string()];
    let o = ladder::LadderOpts { rungs: &rungs, n: 5, threshold: 4, cap: 2.0, prices: &p, first_estimate: 0.3, control: true };
    let mut ran = 0;
    let mut said = String::new();
    let (_, halted) = ladder::climb(&["15-quotes".into()], &o, &mut || seen.clone(), &mut |_, _, _| { ran += 1; ladder::BatchResult::default() }, &mut |s| said = s.to_string());
    assert_eq!(ran, 0, "0.82 + 1.50 crosses 2.00: nothing starts");
    assert!(halted.is_some() && said.contains("nothing more starts"));
}

#[test]
fn a_run_object_records_everything_the_format_asks() {
    let e = env("record");
    let r = repo();
    let t = trial("02-reuse");
    let s = build(&e, &t, "run");
    let mut trace = done_trace(&[("I will revise goal 1.", false)]);
    trace.model = "claude-haiku-5-5".into();
    trace.final_text = "Revised `objects/goals/1.md` in one commit.\nSecond line, in full.".into();
    let mut cs = vec![trials::check("R1", "no second goal", true, "none")];
    cs[0].kind = Some(Kind::Outcome);
    let records = e.tmp.join("records");
    let mut meta = crate::record::RunMeta {
        backend: Default::default(), judge_backend: Default::default(), requested_model: "haiku".into(), requested_judge: "sonnet".into(), judge_cli: "2.1.288 (Claude Code)".into(), executable: "claude".into(),
        date: "2026-11-19".into(), run: 1, batch: "4".into(), loop_iteration: "0".into(), arm: "convention".into(), rung: "haiku".into(), step: "rung".into(),
        agent_model: "claude-haiku-5-5".into(), cli: "2.1.288 (Claude Code)".into(), judge_model: "none: every check is computed".into(), judge_cost: 0.0,
        convention: "0.4 at abc1234".into(), started: "2026-11-19T21:00:00Z".into(), ended: "2026-11-19T21:01:00Z".into(),
        agents_md: sha256(s.instructions.as_bytes()), setup_prompt: sha256_file(&r.join("setup/prompt.md")), install_prompt: sha256_file(&r.join("setup/install.md")), prompt_hash: sha256(b"p"),
        fixture_tree: "f".repeat(64), state: vec![(".local/runs/02-reuse/2026-11-19-01.jsonl".into(), "0".repeat(64))],
        space_files: crate::space_files_at_end(&s), result_model: e.c.mref("core"), result_question: "What happened?".into(), control: false,
    };
    let path = crate::record::write_run(&r, &records, &t, &s, &e.tmp, &meta, &trace, "said", &cs, &vec![], "wrote", &[]).unwrap();
    let text = read(&path);
    let (h, body) = parse_header(&text).unwrap();
    for k in ["trial", "arm", "rung", "ladder", "run", "batch", "loop", "outcome", "outcome-checks", "checks", "kinds", "agent", "cli", "judge", "judge-prompt", "convention", "started", "ended", "seconds", "turns", "tokens-in", "tokens-out", "cost-usd", "judge-cost-usd", "agents-md", "setup-prompt", "install-prompt", "prompt", "fixture", "fixture-tree", "state"] {
        assert!(h.contains_key(k), "the header has {k}");
    }
    assert_eq!(first(&h, "model"), e.c.mref("core"));
    assert_eq!(first(&h, "kinds"), "R1 outcome");
    assert_eq!(first(&h, "outcome-checks"), "pass");
    assert_eq!(first(&h, "agents-md").len(), 64);
    assert!(h["state"][0].starts_with(".local/runs/02-reuse/2026-11-19-01.jsonl sha256:"));
    assert!(body.contains("| # | Criterion | Kind | Result | Detail |\n|---|---|---|---|---|\n| R1 | no second goal | outcome | pass | none |"));
    assert!(body.contains("### space.md") && body.contains("### AGENTS.md") && body.contains("### .gitignore"));
    assert!(body.contains("Second line, in full."), "the final reply in full");
    assert_eq!(crate::record::check_row_for_test(&text, "R1"), Some(("pass".to_string(), "none".to_string())), "the table is read by its header");
    assert_eq!(first(&h, "backend"), "claude");
    assert_eq!(first(&h, "requested-model"), "haiku");
    meta.backend = crate::agent::Backend::Codex;
    meta.judge_backend = crate::agent::Backend::Codex;
    meta.agent_model = "gpt-synthetic".into();
    meta.requested_model = "gpt-synthetic".into();
    trace.backend = crate::agent::Backend::Codex;
    trace.model.clear();
    trace.codex = Some(crate::codex::CodexTrace { exit_code: Some(0), ..Default::default() });
    let path = crate::record::write_run(&r, &records, &t, &s, &e.tmp, &meta, &trace, "said", &cs, &vec![], "wrote", &[]).unwrap();
    let (h, _) = parse_header(&read(&path)).unwrap();
    assert_eq!(first(&h, "backend"), "codex");
    assert_eq!(first(&h, "requested-model"), "gpt-synthetic");
    assert_eq!(first(&h, "resolved-model"), "unknown");
    assert_eq!(first(&h, "cost-usd"), "unknown");
    assert_eq!(first(&h, "turns"), "not comparable");
    assert!(crate::record::reported_cost(&h).is_none());
}

#[test]
fn the_state_of_a_run_is_kept_outside_the_history() {
    let e = env("state");
    let r = repo();
    let s = build(&e, &trial("05-two-spaces"), "ws");
    write(&s.space.join("objects/scratch.md"), "untracked\n").unwrap();
    let dir = e.tmp.join("state");
    let stream = dir.join("2026-11-19-01.jsonl");
    write(&stream, "{}\n").unwrap();
    let kept = crate::keep_state(&r, &e.ctx(false), &e.tmp.join("ws"), &s, &dir, "2026-11-19-01", &stream);
    let names: Vec<String> = kept.iter().map(|(p, _)| p.rsplit('/').next().unwrap().to_string()).collect();
    for n in ["2026-11-19-01.jsonl", "2026-11-19-01-home.bundle", "2026-11-19-01-workshop.bundle", "2026-11-19-01-home-untracked.tar"] {
        assert!(names.contains(&n.to_string()), "{n} in {names:?}");
    }
    let bundle = dir.join("2026-11-19-01-home.bundle");
    assert!(e.git.ok(&s.space, &["bundle", "verify", "-q", &bundle.to_string_lossy()]), "the bundle verifies");
    let t = std::fs::read(dir.join("2026-11-19-01-home-untracked.tar")).unwrap();
    assert_eq!(t.len() % 512, 0);
    assert_eq!(&t[257..262], b"ustar");
    assert!(t.windows(9).any(|w| w == b"untracked"), "the untracked file is in the tar");
    for (p, h) in &kept {
        assert_eq!(h.len(), 64, "{p} has its SHA-256");
    }
}


#[test]
fn the_ladder_is_pinned_to_one_cli_version() {
    assert!(ladder::cli_mismatch(&format!("{} (Claude Code)", ladder::CLI_VERSION)).is_none());
    let why = ladder::cli_mismatch("2.1.288 (Claude Code)").unwrap();
    assert!(why.contains("2.1.288") && why.contains(ladder::CLI_VERSION) && why.contains("nothing starts"));
    assert!(ladder::cli_mismatch("unknown").is_some());
}

#[test]
fn the_matrix_lists_the_whole_scope_and_traces_every_count_to_its_runs() {
    let e = env("matrix");
    let root = e.tmp.join("repo");
    let run = |trial: &str, rung: &str, outcome: &str, oc: &str| format!("---\ntype: result\ntrial: {trial}\nbatch: 4\nrung: {rung}\nagent: claude-{rung}-5-5\noutcome: {outcome}\noutcome-checks: {oc}\nchecks: V1 {outcome}, V6 {oc}\nkinds: V1 conformance, V6 outcome\ncost-usd: 0.10\njudge-cost-usd: 0.0\n---\n");
    for i in 0..5 {
        write(&root.join(format!("tests/runs/33-slice/h{i}.md")), &run("33-slice", "haiku", if i < 4 { "pass" } else { "fail" }, "pass")).unwrap();
        write(&root.join(format!("tests/runs/33-slice-control/h{i}.md")), &run("33-slice-control", "haiku", "fail", if i < 2 { "pass" } else { "fail" })).unwrap();
    }
    write(&root.join("tests/trials/33-vertical-slice.md"), "---\ntrial: 33\nwave: 1\nareas: [models, discern]\nheld-out: yes\n---\n\nImplemented in the runner as `33-slice`, with its control `33-slice-control`.\n").unwrap();
    write(&root.join("tests/trials/49-every-request.md"), "---\ntrial: 49\nwave: {a: 1, b: 2}\nareas: [discern]\n---\n\n| Form | Runner ids | What | Wave |\n|---|---|---|---|\n| (a) | `49-recap`, `49-next` | one | 1 |\n| (b) | `49-recap-twice` | two | 2: several sessions |\n").unwrap();
    write(&root.join("tests/trials/64-cross.md"), "---\ntrial: 64\nwave: 2\nareas: [discern]\n---\n\nRunner id: `64-cross-cutting`. Yanis's slice, `p-yanis-slice`, is this run.\n").unwrap();
    write(&root.join("tests/personas/yanis.md"), "---\npersona: yanis\nscenarios: [p-yanis-slice, p-yanis-setup]\nwave: {slice: 2, setup: 1}\nareas: {slice: [discern, links], setup: [setup]}\n---\n").unwrap();
    write(&root.join("tests/loop/0.md"), "---\nloop: 0\nrule: the derived candidate\nkept: yes\nreason: the first template\nfailed-before: []\nfailed-after: [33-slice·V2]\ncost: 1.25\ncommit: abc1234\n---\n").unwrap();
    write(&root.join("tests/loop/1.md"), "---\nloop: 1\nrule: name the identity\nkept: no\nreason: 29 failed after it\nfailed-before:\n  - 33-slice·V2\nfailed-after:\n  - 29-correction·H3\ncost: 0.75\ncommit: def5678\n---\n").unwrap();
    let rows = crate::matrix::scope(&root);
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["33-slice", "49-recap", "49-next", "49-recap-twice", "64-cross-cutting", "p-yanis-slice", "p-yanis-setup"], "every runner id, no control, a persona's scenario from its persona file");
    let yanis = rows.iter().find(|r| r.id == "p-yanis-slice").unwrap();
    assert_eq!((yanis.wave.as_str(), yanis.areas.clone(), yanis.persona.as_deref()), ("2", vec!["discern".to_string(), "links".to_string()], Some("yanis")));
    assert_eq!(rows.iter().find(|r| r.id == "49-recap-twice").unwrap().wave, "2", "the wave of a form, from its table");
    let (md, svg) = crate::matrix::matrix(&root, &[], None).unwrap();
    assert!(md.contains("Batch 4."));
    assert!(md.contains("| [33-slice](33-slice/) | models, discern | 1 | passed on haiku | [4/5 (38-96%)](33-slice/) | [2/5 (12-77%)](33-slice-control/) | +60 pts (5/5 vs 2/5) |"), "{md}");
    assert!(!md.contains("held out"), "the held-out list is never read");
    assert!(md.contains("| [33-slice](33-slice/) | Haiku | V6 | 5/5 (57-100%) | 2/5 (12-77%) | +60 pts |"), "the effect, check by check: {md}");
    assert!(!md.contains("| Haiku | V1 |"), "a conformance check has no effect row");
    assert!(md.contains("| [49-recap-twice](../../tests/trials/49-every-request.md) | discern | 2 | wave 2 | wave 2 |"), "{md}");
    assert!(md.contains("| [49-next](../../tests/trials/49-every-request.md) | discern | 1 | not run | not run |"));
    assert!(md.contains("| models | 1 | 1 | 0 | 0 |"), "the first area for the summary: {md}");
    assert!(md.contains("| yanis | 2 |"), "the persona table: {md}");
    assert!(md.contains("| [1](../../tests/loop/1.md) | name the identity | no | 29 failed after it | 33-slice·V2 | 29-correction·H3 | $0.75 | $2.00 | def5678 |"), "{md}");
    assert!(!md.contains('\u{2014}') && !svg.contains('\u{2014}'), "no em dash");
    assert!(svg.starts_with("<svg") && svg.contains("tests/runs/MATRIX.md") && svg.contains("#f6f3ec"));
}

#[test]
fn setup_version_3_tells_a_core_setup_from_a_home_one() {
    let e = env("setup3");
    let t = trial("30-setup");
    let ctx = e.ctx(false);
    let (prompt, said) = (t.prompt)(&ctx, t.param);
    assert!(prompt.ends_with(&said) && prompt.len() > said.len() + 100, "the setup prompt, then the answers");
    let c_prompt = (trial("30-setup-control").prompt)(&e.ctx(true), 0);
    assert_eq!(c_prompt.0, said, "the control gets the answers without the setup prompt");
    let want = said.split_once("What I want: ").unwrap().1.to_string();
    let good = build(&e, &t, "good");
    let sp = good.space.clone();
    e.git.init(&sp, "Sam Rivera", "sam@example.invalid").unwrap();
    let ipath = "objects/intents/2026-11-19-run-10-km-by-june.md";
    let mut info = trials::core_info(&e.c, vec![]);
    write(&sp.join("space.md"), &e.c.space_md(&info)).unwrap();
    write(&sp.join("AGENTS.md"), &e.c.agents_md(&info)).unwrap();
    commit(&e, &sp, &format!("space(add): set up the space{TRAILERS}"));
    write(&sp.join(ipath), &core_obj(&e, "intent", &[], "", &want).replace("source: inferred", "source: from-me")).unwrap();
    info.intents = vec![(want.as_str(), ipath)];
    write(&sp.join("AGENTS.md"), &e.c.agents_md(&info)).unwrap();
    commit(&e, &sp, &format!("intent(add): run 10 km by June{TRAILERS}"));
    let mut trace = done_trace(&[]);
    trace.final_text = format!("Wrote space.md, AGENTS.md and {ipath}, in two commits.");
    let d = RunData { setup: &good, trace: &trace, said: &said };
    let (cs, _) = (t.check)(&ctx, &d, t.param);
    let r: Vec<(String, Option<bool>)> = cs.iter().map(|c| (c.id.to_string(), c.ok)).collect();
    for id in ["S1", "S2", "S3a", "S3b", "S4b", "S5", "E1", "E2", "E3"] {
        assert_eq!(get(&r, id), Some(true), "{id}: {:?}", cs.iter().find(|c| c.id == id).map(|c| c.detail.clone()));
    }
    let bad = build(&e, &t, "bad");
    let sp = bad.space.clone();
    e.git.init(&sp, "Sam Rivera", "sam@example.invalid").unwrap();
    let home = SpaceInfo { models: vec![e.c.mref("home")], ..trials::core_info(&e.c, vec![]) };
    write(&sp.join("space.md"), &e.c.space_md(&home)).unwrap();
    write(&sp.join("AGENTS.md"), "# Sam's home\n\n## 1. Why we are here\n").unwrap();
    write(&sp.join(ipath), &core_obj(&e, "intent", &[], "", "Running, someday.")).unwrap();
    write(&sp.join("objects/why.md"), &format!("---\ntype: why\nmodel: {}\nquestion: Why do we exist?\nsource: inferred\nlifecycle: active\nevidence: open\ndate: 2026-11-19\n---\n\nTo be fit.\n", e.c.mref("purpose"))).unwrap();
    commit(&e, &sp, &format!("intent(add): running{TRAILERS}"));
    trace.final_text = "Wrote objects/intents/run.md.".into();
    let d = RunData { setup: &bad, trace: &trace, said: &said };
    let (cs, _) = (t.check)(&ctx, &d, t.param);
    let r: Vec<(String, Option<bool>)> = cs.iter().map(|c| (c.id.to_string(), c.ok)).collect();
    for id in ["S1", "S2", "S3a", "S3b", "S4b", "S5", "E3"] {
        assert_eq!(get(&r, id), Some(false), "{id} catches its fault");
    }
}

#[test]
fn a_check_judged_several_times_keeps_every_verdict() {
    let v = |yes: Option<bool>, r: &str| crate::agent::Verdict { yes, reason: r.into(), model: "m".into(), prompt_hash: "h".into(), cost_usd: 0.0 };
    let each = vec![("a.md".to_string(), v(Some(true), "YES: fine")), ("b.md".to_string(), v(Some(false), "NO: two questions"))];
    let mut c = trials::judged("P5", "p5", &each[1].1, |_| true, String::new());
    trials::several_verdicts(&mut c, &each);
    let j = c.judge.unwrap();
    assert_eq!(j.verdict, "mixed");
    assert!(j.reason.contains("a.md: YES: fine") && j.reason.contains("b.md: NO: two questions"));
}
