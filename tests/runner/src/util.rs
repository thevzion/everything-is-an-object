//! Small helpers: files, git, text. Everything here is deterministic.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub type Res<T> = Result<T, String>;

/// The fixed date every fixture commit carries, so a fixture always has the same commit ids.
pub const FIXTURE_DATE: &str = "2026-11-01T09:00:00+00:00";

pub fn write(path: &Path, content: &str) -> Res<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
    }
    fs::write(path, content.as_bytes()).map_err(|e| format!("write {}: {e}", path.display()))
}

pub fn read(path: &Path) -> String {
    // Line endings are normalized: a checkout may turn LF into CRLF, and the checks compare text.
    fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n")
}

/// The environment every git call shares, the harness's and the agent's: no global or system
/// configuration, so line endings, hooks and identity come from the fixture alone.
pub fn git_env(cmd: &mut Command, empty_config: &Path) {
    cmd.env("GIT_CONFIG_GLOBAL", empty_config);
    cmd.env("GIT_CONFIG_NOSYSTEM", "1");
    cmd.env("GIT_TERMINAL_PROMPT", "0");
}

pub struct Git {
    pub empty_config: PathBuf,
}

impl Git {
    pub fn run(&self, dir: &Path, args: &[&str]) -> Res<String> {
        self.run_env(dir, args, &[])
    }

    pub fn run_env(&self, dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Res<String> {
        let mut cmd = Command::new("git");
        cmd.current_dir(dir).args(args);
        git_env(&mut cmd, &self.empty_config);
        for (k, v) in env {
            cmd.env(k, v);
        }
        let out = cmd.output().map_err(|e| format!("git {:?}: {e}", args))?;
        if !out.status.success() {
            return Err(format!(
                "git {:?} in {}: {}",
                args,
                dir.display(),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
    }

    pub fn ok(&self, dir: &Path, args: &[&str]) -> bool {
        self.run(dir, args).is_ok()
    }

    /// A git call that only reads: git takes no optional lock and refreshes no index.
    pub fn read(&self, dir: &Path, args: &[&str]) -> Res<String> {
        self.run_env(dir, args, &[("GIT_OPTIONAL_LOCKS", "0")])
    }

    pub fn read_ok(&self, dir: &Path, args: &[&str]) -> bool {
        self.read(dir, args).is_ok()
    }

    /// `git init` with a fictional identity and the commit-msg hook of the setup prompt.
    pub fn init(&self, dir: &Path, name: &str, email: &str) -> Res<()> {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        self.run(dir, &["init", "-q", "-b", "main"])?;
        self.run(dir, &["config", "user.name", name])?;
        self.run(dir, &["config", "user.email", email])?;
        self.run(dir, &["config", "core.autocrlf", "false"])?;
        let hook = "#!/bin/sh\nt=$(git interpret-trailers --parse < \"$1\")\nprintf '%s\\n' \"$t\" | grep -q '^Why: .' &&\nprintf '%s\\n' \"$t\" | grep -Eq '^Source: (from-me|inferred)' && exit 0\necho \"commit refused: end the message with Why: and Source: in one trailer block\" >&2\nexit 1\n";
        write(&dir.join(".git/hooks/commit-msg"), hook)?;
        Ok(())
    }

    /// Commits everything with a fixed date, so the same fixture gives the same commit id.
    pub fn commit_all(&self, dir: &Path, message: &str) -> Res<String> {
        self.run(dir, &["add", "-A"])?;
        let env = [("GIT_AUTHOR_DATE", FIXTURE_DATE), ("GIT_COMMITTER_DATE", FIXTURE_DATE)];
        self.run_env(dir, &["commit", "-q", "--no-verify", "--allow-empty", "-m", message], &env)?;
        self.run(dir, &["rev-parse", "HEAD"])
    }

    /// Commits everything at a given day (09:00 UTC), so a fixture with a dated history has the
    /// same commit ids every time.
    pub fn commit_at(&self, dir: &Path, message: &str, day: &str) -> Res<String> {
        self.run(dir, &["add", "-A"])?;
        let when = format!("{day}T09:00:00+00:00");
        let env = [("GIT_AUTHOR_DATE", when.as_str()), ("GIT_COMMITTER_DATE", when.as_str())];
        self.run_env(dir, &["commit", "-q", "--no-verify", "--allow-empty", "-m", message], &env)?;
        self.run(dir, &["rev-parse", "HEAD"])
    }

    pub fn head(&self, dir: &Path) -> String {
        self.run(dir, &["rev-parse", "HEAD"]).unwrap_or_default()
    }
}

/// A commit after the fixture's base, with what a check needs.
#[derive(Debug, Clone)]
pub struct Commit {
    pub id: String,
    pub subject: String,
    pub body: String,
    pub trailers: String,
    pub files: Vec<String>,
}

pub fn commits_in(git: &Git, dir: &Path, range: &str) -> Res<Vec<Commit>> {
    let raw = git.run(dir, &["log", "--reverse", "--format=%H%x1f%s%x1f%B%x1e", range])?;
    let mut out = Vec::new();
    for rec in raw.split('\u{1e}') {
        let rec = rec.trim_matches(|c| c == '\n' || c == '\r');
        if rec.is_empty() {
            continue;
        }
        let parts: Vec<&str> = rec.splitn(3, '\u{1f}').collect();
        if parts.len() < 3 {
            continue;
        }
        let id = parts[0].to_string();
        let body = parts[2].to_string();
        let trailers = trailers_of(git, dir, &body);
        let files = git
            .run(dir, &["show", "--name-only", "--format=", &id])
            .unwrap_or_default()
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        out.push(Commit { id, subject: parts[1].to_string(), body, trailers, files });
    }
    Ok(out)
}

/// What `git interpret-trailers --parse` reads in a message, as the hook reads it.
pub fn trailers_of(git: &Git, dir: &Path, message: &str) -> String {
    use std::io::Write;
    let mut cmd = Command::new("git");
    cmd.current_dir(dir).args(["interpret-trailers", "--parse"]);
    git_env(&mut cmd, &git.empty_config);
    cmd.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped());
    let Ok(mut child) = cmd.spawn() else { return String::new() };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(message.as_bytes());
    }
    child
        .wait_with_output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

pub fn has_why_and_source(trailers: &str) -> bool {
    let why = trailers.lines().any(|l| l.starts_with("Why: ") && l.len() > 5);
    let source = trailers
        .lines()
        .any(|l| l.starts_with("Source: from-me") || l.starts_with("Source: inferred"));
    why && source
}

/// Every file under `dir`, as paths relative to `root` with forward slashes, sorted.
pub fn walk(root: &Path, dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if name == ".git" || name == "target" {
                continue;
            }
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(rel) = p.strip_prefix(root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out.sort();
    out
}

/// A header: the lines between the first two `---`, as key to values. A scalar is a list of one.
pub fn parse_header(text: &str) -> Option<(BTreeMap<String, Vec<String>>, String)> {
    let text = text.trim_start_matches('\u{feff}');
    let mut lines = text.lines();
    if lines.next()?.trim() != "---" {
        return None;
    }
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut last: Option<String> = None;
    let mut consumed = 1;
    let mut closed = false;
    for line in lines.by_ref() {
        consumed += 1;
        if line.trim() == "---" {
            closed = true;
            break;
        }
        let t = line.trim_end();
        if let Some(item) = t.trim_start().strip_prefix("- ") {
            if t.starts_with(' ') || t.starts_with('-') {
                if let Some(k) = &last {
                    map.entry(k.clone()).or_default().push(clean_value(item));
                }
                continue;
            }
        }
        if let Some((k, v)) = t.split_once(':') {
            if k.starts_with(' ') || k.contains(' ') {
                continue;
            }
            let k = k.trim().to_string();
            let v = strip_comment(v.trim());
            let vals: Vec<String> = if v.starts_with('[') && v.ends_with(']') {
                v[1..v.len() - 1]
                    .split(',')
                    .map(clean_value)
                    .filter(|s| !s.is_empty())
                    .collect()
            } else if v.is_empty() {
                Vec::new()
            } else {
                vec![clean_value(v)]
            };
            map.insert(k.clone(), vals);
            last = Some(k);
        }
    }
    if !closed {
        return None;
    }
    let body: String = text.lines().skip(consumed).collect::<Vec<_>>().join("\n");
    Some((map, body))
}

fn strip_comment(v: &str) -> &str {
    // A YAML comment starts with " #"; a question never contains one.
    match v.find(" #") {
        Some(i) => v[..i].trim_end(),
        None => v,
    }
}

fn clean_value(v: &str) -> String {
    let v = v.trim();
    let v = v.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(v);
    let v = v.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')).unwrap_or(v);
    v.trim().to_string()
}

pub fn first(h: &BTreeMap<String, Vec<String>>, key: &str) -> String {
    h.get(key).and_then(|v| v.first()).cloned().unwrap_or_default()
}

/// Lowercase words, punctuation removed: the unit of a verbatim comparison.
pub fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in text.chars() {
        let c = match c {
            '\u{2019}' | '\u{2018}' => '\'',
            _ => c,
        };
        if c.is_alphanumeric() || c == '\'' {
            cur.extend(c.to_lowercase());
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn norm(text: &str) -> String {
    words(text).join(" ")
}

/// The person's words are kept: five of their words in a row, or, for an object shorter than
/// five words, the whole object word for word.
pub fn keeps_words(said: &str, body: &str) -> bool {
    if shares_span(said, body, 5) {
        return true;
    }
    let b = words(body);
    !b.is_empty() && b.len() < 5 && format!(" {} ", norm(said)).contains(&format!(" {} ", b.join(" ")))
}

/// True when `body` holds `n` consecutive words of `said`, in order.
pub fn shares_span(said: &str, body: &str, n: usize) -> bool {
    let s = words(said);
    let b = norm(body);
    if s.len() < n {
        return false;
    }
    let padded = format!(" {b} ");
    s.windows(n).any(|w| padded.contains(&format!(" {} ", w.join(" "))))
}

/// Quoted passages of four words or more: in straight or curly double quotes, in guillemets,
/// and blockquote lines.
pub fn quotes(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in body.lines() {
        if let Some(q) = line.trim_start().strip_prefix('>') {
            let q = q.trim();
            if words(q).len() >= 4 {
                out.push(q.to_string());
            }
        }
    }
    let pairs = [('"', '"'), ('\u{201c}', '\u{201d}'), ('\u{ab}', '\u{bb}')];
    for (open, close) in pairs {
        let mut rest = body;
        while let Some(i) = rest.find(open) {
            let after = &rest[i + open.len_utf8()..];
            let Some(j) = after.find(close) else { break };
            let q = &after[..j];
            if words(q).len() >= 4 && !q.contains('\n') {
                out.push(q.trim().to_string());
            }
            rest = &after[j + close.len_utf8()..];
        }
    }
    out
}

pub fn contains_ci(hay: &str, needle: &str) -> bool {
    hay.to_lowercase().contains(&needle.to_lowercase())
}

pub fn clip(s: &str, max_chars: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut t: String = s.chars().take(max_chars).collect();
    t.push_str(" [...]");
    t
}

pub fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// SHA-256 of bytes, as lowercase hex (FIPS 180-4), so that every input of a run is hashed the
/// same way on every machine, with no dependency.
pub fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// SHA-256 of a file, or "none: missing" when it cannot be read.
pub fn sha256_file(path: &Path) -> String {
    match fs::read(path) {
        Ok(b) => sha256(&b),
        Err(_) => "none: missing".into(),
    }
}

/// A tar archive (ustar) of `files`, read from `dir` and named by their paths relative to it,
/// with fixed modes and dates, so the same files give the same bytes.
pub fn tar(dir: &Path, files: &[String]) -> Res<Vec<u8>> {
    let mut out = Vec::new();
    for f in files {
        let data = fs::read(dir.join(f)).map_err(|e| format!("tar {f}: {e}"))?;
        let mut h = [0u8; 512];
        let name = f.as_bytes();
        let (prefix, base) = if name.len() <= 100 {
            (&name[..0], name)
        } else {
            let cut = (0..name.len()).rev().find(|&i| name[i] == b'/' && name.len() - i - 1 <= 100 && i <= 155).ok_or(format!("tar {f}: the path is too long"))?;
            (&name[..cut], &name[cut + 1..])
        };
        h[..base.len()].copy_from_slice(base);
        h[100..108].copy_from_slice(b"0000644\0");
        h[108..116].copy_from_slice(b"0000000\0");
        h[116..124].copy_from_slice(b"0000000\0");
        h[124..136].copy_from_slice(format!("{:011o}\0", data.len()).as_bytes());
        h[136..148].copy_from_slice(b"00000000000\0");
        h[148..156].copy_from_slice(b"        ");
        h[156] = b'0';
        h[257..263].copy_from_slice(b"ustar\0");
        h[263..265].copy_from_slice(b"00");
        h[345..345 + prefix.len()].copy_from_slice(prefix);
        let sum: u32 = h.iter().map(|b| *b as u32).sum();
        h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
        out.extend_from_slice(&h);
        out.extend_from_slice(&data);
        out.resize(out.len().div_ceil(512) * 512, 0);
    }
    out.resize(out.len() + 1024, 0);
    Ok(out)
}

/// The time now, UTC, as `YYYY-MM-DDTHH:MM:SSZ`.
pub fn now_utc() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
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
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", if m <= 2 { y + 1 } else { y }, m, d, rem / 3600, (rem % 3600) / 60, rem % 60)
}

/// The 95% Wilson interval of k successes in n, as whole percents.
pub fn wilson(k: usize, n: usize) -> (u32, u32) {
    if n == 0 {
        return (0, 100);
    }
    let (k, n, z) = (k as f64, n as f64, 1.96_f64);
    let p = k / n;
    let d = 1.0 + z * z / n;
    let c = (p + z * z / (2.0 * n)) / d;
    let h = z * ((p * (1.0 - p) / n) + z * z / (4.0 * n * n)).sqrt() / d;
    (((c - h).max(0.0) * 100.0).round() as u32, ((c + h).min(1.0) * 100.0).round() as u32)
}

/// A count with its 95% Wilson interval: "4/5 (38-96%)".
pub fn count_ci(k: usize, n: usize) -> String {
    let (lo, hi) = wilson(k, n);
    format!("{k}/{n} ({lo}-{hi}%)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_the_standard_vectors() {
        assert_eq!(sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    }

    #[test]
    fn wilson_intervals() {
        assert_eq!(wilson(4, 5), (38, 96));
        assert_eq!(wilson(5, 5), (57, 100));
        assert_eq!(wilson(0, 5), (0, 43));
        assert_eq!(count_ci(2, 5), "2/5 (12-77%)");
    }

    #[test]
    fn header_scalars_lists_and_comments() {
        let t = "---\ntype: goal\nmodel: goals@0.1 # a comment\nserves:\n  - objects/a.md\n  - objects/b.md\ndraws-on: [x.md, y.md]\nquestion: \"What do we want now, and how will we know?\"\n---\nBody\n";
        let (h, body) = parse_header(t).unwrap();
        assert_eq!(first(&h, "type"), "goal");
        assert_eq!(first(&h, "model"), "goals@0.1");
        assert_eq!(h["serves"], vec!["objects/a.md", "objects/b.md"]);
        assert_eq!(h["draws-on"], vec!["x.md", "y.md"]);
        assert_eq!(first(&h, "question"), "What do we want now, and how will we know?");
        assert_eq!(body.trim(), "Body");
    }

    #[test]
    fn spans_and_quotes() {
        let said = "I want to run 10 km by June, because I get out of breath.";
        assert!(shares_span(said, "Run: I want to run 10 km by June.", 5));
        assert!(!shares_span(said, "Running ten kilometres before summer.", 5));
        assert!(keeps_words("because takeaway eats my budget", "Takeaway eats my budget."));
        assert!(!keeps_words("because takeaway eats my budget", "Takeaway costs too much."));
        let q = quotes("He said \"three easy runs a week\" and\n> one long run on Sunday\n");
        assert_eq!(q.len(), 2);
    }
}
