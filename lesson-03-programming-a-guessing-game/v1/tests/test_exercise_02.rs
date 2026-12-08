mod common;

const EXE: &str = env!("CARGO_BIN_EXE_exercise_02_fix_compile_errors");

fn check(input: &str, want: &str) {
    assert_eq!(
        common::run(EXE, input),
        (want.to_string(), true),
        "input: {input:?}"
    );
}

#[test]
fn compares_total_with_limit() {
    check("10\n20\n", "under\ntotal: 30\n");
    check("90\n20\n", "over\ntotal: 110\n");
    check("40\n60\n", "exact\ntotal: 100\n");
}

#[test]
fn skips_bad_lines() {
    check("abc\n\n 5 \n-1\n", "under\ntotal: 5\n");
}
