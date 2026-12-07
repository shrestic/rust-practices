mod common;

const EXE: &str = env!("CARGO_BIN_EXE_exercise_04_refactor_and_count");

#[test]
fn counts_only_number_guesses() {
    let game = common::play(EXE, &["abc", "", "x1"], true);
    assert!(
        game.won && game.exited_ok,
        "phải thắng và thoát bình thường, output:\n{}",
        game.transcript
    );
    let want = format!("You win!\nGuesses: {}\n", game.search_guesses);
    assert!(
        game.transcript.ends_with(&want),
        "cuối output phải là:\n{want}output thật:\n{}",
        game.transcript
    );
}

#[test]
fn first_guess_right_counts_one() {
    // 0 luôn nhỏ hơn số bí mật: tính là 1 lần đoán
    let game = common::play(EXE, &["0"], true);
    let want = format!("You win!\nGuesses: {}\n", game.search_guesses + 1);
    assert!(
        game.transcript.ends_with(&want),
        "đoán 0 cũng là 1 lần đoán hợp lệ. Cuối output phải là:\n{want}output thật:\n{}",
        game.transcript
    );
}
