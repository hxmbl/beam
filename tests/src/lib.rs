//! Helpers for Beam's end-to-end tests in `tests/`: `loopback.rs` drives the
//! real binaries over plain TCP, `sshd_e2e.rs` through a real sshd.

use std::path::PathBuf;
use std::process::Command;

/// Directory holding the beam binaries, built on demand.
pub fn bin_dir() -> PathBuf {
    let exe = std::env::current_exe().expect("current test exe path");
    // Cargo places integration-test executables under `target/<profile>/build`
    // in CI, not always under `target/<profile>/deps`. Build the sibling app
    // binaries into the same target directory explicitly, then use that
    // profile directory instead of guessing from the test binary's depth.
    let profile_dir = exe
        .ancestors()
        .find(|path| {
            matches!(
                path.file_name().and_then(|name| name.to_str()),
                Some("debug" | "release")
            )
        })
        .expect("test exe has a Cargo profile directory")
        .to_path_buf();
    let target_dir = profile_dir
        .parent()
        .expect("Cargo profile directory has a target directory");
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "-q", "--target-dir"])
        .arg(target_dir)
        .args(["-p", "beam-client", "-p", "beam-server-handler"])
        .status()
        .expect("run cargo build");
    assert!(status.success(), "building beam binaries failed");

    assert!(
        profile_dir.join("beam-client").exists(),
        "no beam-client in {profile_dir:?}"
    );
    assert!(profile_dir.join("beam-server-handler").exists());
    profile_dir
}
