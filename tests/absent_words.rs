//! A word that appears in no conversation has to be named: a list of partial matches
//! must not read as "this was done before".
mod common;
use common::Home;

fn home() -> Home {
    let home = Home::new();
    home.claude("s1", "/demo", &["the kalvo overlay drifts when the window resizes", "pinned the kalvo overlay"]);
    home.claude("s2", "/demo2", &["another overlay in the marvera panel", "moved the overlay"]);
    home
}

#[test]
fn a_word_that_appears_nowhere_is_named() {
    let home = home();
    let run = home.run(&["search", "custom1630 overlay", "--color", "never"]);
    assert!(
        run.out.contains("the word «custom1630» appears in no conversation searched"),
        "a word nobody wrote has to be said: {run:?}"
    );
}

#[test]
fn a_search_whose_words_are_all_there_says_nothing_of_the_kind() {
    let home = home();
    let run = home.run(&["search", "kalvo overlay", "--color", "never"]);
    assert_eq!(run.code, 0, "{run:?}");
    assert!(!run.out.contains("appears in no conversation searched"), "{run:?}");
}

#[test]
fn the_json_answer_carries_the_same_warning() {
    let home = home();
    let answer = home.json(&["search", "custom1630 overlay", "--json"]);
    let warnings = answer["hosts"][0]["coverage"]["warnings"].to_string();
    assert!(warnings.contains("custom1630"), "{warnings}");
}
