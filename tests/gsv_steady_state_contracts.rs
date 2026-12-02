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
fn mesh_wasm_is_20084_bytes_and_sha256_prefix_96e250bd() {
    let p = repo().join("ui").join("assets").join("mesh-wasm.wasm");
    let bytes = std::fs::read(&p).expect("read mesh-wasm.wasm");
    assert_eq!(bytes.len(), 20_084, "mesh-wasm.wasm size");
    let mut h = Sha256::new();
    h.update(&bytes);
    let hex = format!("{:x}", h.finalize());
    assert!(
        hex.starts_with("96e250bd"),
        "sha256 prefix 96e250bd, got {hex}"
    );
    assert_eq!(
        hex,
        "96e250bd23e1ad23205db196f7e62d56c99d74d248a431138563870a2b769360"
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
