use std::fs;
use std::path::Path;

fn legacy_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("legacy_greeter")
}

#[test]
fn main_rs_moved_into_src() {
    let dir = legacy_dir();
    assert!(
        dir.join("src/main.rs").is_file(),
        "legacy_greeter/src/main.rs not found: Cargo expects source files inside src/"
    );
    assert!(
        !dir.join("main.rs").exists(),
        "legacy_greeter/main.rs is still at the top level: move it, don't copy it"
    );
}

#[test]
fn cargo_toml_names_the_package() {
    let manifest = fs::read_to_string(legacy_dir().join("Cargo.toml"))
        .expect("legacy_greeter/Cargo.toml not found");
    assert!(manifest.contains("[package]"), "missing [package] section");
    assert!(
        manifest.contains("name = \"legacy_greeter\""),
        "package must be named legacy_greeter"
    );
}

#[test]
fn package_is_a_workspace_member() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let workspace = fs::read_to_string(root).expect("root Cargo.toml not found");
    assert!(
        workspace.contains("\"lesson-02-hello-cargo/v1/legacy_greeter\""),
        "legacy_greeter is not listed in the workspace members of the root Cargo.toml"
    );
}
