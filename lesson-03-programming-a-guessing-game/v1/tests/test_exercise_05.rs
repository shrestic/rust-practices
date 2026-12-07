mod common;

const EXE: &str = env!("CARGO_BIN_EXE_exercise_05_eof_and_range");
const RANGE_MSG: &str = "Please type a number between 1 and 100.\n";

#[test]
fn eof_right_away_says_bye() {
    let game = common::play(EXE, &[], false);
    assert_eq!(
        game.transcript, "Guess the number!\nPlease input your guess.\nBye!\n",
        "stdin đóng ngay từ đầu"
    );
    assert!(game.exited_ok, "phải thoát với exit code 0");
}

#[test]
fn eof_after_some_input_says_bye() {
    let game = common::play(EXE, &["hello", "0"], false);
    assert!(
        game.transcript
            .ends_with("Please input your guess.\nBye!\n"),
        "gặp EOF giữa chừng cũng phải in Bye! rồi thoát, output:\n{}",
        game.transcript
    );
    assert!(game.exited_ok);
}

#[test]
fn out_of_range_is_rejected() {
    let game = common::play(EXE, &["0", "101", "4294967295"], true);
    let want = format!(
        "Guess the number!\nPlease input your guess.\n{RANGE_MSG}Please input your guess.\n{RANGE_MSG}Please input your guess.\n{RANGE_MSG}Please input your guess.\n"
    );
    assert!(
        game.transcript.starts_with(&want),
        "số ngoài 1..=100 phải in thông báo rồi hỏi lại (không in You guessed), output:\n{}",
        game.transcript
    );
    assert!(
        game.won && game.exited_ok,
        "vẫn phải thắng được, output:\n{}",
        game.transcript
    );
}

#[test]
fn bounds_1_and_100_are_valid() {
    let game = common::play(EXE, &["1", "100"], false);
    assert!(
        game.transcript.contains("You guessed: 1\n")
            && game.transcript.contains("You guessed: 100\n"),
        "1 và 100 nằm trong khoảng, phải được nhận, output:\n{}",
        game.transcript
    );
    assert!(
        !game.transcript.contains(RANGE_MSG),
        "1 và 100 không được báo ngoài khoảng"
    );
}
