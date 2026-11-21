//! Durable attempt limits for backends without a reported dollar cost.
use crate::util::*;
use serde_json::json;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct Budget {
    dir: PathBuf,
    max_runs: usize,
    max_invocations: usize,
}

impl Budget {
    pub fn open(dir: &Path, max_runs: usize, max_invocations: usize) -> Res<Self> {
        if max_runs == 0 || max_invocations == 0 { return Err("attempt limits must be above zero".into()); }
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        Ok(Self { dir: dir.into(), max_runs, max_invocations })
    }

    fn limit(&self, kind: &str) -> usize {
        if kind == "runs" { self.max_runs } else { self.max_invocations }
    }

    pub fn remaining(&self, kind: &str) -> usize {
        let used = std::fs::read_dir(self.dir.join(kind)).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".json")).count();
        self.limit(kind).saturating_sub(used)
    }

    /// An atomic file creation reserves a slot before launch. Failed and interrupted attempts
    /// retain their slot; another runner or a restart cannot silently replenish the allowance.
    pub fn reserve(&self, kind: &str, backend: &str, model: &str) -> Res<()> {
        let dir = self.dir.join(kind);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        for slot in 1..=self.limit(kind) {
            match OpenOptions::new().write(true).create_new(true).open(dir.join(format!("{slot:06}.json"))) {
                Ok(mut file) => {
                    let entry = json!({"kind": kind, "backend": backend, "requested_model": model, "started": now_utc(), "pid": std::process::id(), "max_runs": self.max_runs, "max_invocations": self.max_invocations});
                    file.write_all(entry.to_string().as_bytes()).map_err(|e| e.to_string())?;
                    file.sync_all().map_err(|e| e.to_string())?;
                    return Ok(());
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {},
                Err(e) => return Err(format!("cannot reserve {kind}: {e}")),
            }
        }
        Err(format!("{kind} limit reached ({}); attempts stay counted after restart", self.limit(kind)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_attempts_and_parallel_reservations_keep_the_limit() {
        let e = crate::selftest::env("codex-budget");
        let dir = e.tmp.join("budget");
        let budget = Budget::open(&dir, 2, 3).unwrap();
        let successes = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..8).map(|_| { let b = &budget; scope.spawn(move || b.reserve("invocations", "codex", "synthetic").is_ok()) }).collect();
            handles.into_iter().map(|h| h.join().unwrap()).filter(|ok| *ok).count()
        });
        assert_eq!(successes, 3);
        let resumed = Budget::open(&dir, 2, 3).unwrap();
        assert_eq!(std::fs::read_dir(dir.join("invocations")).unwrap().count(), 3);
        assert_eq!(resumed.remaining("invocations"), 0);
        assert!(resumed.reserve("invocations", "codex", "synthetic").is_err());
        assert!(resumed.reserve("runs", "codex", "synthetic").is_ok());
        assert_eq!(resumed.remaining("runs"), 1);
    }
}
