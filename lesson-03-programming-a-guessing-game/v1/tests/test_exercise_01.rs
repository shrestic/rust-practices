mod common;

const EXE: &str = env!("CARGO_BIN_EXE_exercise_01_basic");

#[test]
fn starts_with_title_and_never_prints_the_secret() {
    let game = common::play(EXE, &[], true);
    assert!(
        game.transcript
            .starts_with("Guess the number!\nPlease input your guess.\n"),
        "phải mở đầu bằng 2 dòng của sách, output:\n{}",
        game.transcript
    );
    assert!(
        !game.transcript.contains("secret number"),
        "bản cuối không được in số bí mật, output:\n{}",
        game.transcript
    );
}

#[test]
fn wins_by_guessing_and_stops_after_win() {
    let game = common::play(EXE, &[], true);
    assert!(
        game.won,
        "chưa thấy dòng You win!, output:\n{}",
        game.transcript
    );
    assert!(
        !game.prompt_after_win,
        "thắng rồi mà vẫn hỏi tiếp (thiếu break?), output:\n{}",
        game.transcript
    );
    assert!(
        game.exited_ok,
        "game không thoát bình thường, output:\n{}",
        game.transcript
    );
    assert!(
        game.transcript.ends_with("You win!\n"),
        "dòng cuối phải là You win!, output:\n{}",
        game.transcript
    );
}

#[test]
fn hints_are_too_small_or_too_big() {
    // 0 luôn nhỏ hơn số bí mật (1..=100)
    let game = common::play(EXE, &["0"], true);
    assert!(
        game.transcript.contains("You guessed: 0\nToo small!\n"),
        "đoán 0 thì phải in You guessed: 0 rồi Too small!, output:\n{}",
        game.transcript
    );
}

#[test]
fn non_number_asks_again_instead_of_crashing() {
    let game = common::play(EXE, &["foo", "  quit  "], true);
    assert!(
        game.transcript.starts_with(
            "Guess the number!\nPlease input your guess.\nPlease input your guess.\nPlease input your guess.\n"
        ),
        "gõ chữ thì phải hỏi lại ngay, không in gì khác, output:\n{}",
        game.transcript
    );
    assert!(
        game.won && game.exited_ok,
        "vẫn phải thắng được sau khi gõ chữ, output:\n{}",
        game.transcript
    );
}
