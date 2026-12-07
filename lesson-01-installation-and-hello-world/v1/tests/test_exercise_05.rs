use std::process::Command;

#[test]
fn prints_expected_lines() {
    let output = Command::new(env!("CARGO_BIN_EXE_exercise_05_refactor_to_rustfmt_style"))
        .output()
        .expect("failed to run exercise_05_refactor_to_rustfmt_style");
    assert!(
        output.status.success(),
        "exercise_05_refactor_to_rustfmt_style exited with an error:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Hello, world!\nRust is fast.\nRust is safe.\n"
    );
}
