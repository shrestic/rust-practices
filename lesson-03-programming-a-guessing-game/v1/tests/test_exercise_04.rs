mod common;

const EXE: &str = env!("CARGO_BIN_EXE_exercise_04_computer_guesses");

fn check(input: &str, want: &str) {
    assert_eq!(
        common::run(EXE, input),
        (want.to_string(), true),
        "input: {input:?}"
    );
}

#[test]
fn finds_the_number() {
    check(" correct \n", "guess: 50\nfound 50 in 1 tries\n");
    check(
        "higher\nlower\ncorrect\n",
        "guess: 50\nguess: 75\nguess: 62\nfound 62 in 3 tries\n",
    );
}

#[test]
fn bad_answer_repeats_same_guess() {
    check(
        "what\ncorrect\n",
        "guess: 50\nsay higher, lower or correct\nguess: 50\nfound 50 in 1 tries\n",
    );
}

#[test]
fn detects_cheating_at_both_ends() {
    check(
        &"lower\n".repeat(20),
        "guess: 50\nguess: 25\nguess: 12\nguess: 6\nguess: 3\nguess: 1\nyou are cheating\n",
    );
    check(
        &"higher\n".repeat(20),
        "guess: 50\nguess: 75\nguess: 88\nguess: 94\nguess: 97\nguess: 99\nguess: 100\nyou are cheating\n",
    );
}

#[test]
fn eof_says_bye() {
    check("", "guess: 50\nbye\n");
}
