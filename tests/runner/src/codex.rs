//! Codex transport and JSONL normalization. Raw events remain in the private run state.

use crate::agent::{AgentConfig, Backend, Event, Trace, Verdict};
use crate::util::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug, Default, Clone)]
pub struct CodexTrace {
    pub items: Vec<Value>,
    pub usage: Vec<Value>,
    pub unknown: Vec<Value>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub exit_code: Option<i32>,
    pub order_known: bool,
}

struct Item {
    value: Value,
    first_line: usize,
    last_line: usize,
    started: bool,
    completed: bool,
}

/// Lexical paths work even after a delete. Resolve no symlinks and claim no access proof.
fn change_path(path: &str, space: &Path) -> (String, bool) {
    fn clean(s: &str) -> String {
        let s = s.replace('\\', "/");
        let s = s.strip_prefix("//?/").unwrap_or(&s);
        let mut parts = Vec::new();
        for p in s.split('/') {
            match p {
                "." => {},
                ".." if parts.last().map_or(false, |p| *p != ".." && *p != "") => { parts.pop(); },
                _ => parts.push(p),
            }
        }
        parts.join("/")
    }
    let base = clean(&space.to_string_lossy());
    let p = path.replace('\\', "/");
    let absolute = p.starts_with('/') || p.as_bytes().get(1) == Some(&b':');
    let full = clean(&if absolute { p } else { format!("{base}/{p}") });
    let prefix = format!("{}/", base.trim_end_matches('/'));
    if full.starts_with(&prefix) || (cfg!(windows) && full.to_lowercase().starts_with(&prefix.to_lowercase())) {
        (full[prefix.len()..].to_string(), false)
    } else {
        (full, true)
    }
}

/// One logical item stays at its first appearance; later snapshots enrich it in place.
/// A successful process and terminal turn are both required. `-o` cannot repair a partial stream.
pub fn parse_codex_stream(path: &Path, space: &Path, last_message: Option<&str>, exit_code: Option<i32>) -> Trace {
    let mut t = Trace { backend: Backend::Codex, ..Default::default() };
    let mut c = CodexTrace { exit_code, order_known: true, ..Default::default() };
    let mut items: Vec<Item> = Vec::new();
    let mut by_id = BTreeMap::new();
    let mut completed = false;
    let mut in_turn = false;
    let mut terminal_line = 0;
    let mut final_line = 0;
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => { c.errors.push(format!("cannot read Codex stream: {e}")); String::new() },
    };
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() { continue; }
        let e: Value = match serde_json::from_str(line) {
            Ok(e) => e,
            Err(_) => { c.errors.push(format!("invalid JSON at line {}", i + 1)); continue; },
        };
        match e["type"].as_str().unwrap_or("") {
            "thread.started" => {}, // A thread id is not a resolved model id.
            "turn.started" => { in_turn = true; completed = false; },
            "item.started" | "item.updated" | "item.completed" => {
                let item = &e["item"];
                let Some(id) = item["id"].as_str() else {
                    c.errors.push(format!("item without id at line {}", i + 1));
                    c.unknown.push(e);
                    continue;
                };
                let index = *by_id.entry(id.to_string()).or_insert_with(|| {
                    items.push(Item { value: json!({}), first_line: i + 1, last_line: i + 1, started: false, completed: false });
                    items.len() - 1
                });
                let saved = &mut items[index];
                if let (Some(dst), Some(src)) = (saved.value.as_object_mut(), item.as_object()) {
                    dst.extend(src.clone());
                }
                saved.last_line = i + 1;
                saved.started |= e["type"] == "item.started";
                saved.completed |= e["type"] == "item.completed";
                if item["type"] == "agent_message" && e["type"] == "item.completed" && i + 1 > final_line {
                    t.final_text = item["text"].as_str().unwrap_or("").to_string();
                    final_line = i + 1;
                }
            }
            "turn.completed" => {
                // A replayed terminal event without a new turn is the same usage report.
                if in_turn || !completed {
                    let u = &e["usage"];
                    t.tokens_in += u["input_tokens"].as_u64().unwrap_or(0);
                    t.tokens_cache_read += u["cached_input_tokens"].as_u64().unwrap_or(0);
                    t.tokens_cache_write += u["cache_write_input_tokens"].as_u64().unwrap_or(0);
                    t.tokens_out += u["output_tokens"].as_u64().unwrap_or(0);
                    c.usage.push(u.clone());
                }
                completed = true;
                in_turn = false;
                terminal_line = i + 1;
            }
            "turn.failed" | "error" => c.errors.push(e["error"]["message"].as_str().or_else(|| e["message"].as_str()).unwrap_or("Codex reported an error").to_string()),
            _ => { c.unknown.push(json!({"line": i + 1, "event": e})); c.order_known = false; },
        }
    }
    for item in items {
        let v = &item.value;
        let kind = v["type"].as_str().unwrap_or("");
        let category = match kind { "command_execution" => "shell", "file_change" => "file-write", "web_search" => "web", "agent_message" => "text", "reasoning" => "reasoning", "error" => "tool-error", _ => "other" };
        c.items.push(json!({"first_line": item.first_line, "last_line": item.last_line, "category": category, "item": v}));
        if !item.completed { c.errors.push(format!("unfinished item at line {}", item.first_line)); }
        match kind {
            "agent_message" => t.events.push(Event::Text(v["text"].as_str().unwrap_or("").into())),
            "command_execution" => {
                let command = v["command"].as_str().unwrap_or("").to_string();
                let writes = crate::agent::shell_writes(&command);
                if writes && !item.started { c.order_known = false; }
                t.events.push(Event::Tool { name: kind.into(), input: command, writes });
                if v["exit_code"].as_i64().map_or(false, |n| n != 0) || v["status"] == "failed" {
                    t.events.push(Event::ToolError(format!("command failed: {}", clip(&one_line(v["aggregated_output"].as_str().unwrap_or("")), 200))));
                }
            }
            "file_change" => {
                if !item.started { c.order_known = false; }
                if let Some(changes) = v["changes"].as_array() {
                    for change in changes {
                        let Some(path) = change["path"].as_str() else { c.errors.push("file change without path".into()); continue; };
                        let (input, outside) = change_path(path, space);
                        if outside { c.warnings.push(format!("file change outside space: {input}")); }
                        t.events.push(Event::Tool { name: kind.into(), input, writes: true });
                    }
                }
                if v["status"] == "failed" { t.events.push(Event::ToolError("file change failed".into())); }
            }
            "web_search" => {
                t.events.push(Event::Tool { name: kind.into(), input: v["query"].as_str().unwrap_or("").into(), writes: false });
                c.errors.push("web_search violates the no-network trial setting".into());
            }
            "error" => t.events.push(Event::ToolError(v["message"].as_str().unwrap_or("Codex item error").into())),
            "reasoning" | "todo_list" => {},
            _ => { c.unknown.push(v.clone()); c.order_known = false; },
        }
        if item.last_line > terminal_line { completed = false; }
    }
    if !completed || in_turn { c.errors.push("no terminal successful turn (stream may be truncated)".into()); }
    match last_message {
        Some(last) if last.trim() == t.final_text.trim() && !last.trim().is_empty() => t.final_text = last.to_string(),
        Some(_) => c.errors.push("last-message file disagrees with the final stream message".into()),
        None => c.errors.push("last-message file is absent".into()),
    }
    if exit_code != Some(0) { c.errors.push(format!("Codex process did not succeed: {exit_code:?}")); }
    t.is_error = !c.errors.is_empty();
    t.got_result = !t.is_error;
    t.codex = Some(c);
    t
}

pub(crate) const ISOLATION_FEATURES_OFF: &[&str] = &["apps", "plugins", "memories", "hooks", "chronicle", "goals", "image_generation", "browser_use", "computer_use", "tool_suggest", "skill_search"];

/// Each argument is passed directly, including paths with spaces. No shell wraps the prompt.
pub(crate) fn command(cfg: &AgentConfig, cwd: &Path, add_dirs: &[PathBuf], model: &str, last: &Path, judge: bool) -> Command {
    let mut cmd = Command::new(&cfg.codex);
    cmd.current_dir(cwd).args(["exec", "--json", "-m", model, "-C"]).arg(cwd)
        .args(["--skip-git-repo-check", "-s", if judge { "read-only" } else { "workspace-write" }, "-o"]).arg(last)
        .args(["--ignore-user-config", "--ignore-rules", "--ephemeral", "-c", "web_search=\"disabled\"", "-c", "features.multi_agent=false"]);
    // Off: what the person's account or the client would add beyond the shell and the space.
    for f in ISOLATION_FEATURES_OFF { cmd.arg("-c").arg(format!("features.{f}=false")); }
    // Without it, Windows refuses every shell command once the user config is ignored.
    #[cfg(windows)]
    cmd.args(["-c", "windows.sandbox=\"elevated\""]);
    // The space is the only writable root: granting the temp folder to a new sandbox walks its
    // whole tree and stalls the first command.
    cmd.args(["-c", "sandbox_workspace_write.exclude_tmpdir_env_var=true", "-c", "sandbox_workspace_write.exclude_slash_tmp=true"]);
    if judge {
        cmd.args(["-c", "project_doc_max_bytes=0", "-c", "features.shell_tool=false", "-c", "features.apply_patch_freeform=false"]);
    }
    for d in add_dirs { cmd.arg("--add-dir").arg(d); }
    cmd.arg("-");
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy();
        if name.starts_with("CODEX_") || name.starts_with("CLAUDE") || name == "AI_AGENT" || name == "BAGGAGE" {
            cmd.env_remove(key);
        }
    }
    // A Codex home of its own, holding only a login made there: the person's home carries their
    // instructions, skills and plugins. Never read or copy credentials.
    if let Some(home) = &cfg.codex_home { cmd.env("CODEX_HOME", home); }
    git_env(&mut cmd, &cfg.empty_git_config);
    for (key, value) in [("GIT_AUTHOR_NAME", "Sam Rivera"), ("GIT_AUTHOR_EMAIL", "sam@example.invalid"), ("GIT_COMMITTER_NAME", "Sam Rivera"), ("GIT_COMMITTER_EMAIL", "sam@example.invalid")] {
        cmd.env(key, value);
    }
    #[cfg(unix)]
    { use std::os::unix::process::CommandExt; cmd.process_group(0); }
    cmd
}

fn stop(child: &mut Child) -> bool {
    #[cfg(windows)]
    let tree_stopped = Command::new("taskkill").args(["/PID", &child.id().to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false);
    #[cfg(unix)]
    let tree_stopped = Command::new("kill").args(["-KILL", "--", &format!("-{}", child.id())]).status().map(|s| s.success()).unwrap_or(false);
    #[cfg(not(any(windows, unix)))]
    let tree_stopped = false;
    let _ = child.kill();
    let _ = child.wait();
    tree_stopped
}

/// The sandbox makes a space's `.git` read-only, and any git folder it can find, and will not
/// reopen it: the agent could never commit. For the run, the repository moves beside the space,
/// reached by `GIT_DIR`, and comes back before any check reads it.
pub(crate) struct GitOutside { inside: PathBuf, pub(crate) outside: PathBuf, back: bool }

impl GitOutside {
    pub(crate) fn take(cwd: &Path) -> Res<Option<GitOutside>> {
        let inside = cwd.join(".git");
        if !inside.is_dir() { return Ok(None); }
        let name = cwd.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "space".into());
        let outside = cwd.with_file_name(format!("{name}.git-outside"));
        std::fs::rename(&inside, &outside).map_err(|e| format!("cannot move the space's .git beside it: {e}"))?;
        Ok(Some(GitOutside { inside, outside, back: false }))
    }
    pub(crate) fn restore(&mut self) -> Res<()> {
        if self.back { return Ok(()); }
        if self.inside.exists() { return Err(format!("the agent left a .git in the space; the repository stays at {}", self.outside.display())); }
        std::fs::rename(&self.outside, &self.inside).map_err(|e| format!("cannot move the repository back into the space: {e}"))?;
        self.back = true;
        Ok(())
    }
}

impl Drop for GitOutside {
    fn drop(&mut self) { let _ = self.restore(); }
}

/// Git for Windows does not read verbatim paths (`\\?\C:\...`).
fn plain(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s).to_string())
}

pub fn run(cfg: &AgentConfig, cwd: &Path, add_dirs: &[PathBuf], model: &str, prompt: &str, stream: &Path, judge: bool) -> Res<Trace> {
    let cwd = std::fs::canonicalize(cwd).map_err(|e| e.to_string())?;
    if let Some(parent) = stream.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    let stream = std::path::absolute(stream).map_err(|e| e.to_string())?;
    let last = stream.with_extension("last-message.txt");
    // A prior invocation's last message must never supply the new invocation's answer.
    if last.exists() { std::fs::remove_file(&last).map_err(|e| e.to_string())?; }
    let mut git_outside = if judge { None } else { GitOutside::take(&cwd)? };
    let mut dirs = add_dirs.to_vec();
    if let Some(g) = &git_outside { dirs.push(plain(&g.outside)); }
    let mut cmd = command(cfg, &cwd, &dirs, model, &last, judge);
    if let Some(g) = &git_outside { cmd.env("GIT_DIR", plain(&g.outside)).env("GIT_WORK_TREE", plain(&cwd)); }
    cmd.stdout(File::create(&stream).map_err(|e| e.to_string())?).stderr(File::create(stream.with_extension("stderr.txt")).map_err(|e| e.to_string())?).stdin(Stdio::piped());
    let start = Instant::now();
    let mut child = cmd.spawn().map_err(|e| format!("cannot start Codex: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("Codex stdin is absent")?;
    let bytes = prompt.as_bytes().to_vec();
    // A large prompt may fill the pipe before the CLI reads it. Keep the timeout active.
    let (sent, received) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = stdin.write_all(&bytes);
        drop(stdin);
        let _ = sent.send(result);
    });
    let mut failures = Vec::new();
    let exit = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s.code(),
            Ok(None) if start.elapsed() < cfg.timeout => std::thread::sleep(Duration::from_millis(50)),
            Ok(None) => { failures.push("Codex timed out".to_string()); if !stop(&mut child) { failures.push("process tree termination was not confirmed".into()); } break None; },
            Err(e) => { failures.push(format!("cannot wait for Codex: {e}")); if !stop(&mut child) { failures.push("process tree termination was not confirmed".into()); } break None; },
        }
    };
    if !matches!(received.recv_timeout(Duration::from_millis(200)), Ok(Ok(()))) {
        failures.push("cannot confirm the complete prompt reached Codex and stdin closed".into());
    }
    if let Some(g) = git_outside.as_mut() { if let Err(e) = g.restore() { failures.push(e); } }
    let last_text = std::fs::read_to_string(&last).ok();
    let mut t = parse_codex_stream(&stream, &cwd, last_text.as_deref(), exit);
    t.requested_model = model.into();
    t.duration_ms = start.elapsed().as_millis() as u64;
    if !failures.is_empty() {
        t.is_error = true;
        t.got_result = false;
        t.codex.as_mut().unwrap().errors.extend(failures);
    }
    write(&stream.with_extension("process.json"), &json!({"backend": "codex", "executable": cfg.codex, "arguments": cmd.get_args().map(|a| a.to_string_lossy().to_string()).collect::<Vec<_>>(), "requested_model": model, "prompt_sha256": sha256(prompt.as_bytes()), "exit_code": exit, "duration_ms": t.duration_ms, "errors": t.codex.as_ref().unwrap().errors}).to_string())?;
    Ok(t)
}

thread_local! {
    static JUDGE_STATE: std::cell::RefCell<Option<(PathBuf, usize)>> = const { std::cell::RefCell::new(None) };
}

pub fn set_judge_state(path: PathBuf) {
    JUDGE_STATE.with(|s| *s.borrow_mut() = Some((path, 0)));
}

pub fn judge(cfg: &AgentConfig, _cwd: &Path, prompt: &str, prompt_hash: String) -> Verdict {
    let dir = JUDGE_STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.as_mut().map(|(p, n)| { *n += 1; p.join(format!("judge-{n}")) })
    });
    let mut verdict = Verdict { yes: None, reason: String::new(), model: cfg.judge.clone(), prompt_hash, cost_usd: 0.0 };
    let Some(dir) = dir else { verdict.reason = "no private judge state directory configured".into(); return verdict; };
    let work = dir.join("workspace");
    let result = std::fs::create_dir_all(&work).map_err(|e| e.to_string())
        .and_then(|_| run(cfg, &work, &[], &cfg.judge, prompt, &dir.join("events.jsonl"), true));
    match result {
        Ok(t) => {
            let c = t.codex.as_ref().unwrap();
            if !t.got_result || c.items.iter().any(|i| !matches!(i["item"]["type"].as_str(), Some("agent_message" | "reasoning"))) || !c.unknown.is_empty() {
                verdict.reason = format!("judge rejected: failed, used a tool, or emitted an unknown item; {}", c.errors.join("; "));
            } else {
                let word = t.final_text.split(|c: char| !c.is_alphabetic()).find(|w| !w.is_empty()).unwrap_or("").to_uppercase();
                verdict.yes = match word.as_str() { "YES" => Some(true), "NO" => Some(false), _ => None };
                verdict.reason = clip(&one_line(&t.final_text), 300);
            }
        }
        Err(e) => verdict.reason = format!("judge did not start: {e}"),
    }
    verdict
}

#[cfg(test)]
mod tests;
