# Working on Beam

`beam-client` owns the SSH wrapper and approval prompt, `beam-server-handler` owns the remote shell hook and execution, and `beam-common` owns the wire contract. Keep approval on the client, default to denial, and keep approval tied to the exact bytes the server verifies before execution. For wire changes, update both ends and the [protocol notes](README.md#development).

## Verify

Use stable Rust. For a change to shared framing, start with `cargo test -p beam-common`; for changes across the two binaries, use the loopback suite (`cargo test -p beam-tests --test loopback`). For behavior changes, run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` as in [CI](.github/workflows/ci.yml). For SSH wrapper, hook or prompt changes use `BEAM_E2E_SSHD=1 cargo test -p beam-tests -- --nocapture` on Linux with `sshd`, `ssh-keygen` and zsh, matching CI's test environment. The harness starts a disposable localhost daemon; don't change the shared daemon or real shell startup files.

Be professionally curious: understand why the code is this way before changing it.
