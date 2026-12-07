use std::process::Command;

#[test]
fn prints_expected_lines() {
    let output = Command::new(env!("CARGO_BIN_EXE_exercise_01_basic"))
        .output()
        .expect("failed to run exercise_01_basic");
    assert!(
        output.status.success(),
        "exercise_01_basic exited with an error:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Hello, world!\nI am learning Rust.\nRust is compiled ahead of time.\n"
    );
}
