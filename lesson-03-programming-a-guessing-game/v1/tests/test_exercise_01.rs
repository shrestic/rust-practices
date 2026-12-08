mod common;

const EXE: &str = env!("CARGO_BIN_EXE_exercise_01_port_stats");

fn check(input: &str, want: &str) {
    assert_eq!(
        common::run(EXE, input),
        (want.to_string(), true),
        "input: {input:?}"
    );
}

#[test]
fn mixed_input() {
    check(
        " 20 \n\nabc\n10\n-5\n30\n",
        "count: 3\nbad: 2\nsum: 60\nmin: 10\nmax: 30\n",
    );
}

#[test]
fn done_stops_reading() {
    check(
        "7\ndone\n100\n",
        "count: 1\nbad: 0\nsum: 7\nmin: 7\nmax: 7\n",
    );
}

#[test]
fn no_data() {
    check("", "count: 0\nbad: 0\nno data\n");
    check("x\n", "count: 0\nbad: 1\nno data\n");
}

#[test]
fn big_values() {
    check(
        "5000000000\n0\n",
        "count: 2\nbad: 0\nsum: 5000000000\nmin: 0\nmax: 5000000000\n",
    );
}
