mod common;

const EXE: &str = env!("CARGO_BIN_EXE_exercise_02_fix_compile_errors");

fn expected(guess: &str, verdict: &str) -> String {
    format!("Guess the number!\nPlease input your guess.\nYou guessed: {guess}\n{verdict}\n")
}

#[test]
fn too_big() {
    let (out, ok) = common::run_with_input(EXE, "50\n");
    assert!(ok);
    assert_eq!(out, expected("50", "Too big!"));
}

#[test]
fn too_small_with_spaces() {
    let (out, ok) = common::run_with_input(EXE, "   7  \n");
    assert!(ok);
    assert_eq!(out, expected("7", "Too small!"));
}

#[test]
fn win() {
    let (out, ok) = common::run_with_input(EXE, "42\n");
    assert!(ok);
    assert_eq!(out, expected("42", "You win!"));
}
