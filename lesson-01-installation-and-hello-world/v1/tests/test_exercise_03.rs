use std::process::Command;

#[test]
fn prints_expected_lines() {
    let output = Command::new(env!("CARGO_BIN_EXE_exercise_03_fix_semicolon_and_brace"))
        .output()
        .expect("failed to run exercise_03_fix_semicolon_and_brace");
    assert!(
        output.status.success(),
        "exercise_03_fix_semicolon_and_brace exited with an error:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Hello, world!\nStatements end with a semicolon.\n"
    );
}
