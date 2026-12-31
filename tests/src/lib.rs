//! Helpers for Beam's end-to-end tests in `tests/`: `loopback.rs` drives the
//! real binaries over plain TCP, `sshd_e2e.rs` through a real sshd.

use std::path::PathBuf;
use std::process::Command;

/// Directory holding the beam binaries, built on demand.
pub fn bin_dir() -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .args([
            "build",
            "-q",
            "-p",
            "beam-client",
            "-p",
            "beam-server-handler",
        ])
        .status()
        .expect("run cargo build");
    assert!(status.success(), "building beam binaries failed");
    // The test binary lives somewhere under target/<profile>/ (older cargo:
    // deps/<test>-<hash>, newer cargo: build/<pkg>/<hash>/out/), and the
    // profile dir holding the built binaries is an ancestor of it.
    let exe = std::env::current_exe().unwrap();
    let dir = exe
        .ancestors()
        .find(|dir| dir.join("beam-client").is_file())
        .expect("no beam-client in any ancestor of the test binary")
        .to_path_buf();
    assert!(
        dir.join("beam-server-handler").exists(),
        "no beam-server-handler in {dir:?}"
    );
    dir
}
