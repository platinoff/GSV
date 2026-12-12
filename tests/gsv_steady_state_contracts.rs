//! SP-B4 steady-state contracts: mechanically assert reproducible baseline facts.
//! No product-quality claim; numerics/orchestration only; G13 blocked.

use sha2::{Digest, Sha256};

fn repo() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn mcp_tool_count_is_62() {
    assert_eq!(gsv::mcp::TOOL_COUNT, 62);
}

#[test]
fn mesh_wasm_matches_the_adopted_artifact() {
    let p = repo().join("ui").join("assets").join("mesh-wasm.wasm");
    let bytes = std::fs::read(&p).expect("read mesh-wasm.wasm");
    assert_eq!(bytes.len(), 21_154, "mesh-wasm.wasm size");
    let mut h = Sha256::new();
    h.update(&bytes);
    let hex = format!("{:x}", h.finalize());
    assert_eq!(
        hex,
        "92fdf1432fd16672b38ac0b1efe3182c07e3217c09133b4949994b0fbf57592b"
    );
    // The LoRA delta kernel must be in the shipped artifact, not only the source.
    assert!(
        bytes
            .windows(b"mesh_lora_delta".len())
            .any(|w| w == b"mesh_lora_delta"),
        "artifact exports mesh_lora_delta"
    );
}

#[test]
fn rust_toolchain_pins_floating_stable_gnu() {
    let toml = std::fs::read_to_string(repo().join("rust-toolchain.toml")).expect("toolchain");
    assert!(
        toml.contains("channel = \"stable-x86_64-pc-windows-gnu\""),
        "{toml}"
    );
    assert!(toml.contains("x86_64-pc-windows-gnu"), "{toml}");
}
