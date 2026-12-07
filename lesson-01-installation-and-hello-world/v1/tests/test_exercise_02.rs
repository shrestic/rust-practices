use std::process::Command;

#[test]
fn prints_expected_lines() {
    let output = Command::new(env!("CARGO_BIN_EXE_exercise_02_fix_missing_bang"))
        .output()
        .expect("failed to run exercise_02_fix_missing_bang");
    assert!(
        output.status.success(),
        "exercise_02_fix_missing_bang exited with an error:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Hello, world!\nprintln! is a macro, not a function.\n"
    );
}
