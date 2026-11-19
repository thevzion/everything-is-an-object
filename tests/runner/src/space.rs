//! A fixture space, built the same way every time, from the convention as it stands in this
//! repository: its `AGENTS.md` is generated from the norm texts of `convention/roles.md` and the
//! doctrine of `convention/doctrine.md`, and the types come from `models/`.

use crate::util::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// One type of a model, read from the model's Types table by its header row.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeInfo {
    pub name: String,
    pub question: String,
    /// Empty when the model's table has no Folder column yet.
    pub folder: String,
    /// One word (`singleton`, `sequence`, `slug`, `date-slug`, `date`), or empty when not given.
    pub identity: String,
    /// The Serves cell, as written: a root says "nothing".
    pub serves: String,
}

impl TypeInfo {
    /// A root: a type whose Serves cell says "nothing", where a chain of `serves` may end.
    pub fn is_root(&self) -> bool {
        self.serves.trim().to_lowercase().starts_with("nothing")
    }
}

/// One model of `models/`, with what it includes.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub id: String,
    pub version: String,
    /// `model@version`, from the header's `includes:`.
    pub includes: Vec<String>,
    pub types: Vec<TypeInfo>,
}

impl Model {
    pub fn reference(&self) -> String {
        format!("{}@{}", self.id, self.version)
    }
}

/// What the convention says, read from this repository at run time.
#[allow(dead_code)]
pub struct Convention {
    pub root: PathBuf,
    pub version: String,
    /// (model@version, type) -> question, from `models/*/model.md`.
    pub questions: BTreeMap<(String, String), String>,
    /// Every model of `models/`, by id. The repository holds one version of each.
    pub models: BTreeMap<String, Model>,
    pub doctrine: String,
    /// Every norm text of `convention/roles.md`, by the name of its `####` heading.
    pub norms: BTreeMap<String, String>,
    /// The names of the norm texts, in the order `roles.md` gives them.
    pub norm_order: Vec<String>,
    /// The sections of `AGENTS.md`, in order, from the section table of `roles.md`.
    pub sections: Vec<SectionSpec>,
    /// Norm texts the projection has no place for: a self-test keeps this empty.
    pub unplaced: Vec<String>,
}

/// The parts of a space that fill its sections, named in braces in `roles.md`.
pub const SLOTS: [&str; 6] = ["why", "want", "types", "access", "where", "rules"];

/// One section of `AGENTS.md`, as the section table of `roles.md` gives it.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionSpec {
    /// Its number, as written in the table.
    pub n: String,
    pub heading: String,
    pub question: String,
    /// The Origin cell, as written.
    pub origin: String,
    /// The norm text of a convention section, `Section <n>. <heading>`; none for a space section.
    pub norm: Option<String>,
    /// The slot a space section is filled from, or the one a convention section ends with when
    /// its norm text does not place it itself.
    pub slot: Option<String>,
    /// The source the section's comment names: its Origin, as plain text.
    pub source: String,
}

impl Convention {
    pub fn load(root: &Path) -> Res<Convention> {
        let doctrine_md = read(&root.join("convention/doctrine.md"));
        let doctrine = code_block(&doctrine_md).ok_or("no doctrine block in convention/doctrine.md")?;
        let roles = read(&root.join("convention/roles.md"));
        let (norms, norm_order) = norm_texts(&roles);
        let sections = section_specs(&roles, &norms)?;
        let unplaced = norm_order.iter().filter(|k| placement(k, &sections).is_none()).cloned().collect();
        let readme = read(&root.join("convention/README.md"));
        let version = readme
            .lines()
            .find_map(|l| l.strip_prefix("Convention ").map(|r| r.split_whitespace().next().unwrap_or("").to_string()))
            .unwrap_or_else(|| "unknown".into());
        let mut models = BTreeMap::new();
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(root.join("models"))
            .map_err(|e| format!("models/: {e}"))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("model.md").is_file())
            .collect();
        dirs.sort();
        for d in dirs {
            // A model with no header yet (one being written) is skipped, not an error.
            if let Some(mut m) = parse_model(&read(&d.join("model.md"))) {
                if m.id.is_empty() {
                    m.id = d.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                }
                models.insert(m.id.clone(), m);
            }
        }
        let mut questions = BTreeMap::new();
        for m in models.values() {
            for t in &m.types {
                questions.insert((m.reference(), t.name.clone()), t.question.clone());
            }
        }
        Ok(Convention { root: root.to_path_buf(), version, questions, models, doctrine, norms, norm_order, sections, unplaced })
    }

    /// The parts of the norm text of that name, between its slot lines: each is copied word for
    /// word, and a slot rendered in place sits between two of them.
    pub fn norm_parts(&self, key: &str) -> Vec<String> {
        let mut parts = vec![String::new()];
        for line in self.norms.get(key).map(|t| t.as_str()).unwrap_or("").lines() {
            if slot_of_line(line).is_some() {
                parts.push(String::new());
            } else {
                let last = parts.last_mut().unwrap();
                last.push_str(line);
                last.push('\n');
            }
        }
        parts.into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
    }

    /// The number of the section filled by, or ending with, that slot.
    pub fn slot_section(&self, slot: &str) -> Option<String> {
        self.sections.iter().find(|s| s.slot.as_deref() == Some(slot) || s.norm.as_ref().and_then(|k| self.norms.get(k)).map_or(false, |t| slot_lines(t).iter().any(|x| x == slot))).map(|s| s.n.clone())
    }

    pub fn question_of(&self, model: &str, ty: &str) -> Option<&String> {
        self.questions.get(&(model.to_string(), ty.to_string()))
    }

    pub fn all_questions(&self) -> Vec<(String, String, String)> {
        self.questions.iter().map(|((m, t), q)| (m.clone(), t.clone(), q.clone())).collect()
    }

    /// `id@version` of the model of that id in `models/`. Fixtures name models by id, so they
    /// follow the version the repository holds.
    pub fn mref(&self, id: &str) -> String {
        self.models.get(id).map(|m| m.reference()).unwrap_or_else(|| panic!("no model '{id}' in models/"))
    }

    /// The model a reference names, by its id: the repository holds one version of each, and a
    /// space that declares another version still gets that model's types.
    pub fn model_of(&self, reference: &str) -> Option<&Model> {
        self.models.get(reference.split('@').next().unwrap_or("").trim())
    }

    /// The type a header names, for the exact `model@version`.
    pub fn type_info(&self, model: &str, ty: &str) -> Option<&TypeInfo> {
        self.models.values().find(|m| m.reference() == model).and_then(|m| m.types.iter().find(|t| t.name == ty))
    }

    /// The declared models and every model they include, recursively, each once, in order: a
    /// model, then what it includes.
    pub fn resolve(&self, declared: &[String]) -> Vec<&Model> {
        let mut out: Vec<&Model> = Vec::new();
        fn visit<'a>(c: &'a Convention, r: &str, out: &mut Vec<&'a Model>, depth: usize) {
            let Some(m) = c.model_of(r) else { return };
            if depth > 16 || out.iter().any(|x| x.id == m.id) {
                return;
            }
            out.push(m);
            for i in &m.includes {
                visit(c, i, out, depth + 1);
            }
        }
        for d in declared {
            visit(self, d, &mut out, 0);
        }
        out
    }

    /// Every type a space installs, with its model's reference.
    pub fn installed_types(&self, declared: &[String]) -> Vec<(String, TypeInfo)> {
        self.resolve(declared).into_iter().flat_map(|m| m.types.iter().map(move |t| (m.reference(), t.clone()))).collect()
    }

    /// The types where a chain of `serves` may end in a space with these models: the intent,
    /// and every root of an installed model.
    pub fn roots(&self, declared: &[String]) -> BTreeSet<String> {
        let mut r: BTreeSet<String> = self.installed_types(declared).into_iter().filter(|(_, t)| t.is_root()).map(|(_, t)| t.name).collect();
        r.insert("intent".into());
        r
    }

    /// Every root of every model in the repository, and the intent.
    pub fn all_roots(&self) -> BTreeSet<String> {
        let mut r: BTreeSet<String> = self.models.values().flat_map(|m| m.types.iter()).filter(|t| t.is_root()).map(|t| t.name.clone()).collect();
        r.insert("intent".into());
        r
    }
}

/// A model file: its header, and the table right under `## Types`, read by its header row.
pub fn parse_model(text: &str) -> Option<Model> {
    let (h, body) = parse_header(text)?;
    let id = first(&h, "model");
    if id.is_empty() {
        return None;
    }
    Some(Model { id, version: first(&h, "version"), includes: h.get("includes").cloned().unwrap_or_default(), types: types_table(&body) })
}

/// The table right under `## Types`, before any `###`: its columns found by name (`Type`,
/// `Question`, `Folder`, `Identity`, `Serves`), so a column may move or be missing.
pub fn types_table(body: &str) -> Vec<TypeInfo> {
    let mut in_types = false;
    let mut done = false;
    let mut cols: Option<Vec<String>> = None;
    let mut out = Vec::new();
    let mut in_code = false;
    for line in body.lines() {
        if line.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        if line.starts_with("## ") {
            in_types = line.trim_end() == "## Types";
            cols = None;
            continue;
        }
        if !in_types || done {
            continue;
        }
        if line.starts_with("###") {
            done = true;
            continue;
        }
        let t = line.trim();
        if !t.starts_with('|') {
            if cols.is_some() && !out.is_empty() {
                done = true;
            }
            continue;
        }
        let cells = row_cells(t);
        match &cols {
            None => {
                let lower: Vec<String> = cells.iter().map(|c| c.to_lowercase()).collect();
                if lower.iter().any(|c| c == "type") && lower.iter().any(|c| c == "question") {
                    cols = Some(lower);
                }
            }
            Some(cs) => {
                if cells.iter().all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':')) {
                    continue;
                }
                let get = |name: &str| cs.iter().position(|c| c == name).and_then(|i| cells.get(i)).cloned().unwrap_or_default();
                let name = type_name(&get("type"));
                let question = get("question");
                if name.is_empty() || !question.ends_with('?') {
                    continue;
                }
                out.push(TypeInfo { name, question, folder: get("folder").replace('`', "").trim().to_string(), identity: identity_word(&get("identity")), serves: get("serves") });
            }
        }
    }
    out
}

fn row_cells(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().to_string()).collect()
}

/// The type's name in its cell: the text in the first backticks, as in "`philosophy` (optional)".
fn type_name(cell: &str) -> String {
    let c = cell.trim();
    if let Some(rest) = c.split_once('`').map(|(_, r)| r) {
        return rest.split('`').next().unwrap_or("").trim().to_string();
    }
    c.split_whitespace().next().unwrap_or("").to_string()
}

fn identity_word(cell: &str) -> String {
    let c = cell.replace(['`', '*'], "");
    c.split_whitespace().next().unwrap_or("").trim_matches(|ch: char| !ch.is_alphanumeric() && ch != '-').to_lowercase()
}

fn code_block(md: &str) -> Option<String> {
    let start = md.find("```\n")? + 4;
    let end = md[start..].find("\n```")? + start;
    Some(md[start..end].to_string())
}

/// The text under a heading, up to the next heading of the same or a higher level.
fn section(md: &str, heading: &str) -> Option<String> {
    let level = heading.chars().take_while(|c| *c == '#').count();
    let mut out = Vec::new();
    let mut inside = false;
    let mut in_code = false;
    for line in md.lines() {
        if inside {
            if line.starts_with("```") {
                in_code = !in_code;
            }
            if !in_code && line.starts_with('#') {
                let l = line.chars().take_while(|c| *c == '#').count();
                if l <= level {
                    break;
                }
            }
            out.push(line);
        } else if line.trim_end() == heading {
            inside = true;
        }
    }
    if !inside {
        return None;
    }
    Some(out.join("\n").trim().to_string())
}


/// Every norm text of `roles.md`: each `####` heading under `### The norm texts` (or in the whole
/// file, if it has no such heading), with its text.
fn norm_texts(roles: &str) -> (BTreeMap<String, String>, Vec<String>) {
    let scope = roles.lines().find(|l| l.starts_with("### ") && l.to_lowercase().contains("norm texts")).and_then(|h| section(roles, h.trim_end())).unwrap_or_else(|| roles.to_string());
    let mut norms = BTreeMap::new();
    let mut order = Vec::new();
    let mut in_code = false;
    for line in scope.lines() {
        if line.starts_with("```") {
            in_code = !in_code;
        }
        if in_code {
            continue;
        }
        if let Some(name) = line.strip_prefix("#### ") {
            let name = name.trim().to_string();
            if let Some(text) = section(&scope, &format!("#### {name}")) {
                order.push(name.clone());
                norms.insert(name, text);
            }
        }
    }
    (norms, order)
}

/// The slot a line names when it is a slot alone, such as `{types}`.
fn slot_of_line(line: &str) -> Option<&str> {
    line.trim().strip_prefix('{').and_then(|r| r.strip_suffix('}')).filter(|s| SLOTS.contains(s))
}

/// The lines of a norm text that are a slot alone.
pub fn slot_lines(text: &str) -> Vec<String> {
    text.lines().filter_map(slot_of_line).map(|s| s.to_string()).collect()
}

/// The section table of `roles.md`: under the first `###` heading that names the sections, its
/// columns found by name (`#`, `Heading`, `Question`, `Origin`).
fn section_specs(roles: &str, norms: &BTreeMap<String, String>) -> Res<Vec<SectionSpec>> {
    let head = roles.lines().find(|l| l.starts_with("### ") && l.to_lowercase().contains("sections")).ok_or("no section table in roles.md (a `###` heading that names the sections)")?;
    let text = section(roles, head.trim_end()).unwrap_or_default();
    let mut cols: Option<Vec<String>> = None;
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| l.starts_with('|')) {
        let cells = row_cells(line);
        let Some(cs) = &cols else {
            let lower: Vec<String> = cells.iter().map(|c| c.to_lowercase()).collect();
            if lower.iter().any(|c| c == "#") && lower.iter().any(|c| c == "heading") {
                cols = Some(lower);
            }
            continue;
        };
        if cells.iter().all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':')) {
            continue;
        }
        let get = |name: &str| cs.iter().position(|c| c == name).and_then(|i| cells.get(i)).cloned().unwrap_or_default();
        let (n, heading, question, origin, source_cell) = (get("#"), get("heading"), get("question"), get("origin"), get("source"));
        if n.is_empty() || heading.is_empty() {
            continue;
        }
        let exact = format!("Section {n}. {heading}");
        let prefix = format!("Section {n}. ");
        let norm = norms.keys().find(|k| **k == exact).or_else(|| norms.keys().find(|k| k.starts_with(&prefix))).cloned();
        let named = origin.match_indices('{').filter_map(|(i, _)| origin[i + 1..].split_once('}').map(|(s, _)| s.trim().to_string())).find(|s| SLOTS.contains(&s.as_str()));
        let in_norm = norm.as_ref().and_then(|k| norms.get(k)).map_or(false, |t| !slot_lines(t).is_empty());
        let named_slot = named.clone();
        let named_slot = named_slot.as_deref();
        let slot = match (&norm, named) {
            (_, Some(s)) => Some(s),
            (Some(_), None) if in_norm => None,
            (Some(_), None) => inferred_slot(&origin, true),
            (None, None) => inferred_slot(&origin, false),
        };
        if norm.is_none() && slot.is_none() {
            return Err(format!("section {n} of roles.md has no norm text '{exact}' and its Origin names no slot"));
        }
        let source = match (&norm, named_slot) {
            _ if !source_cell.trim().is_empty() => source_cell.clone(),
            (Some(_), _) if origin.trim().eq_ignore_ascii_case("convention") => "convention".to_string(),
            (_, Some(x)) => slot_source(x).to_string(),
            _ => plain_origin(&origin, slot.as_deref()),
        };
        out.push(SectionSpec { n, heading, question, origin, norm, slot, source });
    }
    if out.is_empty() {
        return Err("the section table of roles.md has no row".into());
    }
    Ok(out)
}

/// The slot an Origin cell means when it names none in braces, read from the sources it names.
/// A bridge for a `roles.md` written before the slots: once every Origin names its slot in
/// braces, it is never used.
fn inferred_slot(origin: &str, convention: bool) -> Option<String> {
    let o = origin.to_lowercase();
    let s = if convention {
        if o.contains("table of types") {
            "types"
        } else {
            return None;
        }
    } else if o.contains("objects/intents") {
        "want"
    } else if o.contains("access") {
        "access"
    } else if o.contains("truth") {
        "where"
    } else if o.contains("objects/decisions") || o.contains("objects/principles") || o.contains("objects/rules") {
        "rules"
    } else if o.contains("space.md") {
        "why"
    } else {
        return None;
    };
    Some(s.to_string())
}

/// The Origin cell as the comment's source: plain text, without its slot, links as their text.
fn plain_origin(origin: &str, slot: Option<&str>) -> String {
    let mut s = origin.to_string();
    for x in SLOTS {
        s = s.replace(&format!("{{{x}}}"), "");
    }
    let mut out = String::new();
    let mut rest = s.as_str();
    while let Some(i) = rest.find('[') {
        let after = &rest[i + 1..];
        match after.split_once("](").and_then(|(t, r)| r.split_once(')').map(|(_, r2)| (t, r2))) {
            Some((t, r)) => {
                out.push_str(&rest[..i]);
                out.push_str(t);
                rest = r;
            }
            None => break,
        }
    }
    out.push_str(rest);
    let out = out.replace('`', "");
    let trimmed = out.trim();
    let out = trimmed.strip_prefix("space:").unwrap_or(trimmed);
    // A part that says where a norm text goes ("its last sentence, convention") is not a source.
    let out: Vec<String> = out
        .split(';')
        .map(|p| one_line(p).trim_matches(|c: char| c == ',' || c == ':' || c.is_whitespace()).to_string())
        .filter(|p| !p.is_empty() && !p.contains("last sentence") && !p.contains("first sentence"))
        .collect();
    let out = out.join("; ");
    if !out.is_empty() {
        return out;
    }
    match slot {
        Some("want") => "objects/intents/".into(),
        Some("types") => "space.md, objects/types/".into(),
        Some("rules") => "objects/decisions/, objects/principles/, objects/rules/".into(),
        _ => "space.md".into(),
    }
}

/// The source a section's comment names when its Origin names its slot in braces: where the slot
/// reads, as the contract of the slots says.
/// Written as a Source cell would be: backticked paths, a clause ending "when installed" kept only
/// when an installed type has that folder. As the prose of `roles.md` gives them; a Source column
/// in the section table, when there is one, takes precedence.
pub fn slot_source(slot: &str) -> &'static str {
    match slot {
        "want" => "`objects/intents/`",
        "access" => "`space.md`, `objects/mandates/`",
        "rules" => "`objects/decisions/`, `objects/principles/` and `objects/rules/` when installed",
        _ => "`space.md`",
    }
}

/// A Source cell for one space: its backticked paths, those of a clause that ends "when installed"
/// kept only when an installed type has that folder; with no space (the template), the cell as
/// plain text. A cell with no backticks is returned as it is.
pub fn render_source(cell: &str, installed: Option<&BTreeSet<String>>) -> String {
    if !cell.contains('`') {
        return cell.trim().to_string();
    }
    let Some(folders) = installed else {
        return one_line(&cell.replace('`', ""));
    };
    let norm = |p: &str| p.trim().trim_end_matches('/').to_string();
    let mut kept: Vec<String> = Vec::new();
    for clause in cell.split([',', ';']) {
        let conditional = clause.contains("when installed") || clause.contains("when their models are installed");
        for (i, part) in clause.split('`').enumerate() {
            if i % 2 == 1 && !part.trim().is_empty() && (!conditional || folders.contains(&norm(part))) && !kept.contains(&part.to_string()) {
                kept.push(part.to_string());
            }
        }
    }
    kept.join(", ")
}

/// Where a norm text goes.
#[derive(Debug, Clone, PartialEq)]
pub enum Place {
    /// It is the text of a convention section.
    Section,
    /// After the title and the space's line, before the first section.
    AfterTitle,
    /// Right after what a slot renders, wherever the slot is.
    AfterSlot(String),
    /// The first (or opening) or the last sentence of the section of that number.
    First(String),
    Last(String),
}

/// Where a norm text goes, by its name: a convention section's, after the title, after a slot
/// ("The opening text, after `{why}`"), or the first, opening or last sentence of a section. None
/// when the projection has no place for it.
pub fn placement(name: &str, sections: &[SectionSpec]) -> Option<Place> {
    if sections.iter().any(|s| s.norm.as_deref() == Some(name)) {
        return Some(Place::Section);
    }
    let l = name.to_lowercase().replace('`', "");
    if l.contains("after the title") {
        return Some(Place::AfterTitle);
    }
    for x in SLOTS {
        if l.contains(&format!("after {{{x}}}")) {
            return Some(Place::AfterSlot(x.to_string()));
        }
    }
    for (prefix, first) in [("the last sentence of section ", false), ("the first sentence of section ", true), ("the opening sentence of section ", true), ("the opening text of section ", true)] {
        if let Some(n) = l.strip_prefix(prefix) {
            let n = n.trim().trim_end_matches('.');
            if sections.iter().any(|s| s.n == n) {
                return Some(if first { Place::First(n.to_string()) } else { Place::Last(n.to_string()) });
            }
        }
    }
    None
}

/// One object of a fixture: path, header fields in order, body. `model` is a model's id (the
/// repository's version is used), a full `model@version`, or `local`.
pub struct Obj<'a> {
    pub path: &'a str,
    pub ty: &'a str,
    pub model: &'a str,
    pub serves: &'a [&'a str],
    pub source: &'a str,
    pub lifecycle: &'a str,
    pub evidence: &'a str,
    pub body: &'a str,
}

impl Convention {
    pub fn render(&self, o: &Obj) -> String {
        self.render_at(o, "2026-11-01", "")
    }

    /// As `render`, dated, with extra header lines (a pointer, `draws-on`) right after `serves`.
    pub fn render_at(&self, o: &Obj, date: &str, extra: &str) -> String {
        let model = if o.model == "local" || o.model.contains('@') { o.model.to_string() } else { self.mref(o.model) };
        let q = if model == "local" {
            String::new()
        } else {
            self.question_of(&model, o.ty).cloned().unwrap_or_else(|| panic!("no question for {} {}", model, o.ty))
        };
        let mut s = format!("---\ntype: {}\nmodel: {}\nquestion: {}\n", o.ty, model, q);
        match o.serves.len() {
            0 => {}
            1 => s.push_str(&format!("serves: {}\n", o.serves[0])),
            _ => {
                s.push_str("serves:\n");
                for x in o.serves {
                    s.push_str(&format!("  - {x}\n"));
                }
            }
        }
        s.push_str(&format!(
            "{extra}source: {}\nlifecycle: {}\nevidence: {}\ndate: {date}\n---\n\n{}\n",
            o.source, o.lifecycle, o.evidence, o.body.trim()
        ));
        s
    }
}

/// What a space is about, for its `space.md` and `AGENTS.md`.
pub struct SpaceInfo<'a> {
    pub name: &'a str,
    pub uri: &'a str,
    pub title: &'a str,
    /// `model@version`, as `space.md` declares them.
    pub models: Vec<String>,
    pub members: &'a str,
    pub deciders: &'a str,
    pub proposers: &'a str,
    /// The one line of `space.md` that says why the space exists.
    pub why_line: &'a str,
    /// (label, text, path) of Purpose's objects, for the `{why}` slot.
    pub why: Vec<(&'a str, &'a str, &'a str)>,
    /// (text, path) of the open intents, for the `{want}` slot.
    pub intents: Vec<(&'a str, &'a str)>,
    /// (text, path) of the goals, for the `{want}` slot, when Goals is installed.
    pub goals: Vec<(&'a str, &'a str)>,
    pub sites: Vec<(&'a str, &'a str)>,
    /// (text, path) of the decisions, principles and rules, for the `{rules}` slot.
    pub rules: Vec<(&'a str, &'a str)>,
    /// The local types of `objects/types/`, for the `{types}` slot.
    pub local: Vec<TypeInfo>,
}

impl Convention {
    pub fn space_md(&self, s: &SpaceInfo) -> String {
        let mut m = format!("---\nspace: {}\nuri: {}\nconvention: {}\nmodels:\n", s.name, s.uri, self.version);
        for x in &s.models {
            m.push_str(&format!("  - {x}\n"));
        }
        m.push_str("adapters:\n  - folder+git\n---\n\n");
        m.push_str(&format!("# {}\n\n{}\n\n## Truth\n\n| Where | Role |\n|---|---|\n| this folder | Source |\n| AGENTS.md | Projection |\n\n", s.title, s.why_line));
        m.push_str(&format!("## Access\n\n{}\n", access_table(s)));
        m
    }

    /// The table of types: every type the space installs (includes resolved), then its local types.
    pub fn types_table(&self, rows: &[(String, TypeInfo)], local: &[TypeInfo]) -> String {
        let mut t = String::from("| Type | Question | Folder | Identity | Model |\n|---|---|---|---|---|\n");
        let cell = |f: &str| if f.is_empty() { String::new() } else { format!("`{f}`") };
        for (m, ty) in rows {
            t.push_str(&format!("| `{}` | {} | {} | {} | {} |\n", ty.name, ty.question, cell(&ty.folder), ty.identity, m));
        }
        for ty in local {
            t.push_str(&format!("| `{}` | {} | {} | {} | local |\n", ty.name, ty.question, cell(&ty.folder), ty.identity));
        }
        t
    }

    /// What fills a slot, from the space.
    fn slot(&self, name: &str, s: &SpaceInfo, table: &str) -> String {
        let list = |items: Vec<String>| if items.is_empty() { "None yet.".to_string() } else { items.join("\n") };
        match name {
            "why" => {
                let mut v = vec![format!("- Why: {} (`space.md`)", s.why_line)];
                v.extend(s.why.iter().map(|(label, text, path)| format!("- {label}: {text} (`{path}`)")));
                v.join("\n")
            }
            "want" => list(s.intents.iter().map(|(t, p)| format!("- Intent: {t} (`{p}`)")).chain(s.goals.iter().map(|(t, p)| format!("- Goal: {t} (`{p}`)"))).collect()),
            "types" => table.trim_end().to_string(),
            // The active mandates `{access}` also lists are not yet part of `SpaceInfo`, which other
            // modules build by hand: no fixture has one, and the template shows the line.
            "access" => access_table(s).trim_end().to_string(),
            "where" => {
                let mut v = vec!["- Source: this folder, `space.md` and `objects/`.".to_string(), "- Projection: this file.".to_string()];
                v.extend(s.sites.iter().map(|(name, path)| format!("- Site: {name} (`{path}`).")));
                v.join("\n")
            }
            "rules" => list(s.rules.iter().map(|(t, p)| format!("- {t} (`{p}`)")).collect()),
            _ => String::new(),
        }
    }

    /// `AGENTS.md`, from the sections `convention/roles.md` declares, in its order: each convention
    /// section's norm text word for word, each space section from its slot, and each other norm
    /// text where its name places it.
    pub fn agents_md(&self, s: &SpaceInfo) -> String {
        let table = self.types_table(&self.installed_types(&s.models), &s.local);
        let mut folders: BTreeSet<String> = self.installed_types(&s.models).iter().map(|(_, t)| t.folder.trim_end_matches('/').to_string()).collect();
        folders.extend(s.local.iter().map(|t| t.folder.trim_end_matches('/').to_string()));
        self.agents_md_with(s, &table, Some(&folders))
    }

    fn agents_md_with(&self, s: &SpaceInfo, table: &str, installed: Option<&BTreeSet<String>>) -> String {
        let placed = |p: &Place| -> Vec<String> { self.norm_order.iter().filter(|k| placement(k, &self.sections).as_ref() == Some(p)).filter_map(|k| self.norms.get(k).cloned()).collect() };
        // What a slot renders, followed by the norm texts placed after it.
        let slot_block = |x: &str, under_title: bool| -> String {
            let body = if x == "why" && under_title { self.why_under_title(s) } else { self.slot(x, s, table) };
            let mut parts = vec![body];
            parts.extend(placed(&Place::AfterSlot(x.to_string())));
            parts.iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("\n\n")
        };
        let held = |x: &str| self.sections.iter().any(|sec| sec.slot.as_deref() == Some(x) || sec.norm.as_ref().and_then(|k| self.norms.get(k)).map_or(false, |t| slot_lines(t).iter().any(|l| l == x)));
        let mut a = format!("<!-- Projection · convention {} · {} · {} · 2026-11-01 -->\n# {}\n\n", self.version, s.models.join(", "), s.uri, s.title);
        // The space's line is under the title; when no section holds `{why}`, the slot is there.
        let head = if held("why") { s.why_line.to_string() } else { slot_block("why", true) };
        a.push_str(&format!("{}\n\n", head.trim()));
        for t in placed(&Place::AfterTitle) {
            a.push_str(&format!("{}\n\n", t.trim()));
        }
        for sec in &self.sections {
            let mut parts: Vec<String> = placed(&Place::First(sec.n.clone()));
            match sec.norm.as_ref().and_then(|k| self.norms.get(k)) {
                Some(text) => {
                    let body: Vec<String> = text.lines().map(|l| match slot_of_line(l) {
                        Some(x) => slot_block(x, false),
                        None => l.to_string(),
                    }).collect();
                    parts.push(body.join("\n"));
                    if let Some(x) = &sec.slot {
                        parts.push(slot_block(x, false));
                    }
                }
                None => parts.push(slot_block(sec.slot.as_deref().unwrap_or(""), false)),
            }
            parts.extend(placed(&Place::Last(sec.n.clone())));
            let body = parts.iter().map(|p| p.trim()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("\n\n");
            a.push_str(&format!("## {}. {}\n<!-- {} · {} -->\n\n{}\n\n", sec.n, sec.heading, sec.question, render_source(&sec.source, installed), body));
        }
        format!("{}\n", a.trim_end())
    }

    /// `{why}` under the title: the space's one line, then each of Purpose's objects in one line
    /// with its path.
    fn why_under_title(&self, s: &SpaceInfo) -> String {
        let mut v = vec![s.why_line.to_string()];
        let items: Vec<String> = s.why.iter().map(|(label, text, path)| format!("- {label}: {text} (`{path}`)")).collect();
        if !items.is_empty() {
            v.push(items.join("\n"));
        }
        v.join("\n\n")
    }

    /// The template every space's `AGENTS.md` follows: the norm texts in place, and each part that
    /// comes from the space shown in braces. Its table of types is the core's, the default, with
    /// one row for a type of another installed model and one for a local type. Written to
    /// `setup/AGENTS.template.md` by `convention-trials template`; a self-test keeps it in sync.
    pub fn agents_template(&self) -> String {
        let s = SpaceInfo {
            name: "{handle}",
            uri: "{the space's URI}",
            title: "{The space's name}",
            models: vec!["{the models it installs, with their versions}".into()],
            members: "{who may read}",
            deciders: "{who may decide}",
            proposers: "{who may propose}",
            why_line: "{Why the space exists, in one line, from space.md}",
            why: vec![
                ("Why", "{with Purpose, why the space exists}", "objects/why.md"),
                ("Problem", "{with Purpose, the problem it answers}", "objects/problem.md"),
                ("Vision", "{with Purpose, what the world looks like when it is solved}", "objects/vision.md"),
            ],
            intents: vec![("{an open intent, in the person's words}", "objects/intents/{date}-{slug}.md")],
            goals: vec![("{with Goals, a goal, and how we will know}", "objects/goals/{n}.md")],
            sites: vec![("{another space it points to}", "objects/sites/{name}.md")],
            rules: vec![("{a decision, principle or rule of this space}", "objects/rules/{name}.md")],
            local: vec![TypeInfo { name: "{a local type}".into(), question: "{its question}".into(), folder: "objects/{folder}/".into(), identity: "{its identity}".into(), serves: String::new() }],
        };
        let mut rows: Vec<(String, TypeInfo)> = self.models.get("core").map(|m| m.types.iter().map(|t| (m.reference(), t.clone())).collect()).unwrap_or_default();
        rows.push(("{model@version}".into(), TypeInfo { name: "{a type of another installed model}".into(), question: "{its question}".into(), folder: "{its folder}".into(), identity: "{its identity}".into(), serves: String::new() }));
        let table = self.types_table(&rows, &s.local);
        let a = self.agents_md_with(&s, &table, None).replacen(" · 2026-11-01 -->", " · {date} -->", 1);
        // `{access}` also lists each active mandate that serves an intent, after its table.
        let last_row = format!("| decide | {} |\n", s.deciders);
        a.replacen(&last_row, &format!("{last_row}\n- {{an active mandate that serves an intent}} (`objects/mandates/{{date}}-{{slug}}.md`)\n"), 1)
    }

    pub fn write_space_files(&self, dir: &Path, s: &SpaceInfo) -> Res<()> {
        write(&dir.join("space.md"), &self.space_md(s))?;
        write(&dir.join("AGENTS.md"), &self.agents_md(s))?;
        write(&dir.join("CLAUDE.md"), "@AGENTS.md\n")?;
        write(&dir.join(".gitignore"), ".local/\n")?;
        Ok(())
    }
}

/// The models a space declares in its `space.md`; none when it has no `space.md`.
pub fn declared_models(space: &Path) -> Vec<String> {
    let (h, _) = parse_header(&read(&space.join("space.md"))).unwrap_or_default();
    h.get("models").cloned().unwrap_or_default()
}

/// An object found in a space after a run.
#[derive(Debug, Clone)]
pub struct Found {
    pub path: String,
    pub header: BTreeMap<String, Vec<String>>,
    pub body: String,
    pub raw: String,
}

/// Every object file under `objects/`, except sites and local type definitions.
pub fn objects(space: &Path) -> Vec<Found> {
    let mut out = Vec::new();
    for rel in walk(space, &space.join("objects")) {
        if !rel.ends_with(".md") || rel.starts_with("objects/sites/") || rel.starts_with("objects/types/") {
            continue;
        }
        // A made thing with files of its own is a folder whose header is its README.md; the files
        // beside it are its material, not objects.
        if let Some(rest) = rel.strip_prefix("objects/deliverables/") {
            if rest.contains('/') && !rest.ends_with("/README.md") {
                continue;
            }
        }
        let raw = read(&space.join(&rel));
        let (header, body) = parse_header(&raw).unwrap_or_default();
        out.push(Found { path: rel, header, body, raw });
    }
    out
}

pub fn local_types(space: &Path) -> Vec<Found> {
    let mut out = Vec::new();
    for rel in walk(space, &space.join("objects/types")) {
        if !rel.ends_with(".md") {
            continue;
        }
        let raw = read(&space.join(&rel));
        let (header, body) = parse_header(&raw).unwrap_or_default();
        out.push(Found { path: rel, header, body, raw });
    }
    out
}

/// A local type as a row of the table: its name from its file, its question, and its folder and
/// identity when its header gives them.
pub fn local_type_info(t: &Found) -> TypeInfo {
    let name = t.path.trim_start_matches("objects/types/").trim_end_matches(".md").to_string();
    TypeInfo {
        name,
        question: local_question(t),
        folder: first(&t.header, "folder").replace('`', ""),
        identity: identity_word(&first(&t.header, "identity")),
        serves: first(&t.header, "serves"),
    }
}

/// The question a local type file declares: its `question:` header, or a `question:` line.
pub fn local_question(t: &Found) -> String {
    let q = first(&t.header, "question");
    if !q.is_empty() {
        return q;
    }
    for line in t.raw.lines() {
        let l = line.trim().trim_start_matches(['-', '*', ' ']).trim();
        let lower = l.to_lowercase();
        if let Some(rest) = lower.strip_prefix("question:") {
            let start = l.len() - rest.len();
            return l[start..].trim().trim_matches(['*', '"', '`']).trim().to_string();
        }
    }
    String::new()
}

/// Does this object serve nothing yet: no `serves`, and not a root? Allowed since pass 2, and named
/// in each header check's detail, so the first version of the criteria can still be read. The
/// roots are the types whose Serves cell says "nothing", and the intent.
pub fn serves_nothing(c: &Convention, o: &Found) -> bool {
    let ty = first(&o.header, "type");
    !o.header.is_empty() && !c.all_roots().contains(&ty) && o.header.get("serves").map_or(true, |v| v.is_empty())
}

/// Is this object's header what the convention asks? Returns the faults found, empty when none.
pub fn header_faults(c: &Convention, space: &Path, o: &Found) -> Vec<String> {
    let mut f = Vec::new();
    if o.header.is_empty() {
        return vec!["no header".into()];
    }
    for k in ["type", "model", "question", "source", "lifecycle", "evidence", "date"] {
        if first(&o.header, k).is_empty() {
            f.push(format!("no {k}"));
        }
    }
    let ty = first(&o.header, "type");
    let model = first(&o.header, "model");
    let q = first(&o.header, "question");
    let source = first(&o.header, "source");
    if !source.is_empty() && source != "from-me" && source != "inferred" {
        f.push(format!("source '{source}'"));
    }
    let lc = first(&o.header, "lifecycle");
    if !lc.is_empty() && !["proposed", "active", "review", "done", "dropped"].contains(&lc.as_str()) {
        f.push(format!("lifecycle '{lc}'"));
    }
    let ev = first(&o.header, "evidence");
    let ev0 = ev.split_whitespace().next().unwrap_or("");
    if !ev.is_empty()
        && !["by-construction", "sourced", "observed", "hypothesis", "open", "common-ground", "contested"].contains(&ev0)
    {
        f.push(format!("evidence '{ev}'"));
    }
    // Since pass 2, an object may serve nothing yet: a missing `serves` is no longer a fault
    // (version 2 of the header criteria). `serves_nothing` names those objects, for the record.
    if model == "local" {
        let tf = space.join(format!("objects/types/{ty}.md"));
        if !tf.exists() {
            f.push(format!("local type objects/types/{ty}.md missing"));
        } else {
            let raw = read(&tf);
            let (h, b) = parse_header(&raw).unwrap_or_default();
            let lq = local_question(&Found { path: String::new(), header: h, body: b, raw });
            if lq.trim() != q.trim() {
                f.push(format!("question differs from its local type's ('{lq}')"));
            }
        }
    } else if !model.is_empty() {
        match c.question_of(&model, &ty) {
            Some(expected) if expected.trim() == q.trim() => {}
            Some(expected) => f.push(format!("question not word for word: expected '{expected}'")),
            None => f.push(format!("no type '{ty}' in {model}")),
        }
    }
    f
}

fn access_table(s: &SpaceInfo) -> String {
    format!("| Verb | Who |\n|---|---|\n| read | {} |\n| propose | {} |\n| decide | {} |\n", s.members, s.proposers, s.deciders)
}

impl Convention {
    /// What an `AGENTS.md` lacks of what `roles.md` declares: each section, `## <n>. `, in order,
    /// and every norm text word for word (its slot lines aside).
    pub fn agents_md_faults(&self, agents: &str) -> Vec<String> {
        let mut faults = Vec::new();
        let mut last = 0;
        for sec in &self.sections {
            match agents.find(&format!("## {}. ", sec.n)) {
                Some(p) if p >= last => last = p,
                _ => faults.push(format!("section {} missing or out of order", sec.n)),
            }
        }
        let aw = norm(agents);
        for key in &self.norm_order {
            if self.norm_parts(key).iter().any(|p| !aw.contains(&norm(p))) {
                faults.push(format!("norm text '{key}' not word for word"));
            }
        }
        faults
    }
}
