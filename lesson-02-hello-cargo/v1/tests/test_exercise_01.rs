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
        "cargo new creates a project.\ncargo check checks the code without making a binary.\ncargo build puts the binary in target/debug.\ncargo run builds if needed, then runs.\ncargo build --release puts the binary in target/release.\n"
    );
}
