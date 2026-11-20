// A local transport double. It has no model and makes no network request.
use std::io::{Read, Write};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |key: &str| args.iter().position(|a| a == key).map(|i| args[i + 1].clone()).unwrap();
    assert_eq!(args[0], "exec");
    assert_eq!(args.last().unwrap(), "-");
    let last = PathBuf::from(value("-o"));
    let model = value("-m");
    let mut prompt = String::new();
    std::io::stdin().read_to_string(&mut prompt).unwrap();
    std::fs::write(last.with_extension("stdin.txt"), prompt).unwrap();
    eprintln!("fake CLI stderr");
    println!("{{\"type\":\"turn.started\"}}");
    if model == "fake-timeout" {
        std::io::stdout().flush().unwrap();
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
    if model == "fake-tool-judge" {
        println!("{{\"type\":\"item.completed\",\"item\":{{\"id\":\"tool\",\"type\":\"command_execution\",\"command\":\"git status\",\"status\":\"completed\",\"exit_code\":0}}}}");
    }
    println!("{{\"type\":\"item.completed\",\"item\":{{\"id\":\"answer\",\"type\":\"agent_message\",\"text\":\"YES synthetic answer.\"}}}}");
    println!("{{\"type\":\"turn.completed\",\"usage\":{{\"input_tokens\":10,\"output_tokens\":4}}}}");
    std::fs::write(last, "YES synthetic answer.\n").unwrap();
    if model == "fake-exit" { std::process::exit(7); }
}
