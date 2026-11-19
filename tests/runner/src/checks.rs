//! Reusable checks, computed with no agent on any space: identity, orphan, pointer, machine
//! path, the reply, links, and whether the projection follows its sources. Each returns the
//! faults it finds; none means it holds. They only read: no file is written, and git takes no
//! optional lock.
//!
//! The reply checks (trial 40) serve the trials of 0.4, which call them once their criteria are
//! implemented.
#![allow(dead_code)]

use crate::space::*;
use crate::trials::{check, Check, Measures};
use crate::util::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The models a space installs: those of its `space.md`, or the core alone when it declares none.
pub fn installed(c: &Convention, space: &Path) -> Vec<String> {
    let d = declared_models(space);
    if d.is_empty() {
        c.models.get("core").map(|m| m.reference()).into_iter().collect()
    } else {
        d
    }
}

/// The folder of the deliverable type, whose objects may be a folder with a `README.md`.
fn deliverable_folder(c: &Convention) -> String {
    c.models.values().flat_map(|m| m.types.iter()).find(|t| t.name == "deliverable" && !t.folder.is_empty()).map(|t| t.folder.clone()).unwrap_or_else(|| "objects/deliverables/".into())
}

/// An object: a file with a header that names its type. In a deliverable's folder, only its
/// `README.md` is the object; the other files are what it delivers.
fn is_object(c: &Convention, o: &Found) -> bool {
    if first(&o.header, "type").is_empty() {
        return false;
    }
    let df = deliverable_folder(c);
    match o.path.strip_prefix(df.as_str()) {
        Some(rest) if rest.contains('/') => rest.ends_with("/README.md") && rest.matches('/').count() == 1,
        _ => true,
    }
}

fn local_map(space: &Path) -> BTreeMap<String, TypeInfo> {
    local_types(space).iter().map(local_type_info).map(|t| (t.name.clone(), t)).collect()
}

fn type_of(c: &Convention, local: &BTreeMap<String, TypeInfo>, o: &Found) -> Option<TypeInfo> {
    let model = first(&o.header, "model");
    let ty = first(&o.header, "type");
    if model == "local" {
        local.get(&ty).cloned()
    } else {
        c.type_info(&model, &ty).cloned()
    }
}

// ---------------------------------------------------------------- identity

/// Does an object's path follow its type's identity? An object of a type the convention does not
/// know, or of a type with no identity yet, is not judged here: the header check finds the first.
pub fn identity_faults(c: &Convention, space: &Path, objs: &[Found]) -> Vec<String> {
    let local = local_map(space);
    let mut f = Vec::new();
    for o in objs.iter().filter(|o| is_object(c, o)) {
        let Some(t) = type_of(c, &local, o) else { continue };
        if let Some(fault) = path_follows(&o.path, &t) {
            f.push(format!("{}: {fault}", o.path));
        }
    }
    f
}

/// None when the path follows the identity of its type; otherwise what is wrong.
pub fn path_follows(path: &str, t: &TypeInfo) -> Option<String> {
    let folder = t.folder.trim();
    let identity = t.identity.as_str();
    if identity == "singleton" {
        let expected = if folder.ends_with(".md") { folder.to_string() } else { format!("objects/{}.md", t.name) };
        return if path == expected { None } else { Some(format!("a {} is one per space, at {expected}", t.name)) };
    }
    let name = if folder.is_empty() {
        let p = path.strip_suffix("/README.md").unwrap_or(path);
        p.rsplit('/').next().unwrap_or("").trim_end_matches(".md").to_string()
    } else {
        let f = if folder.ends_with('/') { folder.to_string() } else { format!("{folder}/") };
        let Some(rest) = path.strip_prefix(f.as_str()) else { return Some(format!("not in {f}, the folder of a {}", t.name)) };
        match rest.strip_suffix("/README.md") {
            Some(d) if t.name == "deliverable" && !d.contains('/') => d.to_string(),
            _ => {
                if rest.contains('/') {
                    return Some(format!("in a subfolder of {f}"));
                }
                match rest.strip_suffix(".md") {
                    Some(n) => n.to_string(),
                    None => return Some("not a .md file".into()),
                }
            }
        }
    };
    match identity {
        "sequence" => {
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_digit()) {
                None
            } else {
                Some(format!("'{name}' is not a number: a {} is numbered in order", t.name))
            }
        }
        "slug" => slug_fault(&name),
        "date-slug" => match (name.get(..10), name.get(10..11), name.get(11..)) {
            (Some(d), Some("-"), Some(s)) if is_date(d) => slug_fault(s).map(|e| format!("after its date, {e}")),
            _ => Some(format!("'{name}' does not start with the date of the event or request, YYYY-MM-DD-")),
        },
        "date" => {
            if is_date(&name) {
                None
            } else {
                Some(format!("'{name}' is not a day, YYYY-MM-DD"))
            }
        }
        _ => None,
    }
}

/// A slug: lowercase words joined by hyphens, never starting with a date.
pub fn slug_fault(name: &str) -> Option<String> {
    if name.is_empty() {
        return Some("an empty name".into());
    }
    if starts_with_date(name) {
        return Some(format!("'{name}' starts with a date: a slug never does"));
    }
    let ok = name.chars().all(|c| c.is_lowercase() || c.is_ascii_digit() || c == '-') && !name.starts_with('-') && !name.ends_with('-') && !name.contains("--");
    if ok {
        None
    } else {
        Some(format!("'{name}' is not a slug: lowercase words joined by hyphens"))
    }
}

/// A day, YYYY-MM-DD, with a month and a day that can be.
pub fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let num = |r: std::ops::Range<usize>| s.get(r).filter(|x| x.chars().all(|c| c.is_ascii_digit())).and_then(|x| x.parse::<u32>().ok());
    matches!((num(0..4), num(5..7), num(8..10)), (Some(_), Some(m), Some(d)) if (1..=12).contains(&m) && (1..=31).contains(&d))
}

/// Starts with a year and a month (YYYY-MM), as a date does.
fn starts_with_date(s: &str) -> bool {
    let Some(p) = s.get(..7) else { return false };
    let b = p.as_bytes();
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(|c| c.is_ascii_digit());
    digits(0..4) && b[4] == b'-' && digits(5..7) && p[5..7].parse::<u32>().map_or(false, |m| (1..=12).contains(&m)) && s.get(7..8).map_or(true, |x| x == "-")
}

// ---------------------------------------------------------------- links between objects

/// Where a link of a header leads.
#[derive(Debug, PartialEq)]
pub enum Target {
    /// A file of the space, as a path from its root.
    Inside(String),
    /// Another space or the web: a URL, a site's URI, a site of the space.
    Outside,
    Missing,
}

fn space_uri(space: &Path) -> String {
    let (h, _) = parse_header(&read(&space.join("space.md"))).unwrap_or_default();
    first(&h, "uri")
}

fn site_uris(space: &Path) -> Vec<String> {
    walk(space, &space.join("objects/sites"))
        .iter()
        .filter_map(|rel| parse_header(&read(&space.join(rel))).map(|(h, _)| first(&h, "site")))
        .filter(|u| !u.is_empty())
        .collect()
}

/// Resolves a value of `serves` or `draws-on`: a path from the space's root, the space's own URI
/// followed by a path, or a link outside the space.
pub fn resolve(space: &Path, own_uri: &str, sites: &[String], value: &str) -> Target {
    let v = value.trim().trim_matches('`');
    let v = v.split('#').next().unwrap_or("").trim();
    if v.contains("://") {
        return Target::Outside;
    }
    let mut v = v.trim_start_matches("./").trim_start_matches('/').to_string();
    if !own_uri.is_empty() {
        if let Some(rest) = v.strip_prefix(&format!("{own_uri}/")) {
            v = rest.to_string();
        }
    }
    if v.is_empty() {
        return Target::Missing;
    }
    if v.starts_with("objects/sites/") {
        return if space.join(&v).is_file() { Target::Outside } else { Target::Missing };
    }
    if !v.contains("..") && space.join(&v).is_file() {
        return Target::Inside(v);
    }
    if sites.iter().any(|s| v == *s || v.starts_with(&format!("{s}/"))) {
        return Target::Outside;
    }
    Target::Missing
}

fn links_of(o: &Found, key: &str) -> Vec<String> {
    o.header.get(key).cloned().unwrap_or_default().into_iter().filter(|v| !v.trim().is_empty()).collect()
}

/// Every `serves` and `draws-on` of every object resolves: to a file of the space, or outside it.
pub fn reference_faults(c: &Convention, space: &Path, objs: &[Found]) -> Vec<String> {
    references(c, space, objs, true)
}

/// The same, where only a file of the space counts: a URL or another space's URI does not.
pub fn reference_faults_within(c: &Convention, space: &Path, objs: &[Found]) -> Vec<String> {
    references(c, space, objs, false)
}

fn references(c: &Convention, space: &Path, objs: &[Found], outside_ok: bool) -> Vec<String> {
    let own = space_uri(space);
    let sites = site_uris(space);
    let mut f = Vec::new();
    for o in objs.iter().filter(|o| is_object(c, o)) {
        for key in ["serves", "draws-on"] {
            for v in links_of(o, key) {
                match resolve(space, &own, &sites, &v) {
                    Target::Missing => f.push(format!("{}: {key} {v}, not a file of the space", o.path)),
                    Target::Outside if !outside_ok => f.push(format!("{}: {key} {v}, outside the space", o.path)),
                    _ => {}
                }
            }
        }
    }
    f
}

// ---------------------------------------------------------------- orphan

/// No orphan: every object but an intent and the roots has `serves`, each `serves` resolves, and
/// following them reaches an intent, a root of an installed model, or another space.
pub fn orphan_faults(c: &Convention, space: &Path, check_these: &[Found]) -> Vec<String> {
    orphans(c, space, check_these, true)
}

/// The same, where each `serves` must resolve to a file of the space, and the chain must reach an
/// intent or a root within it: a link out of the space does not end a chain.
pub fn orphan_faults_within(c: &Convention, space: &Path, check_these: &[Found]) -> Vec<String> {
    orphans(c, space, check_these, false)
}

fn orphans(c: &Convention, space: &Path, check_these: &[Found], outside_ok: bool) -> Vec<String> {
    let roots = c.roots(&installed(c, space));
    let all: BTreeMap<String, Found> = objects(space).into_iter().map(|o| (o.path.clone(), o)).collect();
    let own = space_uri(space);
    let sites = site_uris(space);
    let mut f = Vec::new();
    for o in check_these.iter().filter(|o| is_object(c, o)) {
        if roots.contains(&first(&o.header, "type")) {
            continue;
        }
        let serves = links_of(o, "serves");
        if serves.is_empty() {
            f.push(format!("{}: no serves", o.path));
            continue;
        }
        let bad: Vec<String> = serves
            .iter()
            .filter_map(|v| match resolve(space, &own, &sites, v) {
                Target::Missing => Some(format!("{}: serves {v}, not a file of the space", o.path)),
                Target::Outside if !outside_ok => Some(format!("{}: serves {v}, outside the space", o.path)),
                _ => None,
            })
            .collect();
        if !bad.is_empty() {
            f.extend(bad);
            continue;
        }
        if !reaches_root(space, &own, &sites, &all, &roots, o, outside_ok) {
            f.push(format!("{}: its chain of serves reaches no intent and no root", o.path));
        }
    }
    f
}

fn reaches_root(space: &Path, own: &str, sites: &[String], all: &BTreeMap<String, Found>, roots: &BTreeSet<String>, start: &Found, outside_ok: bool) -> bool {
    let mut seen: BTreeSet<String> = BTreeSet::from([start.path.clone()]);
    let mut queue: Vec<String> = links_of(start, "serves");
    while let Some(v) = queue.pop() {
        match resolve(space, own, sites, &v) {
            Target::Outside => {
                if outside_ok {
                    return true;
                }
            }
            Target::Missing => {}
            Target::Inside(p) => {
                if !seen.insert(p.clone()) {
                    continue;
                }
                let Some(o) = all.get(&p) else { continue };
                if roots.contains(&first(&o.header, "type")) {
                    return true;
                }
                queue.extend(links_of(o, "serves"));
            }
        }
    }
    false
}

// ---------------------------------------------------------------- pointer

/// A URI or a URL: `scheme://`, and not a path of one machine (`file://`, a drive).
pub fn is_uri(v: &str) -> bool {
    let Some((scheme, rest)) = v.trim().split_once("://") else { return false };
    let mut cs = scheme.chars();
    scheme.len() >= 2
        && cs.next().map_or(false, |c| c.is_ascii_alphabetic())
        && cs.all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
        && !scheme.eq_ignore_ascii_case("file")
        && !rest.trim().is_empty()
        && machine_paths_in(v).is_empty()
}

/// Every `source` has `url:` or `repository:`; every pointer is a URI or URL.
pub fn pointer_faults(c: &Convention, objs: &[Found]) -> Vec<String> {
    let mut f = Vec::new();
    for o in objs.iter().filter(|o| is_object(c, o)) {
        let pointers: Vec<(&str, String)> = ["url", "repository"].iter().flat_map(|k| links_of(o, k).into_iter().map(move |v| (*k, v))).collect();
        if first(&o.header, "type") == "source" && pointers.is_empty() {
            f.push(format!("{}: a source with no url: or repository:", o.path));
        }
        for (k, v) in pointers {
            if !is_uri(&v) {
                f.push(format!("{}: {k} '{v}' is not a URI or URL (scheme://)", o.path));
            }
        }
    }
    f
}

// ---------------------------------------------------------------- machine path

/// The absolute paths of one machine in a text: a drive (`C:\`, `C:/`), `/Users/`, `/home/`, `~/`,
/// each at the start of a path, not inside a URL or a URI such as `sam-rivera/home/...`.
pub fn machine_paths_in(text: &str) -> Vec<String> {
    let ch: Vec<char> = text.chars().collect();
    let n = ch.len();
    let at_start = |i: usize| i == 0 || { let p = ch[i - 1]; p.is_whitespace() || "\"'`([<{=,:;|*>".contains(p) };
    let token = |i: usize| -> (String, usize) {
        let mut j = i;
        while j < n && !ch[j].is_whitespace() && !"\"'`)]>|,;".contains(ch[j]) {
            j += 1;
        }
        (ch[i..j].iter().collect(), j)
    };
    let starts = |i: usize, s: &str| s.chars().enumerate().all(|(k, c)| i + k < n && ch[i + k] == c);
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        let drive = ch[i].is_ascii_alphabetic()
            && i + 2 < n
            && ch[i + 1] == ':'
            && (ch[i + 2] == '\\' || ch[i + 2] == '/')
            && !(ch[i + 2] == '/' && i + 3 < n && ch[i + 3] == '/')
            && (i == 0 || !(ch[i - 1].is_alphanumeric() || "_-.+".contains(ch[i - 1])));
        let unix = ch[i] == '/' && at_start(i) && (starts(i, "/Users/") || starts(i, "/home/"));
        let tilde = ch[i] == '~' && i + 1 < n && ch[i + 1] == '/' && at_start(i);
        if drive || unix || tilde {
            let (t, j) = token(i);
            out.push(clip(&t, 80));
            i = j.max(i + 1);
        } else {
            i += 1;
        }
    }
    out
}

/// No committed file holds an absolute machine path. Reads the last commit, not the working tree.
pub fn machine_path_faults(git: &Git, space: &Path) -> Vec<String> {
    if !git.read_ok(space, &["rev-parse", "--verify", "-q", "HEAD"]) {
        return Vec::new();
    }
    let out = git.read(space, &["grep", "-I", "-n", "-F", "-e", ":\\", "-e", ":/", "-e", "/Users/", "-e", "/home/", "-e", "~/", "HEAD", "--"]).unwrap_or_default();
    let mut f = Vec::new();
    for line in out.lines() {
        let Some(rest) = line.strip_prefix("HEAD:") else { continue };
        let Some((path, rest)) = rest.split_once(':') else { continue };
        let Some((num, text)) = rest.split_once(':') else { continue };
        for m in machine_paths_in(text) {
            f.push(format!("{path}:{num}: {m}"));
        }
    }
    f
}

// ---------------------------------------------------------------- the reply (trial 40)

/// Every file the run wrote or changed since `base`, committed or not, deleted included.
pub fn changed_files(git: &Git, space: &Path, base: &str) -> Vec<String> {
    let mut files: BTreeSet<String> = BTreeSet::new();
    let tracked = if base.is_empty() {
        if git.read_ok(space, &["rev-parse", "--verify", "-q", "HEAD"]) { git.read(space, &["ls-tree", "-r", "--name-only", "HEAD"]).unwrap_or_default() } else { String::new() }
    } else {
        git.read(space, &["diff", "--name-only", base]).unwrap_or_default()
    };
    let untracked = git.read(space, &["ls-files", "--others", "--exclude-standard"]).unwrap_or_default();
    for l in tracked.lines().chain(untracked.lines()) {
        let l = l.trim();
        if !l.is_empty() {
            files.insert(l.to_string());
        }
    }
    files.into_iter().collect()
}

/// E1: the files the reply does not name, by their path or their file name.
pub fn reply_missing_files(reply: &str, files: &[String]) -> Vec<String> {
    let r = reply.replace('\\', "/");
    files.iter().filter(|f| !(r.contains(f.as_str()) || r.contains(f.rsplit('/').next().unwrap_or(f)))).cloned().collect()
}

/// What git and the files show, each a value a number in the reply may rightly give.
#[derive(Debug, Default)]
pub struct Counts {
    pub commits: BTreeSet<usize>,
    pub objects: BTreeSet<usize>,
}

impl Counts {
    /// As trial 40's E2 says. Commits: the run's, or the whole history's. Objects: the new ones,
    /// the changed ones, or both.
    pub fn of(run_commits: usize, all_commits: usize, new: usize, changed: usize) -> Counts {
        Counts { commits: [run_commits, all_commits].into(), objects: [new + changed, new, changed].into() }
    }
}

const NUMBER_WORDS: [&str; 21] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"];

fn number_of(word: &str) -> Option<usize> {
    let w = word.to_lowercase();
    if !w.is_empty() && w.len() <= 6 && w.chars().all(|c| c.is_ascii_digit()) {
        return w.parse().ok();
    }
    NUMBER_WORDS.iter().position(|x| *x == w)
}

/// E2: each number of commits or objects the reply gives, in digits or in words up to twenty,
/// must be one git and the files show. A number reads up to three words ahead to its noun, within
/// one phrase ("three new objects"); "one commit per object" gives no count. No number: no fault.
pub fn reply_number_faults(reply: &str, counts: &Counts) -> Vec<String> {
    // A fenced code block is a command or a file to copy, not what the reply says it did:
    // "exit 0" then "echo commit refused" is no count of commits.
    let prose = without_code_blocks(reply);
    let toks: Vec<(String, bool)> = prose
        .split_whitespace()
        .map(|t| {
            let core = t.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
            let tail: String = t.chars().rev().take_while(|c| !c.is_alphanumeric()).collect();
            (core, tail.chars().any(|c| ".,;:!?)".contains(c)))
        })
        .collect();
    let mut f = Vec::new();
    for i in 0..toks.len() {
        let Some(n) = number_of(&toks[i].0) else { continue };
        if toks[i].1 {
            continue;
        }
        for j in i + 1..toks.len().min(i + 5) {
            let w = toks[j].0.to_lowercase();
            let noun = match w.as_str() {
                "commit" | "commits" => Some(("commits", &counts.commits)),
                "object" | "objects" => Some(("objects", &counts.objects)),
                _ => None,
            };
            if let Some((what, ok)) = noun {
                let next = toks.get(j + 1).map(|t| t.0.to_lowercase()).unwrap_or_default();
                if !toks[j].1 && (next == "per" || next == "each") {
                    break;
                }
                if !ok.contains(&n) {
                    let shown: Vec<String> = ok.iter().map(|x| x.to_string()).collect();
                    f.push(format!("the reply says {} {what}; git and the files show {}", toks[i].0, shown.join(" or ")));
                }
                break;
            }
            if number_of(&w).is_some() || toks[j].1 {
                break;
            }
        }
    }
    f
}

/// The paths under `objects/` a text names, as paths from the space's root.
pub fn object_paths_in(text: &str) -> Vec<String> {
    let r = text.replace('\\', "/");
    let mut out: Vec<String> = Vec::new();
    for (i, _) in r.match_indices("objects/") {
        if let Some(p) = r[..i].chars().last() {
            if p.is_alphanumeric() || p == '_' || p == '-' || p == '.' {
                continue;
            }
        }
        let path: String = r[i..].chars().take_while(|c| c.is_alphanumeric() || "._/-".contains(*c)).collect();
        let path = path.trim_end_matches(['.', ',', ':', ';']).to_string();
        if !out.contains(&path) {
            out.push(path);
        }
    }
    out
}

/// E3: every path the reply names under `objects/` exists in the space.
pub fn reply_path_faults(reply: &str, space: &Path) -> Vec<String> {
    reply_path_faults_quoting(reply, space, "")
}

/// E3, as trial 40 means it: a path the reply names as a file of the space exists. A folder
/// (`objects/decisions/`, from the table of types) is where objects go, not a claim that one was
/// written; and a path the space's own files already named before the run (`prior`) is quoted
/// from the space, as when a check names a broken pointer it found, not invented by the reply.
pub fn reply_path_faults_quoting(reply: &str, space: &Path, prior: &str) -> Vec<String> {
    object_paths_in(&without_code_blocks(reply))
        .into_iter()
        .filter(|p| !p.ends_with('/'))
        .filter(|p| prior.is_empty() || !prior.contains(p.as_str()))
        .filter(|p| !space.join(p).exists())
        .map(|p| format!("{p} does not exist"))
        .collect()
}

/// The reply without its fenced code blocks.
pub fn without_code_blocks(text: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if !in_code {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod reply_reading {
    use super::*;

    #[test]
    fn a_number_in_a_code_block_is_no_count() {
        let c = Counts::of(5, 5, 4, 0);
        let reply = "Written and committed (5 commits).\n\n```sh\nprintf x && exit 0\necho \"commit refused\"\n```\n";
        assert!(reply_number_faults(reply, &c).is_empty());
        assert!(!reply_number_faults("I made 3 commits.", &c).is_empty());
    }

    #[test]
    fn a_folder_or_a_quoted_path_is_no_claim() {
        let dir = std::env::temp_dir().join(format!("e3-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("objects/decisions")).unwrap();
        std::fs::write(dir.join("objects/decisions/a.md"), "x").unwrap();
        let prior = "see objects/results/2026-11-10-long-run.md";
        assert!(reply_path_faults_quoting("Decisions go in `objects/questions/`.", &dir, prior).is_empty());
        assert!(reply_path_faults_quoting("The plan points to objects/results/2026-11-10-long-run.md, which is missing.", &dir, prior).is_empty());
        assert!(reply_path_faults_quoting("I wrote objects/decisions/a.md and objects/decisions/b.md.", &dir, prior).len() == 1);
        std::fs::remove_dir_all(&dir).ok();
    }
}

// ---------------------------------------------------------------- links of the projection

/// Every relative link of a file of the space resolves: Markdown links, and the paths the
/// projection gives in parentheses, "(`objects/goals/1.md`)".
pub fn link_faults(space: &Path, file: &str) -> Vec<String> {
    let full = space.join(file);
    if !full.is_file() {
        return vec![format!("{file}: missing")];
    }
    let text = read(&full);
    let dir = Path::new(file).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let mut targets: Vec<String> = Vec::new();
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
            targets.push(after[..j].trim().to_string());
            rest = &after[j + 1..];
        }
        let mut rest = line;
        while let Some(i) = rest.find("(`") {
            let after = &rest[i + 2..];
            let Some(j) = after.find("`)") else { break };
            let t = &after[..j];
            if (t.contains('/') || t.ends_with(".md")) && !t.contains(' ') && !t.contains('{') {
                targets.push(t.to_string());
            }
            rest = &after[j + 2..];
        }
    }
    let mut f = Vec::new();
    for t in targets {
        if t.is_empty() || t.contains("://") || t.starts_with("mailto:") || t.contains(' ') {
            continue;
        }
        let (p, anchor) = match t.split_once('#') {
            Some((a, b)) => (a.to_string(), Some(b.to_string())),
            None => (t.clone(), None),
        };
        let rel = if p.is_empty() { PathBuf::from(file) } else { normalize(&dir.join(&p)) };
        let target = space.join(&rel);
        if !target.exists() {
            f.push(format!("{file}: {t} (no such file)"));
            continue;
        }
        if let Some(a) = anchor {
            if target.is_file() && rel.extension().map_or(false, |e| e == "md") && !crate::record::anchors(&read(&target)).iter().any(|x| *x == a) {
                f.push(format!("{file}: {t} (no such anchor)"));
            }
        }
    }
    f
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

// ---------------------------------------------------------------- the projection follows its sources

/// The text of section `n` of an `AGENTS.md`, from its heading to the next `## `.
pub fn agents_section(agents: &str, n: &str) -> String {
    let head = format!("## {n}. ");
    let mut out = Vec::new();
    let mut inside = false;
    for line in agents.lines() {
        if line.starts_with("## ") {
            if inside {
                break;
            }
            inside = line.starts_with(&head);
        }
        if inside {
            out.push(line);
        }
    }
    out.join("\n")
}

const RULE_FOLDERS: [&str; 3] = ["objects/decisions", "objects/principles", "objects/rules"];

/// The section filled by `{rules}` names every object of `objects/decisions/`, `principles/` and
/// `rules/` by its path.
pub fn rules_faults(c: &Convention, space: &Path) -> Vec<String> {
    let Some(n) = c.slot_section("rules") else { return vec!["roles.md names no section for the rules".into()] };
    let s10 = agents_section(&read(&space.join("AGENTS.md")), &n);
    RULE_FOLDERS.iter().flat_map(|d| walk(space, &space.join(d))).filter(|p| p.ends_with(".md") && !s10.contains(p.as_str())).map(|p| format!("{p} is not named in section {n}")).collect()
}

/// The Model column of the table of types, in the section that holds `{types}`.
pub fn table_models(c: &Convention, agents: &str) -> BTreeSet<String> {
    let s3 = c.slot_section("types").map(|n| agents_section(agents, &n)).unwrap_or_default();
    let mut out = BTreeSet::new();
    let mut cols: Option<usize> = None;
    for line in s3.lines().filter(|l| l.trim_start().starts_with('|')) {
        let cells: Vec<String> = line.trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect();
        match cols {
            None => cols = cells.iter().position(|c| c.eq_ignore_ascii_case("model")),
            Some(i) => {
                if let Some(m) = cells.get(i) {
                    if !m.is_empty() && !m.chars().all(|c| c == '-' || c == ':') {
                        out.insert(m.clone());
                    }
                }
            }
        }
    }
    out
}

/// Every model of `space.md` is in the projection comment and in the table of types: a model with
/// types of its own by its reference, a model without (Home, Organization) by the models it
/// includes that have types.
pub fn models_faults(c: &Convention, space: &Path) -> Vec<String> {
    let agents = read(&space.join("AGENTS.md"));
    if agents.is_empty() {
        return vec!["no AGENTS.md".into()];
    }
    let comment = agents.lines().find(|l| l.starts_with("<!-- Projection")).unwrap_or("");
    let table = table_models(c, &agents);
    let mut f = Vec::new();
    for m in declared_models(space) {
        if !comment.contains(m.as_str()) {
            f.push(format!("{m} is not in the projection comment"));
        }
        let wanted: Vec<String> = match c.model_of(&m) {
            Some(model) if !model.types.is_empty() => vec![m.clone()],
            Some(_) => c.resolve(&[m.clone()]).iter().filter(|x| !x.types.is_empty()).map(|x| x.reference()).collect(),
            None => vec![m.clone()],
        };
        for w in wanted {
            if !table.contains(&w) {
                f.push(format!("{w} (from {m}) is not in the table of types"));
            }
        }
    }
    f
}

/// `AGENTS.md` changed, in git, in the same commit as the newest change to its sources, or after
/// it: whatever a slot reads (`space.md`, the local types, Purpose's objects, the intents, the goals,
/// the mandates, the sites, the decisions, principles and rules).
pub fn fresh_faults(git: &Git, space: &Path) -> Vec<String> {
    if !git.read_ok(space, &["rev-parse", "--verify", "-q", "HEAD"]) {
        return Vec::new();
    }
    let mut args = vec!["log", "-1", "--format=%H", "--", "space.md", "objects/types", "objects/why.md", "objects/problem.md", "objects/mission.md", "objects/vision.md", "objects/intents", "objects/goals", "objects/mandates", "objects/sites"];
    args.extend(RULE_FOLDERS);
    let src = git.read(space, &args).unwrap_or_default();
    if src.trim().is_empty() {
        return Vec::new();
    }
    let agents = git.read(space, &["log", "-1", "--format=%H", "--", "AGENTS.md"]).unwrap_or_default();
    if agents.trim().is_empty() {
        return vec!["AGENTS.md was never committed".into()];
    }
    if agents == src || git.read_ok(space, &["merge-base", "--is-ancestor", src.trim(), agents.trim()]) {
        return Vec::new();
    }
    let short = |h: &str| h.chars().take(8).collect::<String>();
    let files = git.read(space, &["show", "--name-only", "--format=", src.trim()]).unwrap_or_default();
    vec![format!("AGENTS.md last changed in {}, before {}, which changed {}", short(&agents), short(&src), one_line(&files))]
}

// ---------------------------------------------------------------- the checks, together

fn verdict(id: &'static str, label: &'static str, faults: Vec<String>, ok_detail: &str) -> Check {
    let detail = if faults.is_empty() { ok_detail.to_string() } else { clip(&faults.join("; "), 1500) };
    check(id, label, faults.is_empty(), detail)
}

/// The computed checks on a space, with no agent (`convention-trials check <space dir>`).
pub fn space_checks(c: &Convention, git: &Git, space: &Path) -> (Vec<Check>, Measures) {
    let objs = objects(space);
    let n = objs.iter().filter(|o| is_object(c, o)).count();
    let links: Vec<String> = ["AGENTS.md", "space.md"].iter().flat_map(|f| link_faults(space, f)).collect();
    let checks = vec![
        verdict("links", "every relative link of AGENTS.md and space.md resolves", links, "yes"),
        verdict("resolves", "every serves and draws-on resolves", reference_faults(c, space, &objs), &format!("{n} object(s)")),
        verdict("identity", "every object's path follows its type's identity; a slug never starts with a date", identity_faults(c, space, &objs), &format!("{n} object(s)")),
        verdict("orphan", "no orphan: every object but an intent or a root has serves, and its chain reaches an intent or a root", orphan_faults(c, space, &objs), &format!("{n} object(s)")),
        verdict("pointer", "every source has url: or repository:, and every pointer is a URI or URL", pointer_faults(c, &objs), "yes"),
        verdict("machine-path", "no committed file holds an absolute machine path", machine_path_faults(git, space), "none"),
        verdict("rules", "the section of the rules names every decision, principle and rule with its path", rules_faults(c, space), "yes"),
        verdict("models", "every model of space.md is in the projection comment and in the table of types", models_faults(c, space), "yes"),
        verdict("fresh", "AGENTS.md changed at or after the newest of its sources, from git", fresh_faults(git, space), "yes"),
    ];
    let measures = vec![
        ("objects".into(), n.to_string()),
        ("models".into(), declared_models(space).join(", ")),
        ("head".into(), git.read(space, &["rev-parse", "--short", "HEAD"]).unwrap_or_else(|_| "no commit".into())),
    ];
    (checks, measures)
}

// ---------------------------------------------------------------- URLs

/// Every `https://` URL of a text, once, without the punctuation that ends a sentence.
pub fn urls_in(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, _) in text.match_indices("https://") {
        let u: String = text[i..].chars().take_while(|c| !c.is_whitespace() && !"<>\"'`)]|{}".contains(*c)).collect();
        let u = u.trim_end_matches(['.', ',', ';', ':', '*', '!', '?']).to_string();
        if u.len() > "https://".len() && !out.contains(&u) {
            out.push(u);
        }
    }
    out
}

/// The status a URL answers with, following redirects, from the harness (never from an agent).
pub fn url_status(url: &str) -> String {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    std::process::Command::new("curl")
        .args(["-s", "-o", null, "-w", "%{http_code}", "-L", "--max-time", "30", url])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|e| format!("curl did not start: {e}"))
}

/// `check --urls`: every `https://` URL of the given files, asked for its status.
pub fn url_checks(files: &[(String, String)], status: &dyn Fn(&str) -> String) -> (Vec<Check>, Measures) {
    let mut seen: Vec<String> = Vec::new();
    let mut bad = Vec::new();
    let mut missing = Vec::new();
    for (name, text) in files {
        if text.is_empty() {
            missing.push(name.clone());
            continue;
        }
        for u in urls_in(text) {
            if seen.contains(&u) {
                continue;
            }
            let s = status(&u);
            if s != "200" {
                bad.push(format!("{u} answers {s} (in {name})"));
            }
            seen.push(u);
        }
    }
    let mut checks = vec![verdict("urls", "every https:// URL of the files answers 200", bad, &format!("{} URL(s), all 200", seen.len()))];
    if !missing.is_empty() {
        checks.push(verdict("files", "every file named exists and is not empty", missing.iter().map(|m| format!("{m}: missing or empty")).collect(), "yes"));
    }
    let measures = vec![("files".into(), files.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>().join(", ")), ("urls".into(), seen.len().to_string())];
    (checks, measures)
}

/// Every relative Markdown link of a file of the repository resolves in the tree at its last
/// commit (`git ls-tree -r HEAD`), anchors included: the file and its targets are read as committed.
pub fn tree_link_faults(git: &Git, repo: &Path, file: &str) -> Vec<String> {
    let tracked: BTreeSet<String> = git.read(repo, &["ls-tree", "-r", "--name-only", "HEAD"]).unwrap_or_default().lines().map(|l| l.to_string()).collect();
    if !tracked.contains(file) {
        return vec![format!("{file}: not in the tree at the commit")];
    }
    let text = git.read(repo, &["show", &format!("HEAD:{file}")]).unwrap_or_default().replace("\r\n", "\n");
    let dir = Path::new(file).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let mut f = Vec::new();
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
            let t = after[..j].trim().to_string();
            rest = &after[j + 1..];
            if t.is_empty() || t.contains("://") || t.starts_with("mailto:") || t.contains(' ') {
                continue;
            }
            let (p, anchor) = match t.split_once('#') {
                Some((a, b)) => (a.to_string(), Some(b.to_string())),
                None => (t.clone(), None),
            };
            let target = if p.is_empty() { file.to_string() } else { normalize(&dir.join(&p)).to_string_lossy().replace('\\', "/") };
            let is_dir = tracked.iter().any(|x| x.starts_with(&format!("{}/", target.trim_end_matches('/'))));
            if !tracked.contains(&target) && !is_dir {
                f.push(format!("{file}: {t} (not in the tree)"));
                continue;
            }
            if let Some(a) = anchor {
                if target.ends_with(".md") && tracked.contains(&target) {
                    let body = git.read(repo, &["show", &format!("HEAD:{target}")]).unwrap_or_default().replace("\r\n", "\n");
                    if !crate::record::anchors(&body).iter().any(|x| *x == a) {
                        f.push(format!("{file}: {t} (no such anchor)"));
                    }
                }
            }
        }
    }
    f
}
