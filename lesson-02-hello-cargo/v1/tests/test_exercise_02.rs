use std::process::Command;

#[test]
fn prints_expected_lines() {
    let output = Command::new(env!("CARGO_BIN_EXE_exercise_02_fix_with_cargo_check"))
        .output()
        .expect("failed to run exercise_02_fix_with_cargo_check");
    assert!(
        output.status.success(),
        "exercise_02_fix_with_cargo_check exited with an error:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Cargo builds my code.\ncargo check is fast.\ncargo run builds, then runs.\n"
    );
}
