use std::process::Command;

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ahmcoin-node"))
}

#[test]
fn cli_initializes_verifies_and_reports_local_snapshot() {
    let folder = std::env::temp_dir().join(format!("ahmcoin-cli-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("state.json");
    let path_arg = path.to_str().unwrap();

    let init = binary().args(["init", "--data", path_arg]).output().unwrap();
    assert!(init.status.success(), "{}", String::from_utf8_lossy(&init.stderr));
    assert!(String::from_utf8_lossy(&init.stdout).contains("No coins were minted"));

    let verify = binary().args(["verify", "--data", path_arg]).output().unwrap();
    assert!(verify.status.success(), "{}", String::from_utf8_lossy(&verify.stderr));
    assert!(String::from_utf8_lossy(&verify.stdout).contains("Snapshot valid"));

    let status = binary().args(["status", "--data", path_arg]).output().unwrap();
    assert!(status.status.success(), "{}", String::from_utf8_lossy(&status.stderr));
    assert!(String::from_utf8_lossy(&status.stdout).contains("Accounts: 0"));

    let overwrite = binary().args(["init", "--data", path_arg]).output().unwrap();
    assert!(!overwrite.status.success());
    std::fs::remove_dir_all(folder).unwrap();
}
