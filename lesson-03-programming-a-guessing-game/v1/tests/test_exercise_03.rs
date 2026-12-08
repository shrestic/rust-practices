mod common;

const EXE: &str = env!("CARGO_BIN_EXE_exercise_03_debug_game");

fn check(input: &str, want: &str) {
    assert_eq!(
        common::run(EXE, input),
        (want.to_string(), true),
        "input: {input:?}"
    );
}

#[test]
fn counts_valid_guesses_only() {
    check(
        "42\n10\nabc\n0\n90\n42\n7\n",
        "Too small!\nout of range\nToo big!\nYou win in 3!\n",
    );
}

#[test]
fn bounds_are_valid() {
    check("100\n1\n100\n", "Too small!\nYou win in 2!\n");
    check("50\n101\n", "out of range\nbye\n");
}

#[test]
fn eof_says_bye() {
    check("42\n", "bye\n");
    check("42\n1\n", "Too small!\nbye\n");
}
