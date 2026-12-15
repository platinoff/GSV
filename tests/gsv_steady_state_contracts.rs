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
    assert_eq!(bytes.len(), 21_716, "mesh-wasm.wasm size");
    let mut h = Sha256::new();
    h.update(&bytes);
    let hex = format!("{:x}", h.finalize());
    assert_eq!(
        hex,
        "65732b3247419f35db1f1fda4fd7c5b700be9aefd23cf7710ad762827c0a5188"
    );
    // The LoRA delta kernel must be in the shipped artifact, not only the source.
    assert!(
        bytes
            .windows(b"mesh_lora_delta".len())
            .any(|w| w == b"mesh_lora_delta"),
        "artifact exports mesh_lora_delta"
    );
    // The FP4 (E2M1) + ue8m0 kernels must be in the shipped artifact too.
    for name in [&b"mesh_dequant_fp4"[..], &b"mesh_dot_fp4_f32"[..]] {
        assert!(
            bytes.windows(name.len()).any(|w| w == name),
            "artifact exports {}",
            String::from_utf8_lossy(name)
        );
    }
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
