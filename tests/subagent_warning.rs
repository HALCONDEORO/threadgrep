//! A search that leaves subagent transcripts out has to say so: a "no match" that
//! never looked at them is not a "no match".
mod common;
use common::Home;

#[test]
fn a_search_without_subagents_says_how_many_it_left_out() {
    let home = Home::new();
    home.claude("s1", "/demo", &["the zorvalo overlay is wrong", "fixed the zorvalo overlay"]);
    home.write(
        ".claude/projects/p/s1/subagents/agent-beltro.jsonl",
        common::claude("/demo", &["check the marvera threshold", "the marvera threshold is 12"]),
    );
    let run = home.run(&["search", "marvera threshold", "--color", "never"]);
    assert_eq!(run.code, 1, "nothing to find without the subagents: {run:?}");
    assert!(
        run.out.contains("subagent conversations are not searched") && run.out.contains("--subagents"),
        "a search that left subagents out has to say it: {run:?}"
    );
}

#[test]
fn a_search_that_asks_for_subagents_does_not_warn() {
    let home = Home::new();
    home.claude("s1", "/demo", &["the zorvalo overlay is wrong", "fixed the zorvalo overlay"]);
    home.write(
        ".claude/projects/p/s1/subagents/agent-beltro.jsonl",
        common::claude("/demo", &["check the marvera threshold", "the marvera threshold is 12"]),
    );
    let run = home.run(&["search", "marvera threshold", "--subagents", "--color", "never"]);
    assert_eq!(run.code, 0, "{run:?}");
    assert!(!run.out.contains("subagent conversations are not searched"), "{run:?}");
}
