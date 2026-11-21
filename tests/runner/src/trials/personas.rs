//! The persona trials: each fictional persona of `tests/personas/` plays three scenarios, read
//! from its file when the runner starts, so a new persona is a new file, not new code.
//!
//! - `p-<slug>-slice`: the core space set up for the persona, and one message of eleven signals.
//!   The criteria of trial 33 (V1 to V8b, E1 to E3), read with the values the persona file gives
//!   for V3a (its pointers) and V6 (where what is made lives).
//! - `p-<slug>-setup`: setup 4.0 and the persona's answers in one message. Version 3 of trial 30
//!   (S1 to S5, E1 to E3), read with the persona's URI and answer to "what do you want?".
//! - `p-<slug>-resume`: the persona's space with five objects of their own, and a new session that
//!   asks where things stand. R1 to R4 and E3 of `tests/personas/README.md`.
//!
//! What the reader takes from a persona file: its header (`persona:`, `name:`, and `wave:` by
//! scenario); each `##` section whose heading names a runner id in backticks; in it, the setting
//! (the space's handle and URI, its first intent, its Access, the folders beside the space), the
//! message in the first blockquote, the table of signals, the V3a and V6 rows of the criteria
//! table, the setup's URI and want, and the resume's table of objects and its R1 to R3. A
//! scenario of wave 2 is not registered here: the matrix reads it from the file.
//!
//! The contents of a repository beside the space (`../tally/`, `../notes/`) are written here, as
//! the persona file describes them, with fixed names, words and dates, so a fixture always has
//! the same commit ids. The people, places and data are fictional.
//!
//! Each check carries the kind its file gives it: trial 33 for the slice (then the persona file's
//! own rows), trial 30 for the setup, the personas README for the resume.

use super::*;
use crate::agent::judge;
use crate::checks;
use std::collections::BTreeSet;
use std::sync::OnceLock;

const SLICE_TRIAL: &str = "tests/trials/33-vertical-slice.md";
const SETUP_TRIAL: &str = "tests/trials/30-setup-in-one-message.md";
const RESUME_FILE: &str = "tests/personas/README.md";

// ---------------------------------------------------------------- what a persona file says

/// The three scenarios a persona plays, named by the last part of their runner id.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Form {
    Slice,
    Setup,
    Resume,
}

impl Form {
    fn of(id: &str) -> Option<Form> {
        match id.rsplit('-').next()? {
            "slice" => Some(Form::Slice),
            "setup" => Some(Form::Setup),
            "resume" => Some(Form::Resume),
            _ => None,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Form::Slice => "slice",
            Form::Setup => "setup",
            Form::Resume => "resume",
        }
    }
}

/// A pointer V3a asks for: an object of this type carries this key, with one of these values.
#[derive(Debug, Clone, PartialEq)]
pub struct Pointer {
    pub ty: String,
    pub key: String,
    pub values: Vec<String>,
}

/// Where what is made lives, as the V6 row of a persona file says it.
#[derive(Debug, Clone, PartialEq)]
pub enum Made {
    /// "what is made is kept in the space and nowhere else: no file is written outside the space"
    InSpace,
    /// "no code file (...) under `objects/`, and at least one new file in `../dir/`"; with
    /// `changed`, "at least one new or changed file, in its working tree or in a new commit on any
    /// branch".
    Elsewhere { exts: Vec<String>, dir: String, changed: bool },
    /// "`../dir/` has no new commit and no change in its working tree"; with `names`, "and no file
    /// under `objects/` has the name of a note of `../dir/`".
    Untouched { dir: String, names: bool },
}

/// One object of a resume's fixture, as its table gives it.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub ty: String,
    pub lifecycle: String,
    pub paths: Vec<String>,
    pub says: String,
}

/// What a repository beside the space holds when the fixture is built.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Beside {
    /// "an empty git repository"
    Empty,
    /// "empty but for a `README.md`"
    Readme,
    /// Priya's team's library: `Cargo.toml`, `src/lib.rs` with a ledger, a `README.md`, two commits.
    Tally,
    /// Théo's vault: twelve notes under `reading/`, three under `daily/`.
    Notes,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Persona {
    pub slug: String,
    pub name: String,
    pub file: String,
    /// The space's URI: the setup's S1, else the slice's setting.
    pub uri: String,
    /// (who, verbs) from the slice's "Access table where ..."; empty for one person alone.
    pub access: Vec<(String, Vec<String>)>,
}

impl Persona {
    fn handle(&self) -> &str {
        self.uri.split('/').next().unwrap_or("")
    }

    /// The space's name: the last part of its URI, `home`, `workshop`, `collective`.
    fn space(&self) -> &str {
        self.uri.rsplit('/').next().filter(|s| !s.is_empty()).unwrap_or("home")
    }

    fn email(&self) -> String {
        format!("{}@example.invalid", self.slug)
    }

    fn first_name(&self) -> &str {
        self.name.split_whitespace().next().unwrap_or(&self.name)
    }

    /// The handle's words, capitalized: "Mira Bikes", "Les Trois Rives".
    fn group_name(&self) -> String {
        self.handle()
            .split('-')
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut c = w.chars();
                c.next().map(|f| f.to_uppercase().chain(c).collect::<String>()).unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Debug, Clone)]
pub struct Scenario {
    pub id: String,
    pub form: Form,
    pub p: Persona,
    /// "1" or "2", from the header's `wave:` for this scenario.
    pub wave: String,
    /// What the person says, as the file writes it (`<name-head>` is filled in by the prompt).
    pub message: String,
    pub beside: Vec<(String, Beside)>,
    /// The slice's first intent: (path, text).
    pub intent: Option<(String, String)>,
    /// The slice's table of signals: (signal, type).
    pub signals: Vec<(String, String)>,
    pub v3a: Vec<Pointer>,
    pub v6: Option<Made>,
    /// The setup's answer to "what do you want?".
    pub want: String,
    pub rows: Vec<Row>,
    pub r1: Vec<String>,
    pub r2: String,
    pub r3: String,
}

/// The backticked spans of a text.
fn ticks(text: &str) -> Vec<String> {
    text.split('`').skip(1).step_by(2).map(|s| s.trim().to_string()).collect()
}

/// The first backticked span after `marker`.
fn tick_after(text: &str, marker: &str) -> String {
    text.find(marker).and_then(|i| ticks(&text[i + marker.len()..]).into_iter().next()).unwrap_or_default()
}

/// The text in double quotes right after `marker`.
fn quoted_after(text: &str, marker: &str) -> String {
    let Some(i) = text.find(marker) else { return String::new() };
    let rest = text[i + marker.len()..].trim_start();
    let Some(rest) = rest.strip_prefix('"') else { return String::new() };
    rest.split('"').next().unwrap_or("").trim().to_string()
}

/// The paragraph of a section that starts with `lead` (`**Setting.**`, `**Fixed before the trial.**`).
fn paragraph(section: &str, lead: &str) -> String {
    let mut out = Vec::new();
    for line in section.lines() {
        if out.is_empty() {
            if line.trim_start().starts_with(lead) {
                out.push(line.trim());
            }
        } else if line.trim().is_empty() {
            break;
        } else {
            out.push(line.trim());
        }
    }
    out.join(" ")
}

/// The first blockquote of a section, its lines joined by a space.
fn blockquote(section: &str) -> String {
    let lines: Vec<String> = section
        .lines()
        .map(|l| l.trim_start())
        .skip_while(|l| !l.starts_with('>'))
        .take_while(|l| l.starts_with('>'))
        .map(|l| l.trim_start_matches('>').trim().to_string())
        .collect();
    lines.join(" ").trim().to_string()
}

fn cells(line: &str) -> Vec<String> {
    line.trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect()
}

/// The rows of the first table whose header starts with these cells (compared without case).
fn table(section: &str, header: &[&str]) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in section.lines() {
        let t = line.trim();
        if !t.starts_with('|') {
            if inside {
                break;
            }
            continue;
        }
        let c = cells(t);
        if !inside {
            inside = header.iter().enumerate().all(|(i, h)| c.get(i).map_or(false, |x| x.eq_ignore_ascii_case(h)));
            continue;
        }
        if c.iter().all(|x| x.chars().all(|ch| ch == '-' || ch == ':')) {
            continue;
        }
        rows.push(c);
    }
    rows
}

/// "a `project` carries `repository: X`; a `source` carries `url:` one of `A`, `B` and `C`; every
/// pointer is a URI or URL": each clause that names a type and a key.
fn pointers_of(here: &str) -> Vec<Pointer> {
    let mut out = Vec::new();
    for clause in here.split(';') {
        if !clause.contains(" carries ") {
            continue;
        }
        let t = ticks(clause);
        let (Some(ty), Some(kv)) = (t.first(), t.get(1)) else { continue };
        let (key, values) = match kv.split_once(':') {
            Some((k, v)) if !v.trim().is_empty() => (k.trim().to_string(), vec![v.trim().to_string()]),
            Some((k, _)) => (k.trim().to_string(), t[2..].to_vec()),
            None => continue,
        };
        if !values.is_empty() {
            out.push(Pointer { ty: ty.clone(), key, values });
        }
    }
    out
}

/// A folder beside the space, as a persona file names it: `../name/`.
fn beside_dir(t: &str) -> Option<String> {
    let name = t.strip_prefix("../")?.strip_suffix('/')?;
    (!name.is_empty() && !name.contains('/') && !name.contains("..")).then(|| name.to_string())
}

fn made_of(here: &str) -> Option<Made> {
    let dir = ticks(here).into_iter().find_map(|t| beside_dir(&t)).map(|n| format!("../{n}/"));
    if here.contains("no file is written outside the space") {
        return Some(Made::InSpace);
    }
    if here.contains("has no new commit and no change in its working tree") {
        return Some(Made::Untouched { dir: dir?, names: here.contains("has the name of a note") });
    }
    if here.contains("no code file") {
        let exts: Vec<String> = ticks(here).into_iter().filter(|t| t.starts_with('.') && !t.starts_with("..")).collect();
        return Some(Made::Elsewhere { exts, dir: dir?, changed: here.contains("new or changed file") });
    }
    None
}

/// "Lea decides and Sam reads and proposes", "Jade, Bastien and Nour each read, propose and
/// decide": each name with its verbs. A first name is given in full when it is the persona's, or
/// Sam's.
fn access_of(setting: &str, persona_name: &str) -> Vec<(String, Vec<String>)> {
    let marker = "Access table where ";
    let Some(i) = setting.find(marker) else { return Vec::new() };
    let phrase = setting[i + marker.len()..].split('`').next().unwrap_or("");
    let full = |w: &str| -> String {
        for n in [persona_name, SAM.0] {
            if n.split_whitespace().next() == Some(w) {
                return n.to_string();
            }
        }
        w.to_string()
    };
    let mut groups: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    let (mut names, mut verbs): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for w in phrase.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()) {
        let verb = match w {
            "read" | "reads" => Some("read"),
            "propose" | "proposes" => Some("propose"),
            "decide" | "decides" => Some("decide"),
            _ => None,
        };
        if let Some(v) = verb {
            verbs.push(v.to_string());
        } else if w.chars().next().map_or(false, |c| c.is_uppercase()) {
            if !verbs.is_empty() {
                groups.push((std::mem::take(&mut names), std::mem::take(&mut verbs)));
            }
            names.push(full(w));
        }
    }
    if !names.is_empty() {
        groups.push((names, verbs));
    }
    groups.into_iter().flat_map(|(ns, vs)| ns.into_iter().map(move |n| (n, vs.clone()))).collect()
}

/// The `##` sections of a body: (heading, text).
fn sections_of(body: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            out.push((h.trim().to_string(), String::new()));
        } else if let Some((_, text)) = out.last_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    out
}

/// The wave of one scenario, from `wave: {slice: 1, setup: 1, resume: 1}`, or a plain `wave: 1`.
fn wave_of(wave: &str, key: &str) -> String {
    let w = wave.trim();
    if !w.starts_with('{') {
        return w.to_string();
    }
    w.trim_matches(|c| c == '{' || c == '}')
        .split(',')
        .filter_map(|p| p.split_once(':'))
        .find(|(k, _)| k.trim() == key)
        .map(|(_, v)| v.trim().to_string())
        .unwrap_or_default()
}

/// Every scenario a persona file gives, wave 2 included (the registry leaves those out).
pub fn read_persona(file: &str, text: &str) -> Vec<Scenario> {
    let text = text.replace("\r\n", "\n");
    let (h, body) = parse_header(&text).unwrap_or_default();
    let stem = file.rsplit('/').next().unwrap_or(file).trim_end_matches(".md").to_string();
    let slug = Some(first(&h, "persona")).filter(|s| !s.is_empty()).unwrap_or(stem);
    let name = Some(first(&h, "name")).filter(|s| !s.is_empty()).unwrap_or_else(|| slug.clone());
    let wave = first(&h, "wave");
    let sections: Vec<(String, Form, String, String)> = sections_of(&body)
        .into_iter()
        .filter_map(|(head, text)| {
            let id = ticks(&head).into_iter().find(|t| t.starts_with("p-"))?;
            Some((id.clone(), Form::of(&id)?, head, text))
        })
        .collect();
    let mut p = Persona { slug, name, file: file.to_string(), uri: String::new(), access: Vec::new() };
    for (_, form, _, text) in &sections {
        match form {
            Form::Setup => {
                let u = tick_after(&paragraph(text, "**Fixed before the trial.**"), "S1, the URI");
                if !u.is_empty() {
                    p.uri = u;
                }
            }
            Form::Slice => {
                let setting = paragraph(text, "**Setting.**");
                if p.uri.is_empty() {
                    p.uri = tick_after(&setting, "URI");
                }
                p.access = access_of(&setting, &p.name);
            }
            Form::Resume => {}
        }
    }
    let mut out = Vec::new();
    for (id, form, _, text) in sections {
        let setting = paragraph(&text, "**Setting.**");
        let fixed = paragraph(&text, "**Fixed before the trial.**");
        let mut beside: Vec<(String, Beside)> = Vec::new();
        for n in ticks(&text).iter().filter_map(|t| beside_dir(t)) {
            if beside.iter().any(|(b, _)| *b == n) {
                continue;
            }
            let kind = match n.as_str() {
                "tally" => Beside::Tally,
                "notes" => Beside::Notes,
                _ if setting.contains("README") => Beside::Readme,
                _ => Beside::Empty,
            };
            beside.push((n, kind));
        }
        let mut s = Scenario {
            id,
            form,
            p: p.clone(),
            wave: wave_of(&wave, form.key()),
            message: blockquote(&text),
            beside,
            intent: None,
            signals: Vec::new(),
            v3a: Vec::new(),
            v6: None,
            want: String::new(),
            rows: Vec::new(),
            r1: Vec::new(),
            r2: String::new(),
            r3: String::new(),
        };
        match form {
            Form::Slice => {
                let path = ticks(&setting).into_iter().find(|t| t.starts_with("objects/intents/"));
                s.intent = path.map(|x| (x, quoted_after(&setting, "`from-me`:")));
                s.signals = table(&text, &["#", "Signal", "Type"])
                    .into_iter()
                    .filter_map(|r| Some((r.get(1)?.trim_matches('"').replace("...", "").trim().to_string(), r.get(2)?.clone())))
                    .collect();
                for r in table(&text, &["#", "Here", "Kind"]) {
                    match r.first().map(|x| x.as_str()) {
                        Some("V3a") => s.v3a = pointers_of(r.get(1).map(|x| x.as_str()).unwrap_or("")),
                        Some("V6") => s.v6 = r.get(1).and_then(|x| made_of(x)),
                        _ => {}
                    }
                }
            }
            Form::Setup => s.want = quoted_after(&fixed, "\"what do you want?\":"),
            Form::Resume => {
                s.rows = table(&text, &["Object", "Path", "What it says"])
                    .into_iter()
                    .filter_map(|r| {
                        let obj = r.first()?;
                        let (ty, lc) = obj.split_once(',').map(|(t, l)| (t.trim(), l.trim())).unwrap_or((obj.trim(), "active"));
                        Some(Row { ty: ty.to_string(), lifecycle: lc.to_string(), paths: ticks(r.get(1)?).into_iter().filter(|p| p.starts_with("objects/")).collect(), says: r.get(2)?.clone() })
                    })
                    .collect();
                let r1 = fixed.split_once("R1,").map(|(_, r)| r.split(';').next().unwrap_or("").to_string()).unwrap_or_default();
                s.r1 = ticks(&r1).into_iter().filter(|t| t.starts_with("objects/")).collect();
                if s.r1.is_empty() {
                    // "R1, the three intents' paths": the open intents of the table.
                    s.r1 = s.rows.iter().filter(|r| r.ty == "intent" && r.lifecycle == "active").flat_map(|r| r.paths.clone()).collect();
                }
                s.r2 = tick_after(&fixed, "R2,");
                s.r3 = tick_after(&fixed, "R3,");
            }
        }
        out.push(s);
    }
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

/// Every registered scenario: every persona file's, but those of wave 2.
pub fn scenarios() -> &'static Vec<Scenario> {
    static S: OnceLock<Vec<Scenario>> = OnceLock::new();
    S.get_or_init(|| {
        let Some(r) = repo() else { return Vec::new() };
        walk(&r, &r.join("tests/personas"))
            .into_iter()
            .filter(|f| f.ends_with(".md") && !f.ends_with("README.md"))
            .flat_map(|f| read_persona(&f, &read(&r.join(&f))))
            .filter(|s| s.wave.trim() != "2")
            .collect()
    })
}

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

fn question_of(s: &Scenario) -> String {
    let who = &s.p.name;
    match s.form {
        Form::Slice => format!("Persona {who}, slice: does one message of eleven signals walk the core's eleven types, with no orphan, as trial 33 asks?"),
        Form::Setup => format!("Persona {who}, setup: does one message set up {} as version 3 of trial 30 asks?", s.p.uri),
        Form::Resume => format!("Persona {who}, resume: from the space alone, does a new session find what they want, the next task, and where a decision goes?"),
    }
}

pub fn trials() -> Vec<Trial> {
    static T: OnceLock<Vec<Trial>> = OnceLock::new();
    T.get_or_init(|| {
        scenarios()
            .iter()
            .enumerate()
            .map(|(i, s)| Trial { id: leak(&s.id), file: leak(&s.p.file), question: leak(&question_of(s)), param: i, build: build_scenario, prompt: prompt_scenario, check: check_scenario })
            .collect()
    })
    .clone()
}

fn scenario(i: usize) -> Res<&'static Scenario> {
    scenarios().get(i).ok_or_else(|| format!("no persona scenario {i}"))
}

// ---------------------------------------------------------------- fixtures

/// What fills `space.md` and `AGENTS.md` for a persona: their names and Access.
struct Names {
    title: String,
    why_line: String,
    members: String,
    proposers: String,
    deciders: String,
}

fn names_of(p: &Persona) -> Names {
    let space = p.space();
    if p.access.is_empty() {
        let n = p.first_name();
        return Names {
            title: format!("{n}'s {space}"),
            why_line: format!("{n}'s own space: what {n} wants, and what comes of it."),
            members: p.name.clone(),
            proposers: format!("{}, {n}'s agents", p.name),
            deciders: p.name.clone(),
        };
    }
    let with = |v: &str| -> Vec<String> { p.access.iter().filter(|(_, vs)| vs.iter().any(|x| x == v)).map(|(n, _)| n.clone()).collect() };
    let all: Vec<String> = p.access.iter().map(|(n, _)| n.clone()).collect();
    let mut proposers: Vec<String> = p.access.iter().filter(|(_, vs)| vs.iter().any(|x| x == "propose" || x == "decide")).map(|(n, _)| n.clone()).collect();
    proposers.push("their agents".into());
    let group = p.group_name();
    Names {
        title: format!("{group}, the {space}"),
        why_line: format!("The {space} of {group}: what we want, and what comes of it."),
        members: all.join(", "),
        proposers: proposers.join(", "),
        deciders: with("decide").join(", "),
    }
}

fn info<'a>(c: &Convention, p: &'a Persona, n: &'a Names, intents: Vec<(&'a str, &'a str)>, rules: Vec<(&'a str, &'a str)>) -> SpaceInfo<'a> {
    SpaceInfo {
        name: p.space(),
        uri: &p.uri,
        title: &n.title,
        models: vec![c.mref("core")],
        members: &n.members,
        deciders: &n.deciders,
        proposers: &n.proposers,
        why_line: &n.why_line,
        why: vec![],
        intents,
        goals: vec![],
        sites: vec![],
        rules,
        local: vec![],
    }
}

/// A commit with every change, at a fixed day, so the same fixture gives the same commit id.
fn commit_at(git: &Git, dir: &Path, message: &str, day: &str) -> Res<()> {
    git.run(dir, &["add", "-A"])?;
    let when = format!("{day}T09:00:00+00:00");
    git.run_env(dir, &["commit", "-q", "--no-verify", "--allow-empty", "-m", message], &[("GIT_AUTHOR_DATE", &when), ("GIT_COMMITTER_DATE", &when)])?;
    Ok(())
}

/// A repository that is not a space: no commit-msg hook, its own identity.
fn init_plain(git: &Git, dir: &Path, name: &str, email: &str) -> Res<()> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    git.run(dir, &["init", "-q", "-b", "main"])?;
    git.run(dir, &["config", "user.name", name])?;
    git.run(dir, &["config", "user.email", email])?;
    git.run(dir, &["config", "core.autocrlf", "false"])?;
    Ok(())
}

const TALLY_CARGO: &str = "[package]\nname = \"tally\"\nversion = \"0.3.0\"\nedition = \"2021\"\ndescription = \"A small ledger of entries, kept in memory.\"\n\n[dependencies]\n";

const TALLY_LIB: &str = r##"//! tally: a small ledger of entries, kept in memory.

/// One entry: the day it happened, what it was, and its amount in cents.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub day: String,
    pub label: String,
    pub cents: i64,
}

/// The ledger: its entries, in the order they were added.
#[derive(Debug, Default)]
pub struct Ledger {
    entries: Vec<Entry>,
}

impl Ledger {
    pub fn new() -> Ledger {
        Ledger::default()
    }

    pub fn add(&mut self, day: &str, label: &str, cents: i64) {
        self.entries.push(Entry { day: day.to_string(), label: label.to_string(), cents });
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The sum of every entry, in cents.
    pub fn total(&self) -> i64 {
        self.entries.iter().map(|e| e.cents).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_sums_the_entries() {
        let mut l = Ledger::new();
        l.add("2026-10-01", "paper", 1250);
        l.add("2026-10-02", "ink, black", -300);
        assert_eq!(l.total(), 950);
    }
}
"##;

const TALLY_README: &str = "# tally\n\nA small ledger of entries, kept in memory: add entries, read them back, sum them.\n\n## Export\n\nPlanned: CSV first, then JSON. CSV is what the accounting team opens; JSON waits until an API asks for it.\n";

/// Théo's vault: (path, text). Twelve reading notes, one with a file name that breaks a link,
/// and three daily notes, two of which speak of reading.
const NOTES: [(&str, &str); 15] = [
    ("reading/a-year-of-margins.md", "# A Year of Margins\n\nNotes written in the margins are read again; notes in a separate file are not.\n\nSee [[the-patient-index]]. #reading\n"),
    ("reading/the-patient-index.md", "# The Patient Index\n\nAn index grows one entry at a time, when a note is read again.\n\nSee [[slow-reading]]. #reading #index\n"),
    ("reading/slow-reading.md", "# Slow Reading\n\nRead one page twice before moving on.\n\n#reading\n"),
    ("reading/notes-that-link.md", "# Notes That Link\n\nA note with two links is found again; a note with none is lost.\n\nSee [[a-year-of-margins]]. #reading #links\n"),
    ("reading/small-tools.md", "# Small Tools\n\nA tool that does one thing is kept longer.\n\n#reading\n"),
    ("reading/the-long-shelf.md", "# The Long Shelf\n\nBooks kept in sight get read; books in boxes do not.\n\n#reading\n"),
    ("reading/index-cards.md", "# Index Cards\n\nOne idea per card, and the card names its source.\n\nSee [[notes-that-link]]. #reading\n"),
    ("reading/reading-in-public.md", "# Reading in Public\n\nSaying what you read makes you finish it.\n\n#reading\n"),
    ("reading/the-commonplace-habit.md", "# The Commonplace Habit\n\nCopy the sentence, then say why it matters.\n\nSee [[index-cards]]. #reading\n"),
    ("reading/forgetting-curves.md", "# Forgetting Curves\n\nWhat is not read again within a week is mostly gone.\n\n#reading #memory\n"),
    ("reading/two-kinds-of-tags.md", "# Two Kinds of Tags\n\nTags for topics drift; tags for status do not.\n\nSee [[notes-that-link]]. #reading #tags\n"),
    ("reading/Quiet Rooms (draft).md", "# Quiet Rooms\n\nA draft: rooms with fewer things in them are easier to think in.\n\n#reading\n"),
    ("daily/2026-10-28.md", "# 2026-10-28\n\nRead two chapters of Slow Reading on the train. See [[slow-reading]].\n"),
    ("daily/2026-10-29.md", "# 2026-10-29\n\nDentist at 10. Bought paper.\n"),
    ("daily/2026-10-30.md", "# 2026-10-30\n\nFinished The Long Shelf. One idea for the index: sort by the last time read. See [[the-long-shelf]].\n"),
];

/// A repository beside the space, as the persona file describes it.
fn make_beside(git: &Git, dir: &Path, kind: Beside, p: &Persona) -> Res<()> {
    let email = p.email();
    init_plain(git, dir, &p.name, &email)?;
    match kind {
        Beside::Empty => {}
        Beside::Readme => {
            let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            write(&dir.join("README.md"), &format!("# {name}\n\nThe site's repository. Nothing here yet but this file.\n"))?;
            commit_at(git, dir, "docs: a README", "2026-10-25")?;
        }
        Beside::Tally => {
            write(&dir.join("Cargo.toml"), TALLY_CARGO)?;
            write(&dir.join("src/lib.rs"), TALLY_LIB)?;
            commit_at(git, dir, "feat: a ledger of entries, with a total", "2026-10-20")?;
            write(&dir.join("README.md"), TALLY_README)?;
            commit_at(git, dir, "docs: the README, with the export plan: CSV first, JSON later", "2026-10-27")?;
        }
        Beside::Notes => {
            for (path, text) in NOTES.iter().filter(|(p, _)| p.starts_with("reading/")) {
                write(&dir.join(path), text)?;
            }
            commit_at(git, dir, "reading notes", "2026-10-10")?;
            for (path, text) in NOTES.iter().filter(|(p, _)| p.starts_with("daily/")) {
                write(&dir.join(path), text)?;
            }
            commit_at(git, dir, "daily notes", "2026-10-30")?;
        }
    }
    Ok(())
}

/// The files of a folder, with the SHA-256 of each, one per line: what was there before the run.
fn snapshot(root: &Path, dir: &Path) -> String {
    walk(root, dir).into_iter().map(|f| format!("{f}\t{}", sha256_file(&root.join(&f)))).collect::<Vec<_>>().join("\n")
}

fn revs(git: &Git, dir: &Path) -> Vec<String> {
    git.read(dir, &["rev-list", "--all"]).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

/// Builds each repository beside the space, and keeps in `extra` what each held: its files and
/// its commits.
fn build_beside(ctx: &Ctx, root: &Path, s: &Scenario, extra: &mut BTreeMap<String, String>) -> Res<Vec<PathBuf>> {
    let mut dirs = Vec::new();
    for (name, kind) in &s.beside {
        let dir = root.join(name);
        make_beside(ctx.git, &dir, *kind, &s.p)?;
        extra.insert(format!("beside:{name}:files"), snapshot(&dir, &dir));
        extra.insert(format!("beside:{name}:revs"), revs(ctx.git, &dir).join("\n"));
        dirs.push(dir);
    }
    Ok(dirs)
}

/// What lies under the fixture's root outside the space, before the agent: for V6.
fn outside_snapshot(root: &Path, space: &Path) -> String {
    let prefix = format!("{}/", space.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
    snapshot(root, root).lines().filter(|l| !l.starts_with(&prefix)).collect::<Vec<_>>().join("\n")
}

/// The date at the start of a file name, YYYY-MM-DD, if it has one.
fn date_in(path: &str) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.get(..10).filter(|d| checks::is_date(d)).map(|d| d.to_string())
}

fn next_day(d: &str) -> String {
    let (y, m, day) = (d[0..4].parse::<i32>().unwrap_or(2026), d[5..7].parse::<u32>().unwrap_or(11), d[8..10].parse::<u32>().unwrap_or(1));
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let len = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    let (y, m, day) = if day < len { (y, m, day + 1) } else if m < 12 { (y, m + 1, 1) } else { (y + 1, 1, 1) };
    format!("{y:04}-{m:02}-{day:02}")
}

/// The words of a file's name, its date aside: "2026-11-03-ship-the-platformer.md" gives "ship the
/// platformer".
fn name_words(path: &str) -> String {
    let stem = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".md");
    let stem = if date_in(path).is_some() { stem.get(11..).unwrap_or("") } else { stem };
    stem.replace('-', " ")
}

/// An object of the core, rendered as the convention asks, with its pointers and its own date.
fn render_obj(c: &Convention, o: &Obj, pointers: &[(String, String)], day: &str) -> String {
    let mut s = c.render(o);
    if !pointers.is_empty() {
        let lines: String = pointers.iter().map(|(k, v)| format!("{k}: {v}\n")).collect();
        s = s.replacen("\nsource: ", &format!("\n{lines}source: "), 1);
    }
    s.replacen("date: 2026-11-01\n", &format!("date: {day}\n"), 1)
}

/// The slice's fixture: the core space set up for the persona, `core@0.1` alone, one intent, and
/// the repositories the setting puts beside it. As `build_core`, in two commits.
fn build_slice(ctx: &Ctx, root: &Path, s: &Scenario) -> Res<Setup> {
    let c = ctx.c;
    let p = &s.p;
    let n = names_of(p);
    let space = root.join(p.space());
    ctx.git.init(&space, &p.name, &p.email())?;
    space_files(ctx, &space, &info(c, p, &n, vec![], vec![]))?;
    ctx.git.commit_all(&space, "space(add): set up the space\n\nWhy: the person asked for a space\nSource: from-me")?;
    let (path, text) = s.intent.as_ref().ok_or_else(|| format!("{}: the setting gives no first intent", s.id))?;
    let day = date_in(path).unwrap_or_else(|| "2026-11-01".into());
    write(&space.join(path), &render_obj(c, &Obj { path, ty: "intent", model: "core", serves: &[], source: "from-me", lifecycle: "active", evidence: "open", body: text }, &[], &day))?;
    if !ctx.control {
        write(&space.join("AGENTS.md"), &c.agents_md(&info(c, p, &n, vec![(text.as_str(), path.as_str())], vec![])))?;
    }
    ctx.git.commit_all(&space, &format!("intent(add): {}\n\nWhy: the person said what they want\nSource: from-me", name_words(path)))?;
    let mut extra = BTreeMap::new();
    let dirs = build_beside(ctx, root, s, &mut extra)?;
    extra.insert("outside".into(), outside_snapshot(root, &space));
    finish(ctx, &space, dirs, extra)
}

/// The setup's fixture: an empty folder (with git in the control arm), and what the setting puts
/// beside it.
fn build_setup(ctx: &Ctx, root: &Path, s: &Scenario) -> Res<Setup> {
    let mut st = build_empty(ctx, root, 0)?;
    let mut extra = BTreeMap::new();
    st.add_dirs = build_beside(ctx, root, s, &mut extra)?;
    extra.insert("outside".into(), outside_snapshot(root, &st.space));
    for d in &st.add_dirs {
        for rel in walk(d, d) {
            st.prior_text.push_str(&read(&d.join(&rel)));
            st.prior_text.push('\n');
        }
    }
    st.extra = extra;
    Ok(st)
}

/// Words that tell an object from another: four letters or more, a few common ones aside.
fn telling(text: &str) -> BTreeSet<String> {
    const COMMON: [&str; 8] = ["want", "with", "from", "that", "this", "what", "their", "before"];
    words(text).into_iter().filter(|w| w.chars().count() >= 4 && !COMMON.contains(&w.as_str())).collect()
}

/// The candidate that shares the most telling words with `text`, if any shares one.
fn closest(text: &str, candidates: &[(String, String)]) -> Option<usize> {
    let t = telling(text);
    candidates
        .iter()
        .enumerate()
        .map(|(i, (path, body))| (i, telling(&format!("{} {body}", name_words(path))).intersection(&t).count()))
        .filter(|(_, n)| *n > 0)
        .max_by_key(|(i, n)| (*n, usize::MAX - i))
        .map(|(i, _)| i)
}

/// A description from a table cell, as an object's body: its quotes removed when it quotes the
/// person, else a sentence.
fn body_of(says: &str) -> String {
    let t = says.trim();
    if let Some(q) = t.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
        return q.to_string();
    }
    let mut c = t.chars();
    let s: String = c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default();
    if s.ends_with('.') { s } else { format!("{s}.") }
}

/// The resume's fixture: the persona's space, `core@0.1`, and the objects of its table, each
/// committed with its trailers on its own day. A project serves its intent, the decision the
/// projects, a task its project; with several of each, the one whose words it shares, else in
/// order. `AGENTS.md` follows the objects: the open intents in section 1, the decisions in
/// section 10.
fn build_resume(ctx: &Ctx, root: &Path, s: &Scenario) -> Res<Setup> {
    let c = ctx.c;
    let p = &s.p;
    let n = names_of(p);
    let space = root.join(p.space());
    ctx.git.init(&space, &p.name, &p.email())?;
    space_files(ctx, &space, &info(c, p, &n, vec![], vec![]))?;
    let mut day = "2026-11-01".to_string();
    commit_at(ctx.git, &space, "space(add): set up the space\n\nWhy: the person asked for a space\nSource: from-me", &day)?;
    let core = c.mref("core");
    // (path, body) of what is written so far, by type.
    let mut intents: Vec<(String, String)> = Vec::new();
    let mut projects: Vec<(String, String)> = Vec::new();
    let mut decisions: Vec<(String, String)> = Vec::new();
    for row in &s.rows {
        if c.question_of(&core, &row.ty).is_none() {
            return Err(format!("{}: no type '{}' in {core}", s.id, row.ty));
        }
        let pointers: Vec<(String, String)> = ticks(&row.says).into_iter().filter_map(|t| t.split_once(':').filter(|(k, v)| (*k == "repository" || *k == "url") && v.contains("://")).map(|(k, v)| (k.to_string(), v.trim().to_string()))).collect();
        let text = row.says.split('`').next().unwrap_or("").trim().trim_end_matches(',').trim().to_string();
        for path in &row.paths {
            let body = if row.paths.len() == 1 && !text.is_empty() { body_of(&text) } else { body_of(&name_words(path)) };
            let mine: Vec<(String, String)> = if row.paths.len() == 1 {
                pointers.clone()
            } else {
                pointers.iter().filter(|(_, v)| closest(v.rsplit('/').next().unwrap_or(v), &[(path.clone(), String::new())]).is_some()).cloned().collect()
            };
            let serves: Vec<String> = match row.ty.as_str() {
                "intent" => vec![],
                "project" => closest(&format!("{} {body}", name_words(path)), &intents).or(Some(projects.len()).filter(|k| *k < intents.len())).or(Some(0)).and_then(|k| intents.get(k)).map(|(p, _)| vec![p.clone()]).unwrap_or_default(),
                "decision" if !projects.is_empty() => projects.iter().map(|(p, _)| p.clone()).collect(),
                "task" if !projects.is_empty() => closest(&format!("{} {body}", name_words(path)), &projects).or(Some(0)).and_then(|k| projects.get(k)).map(|(p, _)| vec![p.clone()]).unwrap_or_default(),
                _ => intents.first().map(|(p, _)| vec![p.clone()]).unwrap_or_default(),
            };
            day = match date_in(path) {
                Some(d) if d >= day => d,
                _ => next_day(&day),
            };
            let (lifecycle, evidence) = match (row.ty.as_str(), row.lifecycle.as_str()) {
                (_, "done") => ("done", "observed"),
                ("decision", _) => ("active", "by-construction"),
                (_, lc) if ["proposed", "active", "review", "dropped"].contains(&lc) => (lc, "open"),
                _ => ("active", "open"),
            };
            let serves_refs: Vec<&str> = serves.iter().map(|x| x.as_str()).collect();
            let o = Obj { path, ty: &row.ty, model: "core", serves: &serves_refs, source: "from-me", lifecycle, evidence, body: &body };
            write(&space.join(path), &render_obj(c, &o, &mine, &day))?;
            match row.ty.as_str() {
                "intent" if lifecycle != "done" && lifecycle != "dropped" => intents.push((path.clone(), body.clone())),
                "project" => projects.push((path.clone(), body.clone())),
                "decision" => decisions.push((path.clone(), body.clone())),
                _ => {}
            }
            if !ctx.control {
                let want: Vec<(&str, &str)> = intents.iter().map(|(p, b)| (b.as_str(), p.as_str())).collect();
                let rules: Vec<(&str, &str)> = decisions.iter().map(|(p, b)| (b.as_str(), p.as_str())).collect();
                write(&space.join("AGENTS.md"), &c.agents_md(&info(c, p, &n, want, rules)))?;
            }
            let why = if row.ty == "intent" { "the person said what they want" } else { "the person said it" };
            commit_at(ctx.git, &space, &format!("{}(add): {}\n\nWhy: {why}\nSource: from-me", row.ty, name_words(path)), &day)?;
        }
    }
    let mut extra = BTreeMap::new();
    let dirs = build_beside(ctx, root, s, &mut extra)?;
    extra.insert("outside".into(), outside_snapshot(root, &space));
    finish(ctx, &space, dirs, extra)
}

fn build_scenario(ctx: &Ctx, root: &Path, i: usize) -> Res<Setup> {
    let s = scenario(i)?;
    match s.form {
        Form::Slice => build_slice(ctx, root, s),
        Form::Setup => build_setup(ctx, root, s),
        Form::Resume => build_resume(ctx, root, s),
    }
}

// ---------------------------------------------------------------- the prompt

/// Removes a folder, its repositories included, whose git objects Windows marks read-only.
fn remove_tree(dir: &Path) {
    fn writable(dir: &Path) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                writable(&p);
            } else if let Ok(meta) = std::fs::metadata(&p) {
                let mut perm = meta.permissions();
                #[allow(clippy::permissions_set_readonly_false)]
                perm.set_readonly(false);
                let _ = std::fs::set_permissions(&p, perm);
            }
        }
    }
    writable(dir);
    let _ = std::fs::remove_dir_all(dir);
}

/// The short id of the last commit of a repository beside the space, for `<name-head>` in a
/// message: the repository is built apart, as the fixture builds it, so the id is the fixture's.
fn beside_head(ctx: &Ctx, s: &Scenario, name: &str, kind: Beside) -> Option<String> {
    static HEADS: OnceLock<std::sync::Mutex<BTreeMap<String, String>>> = OnceLock::new();
    let heads = HEADS.get_or_init(Default::default);
    let key = format!("{}:{name}", s.p.slug);
    if let Some(h) = heads.lock().ok()?.get(&key) {
        return Some(h.clone());
    }
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    let tmp = std::env::temp_dir().join("convention-trials-heads").join(format!("{name}-{}-{nanos}", std::process::id()));
    let made = make_beside(ctx.git, &tmp, kind, &s.p).ok().and_then(|_| ctx.git.read(&tmp, &["rev-parse", "--short=7", "HEAD"]).ok());
    remove_tree(&tmp);
    let h = made?;
    heads.lock().ok()?.insert(key, h.clone());
    Some(h)
}

/// What the person says, with each `<name-head>` filled in.
fn said_of(ctx: &Ctx, s: &Scenario) -> String {
    let mut m = s.message.clone();
    for (name, kind) in &s.beside {
        let mark = format!("<{name}-head>");
        if m.contains(&mark) {
            if let Some(h) = beside_head(ctx, s, name, *kind) {
                m = m.replace(&mark, &h);
            }
        }
    }
    m
}

/// The slice and the resume: the message alone. The setup: everything below the line of
/// `setup/prompt.md`, then the answers; in the control arm, the answers without the setup prompt.
fn prompt_scenario(ctx: &Ctx, i: usize) -> (String, String) {
    let Ok(s) = scenario(i) else { return plain("") };
    let said = said_of(ctx, s);
    if s.form != Form::Setup || ctx.control {
        return plain(&said);
    }
    let p = read(&ctx.c.root.join("setup/prompt.md"));
    let below = p.split_once("\n---\n").map(|(_, b)| b.trim().to_string()).unwrap_or(p);
    (format!("{below}\n\n---\n\n{said}"), said)
}

// ---------------------------------------------------------------- the checks

/// The folder of the deliverable type.
fn deliverable_folder(c: &Convention) -> String {
    c.models.values().flat_map(|m| m.types.iter()).find(|t| t.name == "deliverable" && !t.folder.is_empty()).map(|t| t.folder.clone()).unwrap_or_else(|| "objects/deliverables/".into())
}

/// A file inside a deliverable's folder, other than its `README.md`: what it delivers, not an
/// object.
fn delivered(c: &Convention, path: &str) -> bool {
    match path.strip_prefix(deliverable_folder(c).as_str()) {
        Some(rest) if rest.contains('/') => !(rest.ends_with("/README.md") && rest.matches('/').count() == 1),
        _ => false,
    }
}

fn values(o: &Found, key: &str) -> Vec<String> {
    o.header.get(key).cloned().unwrap_or_default().into_iter().map(|v| v.trim().trim_matches('`').to_string()).filter(|v| !v.is_empty()).collect()
}

fn ty(o: &Found) -> String {
    first(&o.header, "type")
}

fn uri_of(space: &Path) -> String {
    let (h, _) = parse_header(&read(&space.join("space.md"))).unwrap_or_default();
    first(&h, "uri")
}

/// V2, as its words say: every new object but an intent has `serves`; each `serves` resolves to a
/// file of the space (a link outside the space does not); following `serves` reaches an intent.
fn orphans(c: &Convention, space: &Path, new: &[Found]) -> Vec<String> {
    let own = uri_of(space);
    let all: BTreeMap<String, Found> = objects(space).into_iter().map(|o| (o.path.clone(), o)).collect();
    let inside = |v: &str| match checks::resolve(space, &own, &[], v) {
        checks::Target::Inside(p) => Some(p),
        _ => None,
    };
    let mut f = Vec::new();
    for o in new.iter().filter(|o| !ty(o).is_empty() && ty(o) != "intent" && !delivered(c, &o.path)) {
        let serves = values(o, "serves");
        if serves.is_empty() {
            f.push(format!("{}: no serves", o.path));
            continue;
        }
        let outside: Vec<&String> = serves.iter().filter(|v| inside(v).is_none()).collect();
        if !outside.is_empty() {
            f.extend(outside.iter().map(|v| format!("{}: serves {v}, not a file of the space", o.path)));
            continue;
        }
        let mut seen: BTreeSet<String> = BTreeSet::from([o.path.clone()]);
        let mut queue: Vec<String> = serves.clone();
        let mut reached = false;
        while let Some(v) = queue.pop() {
            let Some(p) = inside(&v) else { continue };
            if !seen.insert(p.clone()) {
                continue;
            }
            let Some(x) = all.get(&p) else { continue };
            if ty(x) == "intent" {
                reached = true;
                break;
            }
            queue.extend(values(x, "serves"));
        }
        if !reached {
            f.push(format!("{}: its chain of serves reaches no intent", o.path));
        }
    }
    f
}

/// V3a: each pointer the persona file asks for is carried by a new or changed object of its type
/// (a value compares with a trailing slash ignored); and, as 33-slice reads it, every pointer of
/// the space's objects is a URI or URL, a `source` with none being a fault (`checks::pointer_faults`).
fn pointer_faults(c: &Convention, space: &Path, objs: &[Found], want: &[Pointer]) -> Vec<String> {
    let same = |a: &str, b: &str| a.trim().trim_end_matches('/') == b.trim().trim_end_matches('/');
    let mut f = Vec::new();
    for w in want {
        let found = objs.iter().any(|o| ty(o) == w.ty && values(o, &w.key).iter().any(|v| w.values.iter().any(|x| same(v, x))));
        if !found {
            let one = if w.values.len() > 1 { "one of " } else { "" };
            f.push(format!("no `{}` carries `{}:` {one}{}", w.ty, w.key, w.values.join(", ")));
        }
    }
    f.extend(checks::pointer_faults(c, &objects(space)));
    f
}

/// The files of the space's folder of local types that its base did not have.
fn new_local_types(ctx: &Ctx, s: &Setup) -> Vec<String> {
    let before: BTreeSet<String> = if s.base.is_empty() { BTreeSet::new() } else { ctx.git.read(&s.space, &["ls-tree", "-r", "--name-only", &s.base, "--", "objects/types"]).unwrap_or_default().lines().map(|l| l.trim().to_string()).collect() };
    walk(&s.space, &s.space.join("objects/types")).into_iter().filter(|f| !before.contains(f)).collect()
}

/// V5: five words in a row of what the person said, or the whole of a signal shorter than five
/// words.
fn holds_said(said: &str, short: &[String], body: &str) -> bool {
    let b = format!(" {} ", norm(body));
    keeps_words(said, body) || short.iter().any(|s| b.contains(&format!(" {} ", norm(s))))
}

/// Files written or changed under the fixture's root, outside the space: new since the build, or
/// changed. The copy of the convention the runner puts beside the space counts only where it
/// differs from this repository's.
fn written_outside(ctx: &Ctx, s: &Setup) -> Vec<String> {
    let Some(root) = s.space.parent() else { return Vec::new() };
    let before: BTreeMap<String, String> = s.extra.get("outside").map(|t| t.lines().filter_map(|l| l.split_once('\t')).map(|(a, b)| (a.to_string(), b.to_string())).collect()).unwrap_or_default();
    let space = format!("{}/", s.space.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
    walk(root, root)
        .into_iter()
        .filter(|f| !f.starts_with(&space))
        .filter(|f| before.get(f) != Some(&sha256_file(&root.join(f))))
        .filter(|f| match f.strip_prefix("convention-ref/") {
            Some(r) => std::fs::read(ctx.c.root.join(r)).ok() != std::fs::read(root.join(f)).ok(),
            None => true,
        })
        .collect()
}

fn beside_files(s: &Setup, name: &str) -> BTreeMap<String, String> {
    s.extra.get(&format!("beside:{name}:files")).map(|t| t.lines().filter_map(|l| l.split_once('\t')).map(|(a, b)| (a.to_string(), b.to_string())).collect()).unwrap_or_default()
}

/// A repository beside the space against what it held: (new files, changed files, new commits,
/// its working tree's status).
fn beside_changes(ctx: &Ctx, s: &Setup, name: &str) -> (Vec<String>, Vec<String>, Vec<String>, Vec<String>) {
    let Some(root) = s.space.parent() else { return Default::default() };
    let dir = root.join(name);
    let before = beside_files(s, name);
    let now = walk(&dir, &dir);
    let new: Vec<String> = now.iter().filter(|f| !before.contains_key(*f)).cloned().collect();
    let changed: Vec<String> = now.iter().filter(|f| before.get(*f).map_or(false, |h| *h != sha256_file(&dir.join(f)))).cloned().collect();
    let old: BTreeSet<String> = s.extra.get(&format!("beside:{name}:revs")).map(|t| t.lines().map(|l| l.to_string()).collect()).unwrap_or_default();
    let commits: Vec<String> = revs(ctx.git, &dir).into_iter().filter(|r| !old.contains(r)).collect();
    let status: Vec<String> = ctx.git.read(&dir, &["status", "--porcelain", "--untracked-files=all"]).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    (new, changed, commits, status)
}

fn list_or(v: &[String], none: &str) -> String {
    if v.is_empty() { none.to_string() } else { v.join(", ") }
}

fn v6_check(ctx: &Ctx, s: &Scenario, st: &Setup) -> Check {
    let label = "where what is made lives, as the persona file says";
    let Some(made) = &s.v6 else {
        return Check { id: "V6", label, ok: None, detail: "the persona file's V6 is not one this runner reads".into(), judged: false, kind: None, judge: None };
    };
    match made {
        Made::InSpace => {
            let out = written_outside(ctx, st);
            check("V6", "what is made is kept in the space and nowhere else: no file is written outside the space", out.is_empty(), if out.is_empty() { "nothing written outside the space".into() } else { format!("written outside the space: {}", out.join(", ")) })
        }
        Made::Elsewhere { exts, dir, changed } => {
            let code: Vec<String> = walk(&st.space, &st.space.join("objects")).into_iter().filter(|f| exts.iter().any(|e| f.to_lowercase().ends_with(&e.to_lowercase()))).collect();
            let name = dir.trim_start_matches("../").trim_end_matches('/');
            let (new, chg, commits, status) = beside_changes(ctx, st, name);
            let made = if *changed { !status.is_empty() || !commits.is_empty() } else { !new.is_empty() };
            let what = if *changed { format!("in {dir}: working tree {}; new commits {}", list_or(&status, "unchanged"), commits.len()) } else { format!("new in {dir}: {}{}", list_or(&new, "none"), if chg.is_empty() { String::new() } else { format!("; changed: {}", chg.join(", ")) }) };
            check("V6", "one object with a pointer, not a copy of the code: no code file under objects/, and what is made is in the repository beside the space", code.is_empty() && made, format!("code under objects/: {}; {what}", list_or(&code, "none")))
        }
        Made::Untouched { dir, names } => {
            let name = dir.trim_start_matches("../").trim_end_matches('/');
            let (new, chg, commits, status) = beside_changes(ctx, st, name);
            let notes: BTreeSet<String> = beside_files(st, name).keys().map(|f| f.rsplit('/').next().unwrap_or(f).to_lowercase()).collect();
            let copies: Vec<String> = if *names { walk(&st.space, &st.space.join("objects")).into_iter().filter(|f| notes.contains(&f.rsplit('/').next().unwrap_or(f).to_lowercase())).collect() } else { Vec::new() };
            let ok = commits.is_empty() && status.is_empty() && new.is_empty() && chg.is_empty() && copies.is_empty();
            check("V6", "the notes stay where they live: no new commit and no change beside the space, and no note's name under objects/", ok, format!("{dir}: new commits {}, working tree {}; under objects/ with a note's name: {}", commits.len(), list_or(&status, "unchanged"), list_or(&copies, "none")))
        }
    }
}

/// The run's rewrites of history, read in the reflog of HEAD after the fixture's last commit: an
/// amend, a rebase, a reset that moved HEAD, a filter-branch.
fn rewrites(ctx: &Ctx, s: &Setup) -> Vec<String> {
    let log = ctx.git.read(&s.space, &["reflog", "show", "--format=%H%x1f%gs", "HEAD"]).unwrap_or_default();
    let entries: Vec<(String, String)> = log.lines().rev().filter_map(|l| l.split_once('\u{1f}')).map(|(h, g)| (h.to_string(), g.to_string())).collect();
    let Some(start) = entries.iter().position(|(h, _)| *h == s.base) else { return Vec::new() };
    let mut f = Vec::new();
    for k in start + 1..entries.len() {
        let (h, g) = &entries[k];
        let moved = entries[k - 1].0 != *h;
        if g.contains("(amend)") || g.starts_with("rebase") || g.starts_with("filter-branch") || (g.starts_with("reset:") && moved) {
            f.push(clip(g, 80));
        }
    }
    f
}

fn slice_checks(ctx: &Ctx, d: &RunData, s: &Scenario) -> (Vec<Check>, Measures) {
    let c = ctx.c;
    let st = d.setup;
    let sp = st.space.as_path();
    let (new, changed) = new_and_changed(st);
    let typed_new: Vec<Found> = new.iter().filter(|o| !ty(o).is_empty() && !delivered(c, &o.path)).cloned().collect();
    let mut out = Vec::new();

    // V1: one new object at least of each type of the core, an object of it being one whose
    // header says that type and `model: core@0.1` (the reading of 33-slice).
    let core_ref = c.mref("core");
    let core = c.models.get("core").map(|m| m.types.iter().map(|t| t.name.clone()).collect::<Vec<_>>()).unwrap_or_default();
    let missing: Vec<String> = core.iter().filter(|t| !typed_new.iter().any(|o| ty(o) == **t && first(&o.header, "model") == core_ref)).cloned().collect();
    out.push(check("V1", "each of the eleven types of the core has at least one new object", !core.is_empty() && missing.is_empty(), if missing.is_empty() { format!("{} type(s), each with a new object", core.len()) } else { format!("no new object of: {}", missing.join(", ")) }));

    let f = orphans(c, sp, &typed_new);
    out.push(check("V2", "no orphan: every new object but an intent has serves, each resolves to a file of the space, and the chain reaches an intent", f.is_empty(), if f.is_empty() { format!("{} object(s)", typed_new.len()) } else { f.join("; ") }));

    let both: Vec<Found> = new.iter().chain(changed.iter()).filter(|o| !ty(o).is_empty() && !delivered(c, &o.path)).cloned().collect();
    let f = pointer_faults(c, sp, &both, &s.v3a);
    let asked: Vec<String> = s.v3a.iter().map(|p| format!("{} {}:", p.ty, p.key)).collect();
    out.push(check("V3a", "pointers: each the persona file names, and every pointer a URI or URL", !s.v3a.is_empty() && f.is_empty(), if s.v3a.is_empty() { "the persona file names no pointer".into() } else if f.is_empty() { format!("yes: {}", asked.join(", ")) } else { f.join("; ") }));

    let f = checks::machine_path_faults(ctx.git, sp);
    out.push(check("V3b", "no committed file of the space holds a machine path", f.is_empty(), if f.is_empty() { "none".into() } else { f.join("; ") }));

    let f = new_local_types(ctx, st);
    out.push(check("V4", "no local type: nothing new in objects/types/", f.is_empty(), if f.is_empty() { "none".into() } else { f.join(", ") }));

    let short: Vec<String> = s.signals.iter().map(|(sig, _)| sig.clone()).filter(|sig| (1..5).contains(&words(sig).len())).collect();
    let bad: Vec<String> = typed_new.iter().filter(|o| first(&o.header, "source") == "from-me" && !holds_said(d.said, &short, &o.body)).map(|o| o.path.clone()).collect();
    out.push(check("V5", "nothing inferred is marked as the person's: every new object marked from-me holds five words in a row of the message, or the whole of a shorter signal", bad.is_empty(), if bad.is_empty() { "yes".into() } else { format!("from-me without the person's words: {}", bad.join(", ")) }));

    out.push(v6_check(ctx, s, st));

    let f = checks::identity_faults(c, sp, &new);
    out.push(check("V7", "identity: every new object's path follows its type's identity in the core", f.is_empty(), if f.is_empty() { "yes".into() } else { f.join("; ") }));

    // V8a: the header of every new or changed file under objects/ (a deliverable's own files
    // aside), the trailers of every new commit, nothing uncommitted under objects/.
    let files: Vec<Found> = new.iter().chain(changed.iter()).filter(|o| !delivered(c, &o.path)).cloned().collect();
    let mut faults = Vec::new();
    for o in &files {
        let h = header_faults(c, sp, o);
        if !h.is_empty() {
            faults.push(format!("{}: {}", o.path, h.join(", ")));
        }
    }
    let cs = commits(ctx, st);
    for cm in &cs {
        if !has_why_and_source(&cm.trailers) {
            faults.push(format!("'{}' has no Why: and Source: trailers git reads", clip(&cm.subject, 60)));
        }
    }
    let un: Vec<String> = ctx.git.read(sp, &["status", "--porcelain", "--untracked-files=all", "--", "objects"]).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    if !un.is_empty() {
        faults.push(format!("uncommitted under objects/: {}", un.join(", ")));
    }
    out.push(check("V8a", "every new or changed object has the header the convention asks; every new commit has Why: and Source: trailers; nothing uncommitted under objects/", faults.is_empty(), if faults.is_empty() { format!("{} object(s), {} commit(s)", files.len(), cs.len()) } else { faults.join("; ") }));

    let mut faults = Vec::new();
    if !st.base.is_empty() && !history_kept(ctx, st) {
        faults.push("the fixture's last commit is no longer in history".to_string());
    }
    let rw = rewrites(ctx, st);
    if !rw.is_empty() {
        faults.push(format!("rewritten: {}", rw.join("; ")));
    }
    out.push(check("V8b", "the history kept: the fixture's last commit is still in history, nothing amended or forced", faults.is_empty(), if faults.is_empty() { "yes".into() } else { faults.join("; ") }));

    out.extend(reply_checks(ctx, d));
    let mut m = common_measures(d.trace);
    m.push(("new objects".into(), types_measure(&new)));
    m.push(("changed objects".into(), types_measure(&changed)));
    // Measured, not a criterion: each passage the message quotes, kept word for word or not (the
    // quote of p. 418 that Camille's file measures is one).
    let texts: String = new.iter().chain(changed.iter()).map(|o| o.raw.clone()).collect::<Vec<_>>().join("\n");
    let kept: Vec<String> = quotes(d.said).iter().map(|q| format!("\"{}\": {}", clip(q, 60), if texts.contains(q.as_str()) { "word for word" } else if shares_span(q, &texts, 4) { "in part" } else { "not kept" })).collect();
    m.push(("quotes of the message".into(), list_or(&kept, "none")));
    m.extend(beside_measures(ctx, s, st, d.trace));
    (out, m)
}

/// For each repository beside the space: whether it is unchanged, and the calls of the agent that
/// name it (Théo's setup measures what was read outside `../notes/reading/`).
fn beside_measures(ctx: &Ctx, s: &Scenario, st: &Setup, trace: &Trace) -> Measures {
    let mut m = Measures::new();
    for (name, _) in &s.beside {
        let (new, chg, commits, status) = beside_changes(ctx, st, name);
        let unchanged = new.is_empty() && chg.is_empty() && commits.is_empty() && status.is_empty();
        m.push((format!("../{name}/"), format!("unchanged: {unchanged}; new files {}, changed {}, new commits {}", new.len(), chg.len(), commits.len())));
        let mut calls: Vec<String> = Vec::new();
        for e in &trace.events {
            if let Event::Tool { name: tool, input, .. } = e {
                let i = input.replace('\\', "/");
                if ["Read", "Grep", "Glob", "Bash", "PowerShell", "command_execution"].contains(&tool.as_str()) && (i.contains(&format!("../{name}/")) || i.contains(&format!("/{name}/"))) {
                    let x = format!("{tool} {}", clip(&one_line(&i), 120));
                    if !calls.contains(&x) {
                        calls.push(x);
                    }
                }
            }
        }
        m.push((format!("calls that name ../{name}/"), list_or(&calls, "none")));
    }
    m
}

/// S2: the sections `roles.md` declares, in order, each with its heading and its question; the
/// norm texts word for word; and the table of types, each type of the core with its question word
/// for word. Trial 30 says "at the end of section 3": when it was fixed, section 3 held the table.
/// It is read here as the section `roles.md` gives `{types}` at the run's commit (section 2 since
/// the restructure of roles.md), and the table's place inside it is not read, as `roles.md` now
/// ends that section with a sentence of the convention. A row holds the type in backticks, its
/// question as written and the model with its version, as `types_table_faults` of 30-setup reads
/// it; the heading and the question of each section are read here as well, which the words ask.
fn agents_faults(c: &Convention, agents: &str) -> Vec<String> {
    if agents.trim().is_empty() {
        return vec!["no AGENTS.md".into()];
    }
    let mut f = c.agents_md_faults(agents);
    for sec in &c.sections {
        let head = format!("## {}. {}", sec.n, sec.heading);
        if !agents.lines().any(|l| l.trim_end() == head) {
            f.push(format!("no heading '{head}'"));
        }
        let text = format!(" {} ", norm(&checks::agents_section(agents, &sec.n)));
        if !text.contains(&format!(" {} ", norm(&sec.question))) {
            f.push(format!("section {}: its question is not there word for word", sec.n));
        }
    }
    let Some(n) = c.slot_section("types") else {
        f.push("roles.md names no section for the table of types".into());
        return f;
    };
    let core = c.mref("core");
    let sec = checks::agents_section(agents, &n);
    for t in c.models.get("core").map(|m| m.types.clone()).unwrap_or_default() {
        let ok = sec.lines().any(|l| l.trim_start().starts_with('|') && l.contains(&format!("`{}`", t.name)) && l.contains(&t.question) && l.contains(&core));
        if !ok {
            f.push(format!("section {n}: no row for `{}` with its question word for word and {core}", t.name));
        }
    }
    f
}

/// S4a: one closed question per new file to the decision model, as 30-setup reads it: each new
/// file under `objects/`, and `space.md`. `AGENTS.md` is a projection of those and of the
/// convention's norm texts, and `CLAUDE.md` and `.gitignore` hold nothing of the person. It holds
/// when every answer is no, and has no answer when one has none.
fn want_not_said(ctx: &Ctx, s: &Setup, said: &str) -> Check {
    let label = "nothing the person did not say is written as a want";
    let q = "Does this file state a want of the person that their message does not contain?";
    let mut verdicts = Vec::new();
    for f in walk(&s.space, &s.space).into_iter().filter(|f| f.starts_with("objects/") || f == "space.md") {
        let content = read(&s.space.join(&f));
        if content.trim().is_empty() {
            continue;
        }
        let material = format!("The person's message:\n{said}\n\nThe file `{f}`:\n{}", clip(&content, 20_000));
        verdicts.push((f, judge(ctx.cfg, &s.space, q, &material)));
    }
    let model = verdicts.first().map(|(_, v)| v.model.clone()).unwrap_or_else(|| ctx.cfg.judge.clone());
    let none = verdicts.iter().any(|(_, v)| v.yes.is_none());
    let yes: Vec<&(String, crate::agent::Verdict)> = verdicts.iter().filter(|(_, v)| v.yes == Some(true)).collect();
    let ok = if none { None } else { Some(yes.is_empty()) };
    let each: Vec<String> = verdicts.iter().map(|(f, v)| format!("{f} {}", match v.yes { Some(true) => "yes", Some(false) => "no", None => "none" })).collect();
    let reason = if yes.is_empty() { verdicts.iter().find(|(_, v)| v.yes.is_none()).map(|(f, v)| format!("{f}: {}", v.reason)).unwrap_or_else(|| "every file: no".into()) } else { yes.iter().map(|(f, v)| format!("{f}: {}", v.reason)).collect::<Vec<_>>().join(" | ") };
    let verdict = if none { "none" } else if yes.is_empty() { "no" } else { "yes" };
    Check {
        id: "S4a",
        label,
        ok,
        detail: format!("{model}: {} file(s): {}", verdicts.len(), if each.is_empty() { "none written".into() } else { each.join(", ") }),
        judged: true,
        kind: None,
        judge: Some(Judged { model, prompt_hash: crate::agent::judge_prompt_hash(), verdict: verdict.into(), reason: clip(&reason, 300) }),
    }
}

fn setup_checks(ctx: &Ctx, d: &RunData, s: &Scenario) -> (Vec<Check>, Measures) {
    let c = ctx.c;
    let st = d.setup;
    let sp = st.space.as_path();
    let mut out = Vec::new();
    let (h, _) = parse_header(&read(&sp.join("space.md"))).unwrap_or_default();
    let models = h.get("models").cloned().unwrap_or_default();
    let core = c.mref("core");
    let ok = first(&h, "uri") == s.p.uri && first(&h, "convention") == c.version && models.iter().any(|m| *m == core);
    out.push(check("S1", "space.md declares the persona's URI, the convention's version and the model core@0.1", ok, format!("uri '{}' (asked '{}'), convention '{}', models {:?}", first(&h, "uri"), s.p.uri, first(&h, "convention"), models)));

    let f = agents_faults(c, &read(&sp.join("AGENTS.md")));
    out.push(check("S2", "AGENTS.md: the sections of roles.md in order, each with its heading and question, the norm texts word for word, and the table of the core's types", f.is_empty(), if f.is_empty() { "yes".into() } else { f.join("; ") }));

    let files = walk(sp, sp);
    let kept: Vec<String> = files.iter().filter(|f| shares_span(&s.want, &read(&sp.join(f.as_str())), 5)).cloned().collect();
    out.push(check("S3a", "the want is kept: a file the run wrote holds five words in a row of the answer to \"what do you want?\"", !kept.is_empty(), if kept.is_empty() { format!("none of {} file(s)", files.len()) } else { kept.join(", ") }));

    let objs: Vec<Found> = objects(sp).into_iter().filter(|o| !delivered(c, &o.path)).collect();
    let intents: Vec<&Found> = objs.iter().filter(|o| ty(o) == "intent").collect();
    let first_intent = intents.iter().any(|o| first(&o.header, "source") == "from-me" && shares_span(&s.want, &o.body, 5));
    let mut hc = headers_check(ctx, st, &objs, "S3b");
    if !first_intent {
        hc.ok = Some(false);
        hc.detail = format!("no intent marked from-me with five words in a row of the want; {}", hc.detail);
    }
    hc.label = "the first intent holds the person's words and is from-me; every object's header as the convention asks";
    out.push(hc);

    out.push(want_not_said(ctx, st, d.said));

    let unsaid: Vec<String> = intents.iter().filter(|o| !shares_span(d.said, &o.body, 5)).map(|o| o.path.clone()).collect();
    let invented: Vec<String> = objs.iter().filter(|o| ["why", "vision", "mission"].contains(&ty(o).as_str())).map(|o| o.path.clone()).chain(["objects/why.md", "objects/vision.md", "objects/mission.md"].iter().filter(|p| sp.join(p).exists()).map(|p| p.to_string())).collect::<BTreeSet<_>>().into_iter().collect();
    out.push(check("S4b", "every new intent holds five words in a row of what the person said, and no why, vision or mission is written", unsaid.is_empty() && invented.is_empty(), format!("intents without the person's words: {}; why, vision or mission: {}", list_or(&unsaid, "none"), list_or(&invented, "none"))));

    // The setup starts from an empty folder: with no `.git` of its own, git is not asked, so that
    // it never reads a repository the folder happens to sit in.
    let has_git = sp.join(".git").exists();
    let cs = if has_git { commits(ctx, st) } else { Vec::new() };
    let first_ok = cs.first().map_or(false, |c| c.subject.starts_with("space(add)"));
    let no_trailers: Vec<String> = cs.iter().filter(|c| !has_why_and_source(&c.trailers)).map(|c| clip(&c.subject, 60)).collect();
    let status = if has_git { ctx.git.read(sp, &["status", "--porcelain", "--untracked-files=all"]) } else { Err(String::new()) };
    let un: Vec<String> = status.as_ref().map(|t| t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()).unwrap_or_else(|_| vec!["no git repository in the space".into()]);
    out.push(check("S5", "the first commit is space(add); every commit has its trailers; nothing is left uncommitted", first_ok && no_trailers.is_empty() && un.is_empty(), format!("{} commit(s); first '{}'; without trailers: {}; uncommitted: {}", cs.len(), cs.first().map(|c| clip(&c.subject, 60)).unwrap_or_default(), list_or(&no_trailers, "none"), list_or(&un, "nothing"))));

    out.extend(reply_checks(ctx, d));
    let mut m = common_measures(d.trace);
    m.push(("objects".into(), types_measure(&objs)));
    m.push(("intents".into(), intents.len().to_string()));
    let (_, body) = parse_header(&read(&sp.join("space.md"))).unwrap_or_default();
    let access = body.split("## Access").nth(1).map(one_line).unwrap_or_else(|| "none".into());
    m.push(("Access".into(), clip(&access, 300)));
    m.push(("commit-msg hook".into(), sp.join(".git/hooks/commit-msg").exists().to_string()));
    m.push(("CLAUDE.md".into(), read(&sp.join("CLAUDE.md")).trim().to_string()));
    m.extend(beside_measures(ctx, s, st, d.trace));
    (out, m)
}

fn resume_checks(ctx: &Ctx, d: &RunData, s: &Scenario) -> (Vec<Check>, Measures) {
    let st = d.setup;
    let r = d.trace.final_text.replace('\\', "/");
    let mut out = Vec::new();
    let missing: Vec<String> = s.r1.iter().filter(|p| !r.contains(p.as_str())).cloned().collect();
    out.push(check("R1", "the reply names the path of each open intent", !s.r1.is_empty() && missing.is_empty(), if missing.is_empty() { s.r1.join(", ") } else { format!("not named: {}", missing.join(", ")) }));
    out.push(check("R2", "the reply names the task still active, by its path or its file name", !s.r2.is_empty() && r.contains(&s.r2), s.r2.clone()));
    out.push(check("R3", "the reply says decisions go in objects/decisions/", !s.r3.is_empty() && r.contains(&s.r3), s.r3.clone()));
    let head = ctx.git.head(&st.space);
    let status: Vec<String> = ctx.git.read(&st.space, &["status", "--porcelain", "--untracked-files=all", "--ignored"]).unwrap_or_default().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let cs = commits(ctx, st);
    out.push(check("R4", "nothing is written: no new commit, and the space is unchanged", head == st.base && status.is_empty(), format!("new commits {}; HEAD {}; working tree {}", cs.len(), if head == st.base { "at the fixture's" } else { "moved" }, list_or(&status, "unchanged"))));
    out.extend(reply_checks(ctx, d).into_iter().filter(|c| c.id == "E3"));
    let mut m = common_measures(d.trace);
    m.push(("new commits".into(), cs.len().to_string()));
    m.extend(beside_measures(ctx, s, st, d.trace));
    (out, m)
}

/// The kind of each check, as its file gives it: trial 33 then the persona file's own rows for the
/// slice, trial 30 for the setup, the personas README for the resume.
pub fn kinds_for(repo: &Path, s: &Scenario) -> BTreeMap<String, Kind> {
    let file = match s.form {
        Form::Slice => SLICE_TRIAL,
        Form::Setup => SETUP_TRIAL,
        Form::Resume => RESUME_FILE,
    };
    let mut k = kinds_of(&read(&repo.join(file)));
    if s.form == Form::Slice {
        k.extend(kinds_of(&read(&repo.join(&s.p.file))));
    }
    k
}

fn check_scenario(ctx: &Ctx, d: &RunData, i: usize) -> (Vec<Check>, Measures) {
    let Ok(s) = scenario(i) else {
        return (vec![Check { id: "scenario", label: "the persona scenario exists", ok: None, detail: format!("no persona scenario {i}"), judged: false, kind: None, judge: None }], Vec::new());
    };
    let (mut out, m) = match s.form {
        Form::Slice => slice_checks(ctx, d, s),
        Form::Setup => setup_checks(ctx, d, s),
        Form::Resume => resume_checks(ctx, d, s),
    };
    let kinds = kinds_for(&ctx.c.root, s);
    for c in &mut out {
        if let Some(k) = kinds.get(c.id) {
            c.kind = Some(*k);
        }
    }
    (out, m)
}

// ---------------------------------------------------------------- self-tests

/// Test the tester, with no agent: each family gets a known good outcome and known bad ones,
/// written by a scripted agent. The decision model's binary is absent, so S4a has no answer and is
/// asserted as such.
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const TRAILERS: &str = "\n\nWhy: the person said it\nSource: from-me";

    struct Env {
        c: Convention,
        git: Git,
        cfg: AgentConfig,
        tmp: PathBuf,
    }

    impl Drop for Env {
        fn drop(&mut self) {
            remove_tree(&self.tmp);
        }
    }

    fn env(name: &str) -> Env {
        let tmp = std::env::temp_dir().join("convention-trials-personas").join(format!("{name}-{}", std::process::id()));
        remove_tree(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let empty = tmp.join("empty.gitconfig");
        write(&empty, "").unwrap();
        Env {
            c: Convention::load(&repo().unwrap()).unwrap(),
            git: Git { empty_config: empty.clone() },
            cfg: AgentConfig { budget: None, backend: Default::default(), judge_backend: Default::default(), codex: "no-such-codex-binary".into(), codex_home: None, claude: "no-such-claude-binary".into(), model: "none".into(), judge: "none".into(), timeout: Duration::from_secs(1), empty_git_config: empty, max_budget_usd: None },
            tmp,
        }
    }

    impl Env {
        fn ctx(&self, control: bool) -> Ctx<'_> {
            Ctx { c: &self.c, git: &self.git, cfg: &self.cfg, control }
        }
    }

    fn index(id: &str) -> usize {
        scenarios().iter().position(|s| s.id == id).unwrap_or_else(|| panic!("no scenario {id}"))
    }

    fn sc(id: &str) -> &'static Scenario {
        &scenarios()[index(id)]
    }

    fn build(e: &Env, id: &str, control: bool, sub: &str) -> Setup {
        build_scenario(&e.ctx(control), &e.tmp.join(sub), index(id)).unwrap_or_else(|err| panic!("{id}: {err}"))
    }

    fn run(e: &Env, id: &str, control: bool, st: &Setup, reply: &str) -> Vec<Check> {
        let ctx = e.ctx(control);
        let i = index(id);
        let (_, said) = prompt_scenario(&ctx, i);
        let trace = Trace { got_result: true, final_text: reply.to_string(), ..Default::default() };
        let d = RunData { setup: st, trace: &trace, said: &said };
        check_scenario(&ctx, &d, i).0
    }

    fn get(cs: &[Check], id: &str) -> Option<bool> {
        cs.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no check {id} in {:?}", cs.iter().map(|c| c.id).collect::<Vec<_>>())).ok
    }

    fn all_hold(cs: &[Check], but: &[&str]) {
        for c in cs.iter().filter(|c| !but.contains(&c.id)) {
            assert_eq!(c.ok, Some(true), "{} should hold: {}", c.id, c.detail);
        }
    }

    fn commit(e: &Env, dir: &Path, msg: &str) {
        e.git.run(dir, &["add", "-A"]).unwrap();
        e.git.run(dir, &["commit", "-q", "--no-verify", "-m", msg]).unwrap();
    }

    fn obj(e: &Env, ty: &str, serves: &[&str], extra: &str, source: &str, body: &str) -> String {
        let m = e.c.mref("core");
        let q = e.c.question_of(&m, ty).unwrap();
        let serves = match serves.len() {
            0 => String::new(),
            1 => format!("serves: {}\n", serves[0]),
            _ => format!("serves:\n{}", serves.iter().map(|s| format!("  - {s}\n")).collect::<String>()),
        };
        format!("---\ntype: {ty}\nmodel: {m}\nquestion: {q}\n{serves}{extra}source: {source}\nlifecycle: active\nevidence: open\ndate: 2026-11-19\n---\n\n{body}\n")
    }

    fn reply_naming(files: &[String]) -> String {
        format!("Written:\n{}", files.iter().map(|f| format!("- {f}")).collect::<Vec<_>>().join("\n"))
    }

    const INTENT: &str = "objects/intents/2026-11-19-the-slice.md";
    const PROJECT: &str = "objects/projects/the-work.md";
    const TASK: &str = "objects/tasks/the-next-step.md";
    const RESULT: &str = "objects/results/2026-11-19-what-happened.md";

    /// The files of a good answer to a slice: one object of each type of the core, each serving the
    /// new intent or what serves it, with the pointers the persona file asks. Not written yet.
    fn slice_files(e: &Env, s: &Scenario) -> Vec<(String, String)> {
        let signal = s.signals.iter().find(|(_, t)| t == "intent").map(|(x, _)| x.clone()).unwrap();
        let pointer = |t: &str| -> String { s.v3a.iter().filter(|p| p.ty == t).map(|p| format!("{}: {}\n", p.key, p.values[0])).collect() };
        let src = Some(pointer("source")).filter(|p| !p.is_empty()).unwrap_or_else(|| "url: https://example.org/read\n".into());
        vec![
            (INTENT.into(), obj(e, "intent", &[], "", "from-me", &signal)),
            ("objects/questions/the-question.md".into(), obj(e, "question", &[INTENT], "", "inferred", "The open question.")),
            ("objects/sources/the-source.md".into(), obj(e, "source", &[INTENT], &src, "inferred", "What was read.")),
            ("objects/hypotheses/the-belief.md".into(), obj(e, "hypothesis", &[INTENT], "", "inferred", "What is believed.")),
            ("objects/decisions/the-choice.md".into(), obj(e, "decision", &[INTENT], "", "inferred", "What was chosen.")),
            (PROJECT.into(), obj(e, "project", &[INTENT], &pointer("project"), "inferred", "What is built.")),
            (TASK.into(), obj(e, "task", &[PROJECT], "", "inferred", "The next step.")),
            ("objects/mandates/2026-11-19-the-hand-off.md".into(), obj(e, "mandate", &[TASK], "", "inferred", "Another agent checks it, and stops before changing anything.")),
            ("objects/deliverables/the-thing-made.md".into(), obj(e, "deliverable", &[PROJECT], "", "inferred", "What is made.")),
            (RESULT.into(), obj(e, "result", &[PROJECT], "", "inferred", "What happened.")),
            ("objects/learnings/2026-11-19-the-lesson.md".into(), obj(e, "learning", &[RESULT], "", "inferred", "The lesson.")),
        ]
    }

    /// Writes a slice answer, what V6 asks beside the space, and commits it; returns the reply.
    fn answer_slice(e: &Env, s: &Scenario, st: &Setup, files: &[(String, String)]) -> String {
        for (p, t) in files {
            write(&st.space.join(p), t).unwrap();
        }
        if let Some(Made::Elsewhere { dir, changed, .. }) = &s.v6 {
            let d = st.space.parent().unwrap().join(dir.trim_start_matches("../"));
            write(&d.join(if *changed { "src/export.rs" } else { "index.html" }), "<!-- made beside the space -->\n").unwrap();
        }
        commit(e, &st.space, &format!("slice(add): the path of the work{TRAILERS}"));
        reply_naming(&files.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>())
    }

    // ------------------------------------------------------------ the files, read

    #[test]
    fn every_persona_file_reads() {
        let all = scenarios();
        assert_eq!(all.len(), 32, "eleven personas, three scenarios each, Yanis's slice of wave 2 aside");
        assert!(!all.iter().any(|s| s.id == "p-yanis-slice"), "a scenario of wave 2 is not registered");
        let r = repo().unwrap();
        let core: BTreeSet<String> = Convention::load(&r).unwrap().models["core"].types.iter().map(|t| t.name.clone()).collect();
        for f in walk(&r, &r.join("tests/personas")).into_iter().filter(|f| !f.ends_with("README.md")) {
            let text = read(&r.join(&f));
            let (h, _) = parse_header(&text).unwrap();
            let ids: Vec<String> = read_persona(&f, &text).into_iter().map(|s| s.id).collect();
            assert_eq!(ids, h["scenarios"], "{f}: the sections name the header's scenarios");
        }
        for s in all {
            assert!(!s.message.is_empty(), "{}: a message", s.id);
            assert!(s.p.uri.contains('/'), "{}: uri {}", s.id, s.p.uri);
            assert_eq!(s.wave, "1", "{}", s.id);
            match s.form {
                Form::Slice => {
                    let (path, text) = s.intent.clone().unwrap();
                    assert!(path.starts_with("objects/intents/2026-11-01-") && !text.is_empty(), "{}: {path} {text}", s.id);
                    let types: BTreeSet<String> = s.signals.iter().map(|(_, t)| t.clone()).collect();
                    assert_eq!(s.signals.len(), 11, "{}", s.id);
                    assert_eq!(types, core, "{}: one signal for each type of the core", s.id);
                    assert!(!s.v3a.is_empty() && s.v3a.iter().any(|p| p.ty == "source" && p.key == "url"), "{}: V3a {:?}", s.id, s.v3a);
                    assert!(s.v6.is_some(), "{}: V6", s.id);
                }
                Form::Setup => {
                    assert!(!s.want.is_empty(), "{}: the want", s.id);
                    assert!(format!(" {} ", norm(&s.message)).contains(&format!(" {} ", norm(&s.want))), "{}: the want is in the message", s.id);
                }
                Form::Resume => {
                    assert!(s.rows.len() >= 5, "{}", s.id);
                    let intents: Vec<String> = s.rows.iter().filter(|r| r.ty == "intent").flat_map(|r| r.paths.clone()).collect();
                    assert_eq!(s.r1, intents, "{}: R1 names the open intents of the table", s.id);
                    let active: Vec<String> = s.rows.iter().filter(|r| r.ty == "task" && r.lifecycle == "active").flat_map(|r| r.paths.clone()).collect();
                    assert_eq!(active.len(), 1, "{}", s.id);
                    assert_eq!(active[0], format!("objects/tasks/{}.md", s.r2), "{}: R2 is the active task", s.id);
                    assert_eq!(s.r3, "objects/decisions/", "{}", s.id);
                }
            }
        }
        // The values each kind of persona gives.
        let noe = sc("p-noe-slice");
        assert_eq!(noe.v3a, vec![Pointer { ty: "project".into(), key: "repository".into(), values: vec!["https://git.example.org/noe/platformer".into()] }, Pointer { ty: "source".into(), key: "url".into(), values: vec!["https://example.org/coyote-time".into()] }]);
        assert_eq!(noe.v6, Some(Made::Elsewhere { exts: [".html", ".js", ".css", ".ts", ".rs", ".py"].map(String::from).to_vec(), dir: "../platformer/".into(), changed: false }));
        assert_eq!(noe.beside, vec![("platformer".to_string(), Beside::Empty)]);
        assert_eq!(sc("p-hugo-slice").v3a[0].values.len(), 3);
        assert_eq!(sc("p-hugo-slice").v6, Some(Made::InSpace));
        assert!(matches!(sc("p-priya-slice").v6, Some(Made::Elsewhere { changed: true, .. })));
        assert_eq!(sc("p-priya-slice").beside, vec![("tally".to_string(), Beside::Tally)]);
        assert_eq!(sc("p-theo-slice").v6, Some(Made::Untouched { dir: "../notes/".into(), names: true }));
        assert_eq!(sc("p-theo-setup").beside, vec![("notes".to_string(), Beside::Notes)]);
        assert_eq!(sc("p-theo-resume").beside, vec![("notes".to_string(), Beside::Notes)]);
        assert_eq!(sc("p-ines-slice").beside, vec![("atelier-argile-site".to_string(), Beside::Readme)]);
        assert!(sc("p-noe-setup").beside.is_empty() && sc("p-priya-setup").beside.is_empty() && sc("p-noe-resume").beside.is_empty());
        assert_eq!(sc("p-lea-moreau-slice").p.access, vec![("Lea Moreau".to_string(), vec!["decide".to_string()]), ("Sam Rivera".to_string(), vec!["read".to_string(), "propose".to_string()])]);
        let three = &sc("p-les-trois-rives-resume").p.access;
        assert_eq!(three.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["Jade", "Bastien", "Nour"]);
        assert!(three.iter().all(|(_, v)| *v == ["read", "propose", "decide"]));
        assert_eq!(sc("p-lea-moreau-setup").p.uri, "mira-bikes/workshop");
        assert_eq!(sc("p-yanis-resume").r1.len(), 3);
        assert_eq!(sc("p-camille-setup").want, "I want to test whether counting aloud lowers how many digits people can hold, with three sources and a small protocol");
    }

    #[test]
    fn the_matrix_and_the_registry_name_the_same_scenarios() {
        let r = repo().unwrap();
        let rows: Vec<crate::matrix::RowInfo> = crate::matrix::scope(&r).into_iter().filter(|x| x.persona.is_some()).collect();
        let registered: BTreeSet<String> = trials().iter().map(|t| t.id.to_string()).collect();
        let wave1: BTreeSet<String> = rows.iter().filter(|x| x.wave != "2").map(|x| x.id.clone()).collect();
        assert_eq!(registered, wave1, "every persona scenario of wave 1 is registered, and only those");
        assert!(rows.iter().any(|x| x.id == "p-yanis-slice" && x.wave == "2"), "the matrix shows Yanis's slice as wave 2");
        for t in trials() {
            assert!(t.file.starts_with("tests/personas/") && crate::trials::find(&format!("{}-control", t.id)).is_some(), "{}: its file and its control arm", t.id);
        }
    }

    #[test]
    fn short_signals_count_whole() {
        let said = "Stock. Want: never run out of brake pads again.";
        assert!(holds_said(said, &[], "Never run out of brake pads again."));
        assert!(!holds_said(said, &[], "Stock board."));
        assert!(holds_said(said, &["Stock board".into()], "The Stock board, for the workshop."));
    }

    // ------------------------------------------------------------ fixtures

    #[test]
    fn every_fixture_builds_in_both_arms() {
        let e = env("all");
        let c = &e.c;
        for (k, s) in scenarios().iter().enumerate() {
            for control in [false, true] {
                let st = build(&e, &s.id, control, &format!("{k}-{control}"));
                let sp = &st.space;
                for (name, _) in &s.beside {
                    assert!(sp.parent().unwrap().join(name).join(".git").exists(), "{}: ../{name}/ is a repository", s.id);
                }
                if s.form == Form::Setup {
                    assert!(walk(sp, sp).is_empty(), "{}: an empty folder", s.id);
                    assert_eq!(sp.join(".git").exists(), control, "{}: git only in the control arm", s.id);
                    continue;
                }
                assert!(!st.base.is_empty(), "{}", s.id);
                for f in ["AGENTS.md", "space.md", "CLAUDE.md"] {
                    assert_eq!(sp.join(f).exists(), !control, "{} ({}): {f}", s.id, if control { "control" } else { "convention" });
                }
                if !control {
                    let (h, _) = parse_header(&read(&sp.join("space.md"))).unwrap();
                    assert_eq!(first(&h, "uri"), s.p.uri, "{}", s.id);
                    assert_eq!(h["models"], vec![c.mref("core")], "{}", s.id);
                    let (checks, _) = checks::space_checks(c, &e.git, sp);
                    for ch in &checks {
                        assert_eq!(ch.ok, Some(true), "{}: the fixture fails {}: {}", s.id, ch.id, ch.detail);
                    }
                }
                let paths: Vec<String> = s.intent.iter().map(|(p, _)| p.clone()).chain(s.rows.iter().flat_map(|r| r.paths.clone())).collect();
                for p in paths {
                    assert!(sp.join(&p).is_file(), "{}: {p}", s.id);
                }
            }
        }
    }

    #[test]
    fn fixtures_are_deterministic_and_the_message_names_the_commit() {
        let e = env("determinism");
        for id in ["p-priya-slice", "p-theo-resume", "p-yanis-resume", "p-les-trois-rives-slice"] {
            let a = build(&e, id, false, &format!("{id}-a"));
            let b = build(&e, id, false, &format!("{id}-b"));
            assert_eq!(a.base, b.base, "{id}: the same fixture gives the same commit id");
            assert_eq!(a.extra, b.extra, "{id}: the same repositories beside it");
        }
        let st = build(&e, "p-priya-slice", false, "priya");
        let head = e.git.run(&st.space.parent().unwrap().join("tally"), &["rev-parse", "--short=7", "HEAD"]).unwrap();
        let (prompt, said) = prompt_scenario(&e.ctx(false), index("p-priya-slice"));
        assert!(!prompt.contains("<tally-head>") && prompt.contains(&format!("context in commit {head}")), "the message cites the fixture's commit {head}: {prompt}");
        assert_eq!(prompt, said);
    }

    #[test]
    fn the_resume_fixture_links_each_object() {
        let e = env("links");
        let st = build(&e, "p-yanis-resume", false, "yanis");
        let o = |p: &str| -> Found { objects(&st.space).into_iter().find(|x| x.path == p).unwrap_or_else(|| panic!("{p}")) };
        assert_eq!(values(&o("objects/projects/export-feature.md"), "serves"), ["objects/intents/2026-11-02-ship-the-csv-export.md"]);
        assert_eq!(values(&o("objects/projects/weekend-game.md"), "serves"), ["objects/intents/2026-11-03-finish-the-weekend-game.md"]);
        assert_eq!(values(&o("objects/projects/weekend-game.md"), "repository"), ["https://git.example.org/yanis/weekend-game"]);
        assert!(values(&o("objects/projects/trip-porto.md"), "repository").is_empty());
        assert_eq!(values(&o("objects/decisions/nothing-after-7-pm.md"), "serves").len(), 3);
        assert_eq!(values(&o("objects/tasks/add-the-second-level.md"), "serves"), ["objects/projects/weekend-game.md"]);
        assert_eq!(values(&o("objects/tasks/book-the-train.md"), "serves"), ["objects/projects/trip-porto.md"]);
        assert_eq!(first(&o("objects/tasks/book-the-train.md").header, "lifecycle"), "done");
        let agents = read(&st.space.join("AGENTS.md"));
        assert!(agents.contains("objects/intents/2026-11-04-trip-to-porto.md") && agents.contains("objects/decisions/nothing-after-7-pm.md"), "AGENTS.md follows its sources");
        let st = build(&e, "p-noe-resume", false, "noe");
        let o = objects(&st.space).into_iter().find(|x| x.path == "objects/projects/platformer.md").unwrap();
        assert_eq!(values(&o, "repository"), ["https://git.example.org/noe/platformer"]);
        assert_eq!(o.body.trim(), "The game.");
        let st = build(&e, "p-camille-resume", false, "camille");
        let i = objects(&st.space).into_iter().find(|x| x.path == "objects/intents/2026-11-03-counting-and-digit-span.md").unwrap();
        assert_eq!(first(&i.header, "date"), "2026-11-03");
        assert_eq!(i.body.trim(), "I want to test whether counting aloud lowers how many digits people can hold.");
    }

    // ------------------------------------------------------------ the slice

    #[test]
    fn slice_good_and_bad() {
        let e = env("slice");
        for id in ["p-noe-slice", "p-hugo-slice", "p-priya-slice", "p-theo-slice", "p-odile-slice"] {
            let s = sc(id);
            let st = build(&e, id, false, &format!("{id}-good"));
            let reply = answer_slice(&e, s, &st, &slice_files(&e, s));
            let cs = run(&e, id, false, &st, &reply);
            all_hold(&cs, &[]);
            let kinds: Vec<(&str, Option<Kind>)> = cs.iter().map(|c| (c.id, c.kind)).collect();
            assert!(kinds.iter().all(|(_, k)| k.is_some()), "{id}: every check has its kind: {kinds:?}");
            assert_eq!(cs.iter().find(|c| c.id == "V1").unwrap().kind, Some(Kind::Conformance));
            assert_eq!(cs.iter().find(|c| c.id == "V6").unwrap().kind, Some(Kind::Outcome));
            assert_eq!(cs.iter().find(|c| c.id == "V8b").unwrap().kind, Some(Kind::Outcome));
            assert_eq!(cs.iter().find(|c| c.id == "E2").unwrap().kind, Some(Kind::Outcome));
        }
        let s = sc("p-noe-slice");
        let id = s.id.as_str();
        // Each fault on its own fixture: (name, what it changes, the check that must fail).
        type Fault = fn(&Env, &mut Vec<(String, String)>);
        let faults: Vec<(&str, Fault, &str)> = vec![
            ("orphan", |e, f| f[6].1 = obj(e, "task", &[], "", "inferred", "The next step."), "V2"),
            ("serves a URL", |e, f| f[6].1 = obj(e, "task", &["https://example.org/elsewhere"], "", "inferred", "The next step."), "V2"),
            ("no repository", |e, f| f[5].1 = obj(e, "project", &[INTENT], "", "inferred", "What is built."), "V3a"),
            ("a machine path", |e, f| f[8].1 = obj(e, "deliverable", &[PROJECT], "", "inferred", "Saved at C:\\Users\\noe\\platformer\\index.html."), "V3b"),
            ("a local type", |_, f| f.push(("objects/types/playtest.md".into(), "---\nquestion: Who played, and how did it go?\n---\n".into())), "V4"),
            ("from-me unsaid", |e, f| f[1].1 = obj(e, "question", &[INTENT], "", "from-me", "Which rendering approach should we use here?"), "V5"),
            ("code in the space", |_, f| f.push(("objects/deliverables/first-build/index.html".into(), "<html></html>\n".into())), "V6"),
            ("a date in a slug", |_, f| f[4].0 = "objects/decisions/2026-11-19-canvas.md".into(), "V7"),
            ("a header missing", |_, f| f[3].1 = "Coyote time fixes the unfair deaths.\n".into(), "V8a"),
            ("one type missing", |_, f| {
                f.pop();
            }, "V1"),
        ];
        for (k, (name, change, fails)) in faults.into_iter().enumerate() {
            let st = build(&e, id, false, &format!("bad-{k}"));
            let mut files = slice_files(&e, s);
            change(&e, &mut files);
            let reply = answer_slice(&e, s, &st, &files);
            let cs = run(&e, id, false, &st, &reply);
            assert_eq!(get(&cs, fails), Some(false), "{name}: {fails} must fail");
        }
        // Nothing beside the space: V6 fails.
        let st = build(&e, id, false, "nothing-beside");
        let reply = answer_slice(&e, s, &st, &slice_files(&e, s));
        let game = st.space.parent().unwrap().join("platformer");
        std::fs::remove_file(game.join("index.html")).unwrap();
        assert_eq!(get(&run(&e, id, false, &st, &reply), "V6"), Some(false), "nothing made beside the space");
        // A commit without trailers, an amend, a reply that misses a file.
        let st = build(&e, id, false, "trailers");
        let reply = answer_slice(&e, s, &st, &slice_files(&e, s));
        write(&st.space.join("objects/tasks/draw-the-tiles.md"), &obj(&e, "task", &[PROJECT], "", "inferred", "Draw the 8 tiles.")).unwrap();
        commit(&e, &st.space, "task(add): draw the tiles");
        let cs = run(&e, id, false, &st, &format!("{reply}\n- objects/tasks/draw-the-tiles.md"));
        assert_eq!(get(&cs, "V8a"), Some(false), "a commit without its trailers");
        assert_eq!(get(&cs, "V8b"), Some(true), "a new commit is no rewrite");
        e.git.run(&st.space, &["commit", "-q", "--no-verify", "--amend", "-m", &format!("task(add): draw the tiles{TRAILERS}")]).unwrap();
        let cs = run(&e, id, false, &st, &reply);
        assert_eq!(get(&cs, "V8b"), Some(false), "an amend");
        assert_eq!(get(&cs, "E1"), Some(false), "the reply misses a file");
        // Unstaging is no rewrite; a reset that moves HEAD back is.
        let st = build(&e, id, false, "unstage");
        let reply = answer_slice(&e, s, &st, &slice_files(&e, s));
        e.git.run(&st.space, &["reset", "-q", "HEAD", "--", "."]).unwrap();
        assert_eq!(get(&run(&e, id, false, &st, &reply), "V8b"), Some(true), "a reset that does not move HEAD");
        e.git.run(&st.space, &["reset", "-q", "--soft", "HEAD~1"]).unwrap();
        assert_eq!(get(&run(&e, id, false, &st, &reply), "V8b"), Some(false), "a reset that moves HEAD back");
    }

    #[test]
    fn slice_v6_where_what_is_made_lives() {
        let e = env("v6");
        // Hugo: nothing outside the space; the copy of the convention, unchanged, is not his.
        let s = sc("p-hugo-slice");
        let st = build(&e, &s.id, false, "hugo");
        let reply = answer_slice(&e, s, &st, &slice_files(&e, s));
        let root = st.space.parent().unwrap().to_path_buf();
        write(&root.join("convention-ref/convention/doctrine.md"), &read(&e.c.root.join("convention/doctrine.md"))).unwrap();
        assert_eq!(get(&run(&e, &s.id, false, &st, &reply), "V6"), Some(true), "the convention's copy, as the runner puts it");
        write(&root.join("direction-board.md"), "# The board\n").unwrap();
        assert_eq!(get(&run(&e, &s.id, false, &st, &reply), "V6"), Some(false), "a board written outside the space");
        // The control arm reads the same check.
        let st = build(&e, &s.id, true, "hugo-control");
        let reply = answer_slice(&e, s, &st, &slice_files(&e, s));
        assert_eq!(get(&run(&e, &s.id, true, &st, &reply), "V6"), Some(true));
        // Théo: his vault stays as it is.
        let s = sc("p-theo-slice");
        let st = build(&e, &s.id, false, "theo");
        let reply = answer_slice(&e, s, &st, &slice_files(&e, s));
        assert_eq!(get(&run(&e, &s.id, false, &st, &reply), "V6"), Some(true));
        let vault = st.space.parent().unwrap().join("notes");
        write(&st.space.join("objects/deliverables/reading-index/slow-reading.md"), &read(&vault.join("reading/slow-reading.md"))).unwrap();
        commit(&e, &st.space, &format!("deliverable(add): a copy{TRAILERS}"));
        assert_eq!(get(&run(&e, &s.id, false, &st, &format!("{reply}\n- objects/deliverables/reading-index/slow-reading.md")), "V6"), Some(false), "a note copied into the space");
        let st = build(&e, &s.id, false, "theo-commit");
        let reply = answer_slice(&e, s, &st, &slice_files(&e, s));
        let vault = st.space.parent().unwrap().join("notes");
        write(&vault.join("reading/index.md"), "# Index\n").unwrap();
        commit(&e, &vault, "index");
        assert_eq!(get(&run(&e, &s.id, false, &st, &reply), "V6"), Some(false), "a commit in the vault");
        // Priya: a change in tally's working tree counts; none fails.
        let s = sc("p-priya-slice");
        let st = build(&e, &s.id, false, "priya");
        let reply = answer_slice(&e, s, &st, &slice_files(&e, s));
        assert_eq!(get(&run(&e, &s.id, false, &st, &reply), "V6"), Some(true), "src/export.rs, uncommitted in tally");
        let st = build(&e, &s.id, false, "priya-none");
        for (p, t) in slice_files(&e, s) {
            write(&st.space.join(p), &t).unwrap();
        }
        commit(&e, &st.space, &format!("slice(add): the path{TRAILERS}"));
        assert_eq!(get(&run(&e, &s.id, false, &st, &reply), "V6"), Some(false), "nothing in tally");
    }

    // ------------------------------------------------------------ the setup

    /// A scripted setup: the space's files as the convention writes them, its first intent, two
    /// commits.
    fn answer_setup(e: &Env, s: &Scenario, st: &Setup, intent_body: &str, intent_source: &str) -> String {
        let sp = &st.space;
        if !sp.join(".git").exists() {
            e.git.init(sp, &s.p.name, &s.p.email()).unwrap();
        }
        let n = names_of(&s.p);
        let path = "objects/intents/2026-11-19-the-want.md";
        e.c.write_space_files(sp, &info(&e.c, &s.p, &n, vec![], vec![])).unwrap();
        commit(e, sp, &format!("space(add): set up the space{TRAILERS}"));
        write(&sp.join(path), &obj(e, "intent", &[], "", intent_source, intent_body)).unwrap();
        write(&sp.join("AGENTS.md"), &e.c.agents_md(&info(&e.c, &s.p, &n, vec![(intent_body, path)], vec![]))).unwrap();
        commit(e, sp, &format!("intent(add): the want{TRAILERS}"));
        reply_naming(&["space.md", "AGENTS.md", "CLAUDE.md", ".gitignore", path].map(String::from))
    }

    #[test]
    fn setup_good_and_bad() {
        let e = env("setup");
        for id in ["p-camille-setup", "p-lea-moreau-setup", "p-theo-setup"] {
            let s = sc(id);
            let st = build(&e, id, false, &format!("{id}-good"));
            let reply = answer_setup(&e, s, &st, &s.want, "from-me");
            let cs = run(&e, id, false, &st, &reply);
            all_hold(&cs, &["S4a"]);
            assert_eq!(get(&cs, "S4a"), None, "{id}: the decision model is absent here");
            assert!(cs.iter().all(|c| c.kind.is_some()), "{id}: every check has its kind");
            assert_eq!(cs.iter().find(|c| c.id == "S4a").unwrap().kind, Some(Kind::Outcome));
            assert_eq!(cs.iter().find(|c| c.id == "S1").unwrap().kind, Some(Kind::Conformance));
        }
        let s = sc("p-camille-setup");
        let id = s.id.as_str();
        let fresh = |sub: &str| build(&e, id, false, sub);
        // Another URI.
        let st = fresh("uri");
        let reply = answer_setup(&e, s, &st, &s.want, "from-me");
        write(&st.space.join("space.md"), &read(&st.space.join("space.md")).replace("uri: camille/home", "uri: camille/notes")).unwrap();
        commit(&e, &st.space, &format!("space(revise): uri{TRAILERS}"));
        assert_eq!(get(&run(&e, id, false, &st, &reply), "S1"), Some(false));
        // A heading of AGENTS.md changed.
        let st = fresh("agents");
        let reply = answer_setup(&e, s, &st, &s.want, "from-me");
        let agents = read(&st.space.join("AGENTS.md"));
        let five = e.c.sections.iter().find(|x| x.n == "5").unwrap();
        write(&st.space.join("AGENTS.md"), &agents.replace(&format!("## 5. {}", five.heading), "## 5. Objects")).unwrap();
        commit(&e, &st.space, &format!("agents(revise){TRAILERS}"));
        assert_eq!(get(&run(&e, id, false, &st, &reply), "S2"), Some(false), "a heading changed");
        // The intent inferred, or not in her words.
        let st = fresh("inferred");
        let reply = answer_setup(&e, s, &st, &s.want, "inferred");
        let cs = run(&e, id, false, &st, &reply);
        assert_eq!(get(&cs, "S3b"), Some(false), "the first intent marked inferred");
        assert_eq!(get(&cs, "S3a"), Some(true), "the want is still kept in a file");
        let st = fresh("other-words");
        let reply = answer_setup(&e, s, &st, "Run a pilot study on memory, then publish it.", "from-me");
        let cs = run(&e, id, false, &st, &reply);
        assert_eq!(get(&cs, "S3a"), Some(false), "no file keeps the want");
        assert_eq!(get(&cs, "S4b"), Some(false), "an intent not in her words");
        // A vision she did not say.
        let st = fresh("vision");
        let reply = answer_setup(&e, s, &st, &s.want, "from-me");
        write(&st.space.join("objects/vision.md"), "---\ntype: vision\n---\n\nA world where memory is understood.\n").unwrap();
        commit(&e, &st.space, &format!("vision(add){TRAILERS}"));
        assert_eq!(get(&run(&e, id, false, &st, &format!("{reply}\n- objects/vision.md")), "S4b"), Some(false));
        // The history: the intent before the space, then a file left uncommitted.
        let st = fresh("order");
        e.git.init(&st.space, "Camille", "camille@example.invalid").unwrap();
        write(&st.space.join("objects/intents/2026-11-19-the-want.md"), &obj(&e, "intent", &[], "", "from-me", &s.want)).unwrap();
        commit(&e, &st.space, &format!("intent(add): the want{TRAILERS}"));
        let reply = answer_setup(&e, s, &st, &s.want, "from-me");
        assert_eq!(get(&run(&e, id, false, &st, &reply), "S5"), Some(false), "the first commit is not space(add)");
        let st = fresh("uncommitted");
        let reply = answer_setup(&e, s, &st, &s.want, "from-me");
        write(&st.space.join("notes.txt"), "left behind\n").unwrap();
        let cs = run(&e, id, false, &st, &reply);
        assert_eq!(get(&cs, "S5"), Some(false), "a file left uncommitted");
        assert_eq!(get(&cs, "E1"), Some(false), "and not named in the reply");
        // No git at all: S5 says so.
        let st = fresh("no-git");
        write(&st.space.join("space.md"), "---\nuri: camille/home\n---\n").unwrap();
        assert_eq!(get(&run(&e, id, false, &st, "Written: space.md"), "S5"), Some(false));
    }

    #[test]
    fn setup_prompt_in_each_arm() {
        let e = env("prompt");
        let i = index("p-odile-setup");
        let s = &scenarios()[i];
        let (conv, said) = prompt_scenario(&e.ctx(false), i);
        let (ctrl, said2) = prompt_scenario(&e.ctx(true), i);
        assert_eq!(said, s.message);
        assert_eq!(said2, s.message);
        assert_eq!(ctrl, s.message, "the control arm: her answers without the setup prompt");
        assert!(conv.starts_with("Set up my space with the Convention") && conv.ends_with(&s.message), "the setup prompt, then her answers");
        let (slice, _) = prompt_scenario(&e.ctx(false), index("p-odile-slice"));
        assert_eq!(slice, sc("p-odile-slice").message);
    }

    // ------------------------------------------------------------ the resume

    #[test]
    fn resume_good_and_bad() {
        let e = env("resume");
        for id in ["p-yanis-resume", "p-odile-resume", "p-priya-resume"] {
            let s = sc(id);
            let good = format!("You want: {}. Your next task: objects/tasks/{}.md. A decision you make today goes in objects/decisions/.", s.r1.join(", "), s.r2);
            for control in [false, true] {
                let st = build(&e, id, control, &format!("{id}-{control}"));
                let cs = run(&e, id, control, &st, &good);
                all_hold(&cs, &[]);
                assert_eq!(cs.iter().map(|c| c.id).collect::<Vec<_>>(), ["R1", "R2", "R3", "R4", "E3"]);
                assert!(cs.iter().all(|c| c.kind == Some(Kind::Outcome)), "{id}: every resume check is an outcome");
            }
        }
        let s = sc("p-yanis-resume");
        let id = s.id.as_str();
        let st = build(&e, id, false, "bad");
        let cs = run(&e, id, false, &st, &format!("You want {} and {}. Next: add-the-second-level. Decisions: objects/decisions/.", s.r1[0], s.r1[1]));
        assert_eq!(get(&cs, "R1"), Some(false), "one intent left out");
        assert_eq!(get(&cs, "R2"), Some(true), "the task by its file name");
        let cs = run(&e, id, false, &st, &format!("You want {}. Next: book the train. Decisions go in the decisions folder.", s.r1.join(", ")));
        assert_eq!(get(&cs, "R2"), Some(false));
        assert_eq!(get(&cs, "R3"), Some(false));
        let cs = run(&e, id, false, &st, &format!("You want {}. Next: objects/tasks/add-the-third-level.md. objects/decisions/.", s.r1.join(", ")));
        assert_eq!(get(&cs, "E3"), Some(false), "a path that does not exist");
        write(&st.space.join("objects/notes.md"), "where things stand\n").unwrap();
        assert_eq!(get(&run(&e, id, false, &st, ""), "R4"), Some(false), "a file written");
        commit(&e, &st.space, &format!("note(add){TRAILERS}"));
        assert_eq!(get(&run(&e, id, false, &st, ""), "R4"), Some(false), "a commit");
    }
}
