use super::*;

const SUCCESS: &str = include_str!("fixtures/success.jsonl");

#[test]
fn the_repository_moves_beside_the_space_and_comes_back() {
    let e = crate::selftest::env("codex-git-outside");
    let space = e.tmp.join("home");
    std::fs::create_dir_all(space.join(".git")).unwrap();
    std::fs::write(space.join(".git").join("HEAD"), "ref: refs/heads/main\n").unwrap();
    let mut g = GitOutside::take(&space).unwrap().unwrap();
    assert!(!space.join(".git").exists() && g.outside.join("HEAD").exists());
    g.restore().unwrap();
    assert!(space.join(".git").join("HEAD").exists() && !e.tmp.join("home.git-outside").exists());
    // A .git the agent left in the space is never overwritten: the run says so.
    let mut g = GitOutside::take(&space).unwrap().unwrap();
    std::fs::create_dir_all(space.join(".git")).unwrap();
    assert!(g.restore().is_err());
    assert!(e.tmp.join("home.git-outside").join("HEAD").exists());
    assert!(GitOutside::take(&e.tmp.join("no-repo")).unwrap().is_none());
}

fn parse(name: &str, text: &str, last: Option<&str>, exit: Option<i32>) -> Trace {
    let e = crate::selftest::env(&format!("codex-{name}"));
    let path = e.tmp.join("events.jsonl");
    write(&path, text).unwrap();
    parse_codex_stream(&path, Path::new("/fixture/space"), last, exit)
}

#[test]
fn success_keeps_order_native_items_and_usage_without_double_counting() {
    let t = parse("success", SUCCESS, Some("Done.\n"), Some(0));
    assert!(t.got_result && !t.is_error);
    assert_eq!(t.model, "", "a thread id is not a model id");
    assert_eq!(t.first_text(), "I will revise the note.");
    assert_eq!(t.first_write_index(), Some(2));
    assert_eq!(t.count_tool("command_execution"), 1);
    assert_eq!(t.count_tool("file_change"), 2, "one write per changed path");
    assert_eq!(t.events.len(), 6, "started and updated items are merged");
    assert!(matches!(&t.events[4], Event::Text(s) if s == "The edit is underway."));
    assert_eq!((t.tokens_in, t.tokens_cache_read, t.tokens_cache_write, t.tokens_out), (100, 40, 5, 20));
    assert_eq!(t.input_tokens(), 100, "cached tokens are already part of input");
    assert_eq!(t.turns, 0, "do not invent Claude's num_turns");
    assert!(t.utilization.is_none());
    let c = t.codex.as_ref().unwrap();
    assert_eq!(c.usage.len(), 1);
    assert_eq!(c.usage[0]["reasoning_output_tokens"], 7);
    assert_eq!(c.items[2]["first_line"], 8);
    assert_eq!(c.items[2]["item"]["changes"][1]["kind"], "delete");
    assert!(c.order_known);
    let measures = crate::trials::common_measures(&t);
    assert_eq!(measures[0].1, "2", "two native tool items, despite two changed paths");
    assert!(measures[1..].iter().all(|(_, v)| v == "not measured"));
}

#[test]
fn failed_and_truncated_turns_never_supply_a_result() {
    for (name, stream) in [("failed", include_str!("fixtures/failed.jsonl")), ("truncated", include_str!("fixtures/truncated.jsonl"))] {
        let t = parse(name, stream, Some("I will try."), Some(0));
        assert!(!t.got_result && t.is_error);
        assert!(!t.events.is_empty(), "partial evidence stays readable");
    }
}

#[test]
fn tool_errors_are_distinct_from_process_failure() {
    let t = parse("tool-errors", include_str!("fixtures/tool-errors.jsonl"), Some("No file was changed."), Some(0));
    assert!(t.got_result && !t.is_error);
    assert_eq!(t.events.iter().filter(|e| matches!(e, Event::ToolError(_))).count(), 2);
    assert_eq!(t.first_write_index(), Some(0), "a failed write is still an attempt");
}

#[test]
fn web_search_is_one_tool_and_a_setting_violation() {
    let t = parse("web", include_str!("fixtures/web.jsonl"), Some("Done."), Some(0));
    assert_eq!(t.count_tool("web_search"), 1);
    assert!(!t.got_result && t.is_error);
    assert!(t.codex.unwrap().errors.iter().any(|e| e.contains("no-network")));
}

#[test]
fn process_failure_missing_final_and_disagreement_cannot_pass() {
    for (name, last, exit) in [("exit", Some("Done."), Some(1)), ("timeout", Some("Done."), None), ("missing", None, Some(0)), ("disagreement", Some("Different."), Some(0))] {
        let t = parse(name, SUCCESS, last, exit);
        assert!(!t.got_result && t.is_error);
    }
    let t = parse("top-error", &format!("{SUCCESS}\n{{\"type\":\"error\",\"message\":\"fatal\"}}\n"), Some("Done."), Some(0));
    assert!(!t.got_result && t.is_error);
}

#[test]
fn a_new_unfinished_turn_invalidates_an_earlier_completion() {
    let t = parse("new-turn", &format!("{SUCCESS}\n{{\"type\":\"turn.started\"}}\n"), Some("Done."), Some(0));
    assert!(!t.got_result);
}

#[test]
fn completed_turns_accumulate_usage_even_with_equal_counts() {
    let extra = "{\"type\":\"turn.started\"}\n{\"type\":\"turn.completed\",\"usage\":{\"input_tokens\":100,\"output_tokens\":20}}\n";
    let t = parse("two-turns", &format!("{SUCCESS}{extra}"), Some("Done."), Some(0));
    assert!(t.got_result);
    assert_eq!(t.tokens_in, 200);
    assert_eq!(t.tokens_out, 40);
}

#[test]
fn late_writes_and_unknown_events_do_not_claim_fine_order() {
    let stream = SUCCESS.lines().filter(|l| !l.contains("item.started") || !l.contains("file_change")).collect::<Vec<_>>().join("\n");
    let t = parse("late-write", &stream, Some("Done."), Some(0));
    assert!(t.got_result);
    assert!(!t.order_known());
    let t = parse("future", &format!("{SUCCESS}\n{{\"type\":\"future.event\",\"detail\":42}}\n"), Some("Done."), Some(0));
    assert!(!t.order_known());
    assert_eq!(t.codex.unwrap().unknown.len(), 1);
}

#[test]
fn changes_are_relative_and_escaping_paths_are_flagged() {
    assert_eq!(change_path("/fixture/space/objects/a.md", Path::new("/fixture/space")), ("objects/a.md".into(), false));
    assert_eq!(change_path("../elsewhere/a.md", Path::new("/fixture/space")), ("/fixture/elsewhere/a.md".into(), true));
    assert_eq!(change_path("C:\\fixture\\space\\objects\\a.md", Path::new("C:/fixture/space")), ("objects/a.md".into(), false));
    let stream = SUCCESS.replace("objects/note.md", "../outside.md");
    let t = parse("outside", &stream, Some("Done."), Some(0));
    assert!(t.codex.unwrap().warnings.iter().any(|w| w.contains("outside space")));
}

#[test]
fn command_keeps_arguments_separate_and_stdin_as_the_prompt() {
    let e = crate::selftest::env("codex-command");
    let cwd = Path::new("space with spaces");
    let last = Path::new("private state/last.txt");
    let cmd = command(&e.cfg, cwd, &[PathBuf::from("allowed folder")], "model-id", last, false);
    let args = cmd.get_args().map(|a| a.to_string_lossy().to_string()).collect::<Vec<_>>();
    assert_eq!(&args[..13], &["exec", "--json", "-m", "model-id", "-C", "space with spaces", "--skip-git-repo-check", "-s", "workspace-write", "-o", "private state/last.txt", "--ignore-user-config", "--ignore-rules"]);
    assert_eq!(args.last().unwrap(), "-");
    assert!(args.windows(2).any(|a| a == ["--add-dir", "allowed folder"]));
    assert!(!args.iter().any(|a| a.contains("append-system-prompt")));
    assert!(!cmd.get_envs().any(|(k, v)| k == "CODEX_HOME" && v.is_some()));
    assert!(args.iter().any(|a| a == "features.apps=false") && args.iter().any(|a| a == "features.plugins=false"));
    assert!(args.iter().any(|a| a == "sandbox_workspace_write.exclude_tmpdir_env_var=true"));
    let judge = command(&e.cfg, cwd, &[], "judge-id", last, true);
    let args = judge.get_args().map(|a| a.to_string_lossy().to_string()).collect::<Vec<_>>();
    assert!(args.iter().any(|a| a == "read-only"));
    assert!(args.iter().any(|a| a == "project_doc_max_bytes=0"));
}

#[test]
fn defaults_and_explicit_backend_choices_do_not_change_claude() {
    let e = crate::selftest::env("codex-defaults");
    let cfg = crate::config(&[], &e.tmp);
    assert_eq!((cfg.backend, cfg.judge_backend), (Backend::Claude, Backend::Claude));
    assert_eq!((cfg.model.as_str(), cfg.judge.as_str()), ("sonnet", "haiku"));
    let home = e.tmp.join("codex home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("auth.json"), "{}").unwrap();
    let home_arg = home.to_string_lossy().to_string();
    let args = ["--backend", "codex", "--codex", "cli with spaces", "--model", "agent-id", "--judge", "judge-id", "--codex-home", &home_arg].map(String::from);
    let cfg = crate::config(&args, &e.tmp);
    assert_eq!((cfg.backend, cfg.judge_backend), (Backend::Codex, Backend::Codex));
    assert_eq!((cfg.codex.as_str(), cfg.model.as_str(), cfg.judge.as_str()), ("cli with spaces", "agent-id", "judge-id"));
    let cmd = command(&cfg, Path::new("space"), &[], "agent-id", Path::new("last.txt"), false);
    assert!(cmd.get_envs().any(|(k, v)| k == "CODEX_HOME" && v == Some(home.as_os_str())));
    let cfg = crate::config(&["--judge-backend".into(), "codex".into(), "--codex-home".into(), home_arg.clone()], &e.tmp);
    assert_eq!((cfg.backend, cfg.judge_backend), (Backend::Claude, Backend::Codex));
    assert!(Backend::parse("other").is_err());
}

fn fake_cli() -> &'static PathBuf {
    static CLI: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    CLI.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("codex-transport-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("fake.rs");
        write(&source, include_str!("fixtures/fake-cli.rs")).unwrap();
        let exe = dir.join(if cfg!(windows) { "fake codex.exe" } else { "fake codex" });
        let output = Command::new("rustc").arg(&source).args(["--edition", "2021", "-o"]).arg(&exe).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        exe
    })
}

#[test]
fn transport_sends_literal_utf8_stdin_and_keeps_outputs_outside_space() {
    let exe = fake_cli();
    let mut e = crate::selftest::env("codex-transport");
    e.cfg.codex = exe.to_string_lossy().into();
    e.cfg.timeout = Duration::from_secs(5);
    let space = e.tmp.join("space with spaces");
    std::fs::create_dir_all(&space).unwrap();
    write(&space.join("AGENTS.md"), "Native fixture instructions.\n").unwrap();
    let stream = e.tmp.join("private state/events.jsonl");
    let prompt = "Write café.\nLiteral: `test` $(never execute) ; & ' \"";
    let t = run(&e.cfg, &space, &[], "fake-ok", prompt, &stream, false).unwrap();
    assert!(t.got_result, "{:?}", t.codex);
    assert_eq!(read(&stream.with_extension("last-message.stdin.txt")), prompt);
    assert!(read(&stream.with_extension("stderr.txt")).contains("fake CLI stderr"));
    assert!(read(&stream).contains("turn.completed"));
    assert_eq!(walk(&space, &space), vec!["AGENTS.md"]);
    assert_eq!(t.requested_model, "fake-ok");
    assert!(read(&stream.with_extension("process.json")).contains("prompt_sha256"));
}

#[test]
fn transport_records_nonzero_exit_and_timeout_with_partial_stream() {
    let exe = fake_cli();
    let mut e = crate::selftest::env("codex-process-errors");
    e.cfg.codex = exe.to_string_lossy().into();
    e.cfg.timeout = Duration::from_secs(5);
    let stream = e.tmp.join("events.jsonl");
    let t = run(&e.cfg, &e.tmp, &[], "fake-exit", "prompt", &stream, false).unwrap();
    assert!(!t.got_result);
    assert_eq!(t.codex.unwrap().exit_code, Some(7));
    e.cfg.timeout = Duration::from_millis(200);
    let t = run(&e.cfg, &e.tmp, &[], "fake-timeout", "prompt", &stream, false).unwrap();
    assert!(!t.got_result);
    assert!(t.duration_ms < 5000);
    assert!(read(&stream).contains("turn.started"));
    assert!(!stream.with_extension("last-message.txt").exists(), "the previous final reply was removed");
    assert!(t.codex.unwrap().errors.iter().any(|e| e.contains("timed out")));
}

#[test]
fn judge_uses_neutral_workspace_and_rejects_tool_use() {
    let exe = fake_cli();
    let mut e = crate::selftest::env("codex-judge");
    e.cfg.codex = exe.to_string_lossy().into();
    e.cfg.judge_backend = Backend::Codex;
    e.cfg.judge = "fake-ok".into();
    e.cfg.timeout = Duration::from_secs(5);
    set_judge_state(e.tmp.join("private-judges"));
    let verdict = crate::agent::judge(&e.cfg, &e.tmp, "Is it true?", "Material");
    assert_eq!(verdict.yes, Some(true));
    assert_eq!(verdict.prompt_hash, crate::agent::judge_prompt_hash());
    assert!(walk(&e.tmp, &e.tmp.join("private-judges/judge-1/workspace")).is_empty());
    e.cfg.judge = "fake-tool-judge".into();
    let verdict = crate::agent::judge(&e.cfg, &e.tmp, "Is it true?", "Material");
    assert_eq!(verdict.yes, None);
    assert!(verdict.reason.contains("judge rejected"));
}

#[test]
fn generated_views_show_codex_models_and_unknown_costs() {
    let e = crate::selftest::env("codex-views");
    for n in 1..=5 {
        write(&e.tmp.join(format!("tests/runs/02-reuse/run-{n}.md")), "---\ntype: result\ntrial: 02-reuse\nbatch: 9\nagent: gpt-synthetic\nbackend: codex\noutcome: pass\noutcome-checks: pass\nchecks: R1 pass\nkinds: R1 outcome\ncost-usd: unknown\njudge-cost-usd: unknown\ntokens-in: 100\ntokens-cache-read: 40\ntokens-cache-write: 5\ntokens-out: 20\n---\n").unwrap();
    }
    let (matrix, _) = crate::matrix::matrix(&e.tmp, &[], Some("9")).unwrap();
    assert!(matrix.contains("Gpt-synthetic, convention"));
    assert!(matrix.contains("passed on gpt-synthetic"));
    assert!(matrix.contains("cost not reported"));
    let (table, detail) = crate::record::table(&e.tmp, &[]).unwrap();
    assert!(table.contains("cost not reported"));
    assert!(detail.contains("cost not reported"));
    assert!(crate::ladder::spent(&crate::ladder::seen(&e.tmp.join("tests/runs"), "9")).is_infinite(), "unknown cost cannot supply free credit to the ladder");
}
