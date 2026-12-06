use std::process::{Command, Output};

use serde_json::Value;
use tempfile::tempdir;

fn run(storage: &str, command: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_simplefin"))
        .args([command, "--storage", storage])
        .args(args)
        .output()
        .unwrap()
}

fn json(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn configure_persists_owner_and_preserves_existing_settings() {
    let dir = tempdir().unwrap();
    let storage = dir.path().to_str().unwrap();
    json(run(
        storage,
        "add-balance",
        &[
            "--name",
            "Checking",
            "--org",
            "Example Bank",
            "--balance",
            "10",
        ],
    ));
    let listed = json(run(storage, "configure", &["--list"]));
    let account = &listed["data"]["accounts"][0];
    let id = account["id"].as_str().unwrap();
    assert!(account.get("owner").is_none());

    json(run(
        storage,
        "configure",
        &["--set", id, "--name", "Household Checking"],
    ));
    for owner in ["alex", "joint"] {
        json(run(storage, "configure", &["--set", id, "--owner", owner]));
        let listed = json(run(storage, "configure", &["--list"]));
        let account = &listed["data"]["accounts"][0];
        assert_eq!(account["owner"], owner);
        assert_eq!(account["display_name"], "Household Checking");
    }

    let output = run(storage, "configure", &["--list", "--format", "text"]);
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("Owner: joint")
    );
}

#[test]
fn configure_rejects_owner_without_account_or_with_blank_value() {
    let dir = tempdir().unwrap();
    let storage = dir.path().to_str().unwrap();
    assert!(
        !run(storage, "configure", &["--owner", "alex"])
            .status
            .success()
    );
    assert!(
        !run(storage, "configure", &["--set", "a1", "--owner", " "])
            .status
            .success()
    );
}
