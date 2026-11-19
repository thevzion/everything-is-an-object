//! A generic persona trial: one trial per scenario of each `tests/personas/<slug>.md`, read when
//! the runner starts, so a new persona never edits code.
//!
//! What the reader takes from a persona file (to align with the files once they are committed):
//! - its header: `persona:` (else the file's name), and `area:`, `wave:`, `held-out:`, which the
//!   matrix reads from the file itself;
//! - each `## Scenario <name>` (or `## Scenario: <name>`) section is one trial, id
//!   `<slug>-<name as a slug>`; its first blockquote is what the person says; its fixture is an
//!   empty folder when the section says "empty folder", and the core space otherwise.
//!
//! The checks of a scenario are E1 to E3 of trial 40, which every agent trial of 0.4 carries, and
//! the scenario's own criteria, implemented once the coordinator commits them; until then a
//! check marked "criteria" has no answer, so a run of it is an error, never a pass.

use super::*;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct Scenario {
    pub id: String,
    pub file: String,
    pub question: String,
    pub message: String,
    pub empty: bool,
}

/// Reads the scenarios of one persona file.
pub fn scenarios_of(file: &str, text: &str) -> Vec<Scenario> {
    let (h, body) = parse_header(text).unwrap_or_default();
    let stem = file.rsplit('/').next().unwrap_or(file).trim_end_matches(".md").to_string();
    let slug = Some(first(&h, "persona")).filter(|s| !s.is_empty()).unwrap_or(stem);
    let body = if body.is_empty() { text.to_string() } else { body };
    let mut out = Vec::new();
    let mut cur: Option<(String, Vec<String>)> = None;
    let flush = |cur: &mut Option<(String, Vec<String>)>, out: &mut Vec<Scenario>| {
        if let Some((name, lines)) = cur.take() {
            let section = lines.join("\n");
            let message: Vec<String> = lines.iter().map(|l| l.trim_start()).skip_while(|l| !l.starts_with('>')).take_while(|l| l.starts_with('>')).map(|l| l.trim_start_matches('>').trim().to_string()).collect();
            if message.is_empty() {
                return;
            }
            let name_slug: String = words(&name).join("-");
            out.push(Scenario {
                id: format!("{slug}-{name_slug}"),
                file: file.to_string(),
                question: format!("Persona {slug}: {}", name.trim()),
                message: message.join(" "),
                empty: section.to_lowercase().contains("empty folder"),
            });
        }
    };
    for line in body.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            flush(&mut cur, &mut out);
            if let Some(name) = rest.trim().strip_prefix("Scenario") {
                cur = Some((name.trim_start_matches(':').trim().to_string(), Vec::new()));
            }
            continue;
        }
        if let Some((_, lines)) = cur.as_mut() {
            lines.push(line.to_string());
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn repo() -> Option<PathBuf> {
    let mut d = std::env::current_dir().ok()?;
    loop {
        if d.join("convention/doctrine.md").exists() {
            return Some(d);
        }
        if !d.pop() {
            return None;
        }
    }
}

fn scenarios() -> &'static Vec<Scenario> {
    static S: OnceLock<Vec<Scenario>> = OnceLock::new();
    S.get_or_init(|| {
        let Some(r) = repo() else { return Vec::new() };
        walk(&r, &r.join("tests/personas")).into_iter().filter(|f| f.ends_with(".md") && !f.ends_with("README.md")).flat_map(|f| scenarios_of(&f, &read(&r.join(&f)))).collect()
    })
}

pub fn trials() -> Vec<Trial> {
    scenarios()
        .iter()
        .enumerate()
        .map(|(i, s)| Trial {
            id: Box::leak(s.id.clone().into_boxed_str()),
            file: Box::leak(s.file.clone().into_boxed_str()),
            question: Box::leak(s.question.clone().into_boxed_str()),
            param: i,
            build: build_persona,
            prompt: prompt_persona,
            check: check_persona,
        })
        .collect()
}

fn build_persona(ctx: &Ctx, root: &Path, i: usize) -> Res<Setup> {
    match scenarios().get(i) {
        Some(s) if s.empty => build_empty(ctx, root, 0),
        Some(_) => build_core(ctx, root, 0),
        None => Err(format!("no persona scenario {i}")),
    }
}

fn prompt_persona(_: &Ctx, i: usize) -> (String, String) {
    plain(scenarios().get(i).map(|s| s.message.as_str()).unwrap_or(""))
}

fn check_persona(ctx: &Ctx, d: &RunData, _: usize) -> (Vec<Check>, Measures) {
    let mut out = reply_checks(ctx, d);
    out.push(Check { id: "criteria", label: "the scenario's own criteria", ok: None, detail: "not implemented yet: they are implemented once the persona file is committed".into(), judged: false, kind: None, judge: None });
    (out, common_measures(d.trace))
}
