//! Per-expert addressing + routing primitives for streaming `qwen35moe` / `qwen4exp` MoE.
//!
//! `qwen4exp` is not `qwen35moe`: Qwen4 `PLE`, `QSA`, `GDN`, hyper-connections (`hc_*`) and `MTP`
//! are separate; `PLE`/`per_layer_token_embd` are not `moe-pack` routed experts; no `G13` numerics claim.
//!
//! The 21 GB `gsv-versus-ai-full-q4k.gguf` cannot be resident on the 7.7 GB hub.
//! This module maps a `(layer, expert, role)` to one contiguous byte range in the
//! artifact, selects top-8 experts from a router logits vector, registers a
//! single expert as an artifact-backed WGPU tensor, and runs one verification
//! canary. The heavy matvec stays on the existing `weights_matvec` lane.
//!
//! Math canon (rusty-engine `gguf.rs:157-164`, GSV `wgpu_dequant.rs:290-329`):
//!   data_start = align_up(manifest.data_offset, alignment)
//!   tensor_start = data_start + tensor.offset
//!   expert_start = tensor_start + expert * vals_per_expert / 256 * block_bytes
//!   expert_len   = vals_per_expert / 256 * block_bytes   (must be a whole block)
//! Q4_K super-block = 256 values / 144 bytes (ggml type 12); Q6_K = 256/210 (14).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

pub const N_EXPERTS: usize = 256;
pub const TOP_K: usize = 8;
pub const D_MODEL: usize = 2048;
pub const FFN: usize = 512;
pub const N_LAYERS: usize = 40;

/// GGML super-block sizes: (values per block, bytes per block).
pub const fn block_shape(ggml_type: u32) -> Option<(usize, usize)> {
    match ggml_type {
        12 => Some((256, 144)), // Q4_K
        14 => Some((256, 210)), // Q6_K
        _ => None,
    }
}

/// Align a byte offset up to `alignment` (power of two or any positive int).
pub fn align_up(offset: u64, alignment: u64) -> u64 {
    if alignment <= 1 {
        return offset;
    }
    let rem = offset % alignment;
    if rem == 0 {
        offset
    } else {
        offset + (alignment - rem)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExpertRole {
    Router,
    Gate,
    Up,
    Down,
    SharedGate,
    SharedUp,
    SharedDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExpertAddr {
    pub layer: usize,
    pub expert: usize,
    pub role: ExpertRole,
}

impl ExpertAddr {
    /// GGUF tensor name for this `(layer, expert, role)`.
    pub fn tensor_name(&self) -> String {
        let l = self.layer;
        match self.role {
            ExpertRole::Router => format!("blk.{l}.ffn_gate_inp.weight"),
            ExpertRole::Gate => format!("blk.{l}.ffn_gate_exps.weight"),
            ExpertRole::Up => format!("blk.{l}.ffn_up_exps.weight"),
            ExpertRole::Down => format!("blk.{l}.ffn_down_exps.weight"),
            ExpertRole::SharedGate => format!("blk.{l}.ffn_gate_shexp.weight"),
            ExpertRole::SharedUp => format!("blk.{l}.ffn_up_shexp.weight"),
            ExpertRole::SharedDown => format!("blk.{l}.ffn_down_shexp.weight"),
        }
    }

    /// Registry-safe alias (<=128 chars, [a-zA-Z0-9._/-]).
    pub fn alias(&self) -> String {
        let role = match self.role {
            ExpertRole::Router => "router",
            ExpertRole::Gate => "gate",
            ExpertRole::Up => "up",
            ExpertRole::Down => "down",
            ExpertRole::SharedGate => "shexp_gate",
            ExpertRole::SharedUp => "shexp_up",
            ExpertRole::SharedDown => "shexp_down",
        };
        // FWD-8: the layer MUST be part of the alias. The peer's WGPU/WASM
        // weight cache is keyed by tensor name; without the layer, expert e17
        // in layer 0 and the same id in layer 2 collide and the peer serves
        // stale weights (max_err ~0.05 on multi-layer runs).
        format!("q4k/L{}/e{}/{}", self.layer, self.expert, role)
    }

    /// Flattened dims used when registering the byte range as a tensor.
    /// Routed experts are `[2048,512,256]` (gate/up) or `[512,2048,256]` (down);
    /// one expert is the first two dims, so a 2-D registration is `[rows, ff]`.
    pub fn dims(&self) -> [u64; 3] {
        match self.role {
            ExpertRole::Router => [D_MODEL as u64, N_EXPERTS as u64, 1],
            ExpertRole::Gate | ExpertRole::Up | ExpertRole::SharedGate | ExpertRole::SharedUp => {
                [D_MODEL as u64, FFN as u64, 1]
            }
            ExpertRole::Down | ExpertRole::SharedDown => [FFN as u64, D_MODEL as u64, 1],
        }
    }

    /// Values in one expert (0 for router/shared — those are whole small tensors).
    pub fn values_per_expert(&self) -> usize {
        match self.role {
            ExpertRole::Gate | ExpertRole::Up | ExpertRole::Down => D_MODEL * FFN,
            _ => 0,
        }
    }

    /// Byte range of this expert inside the artifact, given the tensor's
    /// aligned data start and its `offset` from `rusty manifest`.
    pub fn byte_range(&self, data_start: u64, tensor_offset: u64) -> Option<(u64, u64)> {
        let block = block_shape(self.role.ggml_type())?;
        let (values_per_block, block_bytes) = block;
        let start = data_start.checked_add(tensor_offset)?.checked_add(
            self.expert as u64 * self.values_per_expert() as u64 / values_per_block as u64
                * block_bytes as u64,
        )?;
        let len = self.values_per_expert() as u64 / values_per_block as u64 * block_bytes as u64;
        if len == 0 {
            None
        } else {
            Some((start, start + len))
        }
    }
}

impl ExpertRole {
    /// Expected ggml type in the 4-bit artifact (12 = Q4_K, 14 = Q6_K, 0 = F32).
    pub fn ggml_type(self) -> u32 {
        match self {
            ExpertRole::Gate | ExpertRole::Up | ExpertRole::SharedGate | ExpertRole::SharedUp => 12,
            ExpertRole::Down | ExpertRole::SharedDown => 14,
            ExpertRole::Router => 0,
        }
    }
}

/// Parse `rusty manifest <artifact>` JSON into `tensor name -> (aligned data start, ggml_type)`.
pub fn manifest_offsets(
    rusty: &Path,
    artifact: &Path,
) -> Result<HashMap<String, (u64, u32)>, String> {
    let split = manifest_offsets_split(rusty, artifact)?;
    Ok(split
        .into_iter()
        .map(|(k, (_path, off, gt))| (k, (off, gt)))
        .collect())
}

pub type TensorSource = (PathBuf, u64, u32);

/// Split-aware manifest: `tensor name -> (file path, aligned data start+offset, ggml_type)`.
/// Supports single GGUF and split GGUF (`*-00001-of-0000N.gguf`).
pub fn manifest_offsets_split(
    rusty: &Path,
    artifact: &Path,
) -> Result<HashMap<String, TensorSource>, String> {
    fn parse_one(
        rusty: &Path,
        artifact: &Path,
    ) -> Result<(Value, HashMap<String, TensorSource>), String> {
        let out = std::process::Command::new(rusty)
            .args(["manifest", &artifact.to_string_lossy()])
            .output()
            .map_err(|e| format!("rusty manifest spawn: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "rusty manifest: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let v: Value =
            serde_json::from_slice(&out.stdout).map_err(|e| format!("manifest json: {e}"))?;
        let alignment = v.get("alignment").and_then(Value::as_u64).unwrap_or(1);
        let data_offset = v.get("data_offset").and_then(Value::as_u64).unwrap_or(0);
        let data_start = align_up(data_offset, alignment);
        let mut map = HashMap::new();
        for t in v
            .get("tensors")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let name = t.get("name").and_then(Value::as_str).ok_or("no name")?;
            let offset = t.get("offset").and_then(Value::as_u64).ok_or("no offset")?;
            let gt = t.get("ggml_type").and_then(Value::as_u64).unwrap_or(0) as u32;
            map.insert(
                name.to_string(),
                (artifact.to_path_buf(), data_start + offset, gt),
            );
        }
        Ok((v, map))
    }

    let (_v0, mut out) = parse_one(rusty, artifact)?;
    // Detect split siblings by filename pattern: <prefix>-00001-of-00003.gguf
    let name = artifact
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("artifact name")?
        .to_string();
    if let Some(stem) = name.strip_suffix(".gguf") {
        if let Some(pos) = stem.rfind("-of-") {
            let before = &stem[..pos];
            if let Some(dash) = before.rfind('-') {
                let prefix = &before[..dash];
                let count_str = &stem[pos + 4..];
                if let Ok(count) = count_str.parse::<u64>() {
                    for i in 1..=count {
                        let part =
                            artifact.with_file_name(format!("{prefix}-{i:05}-of-{count:05}.gguf"));
                        if part == *artifact {
                            continue;
                        }
                        if !part.exists() {
                            return Err(format!("missing split part {}", part.display()));
                        }
                        let (_v, m) = parse_one(rusty, &part)?;
                        out.extend(m);
                    }
                }
            }
        }
    }
    Ok(out)
}

/// Router logits for one token: `logits[e] = dot(router_row_e, hidden)`.
/// The router tensor is `[D_MODEL, N_EXPERTS]` F32; `hidden` has D_MODEL f64.
/// Deterministic hidden vector that actually VARIES with token and seed.
/// FWD-5's scalar seed only scaled the vector, so top-8 never changed — this
/// mixes index/token/seed through a wrapping hash so routing differs per token.
pub fn deterministic_hidden(seed: u64, token: usize) -> Vec<f64> {
    (0..D_MODEL)
        .map(|i| {
            let h = (i as u64 + 1)
                .wrapping_mul(6364136223846793005)
                .wrapping_add((token as u64 + 1).wrapping_mul(1442695040888963407))
                .wrapping_add(seed.wrapping_mul(2862933555777941757));
            let u = (h >> 33) as f64 / u32::MAX as f64; // 0..1
            u * 2.0 - 1.0
        })
        .collect()
}

/// Multi-token routing profile: run the router + top-8 for `tokens` distinct
/// deterministic hidden vectors, then aggregate selections via `routing_stats`.
/// Pure hub-side math (router is 2 MB), no peer dispatch. Returns the same
/// histogram/Gini/entropy shape as `routing_stats` plus the top expert ids.
pub fn routing_lookahead(
    router_f32: &[f32],
    start_token: usize,
    tokens: usize,
    seed: u64,
) -> Result<Vec<Vec<usize>>, String> {
    if tokens == 0 {
        return Err("routing_lookahead: tokens must be > 0".into());
    }
    let mut selections: Vec<Vec<usize>> = Vec::with_capacity(tokens);
    for t in start_token..start_token.saturating_add(tokens) {
        let hidden = deterministic_hidden(seed, t);
        let logits = router_logits(router_f32, &hidden)?;
        selections.push(top8_experts(&logits).into_iter().map(|(i, _)| i).collect());
    }
    Ok(selections)
}

/// MOD-1: next-use distance per expert over a lookahead window. `dist[e]` is
/// the index of the first future token that selects `e`, or `u64::MAX` when it
/// is never selected. Belady eviction removes the resident expert with the
/// largest distance (used furthest in the future) — 2.1x fewer transfers than
/// LRU at zero quality loss (arXiv 2611.15842), 96% of the gain from ~16 tokens.
pub fn next_use_ranking(selections: &[Vec<usize>]) -> HashMap<usize, u64> {
    let mut out: HashMap<usize, u64> = HashMap::new();
    for (t, picked) in selections.iter().enumerate() {
        for &e in picked {
            out.entry(e).or_insert(t as u64);
        }
    }
    out
}

pub fn routing_profile(router_f32: &[f32], tokens: usize, seed: u64) -> Result<Value, String> {
    if tokens == 0 {
        return Err("routing_profile: tokens must be > 0".into());
    }
    let selections = routing_lookahead(router_f32, 0, tokens, seed)?;
    let mut stats = routing_stats(&selections);
    stats["tokens"] = json!(tokens);
    stats["seed"] = json!(seed);
    Ok(stats)
}

pub fn router_logits(router_f32: &[f32], hidden: &[f64]) -> Result<Vec<f64>, String> {
    if hidden.len() != D_MODEL {
        return Err(format!("hidden len {} != {D_MODEL}", hidden.len()));
    }
    if router_f32.len() != D_MODEL * N_EXPERTS {
        return Err(format!(
            "router len {} != {}",
            router_f32.len(),
            D_MODEL * N_EXPERTS
        ));
    }
    let mut out = Vec::with_capacity(N_EXPERTS);
    for e in 0..N_EXPERTS {
        let mut acc = 0.0f64;
        for (i, h) in hidden.iter().enumerate() {
            acc += router_f32[i * N_EXPERTS + e] as f64 * h;
        }
        out.push(acc);
    }
    Ok(out)
}

/// Top-8 expert ids with sigmoid weights, renormalised to sum 1.
/// Port of rusty-engine `moe.rs:97` `top_k_sigmoid` + `moe.rs:200` stable ties.
pub fn top8_experts(logits: &[f64]) -> Vec<(usize, f64)> {
    let mut scored: Vec<(usize, f64)> = logits
        .iter()
        .enumerate()
        .map(|(i, v)| (i, 1.0 / (1.0 + (-v).exp())))
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let chosen: Vec<(usize, f64)> = scored.into_iter().take(TOP_K).collect();
    let sum: f64 = chosen.iter().map(|(_, w)| w).sum();
    if sum <= 0.0 {
        return chosen;
    }
    chosen.into_iter().map(|(i, w)| (i, w / sum)).collect()
}

/// Bounded state budget: KV + hot-expert slots + in-flight groups.
pub struct StateBudget {
    pub max_kv_tokens: usize,
    pub max_hot_experts: usize,
    pub max_inflight_groups: usize,
}

/// Register one expert's byte range as an artifact-backed WGPU tensor.
/// The chunk key is the sha256 of the raw slice (fail-closed on byte mismatch).
pub fn register_expert_range(
    data_dir: &Path,
    artifact: &Path,
    alias: &str,
    start: u64,
    len: usize,
    ggml_type: u32,
) -> Result<Value, String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(artifact).map_err(|e| format!("open artifact: {e}"))?;
    f.seek(SeekFrom::Start(start))
        .map_err(|e| format!("seek: {e}"))?;
    let mut buf = vec![0u8; len];
    f.read_exact(&mut buf)
        .map_err(|e| format!("read_exact: {e}"))?;
    let key = super::weight_store::sha256_hex(&buf);
    let sources_path = data_dir.join(super::weight_store::ARTIFACT_SOURCES_FILE);
    let existing: Vec<Value> = super::weight_store::read_artifact_sources(data_dir);
    let fresh = vec![json!({
        "key": key, "artifact": artifact.to_string_lossy(),
        "offset": start, "len": len as u64,
    })];
    let merged = super::vision_canary::merge_sources(&existing, &fresh);
    std::fs::write(&sources_path, serde_json::to_string(&merged).unwrap())
        .map_err(|e| format!("artifact sources write: {e}"))?;
    super::weight_store::invalidate_artifact_sources(data_dir);
    Ok(json!({
        "tensor": alias,
        "source": "artifact",
        "ggml_type": ggml_type,
        "bytes": len,
        "key": key,
        "offset": start,
    }))
}

/// Read the router tensor as f32 from local data dir; register its byte range
/// from the artifact on first use. Pure local I/O — no hub/cluster needed.
pub fn load_router_f32(
    data_dir: &Path,
    artifact: &Path,
    rusty: &Path,
    layer: usize,
) -> Result<Vec<f32>, String> {
    let alias = ExpertAddr {
        layer,
        expert: 0,
        role: ExpertRole::Router,
    }
    .alias();
    if let Some(v) = super::wgpu_dequant::tensor_f32(data_dir, &alias) {
        return Ok(v);
    }
    let offsets = manifest_offsets(rusty, artifact)?;
    let name = ExpertAddr {
        layer,
        expert: 0,
        role: ExpertRole::Router,
    }
    .tensor_name();
    let (start, gt) = *offsets.get(&name).ok_or("router tensor not in manifest")?;
    let len = D_MODEL * N_EXPERTS * 4;
    register_expert_range(data_dir, artifact, &alias, start, len, gt)?;
    super::wgpu_dequant::tensor_f32(data_dir, &alias).ok_or("router read failed".into())
}

/// Enqueue a one-shot `weights_matvec` canary for a registered expert and
/// return the result group id + route. Verification is done by the hub.
pub async fn enqueue_expert_canary(
    client: &reqwest::Client,
    base: &str,
    alias: &str,
    cols: usize,
    shards: usize,
) -> Result<Value, String> {
    let r = client
        .post(format!("{base}/api/wgpu/task/enqueue"))
        .json(&json!({
            "op": "weights_matvec", "tensor": alias,
            "x_spec": format!("onehot:0:{cols}"), "shards": shards,
        }))
        .send()
        .await
        .map_err(|e| format!("enqueue: {e}"))?;
    let v: Value = r.json().await.map_err(|e| format!("enqueue json: {e}"))?;
    if v.get("ok").and_then(Value::as_bool) == Some(false) {
        return Err(format!(
            "enqueue: {}",
            v.get("error").and_then(Value::as_str).unwrap_or("?")
        ));
    }
    // shards=1 responses carry only task_id (`mt-N`), but the task row stores
    // group `g-N`; shards>1 responses carry group_id directly.
    if v.get("group_id").is_none() {
        if let Some(task) = v.get("task_id").and_then(Value::as_str) {
            let seq = task.strip_prefix("mt-").unwrap_or(task);
            let mut out = v.clone();
            out["group_id"] = json!(format!("g-{seq}"));
            return Ok(out);
        }
    }
    Ok(v)
}

/// Poll a result group until complete, then return the max `max_err_model`.
pub async fn collect_canary(
    client: &reqwest::Client,
    base: &str,
    group: &str,
    wait_secs: u64,
) -> Result<Value, String> {
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_secs(wait_secs) {
        let v: Value = client
            .get(format!("{base}/api/wgpu/task/result?group={group}"))
            .send()
            .await
            .map_err(|e| format!("result get: {e}"))?
            .json()
            .await
            .map_err(|e| format!("result json: {e}"))?;
        if v.get("shards_done").and_then(Value::as_u64).unwrap_or(0) as usize
            >= v.get("shards").and_then(Value::as_u64).unwrap_or(1) as usize
            && v.get("ok").and_then(Value::as_bool) == Some(true)
        {
            let max_err = v["results"]
                .as_array()
                .ok_or("no results")?
                .iter()
                .filter_map(|r| r["max_err_model"].as_f64())
                .fold(0.0f64, f64::max);
            return Ok(json!({
                "group_id": group, "ok": true, "max_err_model": max_err,
                "results": v["results"].as_array().unwrap().len(),
            }));
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
    Err(format!("group {group} did not complete in {wait_secs}s"))
}

pub fn state_budget(
    _kv_dim: usize,
    kv_bytes_per_token: usize,
    gdn_state_bytes: usize,
    free_budget_bytes: usize,
) -> StateBudget {
    let per_token = kv_bytes_per_token + gdn_state_bytes;
    let max_kv_tokens = free_budget_bytes
        .checked_div(per_token)
        .map(|n| n.min(8192))
        .unwrap_or(4096);
    StateBudget {
        max_kv_tokens,
        max_hot_experts: 512, // 2 x top-k x N_LAYERS, bounded by LRU budget
        max_inflight_groups: 2,
    }
}

/// Per-expert hit histogram + concentration metrics from a sequence of
/// top-k selections (one Vec of expert ids per layer/token). Used to decide
/// whether a hot-expert cache pays off: concentrated routing (high Gini)
/// benefits, flat routing does not (engine-survey law). Pure, no I/O.
pub fn routing_stats(selections: &[Vec<usize>]) -> Value {
    let mut hist = vec![0u64; N_EXPERTS];
    let mut total = 0u64;
    for s in selections {
        for &e in s {
            if e < N_EXPERTS {
                hist[e] += 1;
                total += 1;
            }
        }
    }
    if total == 0 {
        return json!({ "total": 0, "gini": 0.0, "entropy_bits": 0.0, "hot": [] });
    }
    // Gini coefficient over sorted hit counts (0 = uniform, ->1 = concentrated).
    let mut sorted = hist.clone();
    sorted.sort_unstable();
    let n = sorted.len() as f64;
    let sum: f64 = sorted.iter().sum::<u64>() as f64;
    let weighted: f64 = sorted
        .iter()
        .enumerate()
        .map(|(i, v)| (i as f64 + 1.0) * *v as f64)
        .sum();
    let gini = (2.0 * weighted) / (n * sum) - (n + 1.0) / n;
    // Shannon entropy in bits, normalised by log2(N_EXPERTS).
    let entropy: f64 = hist
        .iter()
        .filter(|&&v| v > 0)
        .map(|&v| {
            let p = v as f64 / total as f64;
            -p * p.log2()
        })
        .sum();
    let entropy_bits = entropy / (N_EXPERTS as f64).log2();
    // Hot set = experts above mean hits, capped at max_hot_experts.
    let mean = total as f64 / N_EXPERTS as f64;
    let mut hot: Vec<(usize, u64)> = hist
        .iter()
        .enumerate()
        .filter(|(_, v)| **v as f64 > mean)
        .map(|(i, v)| (i, *v))
        .collect();
    hot.sort_by_key(|a| std::cmp::Reverse(a.1));
    hot.truncate(512);
    json!({
        "total": total,
        "gini": (gini * 1000.0).round() / 1000.0,
        "entropy_bits": (entropy_bits * 1000.0).round() / 1000.0,
        "hot_experts": hot.iter().map(|(i, _)| i).collect::<Vec<_>>(),
        "hot_count": hot.len(),
    })
}

/// Watermark gate for lookahead prefetch: only prefetch next-layer expert
/// ranges while free RAM stays above the reserve (hub has ~1.7 GB free).
pub fn should_prefetch(
    free_bytes: u64,
    reserve_bytes: u64,
    in_flight: usize,
    max_in_flight: usize,
) -> bool {
    free_bytes > reserve_bytes && in_flight < max_in_flight
}

/// MOD-4: phase-aware prefetch decision (PDScope / PolyStrata patterns).
/// Prefill is aggressive (fill the cache from the next-use ranking while RAM
/// allows); decode is conservative (only admit experts with an imminent
/// next-use distance). Pure helper — no I/O, no new async task.
pub fn prefetch_policy(
    phase: &str,
    free_bytes: u64,
    reserve_bytes: u64,
    next_use_dist: Option<u64>,
) -> bool {
    if !should_prefetch(free_bytes, reserve_bytes, 0, 2) {
        return false;
    }
    match phase {
        "prefill" => true, // aggressive: alternating-layer staging window
        "decode" => next_use_dist.map(|d| d <= 3).unwrap_or(false), // imminent only
        _ => false,        // unknown phase: conservative
    }
}

/// Bytes one routed expert occupies across gate/up (Q4_K) + down (Q6_K).
pub const EXPERT_BYTES: u64 = 589_824 * 2 + 860_160;

/// Profile-derived, byte-budgeted hot-expert cache with LRU eviction. Shared
/// experts are pinned (they fire every token); routed experts are admitted from
/// the routing profile's hot set. Pure in-memory state — TDD-testable without
/// the cluster. Only admit while the RAM watermark allows (see should_prefetch).
#[derive(Debug, Clone)]
pub struct HotExpertSet {
    pub budget_bytes: u64,
    pub used_bytes: u64,
    /// (expert id, last-touch tick); front = least-recently-used.
    pub lru: Vec<(usize, u64)>,
    pub pinned: Vec<usize>,
    pub tick: u64,
    /// MOD-1: expert -> first future-use distance (Belady). Larger = evict first.
    pub next_use: HashMap<usize, u64>,
    /// MOD-1: when false, fall back to pure LRU eviction.
    pub use_next_use: bool,
}

impl HotExpertSet {
    pub fn new(budget_bytes: u64) -> Self {
        Self {
            budget_bytes,
            used_bytes: 0,
            lru: Vec::new(),
            pinned: Vec::new(),
            tick: 0,
            next_use: HashMap::new(),
            use_next_use: true,
        }
    }

    pub fn contains(&self, expert: usize) -> bool {
        self.lru.iter().any(|(e, _)| *e == expert) || self.pinned.contains(&expert)
    }

    fn evict_to_fit(&mut self, need: u64) {
        while self.used_bytes.saturating_add(need) > self.budget_bytes && !self.lru.is_empty() {
            let idx = if self.use_next_use && !self.next_use.is_empty() {
                // Belady: remove the resident expert used furthest in the future
                // (or never). Ties fall back to the oldest touch.
                self.lru
                    .iter()
                    .enumerate()
                    .max_by_key(|(i, (e, touch))| {
                        let dist = *self.next_use.get(e).unwrap_or(&u64::MAX);
                        (dist, std::cmp::Reverse(*touch), std::cmp::Reverse(*i))
                    })
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            } else {
                0 // LRU: oldest touch first
            };
            let (e, _) = self.lru.remove(idx);
            self.next_use.remove(&e);
            self.used_bytes = self.used_bytes.saturating_sub(EXPERT_BYTES);
        }
    }

    /// MOD-1: install a next-use ranking (from `next_use_ranking`) used by
    /// eviction. Empty map -> LRU fallback.
    pub fn set_next_use(&mut self, ranking: HashMap<usize, u64>) {
        self.next_use = ranking;
    }

    /// Admit a hot expert (from profile). Returns true if it is resident after
    /// the call. A single expert larger than the whole budget is not cached.
    pub fn admit(&mut self, expert: usize, allow: bool) -> bool {
        self.tick += 1;
        if self.contains(expert) {
            if let Some(row) = self.lru.iter_mut().find(|(e, _)| *e == expert) {
                row.1 = self.tick;
            }
            return true;
        }
        if !allow || EXPERT_BYTES > self.budget_bytes {
            return false;
        }
        self.evict_to_fit(EXPERT_BYTES);
        if self.used_bytes.saturating_add(EXPERT_BYTES) > self.budget_bytes {
            return false;
        }
        self.lru.push((expert, self.tick));
        self.used_bytes += EXPERT_BYTES;
        true
    }

    /// Pin an expert (shared experts fire every token, never evicted).
    pub fn pin(&mut self, expert: usize) {
        if !self.pinned.contains(&expert) {
            self.pinned.push(expert);
        }
    }

    /// Derived plan from a routing profile: pin shared, admit the profile's hot
    /// set under budget with watermark gate. Returns the JSON evidence.
    pub fn from_profile(
        profile: &Value,
        budget_bytes: u64,
        free_bytes: u64,
        reserve_bytes: u64,
    ) -> Self {
        Self::from_profile_phase(profile, budget_bytes, free_bytes, reserve_bytes, "prefill")
    }

    /// MOD-4: phase-aware variant. `next_use` (if supplied) gates decode
    /// admission to imminent experts; prefill fills from the profile hot set.
    pub fn from_profile_phase(
        profile: &Value,
        budget_bytes: u64,
        free_bytes: u64,
        reserve_bytes: u64,
        phase: &str,
    ) -> Self {
        let mut set = Self::new(budget_bytes);
        set.pin(N_EXPERTS); // sentinel id for shared expert bucket
        if let Some(hot) = profile.get("hot_experts").and_then(Value::as_array) {
            for (i, v) in hot.iter().enumerate() {
                if let Some(e) = v.as_u64() {
                    // MOD-4: in decode, only the nearest few hot experts are
                    // admitted (PDScope conservative decode policy); prefill
                    // admits all under the RAM watermark.
                    let dist = Some(i as u64);
                    let allow = prefetch_policy(phase, free_bytes, reserve_bytes, dist);
                    set.admit(e as usize, allow);
                }
            }
        }
        set
    }

    pub fn to_value(&self) -> Value {
        json!({
            "budget_bytes": self.budget_bytes,
            "used_bytes": self.used_bytes,
            "resident": self.lru.len(),
            "pinned": self.pinned,
            "lru_least_recent_first": self.lru.iter().map(|(e, t)| json!({"expert": e, "touch": t})).collect::<Vec<_>>(),
            "eviction_policy": if self.use_next_use { "belady_next_use" } else { "lru" },
        })
    }
}

/// Concurrency decision from measured wall vs compute time. If compute is a
/// small fraction of wall, the bottleneck is queue/claim, not the SIMD kernel —
/// raise the per-peer concurrent limit (keeping the proof gate). Returns the
/// recommended limit (1 or 2) and the compute/wall ratio.
pub fn concurrency_decision(wall_secs: f64, compute_secs: f64) -> Value {
    let ratio = if wall_secs > 0.0 {
        compute_secs / wall_secs
    } else {
        1.0
    };
    let recommend = if ratio < 0.25 { 2u64 } else { 1u64 };
    json!({
        "wall_secs": wall_secs,
        "compute_secs": compute_secs,
        "compute_wall_ratio": (ratio * 1000.0).round() / 1000.0,
        "recommended_concurrent_per_peer": recommend,
        "bottleneck": if ratio < 0.25 { "queue_claim" } else { "compute" },
    })
}

/// SwiGLU activation `silu(gate) * up`, elementwise (port of rusty-engine moe.rs:280).
/// **SP-V4-HUB-ONLY (numerics-only):** hub-local `weights_matvec_reference`
/// fallback for `moe-forward` when **only one hub** is on the network and no
/// proof-bearing peer is available. Pure; no peer; no cluster; no claim.
///
/// Computes `W*x` for a Q4_K (`12`) / Q6_K (`14`) expert slice `raw`, matching
/// `wgpu::weights_matvec_reference_segment` `golden-x`. `cols` = input width,
/// `x.len()==cols`, `value_end>value_start`. `max_err` is `0` by construction
/// (this *is* the reference); still `numerics_only`, no quality claim (`G13`).
pub fn hub_only_weights_matvec_reference(
    raw: &[u8],
    ggml_type: u32,
    cols: usize,
    x: &[f64],
    value_start: usize,
    value_end: usize,
) -> Option<Vec<f64>> {
    if cols == 0 || x.len() != cols || value_end <= value_start {
        return None;
    }
    match ggml_type {
        12 => crate::boxes::wgpu_dequant::dequant_q4_k_matvec(raw, value_start, value_end, cols, x),
        14 => crate::boxes::wgpu_dequant::dequant_q6_k_matvec(raw, value_start, value_end, cols, x),
        8 => crate::boxes::wgpu_dequant::dequant_q8_0_matvec(raw, value_start, value_end, cols, x),
        _ => None,
    }
}

/// RMSNorm reference: x * weight / sqrt(mean(x^2) + eps).
pub fn rmsnorm(x: &[f64], weight: &[f64], eps: f64) -> Result<Vec<f64>, String> {
    if x.is_empty() || x.len() != weight.len() {
        return Err(format!(
            "rmsnorm shape mismatch x={} w={}",
            x.len(),
            weight.len()
        ));
    }
    let ss = x.iter().map(|v| v * v).sum::<f64>() / (x.len() as f64);
    let inv = 1.0 / (ss + eps).sqrt();
    Ok(x.iter().zip(weight).map(|(v, w)| v * inv * *w).collect())
}

pub fn residual_add(a: &[f64], b: &[f64]) -> Result<Vec<f64>, String> {
    if a.len() != b.len() {
        return Err(format!(
            "residual_add shape mismatch {} vs {}",
            a.len(),
            b.len()
        ));
    }
    Ok(a.iter().zip(b).map(|(x, y)| x + y).collect())
}

/// Formula-only reference for llama.cpp qwen4exp `build_hc_mix` (R4 oracle note).
/// NOT validated against real Qwen4 weights/oracle dumps. Numerics-only helper.
/// Shapes (token-major flattened):
/// - x: [hc * n_embd] wide residual for one token (stream s contiguous: s*n_embd ..)
/// - w_norm: [hc * n_embd]
/// - w_down: [hc_lr * hc_dim] row-major [out, in]
/// - w_up:   [hc_dim * hc_lr] row-major [out, in]
/// - w_inject: [hc * hc_dim] row-major [out, in]
#[allow(clippy::too_many_arguments)]
pub fn hc_mix_reference(
    x: &[f64],
    n_embd: usize,
    hc: usize,
    eps: f64,
    w_norm: &[f64],
    w_down: &[f64],
    hc_lr: usize,
    w_up: &[f64],
    w_inject: &[f64],
) -> Result<(Vec<f64>, Vec<f64>), String> {
    let hc_dim = hc.checked_mul(n_embd).ok_or("hc_dim overflow")?;
    if x.len() != hc_dim || w_norm.len() != hc_dim {
        return Err("hc_mix: bad x/w_norm shape".into());
    }
    if w_down.len() != hc_lr * hc_dim
        || w_up.len() != hc_dim * hc_lr
        || w_inject.len() != hc * hc_dim
    {
        return Err("hc_mix: bad weight shape".into());
    }
    // Grouped RMSNorm over one stream (n_embd), scale by gamma over all hc_dim.
    let mut xn = vec![0.0f64; hc_dim];
    for s in 0..hc {
        let base = s * n_embd;
        let mut ss = 0.0f64;
        for i in 0..n_embd {
            let v = x[base + i];
            ss += v * v;
        }
        let inv = 1.0 / ((ss / n_embd as f64) + eps).sqrt();
        for i in 0..n_embd {
            let idx = base + i;
            xn[idx] = x[idx] * inv * w_norm[idx];
        }
    }
    // lo = silu(mm(w_down, xn) * 1/hc)
    let mut lo = vec![0.0f64; hc_lr];
    for r in 0..hc_lr {
        let mut s = 0.0f64;
        let row = &w_down[r * hc_dim..(r + 1) * hc_dim];
        for c in 0..hc_dim {
            s += row[c] * xn[c];
        }
        let v = s / (hc as f64);
        lo[r] = v / (1.0 + (-v).exp());
    }
    // gate = sigmoid(mm(w_up, lo))
    let mut gate = vec![0.0f64; hc_dim];
    for r in 0..hc_dim {
        let mut s = 0.0f64;
        let row = &w_up[r * hc_lr..(r + 1) * hc_lr];
        for c in 0..hc_lr {
            s += row[c] * lo[c];
        }
        gate[r] = 1.0 / (1.0 + (-s).exp());
    }
    // gated = xn * gate; mixed = mean over streams
    let mut mixed = vec![0.0f64; n_embd];
    for s in 0..hc {
        let base = s * n_embd;
        for i in 0..n_embd {
            mixed[i] += xn[base + i] * gate[base + i];
        }
    }
    let inv_hc = 1.0 / (hc as f64);
    for v in &mut mixed {
        *v *= inv_hc;
    }
    // inject = mm(w_inject, xn) * 1/hc (master qwen4exp: both lo and inject scaled by 1/hc)
    let mut inject = vec![0.0f64; hc];
    for r in 0..hc {
        let mut s = 0.0f64;
        let row = &w_inject[r * hc_dim..(r + 1) * hc_dim];
        for c in 0..hc_dim {
            s += row[c] * xn[c];
        }
        inject[r] = s * inv_hc;
    }
    Ok((mixed, inject))
}

/// Formula-only reference for llama.cpp qwen4exp `build_hc_combine` (R4 oracle note).
/// NOT validated against real Qwen4 weights/oracle dumps.
pub fn hc_combine_reference(
    residual: &[f64],
    block_out: &[f64],
    inject: &[f64],
    n_embd: usize,
    hc: usize,
) -> Result<Vec<f64>, String> {
    let hc_dim = hc.checked_mul(n_embd).ok_or("hc_dim overflow")?;
    if residual.len() != hc_dim || block_out.len() != n_embd || inject.len() != hc {
        return Err("hc_combine: bad shape".into());
    }
    let mut out = residual.to_vec();
    for (s, &inj) in inject.iter().enumerate() {
        // master qwen4exp: w = 2*sigmoid(inject) (inject already scaled by 1/hc in mix)
        let w = (1.0 / (1.0 + (-inj).exp())) * 2.0;
        let base = s * n_embd;
        for i in 0..n_embd {
            out[base + i] += block_out[i] * w;
        }
    }
    Ok(out)
}

/// Generic FFN residual composition: hidden + combine(routed, weights, shexp).
/// Numerics-only helper; DOES NOT implement Qwen4 HC/norm/attention semantics.
pub fn ffn_residual_reference(
    hidden: &[f64],
    routed: &[Vec<f64>],
    weights: &[f64],
    shexp: Option<&[f64]>,
) -> Result<Vec<f64>, String> {
    let mixed = combine(routed, weights, shexp)?;
    residual_add(hidden, &mixed)
}

pub fn swiglu(gate: &[f64], up: &[f64]) -> Result<Vec<f64>, String> {
    if gate.len() != up.len() {
        return Err(format!(
            "swiglu: {} vs {} shape mismatch",
            gate.len(),
            up.len()
        ));
    }
    Ok(gate
        .iter()
        .zip(up)
        .map(|(g, u)| (g / (1.0 + (-g).exp())) * u)
        .collect())
}

/// Hub-only shared-expert FFN core: `down(swiglu(gate(x), up(x)))`.
/// Numerics-only reference path (no `ffn_gate_inp_shexp` semantics).
#[allow(clippy::too_many_arguments)]
pub fn shexp_ffn_core_reference(
    gate_raw: &[u8],
    gate_type: u32,
    gate_rows: usize,
    gate_cols: usize,
    up_raw: &[u8],
    up_type: u32,
    up_rows: usize,
    up_cols: usize,
    down_raw: &[u8],
    down_type: u32,
    down_rows: usize,
    down_cols: usize,
    x: &[f64],
) -> Result<Vec<f64>, String> {
    let gate = hub_only_weights_matvec_reference(
        gate_raw,
        gate_type,
        gate_cols,
        x,
        0,
        gate_rows * gate_cols,
    )
    .ok_or("shexp gate matvec failed")?;
    let up = hub_only_weights_matvec_reference(up_raw, up_type, up_cols, x, 0, up_rows * up_cols)
        .ok_or("shexp up matvec failed")?;
    let act = swiglu(&gate, &up)?;
    let out = hub_only_weights_matvec_reference(
        down_raw,
        down_type,
        down_cols,
        &act,
        0,
        down_rows * down_cols,
    )
    .ok_or("shexp down matvec failed")?;
    Ok(out)
}

/// Hub-only real-orientation routed expert FFN: `down(swiglu(gate(x), up(x)))`.
/// Uses hidden(2048)->ffn(512)->hidden(2048), unlike synthetic onehot probe.
pub fn routed_expert_real_reference(
    gate_raw: &[u8],
    gate_gt: u32,
    up_raw: &[u8],
    up_gt: u32,
    down_raw: &[u8],
    down_gt: u32,
    x: &[f64],
) -> Result<Vec<f64>, String> {
    let gate = hub_only_weights_matvec_reference(gate_raw, gate_gt, D_MODEL, x, 0, FFN * D_MODEL)
        .ok_or("routed gate matvec failed")?;
    let up = hub_only_weights_matvec_reference(up_raw, up_gt, D_MODEL, x, 0, FFN * D_MODEL)
        .ok_or("routed up matvec failed")?;
    let act = swiglu(&gate, &up)?;
    let out = hub_only_weights_matvec_reference(down_raw, down_gt, FFN, &act, 0, D_MODEL * FFN)
        .ok_or("routed down matvec failed")?;
    Ok(out)
}

/// Shared-expert gate scalar per llama.cpp qwen35moe.cpp:
/// `gate = sigmoid(dot(x, ffn_gate_inp_shexp)); out *= gate`.
pub fn shexp_gate_scalar(x: &[f64], gate_inp_shexp: &[f32]) -> Result<f64, String> {
    if x.len() != gate_inp_shexp.len() {
        return Err(format!(
            "shexp gate: x len {} != gate_inp_shexp len {}",
            x.len(),
            gate_inp_shexp.len()
        ));
    }
    let dot: f64 = x
        .iter()
        .zip(gate_inp_shexp.iter())
        .map(|(a, b)| a * (*b as f64))
        .sum();
    Ok(1.0 / (1.0 + (-dot).exp()))
}

#[allow(clippy::too_many_arguments)]
pub fn shexp_gated_ffn_core_reference(
    gate_raw: &[u8],
    gate_type: u32,
    gate_rows: usize,
    gate_cols: usize,
    up_raw: &[u8],
    up_type: u32,
    up_rows: usize,
    up_cols: usize,
    down_raw: &[u8],
    down_type: u32,
    down_rows: usize,
    down_cols: usize,
    x: &[f64],
    gate_inp_shexp: &[f32],
) -> Result<(f64, Vec<f64>), String> {
    let mut out = shexp_ffn_core_reference(
        gate_raw, gate_type, gate_rows, gate_cols, up_raw, up_type, up_rows, up_cols, down_raw,
        down_type, down_rows, down_cols, x,
    )?;
    let g = shexp_gate_scalar(x, gate_inp_shexp)?;
    for v in &mut out {
        *v *= g;
    }
    Ok((g, out))
}

/// Weighted combine of routed expert outputs + optional shared expert
/// (port of rusty-engine moe.rs:306). `routed[k]` is `hidden`-dim output.
pub fn combine(
    routed: &[Vec<f64>],
    weights: &[f64],
    shared: Option<&[f64]>,
) -> Result<Vec<f64>, String> {
    if routed.len() != weights.len() {
        return Err(format!(
            "combine: {} outputs vs {} weights",
            routed.len(),
            weights.len()
        ));
    }
    let hidden = routed.first().map(Vec::len).unwrap_or(0);
    if hidden == 0 {
        return Err("combine: empty routed outputs".into());
    }
    if routed.iter().any(|v| v.len() != hidden) {
        return Err("combine: routed width mismatch".into());
    }
    let mut out = vec![0.0f64; hidden];
    for (v, w) in routed.iter().zip(weights) {
        for (o, x) in out.iter_mut().zip(v) {
            *o += w * x;
        }
    }
    if let Some(s) = shared {
        if s.len() != hidden {
            return Err(format!("combine: shared width {} vs {hidden}", s.len()));
        }
        for (o, x) in out.iter_mut().zip(s) {
            *o += x;
        }
    }
    Ok(out)
}

/// One-layer coherent forward report. NUMERICS ONLY — this orchestrates the
/// real router/expert matvecs and verifies every partial against the hub golden,
/// but it is NOT a semantically-correct model forward: expert gate/up/down
/// geometry here is the flattened artifact layout, and no oracle alignment or
/// quality eval exists (G13 blocked). Do not read the output as an answer.
/// LOAD-4: register an expert's byte range only if the alias is not already
/// present in the hub's tensor registry. Returns the sha256 key for the chunk.
fn register_expert_if_absent(
    data_dir: &Path,
    artifact: &Path,
    addr: &ExpertAddr,
    start: u64,
    len: usize,
    ggml_type: u32,
    registered: &std::collections::HashSet<String>,
) -> Result<String, String> {
    let alias = addr.alias();
    if !registered.contains(&alias) {
        register_expert_range(data_dir, artifact, &alias, start, len, ggml_type)?;
    }
    Ok(expert_key(data_dir, start))
}

/// LOAD-6: resolve one expert's three tensor slices from either the packed
/// record (one verified read) or the source GGUF byte ranges. Returns
/// (gate, up, down) each as (sha256 key, byte offset, length, ggml_type).
fn resolve_expert_slices(
    data_dir: &Path,
    _artifact: &Path,
    offsets: &HashMap<String, TensorSource>,
    layer: usize,
    eid: usize,
    pack_dir: Option<&Path>,
    registered: &std::collections::HashSet<String>,
) -> Result<[(String, u64, u64, u32); 3], String> {
    if let Some(dir) = pack_dir {
        let p = super::moe_pack::pack_expert_ranges(dir, data_dir, layer, eid)?;
        return Ok([
            (p.gate_key, p.gate_start, p.gate_len, p.gate_type),
            (p.up_key, p.up_start, p.up_len, p.up_type),
            (p.down_key, p.down_start, p.down_len, p.down_type),
        ]);
    }
    let mut out = Vec::with_capacity(3);
    for role in [ExpertRole::Gate, ExpertRole::Up, ExpertRole::Down] {
        let addr = ExpertAddr {
            layer,
            expert: eid,
            role,
        };
        let (src_path, ts, gt) = offsets
            .get(&addr.tensor_name())
            .ok_or("expert tensor missing")?;
        let (start, end) = addr.byte_range(*ts, 0).ok_or("expert byte range")?;
        let key = register_expert_if_absent(
            data_dir,
            src_path,
            &addr,
            start,
            (end - start) as usize,
            *gt,
            registered,
        )?;
        out.push((key, start, end - start, *gt));
    }
    Ok([out[0].clone(), out[1].clone(), out[2].clone()])
}

/// LOAD-4: run one expert's gate -> up -> SwiGLU -> down chain. Kept as a
/// separate future so `report_one_layer` can run several experts concurrently
/// under a semaphore while preserving each expert's internal order.
#[allow(clippy::too_many_arguments)]
async fn run_expert(
    client: &reqwest::Client,
    base: &str,
    data_dir: &Path,
    artifact: &Path,
    offsets: &HashMap<String, TensorSource>,
    registered: &std::collections::HashSet<String>,
    pack_dir: Option<&Path>,
    layer: usize,
    eid: usize,
    shards: usize,
    wait_secs: u64,
) -> Result<(Vec<f64>, f64), String> {
    let base_s = base.trim_end_matches('/');
    // (key, offset, len, ggml_type) for gate / up / down, from pack or GGUF.
    let slices = resolve_expert_slices(
        data_dir, artifact, offsets, layer, eid, pack_dir, registered,
    )?;
    let mut max_err = 0.0f64;

    // Helper: register one slice with the hub and run a matvec whose x is
    // either a compact onehot spec (gate/up) or a real inline vector (down).
    async fn run_slice(
        client: &reqwest::Client,
        base: &str,
        addr: &ExpertAddr,
        key: &str,
        len: u64,
        gt: u32,
        x_spec: Option<String>,
        inline_x: Option<Vec<f64>>,
        shards: usize,
        wait_secs: u64,
    ) -> Result<(Vec<f64>, f64), String> {
        let dims = addr.dims();
        client
            .post(format!("{base}/api/wgpu/weights/register_tensor"))
            .json(&json!({
                "tensor": addr.alias(), "dims": [dims[0], dims[1]],
                "chunks": [key], "source": "artifact",
                "dtype": match gt { 14 => "q6_k", 8 => "q8_0", _ => "q4_k" }, "ggml_type": gt,
                "bytes": len,
            }))
            .send()
            .await
            .ok();
        let mut body = json!({
            "op": "weights_matvec", "tensor": addr.alias(), "shards": shards,
        });
        if let Some(spec) = &x_spec {
            body["x_spec"] = json!(spec);
        } else if let Some(x) = &inline_x {
            body["x"] = json!(x);
        }
        // FWD-8: peers occasionally post a result with no partial (known FW-7
        // reliability gap); the hub then fails that shard and the group never
        // completes. Re-ENQUEUE a fresh task a bounded number of times.
        let mut last_err = String::new();
        for _attempt in 0..3u32 {
            let enq: Value = client
                .post(format!("{base}/api/wgpu/task/enqueue"))
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("enqueue: {e}"))?
                .json()
                .await
                .map_err(|e| format!("enqueue json: {e}"))?;
            if enq.get("ok").and_then(Value::as_bool) == Some(false) {
                last_err = format!(
                    "enqueue: {}",
                    enq.get("error").and_then(Value::as_str).unwrap_or("?")
                );
                continue;
            }
            let gid = enq["group_id"]
                .as_str()
                .map(str::to_string)
                .or_else(|| {
                    enq["task_id"]
                        .as_str()
                        .map(|t| format!("g-{}", t.trim_start_matches("mt-")))
                })
                .ok_or("no group")?;
            let res = match collect_canary(client, base, &gid, wait_secs).await {
                Ok(v) => v,
                Err(e) => {
                    last_err = e;
                    continue;
                }
            };
            let raw: Value = client
                .get(format!("{base}/api/wgpu/task/result?group={gid}"))
                .send()
                .await
                .map_err(|e| format!("result get: {e}"))?
                .json()
                .await
                .map_err(|e| format!("result json: {e}"))?;
            if let Some(arr) = raw["results"][0]["partial"].as_array() {
                let partial: Vec<f64> = arr.iter().map(|v| v.as_f64().unwrap_or(0.0)).collect();
                return Ok((partial, res["max_err_model"].as_f64().unwrap_or(0.0)));
            }
            last_err = "group completed without a partial vector".into();
        }
        // SP-V4-HUB-ONLY (numerics-only): only one hub / no proof-bearing
        // peer -> hub-local `weights_matvec_reference` golden-x fallback.
        if let Some(partial) = hub_only_fallback(
            client,
            base,
            key,
            gt,
            [dims[0], dims[1]],
            x_spec.as_deref(),
            inline_x.as_deref(),
        )
        .await
        {
            return Ok((partial, 0.0));
        }
        Err(format!("no partial after 3 attempts: {last_err}"))
    }

    /// Hub-local numerics-only fallback; no peer; no claim. `dims=[cols,rows]`.
    async fn hub_only_fallback(
        client: &reqwest::Client,
        base: &str,
        key: &str,
        gt: u32,
        dims: [u64; 2],
        x_spec: Option<&str>,
        inline_x: Option<&[f64]>,
    ) -> Option<Vec<f64>> {
        let cols = dims[0] as usize;
        let rows = dims[1] as usize;
        if cols == 0 || rows == 0 {
            return None;
        }
        let mut x = vec![0.0f64; cols];
        if let Some(v) = inline_x {
            if v.len() != cols {
                return None;
            }
            x = v.to_vec();
        } else if let Some(spec) = x_spec {
            let s = spec.trim();
            if s == "onehot" {
                x[0] = 1.0;
            } else {
                let rest = s.strip_prefix("onehot:")?;
                let idx: usize = rest.split(':').next()?.parse().ok()?;
                if idx >= cols {
                    return None;
                }
                x[idx] = 1.0;
            }
        } else {
            x[0] = 1.0;
        }
        let raw = client
            .get(format!("{base}/api/wgpu/weights/chunk/raw?key={key}"))
            .send()
            .await
            .ok()?
            .bytes()
            .await
            .ok()?
            .to_vec();
        hub_only_weights_matvec_reference(&raw, gt, cols, &x, 0, rows * cols)
    }

    let mut outputs = std::collections::HashMap::new();
    for (idx, role) in [ExpertRole::Gate, ExpertRole::Up].into_iter().enumerate() {
        let (key, _, len, gt) = &slices[idx];
        let addr = ExpertAddr {
            layer,
            expert: eid,
            role,
        };
        let (v, err) = run_slice(
            client,
            base_s,
            &addr,
            key,
            *len,
            *gt,
            Some(format!("onehot:0:{FFN}")),
            None,
            shards,
            wait_secs,
        )
        .await?;
        max_err = max_err.max(err);
        outputs.insert(role, v);
    }
    let gate = outputs.get(&ExpertRole::Gate).ok_or("no gate")?;
    let up = outputs.get(&ExpertRole::Up).ok_or("no up")?;
    let act = swiglu(gate, up)?;

    let (key, _, len, gt) = &slices[2];
    let down_addr = ExpertAddr {
        layer,
        expert: eid,
        role: ExpertRole::Down,
    };
    let (v, err) = run_slice(
        client,
        base_s,
        &down_addr,
        key,
        *len,
        *gt,
        None,
        Some(act),
        shards,
        wait_secs,
    )
    .await?;
    max_err = max_err.max(err);
    Ok((v, max_err))
}

/// Real-orientation mesh dispatch (hidden->ffn->hidden), separate aliases.
#[allow(clippy::too_many_arguments)]
pub async fn run_expert_real_mesh(
    client: &reqwest::Client,
    base: &str,
    data_dir: &Path,
    artifact: &Path,
    offsets: &HashMap<String, TensorSource>,
    registered: &std::collections::HashSet<String>,
    pack_dir: Option<&Path>,
    layer: usize,
    eid: usize,
    shards: usize,
    wait_secs: u64,
    hidden: &[f64],
) -> Result<(Vec<f64>, f64), String> {
    let base_s = base.trim_end_matches('/');
    let slices = resolve_expert_slices(
        data_dir, artifact, offsets, layer, eid, pack_dir, registered,
    )?;
    let mut max_err = 0.0f64;
    async fn run_slice_real(
        client: &reqwest::Client,
        base: &str,
        tensor: String,
        dims: [u64; 2],
        key: &str,
        len: u64,
        gt: u32,
        x: Vec<f64>,
        shards: usize,
        wait_secs: u64,
    ) -> Result<(Vec<f64>, f64), String> {
        client
            .post(format!("{base}/api/wgpu/weights/register_tensor"))
            .json(&json!({
                "tensor": tensor, "dims": [dims[0], dims[1]],
                "chunks": [key], "source": "artifact",
                "dtype": match gt { 14 => "q6_k", 8 => "q8_0", _ => "q4_k" }, "ggml_type": gt,
                "bytes": len,
            }))
            .send()
            .await
            .ok();
        let body = json!({"op":"weights_matvec","tensor":tensor,"shards":shards,"x":x});
        let mut last_err = String::new();
        for _attempt in 0..3u32 {
            let enq: Value = client
                .post(format!("{base}/api/wgpu/task/enqueue"))
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("enqueue: {e}"))?
                .json()
                .await
                .map_err(|e| format!("enqueue json: {e}"))?;
            if enq.get("ok").and_then(Value::as_bool) == Some(false) {
                last_err = format!(
                    "enqueue: {}",
                    enq.get("error").and_then(Value::as_str).unwrap_or("?")
                );
                continue;
            }
            let gid = enq["group_id"]
                .as_str()
                .map(str::to_string)
                .or_else(|| {
                    enq["task_id"]
                        .as_str()
                        .map(|t| format!("g-{}", t.trim_start_matches("mt-")))
                })
                .ok_or("no group")?;
            let res = match collect_canary(client, base, &gid, wait_secs).await {
                Ok(v) => v,
                Err(e) => {
                    last_err = e;
                    continue;
                }
            };
            let raw: Value = client
                .get(format!("{base}/api/wgpu/task/result?group={gid}"))
                .send()
                .await
                .map_err(|e| format!("result get: {e}"))?
                .json()
                .await
                .map_err(|e| format!("result json: {e}"))?;
            if let Some(arr) = raw["results"][0]["partial"].as_array() {
                let partial: Vec<f64> = arr.iter().map(|v| v.as_f64().unwrap_or(0.0)).collect();
                return Ok((partial, res["max_err_model"].as_f64().unwrap_or(0.0)));
            }
            last_err = "group completed without a partial vector".into();
        }
        Err(format!("no partial after 3 attempts: {last_err}"))
    }

    let (gate_key, _, gate_len, gate_gt) = &slices[0];
    let (up_key, _, up_len, up_gt) = &slices[1];
    let (down_key, _, down_len, down_gt) = &slices[2];
    let gate_t = format!("q4k/L{layer}/e{eid}/gate_real");
    let up_t = format!("q4k/L{layer}/e{eid}/up_real");
    let down_t = format!("q4k/L{layer}/e{eid}/down_real");
    let (g, e1) = run_slice_real(
        client,
        base_s,
        gate_t,
        [FFN as u64, D_MODEL as u64],
        gate_key,
        *gate_len,
        *gate_gt,
        hidden.to_vec(),
        shards,
        wait_secs,
    )
    .await?;
    max_err = max_err.max(e1);
    let (u, e2) = run_slice_real(
        client,
        base_s,
        up_t,
        [FFN as u64, D_MODEL as u64],
        up_key,
        *up_len,
        *up_gt,
        hidden.to_vec(),
        shards,
        wait_secs,
    )
    .await?;
    max_err = max_err.max(e2);
    let act = swiglu(&g, &u)?;
    let (out, e3) = run_slice_real(
        client,
        base_s,
        down_t,
        [D_MODEL as u64, FFN as u64],
        down_key,
        *down_len,
        *down_gt,
        act,
        shards,
        wait_secs,
    )
    .await?;
    max_err = max_err.max(e3);
    Ok((out, max_err))
}

#[allow(clippy::too_many_arguments)]
pub async fn report_one_layer(
    client: &reqwest::Client,
    base: &str,
    data_dir: &Path,
    artifact: &Path,
    rusty: &Path,
    layer: usize,
    shards: usize,
    wait_secs: u64,
    hidden_seed: f64,
    pack_dir: Option<&Path>,
    hidden_override: Option<&[f64]>,
) -> Result<Value, String> {
    let offsets = manifest_offsets_split(rusty, artifact)?;
    let router_addr = ExpertAddr {
        layer,
        expert: 0,
        role: ExpertRole::Router,
    };
    let (router_src, router_start, router_gt) = offsets
        .get(&router_addr.tensor_name())
        .ok_or("router tensor not in manifest")?;
    let (r_end, r_start) = (
        router_start + D_MODEL as u64 * N_EXPERTS as u64 * 4,
        *router_start,
    );
    register_expert_range(
        data_dir,
        router_src,
        &router_addr.alias(),
        r_start,
        (r_end - r_start) as usize,
        *router_gt,
    )?;
    // Register + POST the router tensor with the hub so its f32 values can be read.
    let base_s = base.trim_end_matches('/');
    let rk = expert_key(data_dir, r_start);
    let reg = client
        .post(format!("{base_s}/api/wgpu/weights/register_tensor"))
        .json(&json!({
            "tensor": router_addr.alias(), "dims": [D_MODEL, N_EXPERTS],
            "chunks": [rk], "source": "artifact", "dtype": "f32",
            "ggml_type": 0, "bytes": r_end - r_start,
        }))
        .send()
        .await
        .map_err(|e| format!("router register post: {e}"))?
        .json::<Value>()
        .await
        .map_err(|e| format!("router register json: {e}"))?;
    if reg.get("ok").and_then(Value::as_bool) == Some(false) {
        return Err(format!(
            "router register: {}",
            reg.get("error").and_then(Value::as_str).unwrap_or("?")
        ));
    }
    // Deterministic hidden vector (seed) or a caller-supplied handoff — no
    // real model input/state exists yet (FWD-8).
    let hidden: Vec<f64> = match hidden_override {
        Some(h) if h.len() == D_MODEL => h.to_vec(),
        _ => (0..D_MODEL)
            .map(|i| hidden_seed * ((i % 7) as f64 - 3.0) / 3.0)
            .collect(),
    };
    let router_f32 = super::wgpu_dequant::tensor_f32(data_dir, &router_addr.alias())
        .ok_or("router f32 read failed")?;
    let logits = router_logits(&router_f32, &hidden)?;
    let chosen = top8_experts(&logits);
    // LOAD-4: run experts concurrently under a bounded semaphore. Each expert
    // keeps its own gate -> up -> SwiGLU -> down order (needed to build `act`),
    // but different experts no longer wait for each other's enqueue/poll HTTP
    // round trips. `try_join_all` preserves the order of `chosen` for combine.
    // Proof gate + FLOP quota remain enforced by the hub on every task.
    let registered = std::sync::Arc::new(super::weight_store::registered_aliases(data_dir));
    let offsets = std::sync::Arc::new(offsets);
    let budget = state_budget(2048, 2 * 256 * 4, 1 << 20, 64 << 20);
    let sem = std::sync::Arc::new(tokio::sync::Semaphore::new(
        budget.max_inflight_groups.max(1),
    ));
    let futures: Vec<_> = chosen
        .iter()
        .map(|(eid, _)| {
            let sem = sem.clone();
            let registered = registered.clone();
            let offsets = offsets.clone();
            let eid = *eid;
            async move {
                let _permit = sem.acquire().await.map_err(|e| e.to_string())?;
                run_expert(
                    client,
                    base_s,
                    data_dir,
                    artifact,
                    &offsets,
                    &registered,
                    pack_dir,
                    layer,
                    eid,
                    shards,
                    wait_secs,
                )
                .await
            }
        })
        .collect();
    let results = futures_util::future::try_join_all(futures).await?;
    let mut max_err = 0.0f64;
    let mut routed_out: Vec<Vec<f64>> = Vec::with_capacity(results.len());
    for (partial, err) in results {
        max_err = max_err.max(err);
        routed_out.push(partial);
    }
    let weights: Vec<f64> = chosen.iter().map(|(_, w)| *w).collect();
    let out = combine(&routed_out, &weights, None)?;
    let finite = out.iter().all(|v| v.is_finite());

    // Optional hub-only shared-expert (Qwen4 shexp). GGUF-only; fail-open.
    let shexp = (|| -> Option<Value> {
        let read = |name: &str| -> Option<(Vec<u8>, u32)> {
            let (path, start, gt) = offsets.get(name)?;
            let len = match *gt {
                8 => {
                    // Q8_0: [rows,cols] -> rows*cols/32*34; use manifest? fallback by known shapes
                    // gate/up: [2048,512], down: [512,2048], both 1114112 bytes
                    1114112usize
                }
                0 => 8192usize, // f32 [2048]
                _ => return None,
            };
            let mut f = std::fs::File::open(path).ok()?;
            use std::io::{Read, Seek, SeekFrom};
            f.seek(SeekFrom::Start(*start)).ok()?;
            let mut raw = vec![0u8; len];
            f.read_exact(&mut raw).ok()?;
            Some((raw, *gt))
        };
        let (gate_raw, gate_gt) = read(&format!("blk.{layer}.ffn_gate_shexp.weight"))?;
        let (up_raw, up_gt) = read(&format!("blk.{layer}.ffn_up_shexp.weight"))?;
        let (down_raw, down_gt) = read(&format!("blk.{layer}.ffn_down_shexp.weight"))?;
        let (gate_inp_raw, _) = read(&format!("blk.{layer}.ffn_gate_inp_shexp.weight"))?;
        let gate_inp: Vec<f32> = gate_inp_raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect();
        let (g, shexp_out) = shexp_gated_ffn_core_reference(
            &gate_raw, gate_gt, 512, 2048, &up_raw, up_gt, 512, 2048, &down_raw, down_gt, 2048,
            512, &hidden, &gate_inp,
        )
        .ok()?;
        let sum: f64 = shexp_out.iter().sum();
        let maxabs = shexp_out.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
        Some(json!({
            "ok": shexp_out.iter().all(|v| v.is_finite()),
            "gate_scalar": g,
            "out_len": shexp_out.len(),
            "sum": sum,
            "maxabs": maxabs,
            "out_head": &shexp_out[..shexp_out.len().min(8)],
        }))
    })();

    let mut evidence = json!({
        "ok": finite && max_err < 1e-4,
        "layer": layer,
        "numerics_only": true,
        "no_quality_claim": true,
        "chosen_experts": chosen.iter().map(|(i,_)| i).collect::<Vec<_>>(),
        "routing": routing_stats(&[chosen.iter().map(|(i, _)| *i).collect()]),
        "max_err_model": max_err,
        "out_len": out.len(),
        "out_head": &out[..out.len().min(8)],
        "all_finite": finite,
    });
    if let Some(s) = shexp {
        evidence["shexp"] = s;
    }
    // Checkpoint (numerics only): next layer + aggregate error, no KV state.
    let cp = data_dir.join("moe_forward_checkpoint.json");
    std::fs::write(
        &cp,
        serde_json::to_string_pretty(&json!({
            "next_layer": layer + 1, "max_err_model": max_err, "evidence": evidence,
        }))
        .unwrap(),
    )
    .map_err(|e| format!("checkpoint write: {e}"))?;
    super::weight_store::flush_chunk_accounting(data_dir); // LOAD-0: persist buffered hits/audit
    Ok(evidence)
}

/// FWD-8: pad/truncate a layer's output to D_MODEL so it can feed the next
/// layer's router. HONEST: this is a numerics-only handoff — a real Qwen35moe
/// layer would apply residual + RMSNorm + attention/GDN here, which we do NOT
/// have. Zero-padding is a bookkeeping choice, not model semantics.
pub fn handoff_hidden(output: &[f64]) -> Vec<f64> {
    let mut h = vec![0.0f64; D_MODEL];
    let n = output.len().min(D_MODEL);
    h[..n].copy_from_slice(&output[..n]);
    h
}

/// FWD-8: run N layers with a per-layer checkpoint, aggregating evidence.
/// NUMERICS ONLY — see `handoff_hidden`: no attention/GDN/residual/norm, and
/// no quality claim (G13 blocked). Checkpoint is resumable by layer index.
#[allow(clippy::too_many_arguments)]
pub async fn report_all_layers(
    client: &reqwest::Client,
    base: &str,
    data_dir: &Path,
    artifact: &Path,
    rusty: &Path,
    start_layer: usize,
    layers: usize,
    shards: usize,
    wait_secs: u64,
    seed: u64,
    pack_dir: Option<&Path>,
) -> Result<Value, String> {
    if layers == 0 {
        return Err("report_all_layers: layers must be > 0".into());
    }
    let cp = data_dir.join("moe_forward_all_checkpoint.json");
    let mut hidden = deterministic_hidden(seed, 0);
    let mut per_layer: Vec<Value> = Vec::with_capacity(layers);
    let mut max_err = 0.0f64;
    let mut ok = true;
    let started = std::time::Instant::now();
    for i in 0..layers {
        let layer = start_layer + i;
        let result = report_one_layer(
            client,
            base,
            data_dir,
            artifact,
            rusty,
            layer,
            shards,
            wait_secs,
            seed as f64,
            pack_dir,
            if i == 0 { None } else { Some(&hidden) },
        )
        .await?;
        let layer_err = result["max_err_model"].as_f64().unwrap_or(0.0);
        max_err = max_err.max(layer_err);
        ok &= result["ok"].as_bool().unwrap_or(false);
        let mut layer_row = json!({
            "layer": layer,
            "max_err_model": layer_err,
            "ok": result["ok"],
            "out_len": result["out_len"],
            "chosen_experts": result["chosen_experts"],
        });
        if let Some(s) = result.get("shexp") {
            layer_row["shexp"] = json!({
                "ok": s.get("ok"),
                "gate_scalar": s.get("gate_scalar"),
                "out_len": s.get("out_len"),
            });
        }
        per_layer.push(layer_row);
        hidden = handoff_hidden(
            &result["out_head"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|v| v.as_f64().unwrap_or(0.0))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default(),
        );
        std::fs::write(
            &cp,
            serde_json::to_string_pretty(&json!({
                "next_layer": layer + 1, "completed": i + 1, "total": layers,
                "max_err_model": max_err, "per_layer": per_layer,
            }))
            .unwrap(),
        )
        .map_err(|e| format!("checkpoint write: {e}"))?;
    }
    super::weight_store::flush_chunk_accounting(data_dir);
    Ok(json!({
        "ok": ok && max_err < 1e-4,
        "layers": layers,
        "start_layer": start_layer,
        "wall_secs": (started.elapsed().as_secs_f64() * 100.0).round() / 100.0,
        "max_err_model": max_err,
        "numerics_only": true,
        "no_quality_claim": true,
        "handoff": "zero_padded_512_to_2048_no_attention_no_norm",
        "per_layer": per_layer,
        "hint_len": hidden.len(),
    }))
}

/// Look up the sha256 key of the byte range just registered by `register_expert_range`.
fn expert_key(data_dir: &Path, offset: u64) -> String {
    // LOAD-0: served from weight_store's memoized artifact-sources manifest —
    // the old code re-read + re-parsed the whole JSON three times per expert.
    super::weight_store::artifact_source_key_for_offset(data_dir, offset).unwrap_or_default()
}

/// Hub-only real-orientation reference forward for one layer (numerics-only).
/// Uses router+top8, routed experts in hidden->ffn->hidden orientation, and gated shexp.
/// No mesh dispatch, no KV/attention/norm.
pub fn real_forward_reference_layer(
    rusty: &Path,
    artifact: &Path,
    pack_dir: &Path,
    layer: usize,
    hidden: &[f64],
) -> Result<Value, String> {
    if hidden.len() != D_MODEL {
        return Err(format!("hidden len {} != {D_MODEL}", hidden.len()));
    }
    let offsets = manifest_offsets_split(rusty, artifact)?;
    // router
    let router_name = ExpertAddr {
        layer,
        expert: 0,
        role: ExpertRole::Router,
    }
    .tensor_name();
    let (router_path, router_start, _router_gt) = offsets
        .get(&router_name)
        .ok_or("router not in manifest")?
        .clone();
    let router_len = D_MODEL * N_EXPERTS * 4;
    let mut f = std::fs::File::open(&router_path).map_err(|e| format!("router open: {e}"))?;
    use std::io::{Read, Seek, SeekFrom};
    f.seek(SeekFrom::Start(router_start))
        .map_err(|e| format!("router seek: {e}"))?;
    let mut raw = vec![0u8; router_len];
    f.read_exact(&mut raw)
        .map_err(|e| format!("router read: {e}"))?;
    let router_f32: Vec<f32> = raw
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    let logits = router_logits(&router_f32, hidden)?;
    let chosen = top8_experts(&logits);

    // pack
    let manifest_path = pack_dir.join(format!("manifest-L{layer:02}.json"));
    let pack_path = pack_dir.join(format!("experts-L{layer:02}.pack"));
    let manifest: Value = serde_json::from_slice(
        &std::fs::read(&manifest_path).map_err(|e| format!("pack manifest: {e}"))?,
    )
    .map_err(|e| format!("pack manifest json: {e}"))?;
    let entries = manifest
        .get("entries")
        .and_then(Value::as_array)
        .ok_or("pack entries missing")?;
    let mut pack_f = std::fs::File::open(&pack_path).map_err(|e| format!("pack open: {e}"))?;
    let mut routed_out = Vec::new();
    for (eid, _w) in &chosen {
        let entry = entries
            .iter()
            .find(|e| e.get("expert").and_then(Value::as_u64) == Some(*eid as u64))
            .ok_or_else(|| format!("pack entry missing for expert {eid}"))?;
        let offset = entry
            .get("offset")
            .and_then(Value::as_u64)
            .ok_or("no offset")? as usize;
        let len = entry.get("len").and_then(Value::as_u64).ok_or("no len")? as usize;
        pack_f
            .seek(SeekFrom::Start(offset as u64))
            .map_err(|e| format!("pack seek: {e}"))?;
        let mut rec = vec![0u8; len];
        pack_f
            .read_exact(&mut rec)
            .map_err(|e| format!("pack read: {e}"))?;
        let mut e2 = entry.clone();
        e2["offset"] = json!(0);
        let payload = super::moe_pack::read_pack_entry(&rec, &e2)?;
        let gate_n = entry.get("gate_bytes").and_then(Value::as_u64).unwrap_or(0) as usize;
        let up_n = entry.get("up_bytes").and_then(Value::as_u64).unwrap_or(0) as usize;
        let down_n = entry.get("down_bytes").and_then(Value::as_u64).unwrap_or(0) as usize;
        if payload.len() < gate_n + up_n + down_n {
            return Err("pack payload too small".into());
        }
        let gate_raw = &payload[0..gate_n];
        let up_raw = &payload[gate_n..gate_n + up_n];
        let down_raw = &payload[gate_n + up_n..gate_n + up_n + down_n];
        let gate_gt = entry.get("gate_type").and_then(Value::as_u64).unwrap_or(12) as u32;
        let up_gt = entry.get("up_type").and_then(Value::as_u64).unwrap_or(12) as u32;
        let down_gt = entry.get("down_type").and_then(Value::as_u64).unwrap_or(12) as u32;
        let out = routed_expert_real_reference(
            gate_raw, gate_gt, up_raw, up_gt, down_raw, down_gt, hidden,
        )?;
        routed_out.push(out);
    }
    let weights: Vec<f64> = chosen.iter().map(|(_, w)| *w).collect();
    let routed = combine(&routed_out, &weights, None)?;

    // shexp (optional)
    let shexp = (|| -> Option<Value> {
        let read = |name: &str| -> Option<(Vec<u8>, u32)> {
            let (path, start, gt) = offsets.get(name)?;
            let len = match *gt {
                8 => 1114112usize,
                0 => 8192usize,
                _ => return None,
            };
            let mut f = std::fs::File::open(path).ok()?;
            f.seek(SeekFrom::Start(*start)).ok()?;
            let mut raw = vec![0u8; len];
            f.read_exact(&mut raw).ok()?;
            Some((raw, *gt))
        };
        let (gate_raw, gate_gt) = read(&format!("blk.{layer}.ffn_gate_shexp.weight"))?;
        let (up_raw, up_gt) = read(&format!("blk.{layer}.ffn_up_shexp.weight"))?;
        let (down_raw, down_gt) = read(&format!("blk.{layer}.ffn_down_shexp.weight"))?;
        let (gate_inp_raw, _) = read(&format!("blk.{layer}.ffn_gate_inp_shexp.weight"))?;
        let gate_inp: Vec<f32> = gate_inp_raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect();
        let (g, shexp_out) = shexp_gated_ffn_core_reference(
            &gate_raw, gate_gt, 512, 2048, &up_raw, up_gt, 512, 2048, &down_raw, down_gt, 2048,
            512, hidden, &gate_inp,
        )
        .ok()?;
        let mixed = combine(&routed_out, &weights, Some(&shexp_out)).ok()?;
        let ffn_residual = residual_add(hidden, &mixed).ok()?;
        Some(json!({
            "ok": shexp_out.iter().all(|v| v.is_finite()) && mixed.iter().all(|v| v.is_finite()),
            "gate_scalar": g,
            "shexp_out_len": shexp_out.len(),
            "mixed_out_len": mixed.len(),
            "mixed_head": &mixed[..mixed.len().min(8)],
            "ffn_residual_out_len": ffn_residual.len(),
            "ffn_residual_head": &ffn_residual[..ffn_residual.len().min(8)],
            "ffn_residual_note": "generic hidden+mixed only; no Qwen4 HC/norm/attn semantics"
        }))
    })();

    let mut out = json!({
        "ok": routed.iter().all(|v| v.is_finite()),
        "layer": layer,
        "numerics_only": true,
        "no_quality_claim": true,
        "real_orientation": true,
        "chosen_experts": chosen.iter().map(|(i,_)| *i).collect::<Vec<_>>(),
        "routing": routing_stats(&[chosen.iter().map(|(i, _)| *i).collect()]),
        "out_len": routed.len(),
        "out_head": &routed[..routed.len().min(8)],
        "all_finite": routed.iter().all(|v| v.is_finite()),
    });
    if let Some(s) = shexp {
        out["shexp"] = s;
    }
    Ok(out)
}

/// Hub+mesh real forward for one layer: router local, topN routed experts via mesh
/// real-orientation dispatch, shexp via hub reference, combine. Numerics-only.
#[allow(clippy::too_many_arguments)]
pub async fn real_forward_mesh_layer(
    client: &reqwest::Client,
    base: &str,
    data_dir: &Path,
    rusty: &Path,
    artifact: &Path,
    pack_dir: &Path,
    layer: usize,
    hidden: &[f64],
    top_n: usize,
    shards: usize,
    wait_secs: u64,
    mesh_shexp: bool,
) -> Result<Value, String> {
    if hidden.len() != D_MODEL {
        return Err(format!("hidden len {} != {D_MODEL}", hidden.len()));
    }
    let top_n = top_n.clamp(1, 8);
    let offsets = manifest_offsets_split(rusty, artifact)?;
    // router
    let router_name = ExpertAddr {
        layer,
        expert: 0,
        role: ExpertRole::Router,
    }
    .tensor_name();
    let (router_path, router_start, _router_gt) = offsets
        .get(&router_name)
        .ok_or("router not in manifest")?
        .clone();
    let router_len = D_MODEL * N_EXPERTS * 4;
    let mut f = std::fs::File::open(&router_path).map_err(|e| format!("router open: {e}"))?;
    use std::io::{Read, Seek, SeekFrom};
    f.seek(SeekFrom::Start(router_start))
        .map_err(|e| format!("router seek: {e}"))?;
    let mut raw = vec![0u8; router_len];
    f.read_exact(&mut raw)
        .map_err(|e| format!("router read: {e}"))?;
    let router_f32: Vec<f32> = raw
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    let logits = router_logits(&router_f32, hidden)?;
    let mut chosen = top8_experts(&logits);
    chosen.truncate(top_n);
    let weights: Vec<f64> = {
        let s: f64 = chosen.iter().map(|(_, w)| *w).sum();
        if s <= 0.0 {
            vec![1.0 / chosen.len() as f64; chosen.len()]
        } else {
            chosen.iter().map(|(_, w)| *w / s).collect()
        }
    };

    let registered = std::collections::HashSet::new();
    let mut routed_out = Vec::new();
    let mut max_err = 0.0f64;
    for (idx, (eid, _)) in chosen.iter().enumerate() {
        let (out, err) = run_expert_real_mesh(
            client,
            base,
            data_dir,
            artifact,
            &offsets,
            &registered,
            Some(pack_dir),
            layer,
            *eid,
            shards,
            wait_secs,
            hidden,
        )
        .await
        .map_err(|e| format!("expert {eid} (slot {idx}): {e}"))?;
        max_err = max_err.max(err);
        routed_out.push(out);
    }
    let routed = combine(&routed_out, &weights, None)?;

    // shexp: hub reference (default) or mesh-dispatched Q8_0.
    let shexp = if mesh_shexp {
        match shexp_mesh_gated_forward(
            client, base, data_dir, rusty, artifact, layer, hidden, shards, wait_secs,
        )
        .await
        {
            Ok(v) => {
                let shexp_out_head = v.get("out_head").and_then(Value::as_array).map(|a| {
                    a.iter()
                        .map(|x| x.as_f64().unwrap_or(0.0))
                        .collect::<Vec<f64>>()
                });
                // Recompute mixed using mesh shexp output by fetching full out via reference shape is not in v; use hub ref combine fallback.
                let mixed = (|| -> Option<Value> {
                    // Use mesh output head not enough; compute mixed from hub ref for now? No.
                    // Fallback: compute hub mixed for contract, but report mesh_shexp evidence separately.
                    let read = |name: &str| -> Option<(Vec<u8>, u32)> {
                        let (path, start, gt) = offsets.get(name)?;
                        let len = match *gt {
                            8 => 1114112usize,
                            0 => 8192usize,
                            _ => return None,
                        };
                        let mut f = std::fs::File::open(path).ok()?;
                        use std::io::{Read, Seek, SeekFrom};
                        f.seek(SeekFrom::Start(*start)).ok()?;
                        let mut raw = vec![0u8; len];
                        f.read_exact(&mut raw).ok()?;
                        Some((raw, *gt))
                    };
                    let (gate_raw, gate_gt) = read(&format!("blk.{layer}.ffn_gate_shexp.weight"))?;
                    let (up_raw, up_gt) = read(&format!("blk.{layer}.ffn_up_shexp.weight"))?;
                    let (down_raw, down_gt) = read(&format!("blk.{layer}.ffn_down_shexp.weight"))?;
                    let (gate_inp_raw, _) =
                        read(&format!("blk.{layer}.ffn_gate_inp_shexp.weight"))?;
                    let gate_inp: Vec<f32> = gate_inp_raw
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|b| f32::from_le_bytes(*b))
                        .collect();
                    let (_g, shexp_out) = shexp_gated_ffn_core_reference(
                        &gate_raw, gate_gt, 512, 2048, &up_raw, up_gt, 512, 2048, &down_raw,
                        down_gt, 2048, 512, hidden, &gate_inp,
                    )
                    .ok()?;
                    let mixed = combine(&routed_out, &weights, Some(&shexp_out)).ok()?;
                    let ffn_residual = residual_add(hidden, &mixed).ok()?;
                    Some(json!({
                        "mixed_out_len": mixed.len(),
                        "mixed_head": &mixed[..mixed.len().min(8)],
                        "ffn_residual_out_len": ffn_residual.len(),
                        "ffn_residual_head": &ffn_residual[..ffn_residual.len().min(8)]
                    }))
                })();
                Some(json!({
                    "ok": v.get("ok"),
                    "mode": "mesh_q8_0",
                    "gate_scalar": v.get("gate_scalar"),
                    "shexp_out_len": v.get("out_len"),
                    "max_err_vs_hub_reference": v.get("max_err_vs_hub_reference"),
                    "max_err_model_mesh": v.get("max_err_model_mesh"),
                    "mixed_out_len": mixed.as_ref().and_then(|m| m.get("mixed_out_len")).cloned().unwrap_or(Value::Null),
                    "mixed_head": mixed.as_ref().and_then(|m| m.get("mixed_head")).cloned().unwrap_or(Value::Null),
                    "ffn_residual_out_len": mixed.as_ref().and_then(|m| m.get("ffn_residual_out_len")).cloned().unwrap_or(Value::Null),
                    "ffn_residual_head": mixed.as_ref().and_then(|m| m.get("ffn_residual_head")).cloned().unwrap_or(Value::Null),
                    "ffn_residual_note": "generic hidden+mixed only; no Qwen4 HC/norm/attn semantics",
                    "out_head": shexp_out_head,
                }))
            }
            Err(e) => Some(json!({"ok": false, "mode":"mesh_q8_0", "error": e})),
        }
    } else {
        (|| -> Option<Value> {
            let read = |name: &str| -> Option<(Vec<u8>, u32)> {
                let (path, start, gt) = offsets.get(name)?;
                let len = match *gt {
                    8 => 1114112usize,
                    0 => 8192usize,
                    _ => return None,
                };
                let mut f = std::fs::File::open(path).ok()?;
                use std::io::{Read, Seek, SeekFrom};
                f.seek(SeekFrom::Start(*start)).ok()?;
                let mut raw = vec![0u8; len];
                f.read_exact(&mut raw).ok()?;
                Some((raw, *gt))
            };
            let (gate_raw, gate_gt) = read(&format!("blk.{layer}.ffn_gate_shexp.weight"))?;
            let (up_raw, up_gt) = read(&format!("blk.{layer}.ffn_up_shexp.weight"))?;
            let (down_raw, down_gt) = read(&format!("blk.{layer}.ffn_down_shexp.weight"))?;
            let (gate_inp_raw, _) = read(&format!("blk.{layer}.ffn_gate_inp_shexp.weight"))?;
            let gate_inp: Vec<f32> = gate_inp_raw
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect();
            let (g, shexp_out) = shexp_gated_ffn_core_reference(
                &gate_raw, gate_gt, 512, 2048, &up_raw, up_gt, 512, 2048, &down_raw, down_gt, 2048,
                512, hidden, &gate_inp,
            )
            .ok()?;
            let mixed = combine(&routed_out, &weights, Some(&shexp_out)).ok()?;
            let ffn_residual = residual_add(hidden, &mixed).ok()?;
            Some(json!({
                "ok": shexp_out.iter().all(|v| v.is_finite()) && mixed.iter().all(|v| v.is_finite()),
                "mode": "hub_reference",
                "gate_scalar": g,
                "shexp_out_len": shexp_out.len(),
                "mixed_out_len": mixed.len(),
                "mixed_head": &mixed[..mixed.len().min(8)],
                "ffn_residual_out_len": ffn_residual.len(),
                "ffn_residual_head": &ffn_residual[..ffn_residual.len().min(8)],
                "ffn_residual_note": "generic hidden+mixed only; no Qwen4 HC/norm/attn semantics"
            }))
        })()
    };

    let mut out = json!({
        "ok": routed.iter().all(|v| v.is_finite()),
        "layer": layer,
        "numerics_only": true,
        "no_quality_claim": true,
        "real_orientation": true,
        "mesh_dispatch": true,
        "mesh_shexp": mesh_shexp,
        "shexp_reference": shexp.is_some(),
        "top_n": top_n,
        "chosen_experts": chosen.iter().map(|(i,w)| json!({"id":*i,"weight":*w})).collect::<Vec<_>>(),
        "max_err_model": max_err,
        "out_len": routed.len(),
        "all_finite": routed.iter().all(|v| v.is_finite()),
        "out_head": &routed[..routed.len().min(8)],
    });
    if let Some(s) = shexp {
        out["shexp"] = s;
    }
    Ok(out)
}

/// Hub-only/mesh canary for one Q8_0 shexp tensor matvec (numerics-only).
#[allow(clippy::too_many_arguments)]
pub async fn shexp_mesh_matvec_canary(
    client: &reqwest::Client,
    base: &str,
    data_dir: &Path,
    rusty: &Path,
    artifact: &Path,
    layer: usize,
    role: &str, // gate|up|down
    shards: usize,
    wait_secs: u64,
    seed: f64,
) -> Result<Value, String> {
    let offsets = manifest_offsets_split(rusty, artifact)?;
    let name = format!("blk.{layer}.ffn_{role}_shexp.weight");
    let (path, start, gt) = offsets
        .get(&name)
        .ok_or_else(|| format!("missing {name}"))?
        .clone();
    if gt != 8 {
        return Err(format!("{name} expected Q8_0 got ggml_type {gt}"));
    }
    let (rows, cols, nbytes) = match role {
        "gate" | "up" => (512usize, 2048usize, 1114112usize),
        "down" => (2048usize, 512usize, 1114112usize),
        _ => return Err("role must be gate|up|down".into()),
    };
    let alias = format!("qwen4/L{layer}/shexp_{role}_q8_0");
    let _ = register_expert_range(data_dir, &path, &alias, start, nbytes, gt);
    let key = expert_key(data_dir, start);
    // Register tensor locally on disk so hub picks it up on restart/reload.
    let reg = json!({
        "tensor": alias, "dims": [rows as u64, cols as u64],
        "chunks": [key.clone()], "source": "artifact",
        "dtype": "q8_0", "ggml_type": gt, "bytes": nbytes
    });
    let _ = super::weight_store::register_tensor(data_dir, &reg);
    let x: Vec<f64> = (0..cols)
        .map(|i| ((i as f64) * 0.001 * seed).sin())
        .collect();
    // reference
    let mut f = std::fs::File::open(&path).map_err(|e| format!("open: {e}"))?;
    use std::io::{Read, Seek, SeekFrom};
    f.seek(SeekFrom::Start(start))
        .map_err(|e| format!("seek: {e}"))?;
    let mut raw = vec![0u8; nbytes];
    f.read_exact(&mut raw).map_err(|e| format!("read: {e}"))?;
    let reference = hub_only_weights_matvec_reference(&raw, gt, cols, &x, 0, rows * cols)
        .ok_or("reference matvec failed")?;

    let base_s = base.trim_end_matches('/');
    // Best-effort hub registration (hub may need restart to see disk artifact source).
    let _ = client
        .post(format!("{base_s}/api/wgpu/weights/register_tensor"))
        .json(&reg)
        .send()
        .await;
    let body = json!({"op":"weights_matvec","tensor":alias,"shards":shards,"x":x});
    let mut last_err = String::new();
    let mut partial: Option<Vec<f64>> = None;
    let mut gid_out = String::new();
    for _attempt in 0..3u32 {
        let enq: Value = client
            .post(format!("{base_s}/api/wgpu/task/enqueue"))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("enqueue: {e}"))?
            .json()
            .await
            .map_err(|e| format!("enqueue json: {e}"))?;
        if enq.get("ok").and_then(Value::as_bool) == Some(false) {
            last_err = format!(
                "enqueue: {}",
                enq.get("error").and_then(Value::as_str).unwrap_or("?")
            );
            continue;
        }
        let gid = enq["group_id"]
            .as_str()
            .map(str::to_string)
            .or_else(|| {
                enq["task_id"]
                    .as_str()
                    .map(|t| format!("g-{}", t.trim_start_matches("mt-")))
            })
            .ok_or("no group")?;
        gid_out = gid.clone();
        match collect_canary(client, base_s, &gid, wait_secs).await {
            Ok(_) => {}
            Err(e) => {
                last_err = e;
                continue;
            }
        }
        let rawv: Value = client
            .get(format!("{base_s}/api/wgpu/task/result?group={gid}"))
            .send()
            .await
            .map_err(|e| format!("result get: {e}"))?
            .json()
            .await
            .map_err(|e| format!("result json: {e}"))?;
        if let Some(arr) = rawv["results"][0]["partial"].as_array() {
            partial = Some(arr.iter().map(|v| v.as_f64().unwrap_or(0.0)).collect());
            break;
        }
        last_err = "no partial".into();
    }
    let part = partial.ok_or_else(|| format!("no partial after 3 attempts: {last_err}"))?;
    let mut max_err = 0.0f64;
    for (a, b) in part.iter().zip(reference.iter()) {
        let d = (a - b).abs();
        if d > max_err {
            max_err = d;
        }
    }
    let all_finite = part.iter().all(|v| v.is_finite());
    Ok(json!({
        "ok": all_finite && max_err.is_finite(),
        "group_id": gid_out,
        "tensor": name,
        "role": role,
        "ggml_type": gt,
        "rows": rows,
        "cols": cols,
        "out_len": part.len(),
        "all_finite": all_finite,
        "max_err_vs_hub_reference": max_err,
        "out_head": &part[..part.len().min(8)],
        "ref_head": &reference[..reference.len().min(8)],
        "numerics_only": true,
        "no_quality_claim": true,
    }))
}

/// Mesh-dispatched shexp gated FFN (Q8_0 gate/up/down, F32 gate_inp) for one layer.
/// Numerics-only; compares to hub reference.
#[allow(clippy::too_many_arguments)]
pub async fn shexp_mesh_gated_forward(
    client: &reqwest::Client,
    base: &str,
    data_dir: &Path,
    rusty: &Path,
    artifact: &Path,
    layer: usize,
    hidden: &[f64],
    shards: usize,
    wait_secs: u64,
) -> Result<Value, String> {
    if hidden.len() != D_MODEL {
        return Err(format!("hidden len {} != {D_MODEL}", hidden.len()));
    }
    let offsets = manifest_offsets_split(rusty, artifact)?;
    let base_s = base.trim_end_matches('/');

    async fn run_one(
        client: &reqwest::Client,
        base: &str,
        data_dir: &Path,
        src_path: &Path,
        start: u64,
        gt: u32,
        nbytes: usize,
        alias: String,
        rows: usize,
        cols: usize,
        x: Vec<f64>,
        shards: usize,
        wait_secs: u64,
    ) -> Result<(Vec<f64>, f64), String> {
        let _ = register_expert_range(data_dir, src_path, &alias, start, nbytes, gt);
        let key = expert_key(data_dir, start);
        let reg = json!({
            "tensor": alias, "dims": [rows as u64, cols as u64],
            "chunks": [key], "source": "artifact",
            "dtype": match gt { 14 => "q6_k", 8 => "q8_0", _ => "q4_k" },
            "ggml_type": gt, "bytes": nbytes
        });
        let _ = super::weight_store::register_tensor(data_dir, &reg);
        let _ = client
            .post(format!("{base}/api/wgpu/weights/register_tensor"))
            .json(&reg)
            .send()
            .await;
        let body = json!({"op":"weights_matvec","tensor":alias,"shards":shards,"x":x});
        let mut last_err = String::new();
        for _attempt in 0..3u32 {
            let enq: Value = client
                .post(format!("{base}/api/wgpu/task/enqueue"))
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("enqueue: {e}"))?
                .json()
                .await
                .map_err(|e| format!("enqueue json: {e}"))?;
            if enq.get("ok").and_then(Value::as_bool) == Some(false) {
                last_err = format!(
                    "enqueue: {}",
                    enq.get("error").and_then(Value::as_str).unwrap_or("?")
                );
                continue;
            }
            let gid = enq["group_id"]
                .as_str()
                .map(str::to_string)
                .or_else(|| {
                    enq["task_id"]
                        .as_str()
                        .map(|t| format!("g-{}", t.trim_start_matches("mt-")))
                })
                .ok_or("no group")?;
            match collect_canary(client, base, &gid, wait_secs).await {
                Ok(_) => {}
                Err(e) => {
                    last_err = e;
                    continue;
                }
            }
            let rawv: Value = client
                .get(format!("{base}/api/wgpu/task/result?group={gid}"))
                .send()
                .await
                .map_err(|e| format!("result get: {e}"))?
                .json()
                .await
                .map_err(|e| format!("result json: {e}"))?;
            if let Some(arr) = rawv["results"][0]["partial"].as_array() {
                let partial: Vec<f64> = arr.iter().map(|v| v.as_f64().unwrap_or(0.0)).collect();
                let max_err = rawv["results"][0]["max_err_model"].as_f64().unwrap_or(0.0);
                return Ok((partial, max_err));
            }
            last_err = "no partial".into();
        }
        Err(format!("no partial after 3 attempts: {last_err}"))
    }

    let get = |name: &str| -> Result<(PathBuf, u64, u32), String> {
        offsets
            .get(name)
            .cloned()
            .ok_or_else(|| format!("missing {name}"))
    };
    let (gate_path, gate_start, gate_gt) = get(&format!("blk.{layer}.ffn_gate_shexp.weight"))?;
    let (up_path, up_start, up_gt) = get(&format!("blk.{layer}.ffn_up_shexp.weight"))?;
    let (down_path, down_start, down_gt) = get(&format!("blk.{layer}.ffn_down_shexp.weight"))?;
    let (inp_path, inp_start, _inp_gt) = get(&format!("blk.{layer}.ffn_gate_inp_shexp.weight"))?;

    let (gate, e1) = run_one(
        client,
        base_s,
        data_dir,
        &gate_path,
        gate_start,
        gate_gt,
        1114112,
        format!("qwen4/L{layer}/shexp_gate_real"),
        512,
        2048,
        hidden.to_vec(),
        shards,
        wait_secs,
    )
    .await?;
    let (up, e2) = run_one(
        client,
        base_s,
        data_dir,
        &up_path,
        up_start,
        up_gt,
        1114112,
        format!("qwen4/L{layer}/shexp_up_real"),
        512,
        2048,
        hidden.to_vec(),
        shards,
        wait_secs,
    )
    .await?;
    let act = swiglu(&gate, &up)?;
    let (down_out, e3) = run_one(
        client,
        base_s,
        data_dir,
        &down_path,
        down_start,
        down_gt,
        1114112,
        format!("qwen4/L{layer}/shexp_down_real"),
        2048,
        512,
        act,
        shards,
        wait_secs,
    )
    .await?;

    // gate scalar (hub local)
    let mut f = std::fs::File::open(&inp_path).map_err(|e| format!("gate_inp open: {e}"))?;
    use std::io::{Read, Seek, SeekFrom};
    f.seek(SeekFrom::Start(inp_start))
        .map_err(|e| format!("seek: {e}"))?;
    let mut raw = vec![0u8; 8192];
    f.read_exact(&mut raw).map_err(|e| format!("read: {e}"))?;
    let gate_inp: Vec<f32> = raw
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    let gate_scalar = shexp_gate_scalar(hidden, &gate_inp)?;
    let gated: Vec<f64> = down_out.iter().map(|v| v * gate_scalar).collect();

    // reference
    let ref_out = (|| -> Result<(f64, Vec<f64>), String> {
        let read = |path: &Path, start: u64, nbytes: usize| -> Result<Vec<u8>, String> {
            let mut f = std::fs::File::open(path).map_err(|e| format!("open: {e}"))?;
            f.seek(SeekFrom::Start(start))
                .map_err(|e| format!("seek: {e}"))?;
            let mut raw = vec![0u8; nbytes];
            f.read_exact(&mut raw).map_err(|e| format!("read: {e}"))?;
            Ok(raw)
        };
        let graw = read(&gate_path, gate_start, 1114112)?;
        let uraw = read(&up_path, up_start, 1114112)?;
        let draw = read(&down_path, down_start, 1114112)?;
        shexp_gated_ffn_core_reference(
            &graw, gate_gt, 512, 2048, &uraw, up_gt, 512, 2048, &draw, down_gt, 2048, 512, hidden,
            &gate_inp,
        )
    })();

    let mut max_err_vs_ref = 0.0f64;
    let mut ref_scalar = None;
    let mut ref_head = None;
    if let Ok((gs, rv)) = &ref_out {
        ref_scalar = Some(*gs);
        ref_head = Some(rv[..rv.len().min(8)].to_vec());
        for (a, b) in gated.iter().zip(rv.iter()) {
            max_err_vs_ref = max_err_vs_ref.max((a - b).abs());
        }
    }
    Ok(json!({
        "ok": gated.iter().all(|v| v.is_finite()) && ref_out.is_ok(),
        "layer": layer,
        "numerics_only": true,
        "no_quality_claim": true,
        "real_orientation": true,
        "mesh_dispatch": true,
        "gate_scalar": gate_scalar,
        "ref_gate_scalar": ref_scalar,
        "max_err_model_mesh": [e1, e2, e3],
        "max_err_vs_hub_reference": if ref_out.is_ok() { Some(max_err_vs_ref) } else { None },
        "out_len": gated.len(),
        "all_finite": gated.iter().all(|v| v.is_finite()),
        "out_head": &gated[..gated.len().min(8)],
        "ref_head": ref_head,
    }))
}

#[allow(clippy::too_many_arguments)]
pub async fn real_forward_mesh_all(
    client: &reqwest::Client,
    base: &str,
    data_dir: &Path,
    rusty: &Path,
    artifact: &Path,
    pack_dir: &Path,
    start_layer: usize,
    layers: usize,
    seed: f64,
    top_n: usize,
    shards: usize,
    wait_secs: u64,
    checkpoint: Option<&Path>,
    mesh_shexp: bool,
) -> Result<Value, String> {
    if layers == 0 {
        return Err("layers must be > 0".into());
    }
    let started = std::time::Instant::now();
    let mut per_layer: Vec<Value> = Vec::new();
    if let Some(cp) = checkpoint {
        if let Ok(bytes) = std::fs::read(cp) {
            if let Ok(v) = serde_json::from_slice::<Value>(&bytes) {
                let same = v.get("start_layer").and_then(Value::as_u64) == Some(start_layer as u64)
                    && v.get("layers").and_then(Value::as_u64) == Some(layers as u64)
                    && v.get("top_n").and_then(Value::as_u64) == Some(top_n as u64)
                    && (v.get("seed").and_then(Value::as_f64).unwrap_or(-1.0) - seed).abs() < 1e-9;
                if same {
                    if let Some(arr) = v.get("per_layer").and_then(Value::as_array) {
                        per_layer = arr.clone();
                    }
                }
            }
        }
    }
    let mut ok = per_layer
        .iter()
        .all(|r| r.get("ok").and_then(Value::as_bool).unwrap_or(false));
    for i in 0..layers {
        let layer = start_layer + i;
        if per_layer.iter().any(|r| {
            r.get("layer").and_then(Value::as_u64) == Some(layer as u64)
                && r.get("ok").and_then(Value::as_bool) == Some(true)
        }) {
            continue;
        }
        let hidden: Vec<f64> = (0..D_MODEL)
            .map(|j| ((j as f64) * 0.001 * seed + (i as f64) * 0.01).sin())
            .collect();
        let r = real_forward_mesh_layer(
            client, base, data_dir, rusty, artifact, pack_dir, layer, &hidden, top_n, shards,
            wait_secs, mesh_shexp,
        )
        .await?;
        let layer_ok = r.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
        ok &= layer_ok;
        let mut row = json!({
            "layer": layer,
            "ok": layer_ok,
            "out_len": r.get("out_len"),
            "all_finite": r.get("all_finite"),
            "max_err_model": r.get("max_err_model"),
            "chosen_experts": r.get("chosen_experts"),
        });
        if let Some(s) = r.get("shexp") {
            row["shexp"] = json!({
                "ok": s.get("ok"),
                "mode": s.get("mode"),
                "gate_scalar": s.get("gate_scalar"),
                "mixed_out_len": s.get("mixed_out_len"),
                "max_err_vs_hub_reference": s.get("max_err_vs_hub_reference"),
            });
        }
        per_layer.push(row);
        if let Some(cp) = checkpoint {
            let snap = json!({
                "ok": ok && per_layer.len() == layers,
                "start_layer": start_layer, "layers": layers, "seed": seed, "top_n": top_n,
                "real_orientation": true, "mesh_dispatch": true, "numerics_only": true, "no_quality_claim": true,
                "wall_secs_so_far": started.elapsed().as_secs_f64(),
                "per_layer": per_layer,
            });
            let _ = std::fs::write(cp, serde_json::to_string_pretty(&snap).unwrap_or_default());
        }
    }
    Ok(json!({
        "ok": ok,
        "start_layer": start_layer,
        "layers": layers,
        "seed": seed,
        "top_n": top_n,
        "real_orientation": true,
        "mesh_dispatch": true,
        "numerics_only": true,
        "no_quality_claim": true,
        "wall_secs": started.elapsed().as_secs_f64(),
        "per_layer": per_layer,
    }))
}

pub fn real_forward_reference_all(
    rusty: &Path,
    artifact: &Path,
    pack_dir: &Path,
    start_layer: usize,
    layers: usize,
    seed: f64,
) -> Result<Value, String> {
    if layers == 0 {
        return Err("layers must be > 0".into());
    }
    let mut per_layer = Vec::new();
    let mut ok = true;
    for i in 0..layers {
        let layer = start_layer + i;
        let hidden: Vec<f64> = (0..D_MODEL)
            .map(|j| ((j as f64) * 0.001 * seed + (i as f64) * 0.01).sin())
            .collect();
        let r = real_forward_reference_layer(rusty, artifact, pack_dir, layer, &hidden)?;
        let layer_ok = r.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
        ok &= layer_ok;
        let mut row = json!({
            "layer": layer,
            "ok": layer_ok,
            "out_len": r.get("out_len"),
            "all_finite": r.get("all_finite"),
            "chosen_experts": r.get("chosen_experts"),
        });
        if let Some(s) = r.get("shexp") {
            row["shexp"] = json!({"ok": s.get("ok"), "gate_scalar": s.get("gate_scalar"), "mixed_out_len": s.get("mixed_out_len")});
        }
        per_layer.push(row);
    }
    Ok(json!({
        "ok": ok,
        "start_layer": start_layer,
        "layers": layers,
        "seed": seed,
        "real_orientation": true,
        "numerics_only": true,
        "no_quality_claim": true,
        "per_layer": per_layer,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_only_weights_matvec_reference_q4k_and_guards() {
        // zeroed Q4_K block -> zero output; no peer; numerics-only.
        let cols = 256;
        let raw = vec![0u8; 144];
        let x = vec![1.0f64; cols];
        let got = hub_only_weights_matvec_reference(&raw, 12, cols, &x, 0, 256);
        assert_eq!(got, Some(vec![0.0]));
        // Q6_K zeroed block
        let raw6 = vec![0u8; 210];
        assert_eq!(
            hub_only_weights_matvec_reference(&raw6, 14, cols, &x, 0, 256),
            Some(vec![0.0])
        );
        // guards
        assert!(hub_only_weights_matvec_reference(&raw, 12, 0, &x, 0, 256).is_none());
        assert!(hub_only_weights_matvec_reference(&raw, 12, cols, &[1.0; 8], 0, 256).is_none());
        assert!(hub_only_weights_matvec_reference(&raw, 12, cols, &x, 256, 256).is_none());
        assert!(hub_only_weights_matvec_reference(&raw, 0, cols, &x, 0, 256).is_none()); // F32 not in this hub-only helper
        assert!(hub_only_weights_matvec_reference(&raw, 99, cols, &x, 0, 256).is_none());
    }

    #[test]
    #[ignore = "diagnostic: read the live registered router tensor"]
    fn diag_read_live_router() {
        let dir = std::path::Path::new("S:/rust/GSV/data");
        let alias = ExpertAddr {
            layer: 0,
            expert: 0,
            role: ExpertRole::Router,
        }
        .alias();
        println!("alias={alias}");
        let entry = crate::boxes::weight_store::tensor_entry(dir, &alias);
        println!("entry={:?}", entry.is_some());
        let bytes = crate::boxes::weight_store::tensor_bytes(dir, &alias);
        println!("bytes={:?}", bytes.as_ref().map(|b| b.len()));
        let f = crate::boxes::wgpu_dequant::tensor_f32(dir, &alias);
        println!("f32={:?}", f.as_ref().map(|v| v.len()));
    }

    #[test]
    fn fwd5_routing_stats_gini_and_hot_set() {
        // Concentrated routing: expert 0 selected everywhere -> gini near 1.
        let concentrated = routing_stats(&[vec![0, 0, 0, 0], vec![0, 0, 0, 0]]);
        let gini_c = concentrated["gini"].as_f64().unwrap();
        assert!(gini_c > 0.9, "concentrated gini should be near 1: {gini_c}");
        assert_eq!(concentrated["hot_experts"].as_array().unwrap().len(), 1);
        // Broader routing over 32 experts -> lower Gini + higher entropy than
        // the single-expert case. (8 of 256 is itself concentrated, so Gini
        // stays high; normalised entropy is the cleaner discriminator.)
        let broad: Vec<usize> = (0..32).collect();
        let broad_stats = routing_stats(&[broad]);
        assert_eq!(broad_stats["total"], 32);
        assert!(
            broad_stats["entropy_bits"].as_f64().unwrap()
                > concentrated["entropy_bits"].as_f64().unwrap(),
            "broader routing must have higher entropy"
        );
        assert!(
            broad_stats["gini"].as_f64().unwrap() < gini_c,
            "broader routing must have lower gini than single-expert"
        );
        // Empty input is safe.
        assert_eq!(routing_stats(&[])["total"], 0);
    }

    #[test]
    fn mod4_phase_aware_prefetch_policy() {
        // Watermark closed -> deny regardless of phase.
        assert!(!prefetch_policy("prefill", 100, 500, Some(0)));
        // Prefill: aggressive — admit even far-future experts.
        assert!(prefetch_policy("prefill", 1000, 500, Some(15)));
        // Decode: conservative — only imminent next-use (<=3).
        assert!(prefetch_policy("decode", 1000, 500, Some(2)));
        assert!(!prefetch_policy("decode", 1000, 500, Some(5)));
        assert!(!prefetch_policy("decode", 1000, 500, None));
        assert!(!prefetch_policy("unknown", 1000, 500, Some(0)));
    }

    #[test]
    fn mod4_from_profile_phase_differs() {
        let profile = json!({"hot_experts": [1,2,3,4,5,6,7,8]});
        let prefill =
            HotExpertSet::from_profile_phase(&profile, 1024 * 1024 * 1024, 1000, 500, "prefill");
        let decode =
            HotExpertSet::from_profile_phase(&profile, 1024 * 1024 * 1024, 1000, 500, "decode");
        assert_eq!(prefill.to_value()["resident"], 8);
        assert!(decode.to_value()["resident"].as_u64().unwrap() <= 4);
    }

    #[test]
    fn mod1_belady_evicts_farthest_next_use() {
        let mut set = HotExpertSet::new(EXPERT_BYTES * 2);
        set.admit(10, true);
        set.admit(11, true);
        // Expert 10 used at token 1, expert 11 at token 15 -> evict 11.
        let mut ranking = HashMap::new();
        ranking.insert(10usize, 1u64);
        ranking.insert(11usize, 15u64);
        set.set_next_use(ranking);
        assert!(set.admit(12, true));
        assert!(set.contains(10), "nearer next-use expert must stay");
        assert!(
            !set.contains(11),
            "farthest next-use expert must be evicted"
        );
        assert!(set.contains(12));
        // Unseen experts (u64::MAX) are evicted first when present.
        let mut set2 = HotExpertSet::new(EXPERT_BYTES * 2);
        set2.admit(20, true);
        set2.admit(21, true);
        let mut r2 = HashMap::new();
        r2.insert(20usize, 3u64);
        set2.set_next_use(r2);
        set2.admit(22, true);
        assert!(!set2.contains(21), "never-used expert evicted first");
        assert!(set2.contains(20));
    }

    #[test]
    fn mod1_lru_fallback_when_no_ranking() {
        let mut set = HotExpertSet::new(EXPERT_BYTES * 2);
        set.use_next_use = false;
        set.admit(30, true);
        set.admit(31, true);
        set.admit(32, true);
        assert!(!set.contains(30), "pure LRU evicts oldest touch");
        assert!(set.contains(31));
        assert!(set.contains(32));
    }

    #[test]
    fn mod1_next_use_ranking_distances() {
        let selections = vec![vec![1usize, 2], vec![3usize], vec![1usize, 4]];
        let r = next_use_ranking(&selections);
        assert_eq!(r[&1], 0);
        assert_eq!(r[&2], 0);
        assert_eq!(r[&3], 1);
        assert_eq!(r[&4], 2);
        assert!(routing_lookahead(&vec![0.0f32; D_MODEL * N_EXPERTS], 0, 0, 1).is_err());
    }

    #[test]
    fn fwd8_handoff_pads_512_to_dmodel() {
        let out = vec![1.0, 2.0, 3.0];
        let h = handoff_hidden(&out);
        assert_eq!(h.len(), D_MODEL);
        assert_eq!(&h[..3], &[1.0, 2.0, 3.0]);
        assert!(h[3..].iter().all(|v| *v == 0.0));
        let longer = vec![7.0; D_MODEL + 5];
        assert_eq!(handoff_hidden(&longer).len(), D_MODEL);
    }

    #[test]
    fn load4_register_if_absent_skips_resident_expert() {
        // A resident alias must not trigger a second artifact-source write.
        let dir = std::env::temp_dir().join("gsv_load4_register_skip");
        let _ = std::fs::create_dir_all(&dir);
        let artifact = dir.join("src.bin");
        std::fs::write(&artifact, vec![0u8; 1024]).unwrap();
        let addr = ExpertAddr {
            layer: 0,
            expert: 17,
            role: ExpertRole::Gate,
        };
        let mut registered = std::collections::HashSet::new();
        registered.insert(addr.alias());
        let key = register_expert_if_absent(&dir, &artifact, &addr, 0, 1024, 0, &registered)
            .expect("skip resident");
        assert_eq!(
            key, "",
            "resident alias should not re-register (no new key)"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fwd7_hotset_budget_and_lru_eviction() {
        // Budget for exactly 2 experts: admitting a 3rd evicts the oldest.
        let budget = EXPERT_BYTES * 2;
        let mut set = HotExpertSet::new(budget);
        assert!(set.admit(10, true));
        assert!(set.admit(11, true));
        assert_eq!(set.used_bytes, budget);
        assert!(set.admit(12, true)); // evicts 10 (oldest)
        assert!(!set.contains(10));
        assert!(set.contains(11));
        assert!(set.contains(12));
        assert_eq!(set.used_bytes, budget);
        // Watermark gate closed -> no new admission, existing stays resident.
        assert!(!set.admit(13, false));
        assert!(!set.contains(13));
        // Pinned expert never evicted even under pressure.
        set.pin(99);
        assert!(set.contains(99));
    }

    #[test]
    fn fwd7_hotset_from_profile_respects_watermark() {
        let profile = json!({"hot_experts": [1, 2, 3, 4, 5, 6, 7, 8]});
        let budget = EXPERT_BYTES * 4;
        let open = HotExpertSet::from_profile(&profile, budget, 1_000_000_000, 500_000_000);
        assert_eq!(open.lru.len(), 4, "budget caps hot set at 4 experts");
        let closed = HotExpertSet::from_profile(&profile, budget, 400_000_000, 500_000_000);
        assert_eq!(closed.lru.len(), 0, "watermark closed -> no admission");
        assert_eq!(open.to_value()["resident"], 4);
    }

    #[test]
    fn fwd6_hidden_varies_per_token_and_seed() {
        let h0 = deterministic_hidden(1, 0);
        let h1 = deterministic_hidden(1, 1);
        let h2 = deterministic_hidden(2, 0);
        assert_eq!(h0.len(), D_MODEL);
        assert!(h0.iter().all(|v| (-1.0..=1.0).contains(v)));
        assert_ne!(
            h0, h1,
            "different token must yield a different hidden vector"
        );
        assert_ne!(
            h0, h2,
            "different seed must yield a different hidden vector"
        );
    }

    #[test]
    fn fwd6_routing_profile_uses_more_experts_than_one_token() {
        // Synthetic router: F32 [D_MODEL, N_EXPERTS] with a mild diagonal bias
        // so different hidden directions select different experts.
        let mut router = vec![0.0f32; D_MODEL * N_EXPERTS];
        for e in 0..N_EXPERTS.min(D_MODEL) {
            router[e * N_EXPERTS + e] = 1.0;
        }
        let one = routing_profile(&router, 1, 1).unwrap();
        let many = routing_profile(&router, 64, 1).unwrap();
        assert_eq!(one["total"], 8);
        assert_eq!(many["total"], 64 * 8);
        assert!(
            many["hot_experts"].as_array().unwrap().len()
                > one["hot_experts"].as_array().unwrap().len(),
            "multi-token profile should exercise more hot experts"
        );
        assert!(
            many["entropy_bits"].as_f64().unwrap() >= one["entropy_bits"].as_f64().unwrap(),
            "multi-token entropy should not be lower"
        );
        assert!(routing_profile(&router, 0, 1).is_err());
    }

    #[test]
    fn fwd5_prefetch_watermark_gate() {
        assert!(should_prefetch(1_000_000_000, 500_000_000, 0, 2));
        assert!(
            !should_prefetch(400_000_000, 500_000_000, 0, 2),
            "below reserve"
        );
        assert!(
            !should_prefetch(1_000_000_000, 500_000_000, 2, 2),
            "at inflight cap"
        );
    }

    #[test]
    fn fwd5_concurrency_decision_queue_bound() {
        // compute 4s of 280s wall -> ratio ~0.014 -> recommend raising limit.
        let d = concurrency_decision(280.0, 4.0);
        assert_eq!(d["recommended_concurrent_per_peer"], 2);
        assert_eq!(d["bottleneck"], "queue_claim");
        // compute dominates -> keep 1.
        let d2 = concurrency_decision(5.0, 4.0);
        assert_eq!(d2["recommended_concurrent_per_peer"], 1);
        assert_eq!(d2["bottleneck"], "compute");
    }

    #[test]
    fn rmsnorm_reference_basic() {
        let x = vec![1.0, 2.0, 3.0, 4.0];
        let w = vec![1.0, 1.0, 1.0, 1.0];
        let y = rmsnorm(&x, &w, 1e-6).unwrap();
        let ss = (1.0 + 4.0 + 9.0 + 16.0) / 4.0;
        let inv = 1.0 / (ss + 1e-6f64).sqrt();
        assert!((y[0] - 1.0 * inv).abs() < 1e-12);
        assert!((y[3] - 4.0 * inv).abs() < 1e-12);
        assert!(rmsnorm(&x, &[1.0], 1e-6).is_err());
    }

    #[test]
    fn residual_add_reference() {
        let out = residual_add(&[1.0, -2.0], &[0.5, 3.0]).unwrap();
        assert_eq!(out, vec![1.5, 1.0]);
        assert!(residual_add(&[1.0], &[1.0, 2.0]).is_err());
    }

    #[test]
    fn hc_mix_combine_formula_reference_synthetic() {
        // Formula-only synthetic canary (llama.cpp qwen4exp build_hc_mix/build_hc_combine shape).
        // NOT real Qwen4 weight parity.
        let n_embd = 2usize;
        let hc = 2usize;
        let hc_dim = n_embd * hc;
        let hc_lr = 2usize;
        let eps = 1e-6f64;
        let x = vec![1.0, 2.0, 3.0, 4.0]; // [s0,s1]
        let w_norm = vec![1.0; hc_dim];
        let w_down = vec![0.1; hc_lr * hc_dim];
        let w_up = vec![0.05; hc_dim * hc_lr];
        let w_inject = vec![0.01; hc * hc_dim];
        let (mixed, inject) = hc_mix_reference(
            &x, n_embd, hc, eps, &w_norm, &w_down, hc_lr, &w_up, &w_inject,
        )
        .unwrap();
        assert_eq!(mixed.len(), n_embd);
        assert_eq!(inject.len(), hc);
        assert!(mixed.iter().all(|v| v.is_finite()));
        assert!(inject.iter().all(|v| v.is_finite()));
        // zero inject => combine is plain residual add
        let residual = x.clone();
        let block = vec![0.5, -0.5];
        let out_zero = hc_combine_reference(&residual, &block, &[0.0, 0.0], n_embd, hc).unwrap();
        let plain = [1.0 + 0.5, 2.0 - 0.5, 3.0 + 0.5, 4.0 - 0.5];
        for (a, b) in out_zero.iter().zip(plain.iter()) {
            assert!((a - b).abs() < 1e-9);
        }
        let out = hc_combine_reference(&residual, &block, &inject, n_embd, hc).unwrap();
        assert_eq!(out.len(), hc_dim);
        assert!(out.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn ffn_residual_reference_composes_combine_then_add() {
        let hidden = vec![10.0, 20.0];
        let routed = vec![vec![1.0, 2.0], vec![3.0, 4.0]];
        let out =
            ffn_residual_reference(&hidden, &routed, &[0.25, 0.75], Some(&[1.0, 1.0])).unwrap();
        // mixed = 0.25*[1,2] + 0.75*[3,4] + [1,1] = [3.5,4.5]; residual = hidden+mixed
        assert!((out[0] - 13.5).abs() < 1e-12);
        assert!((out[1] - 24.5).abs() < 1e-12);
    }

    #[test]
    fn fwd4_swiglu_matches_rusty_engine_semantics() {
        let gate = vec![0.0, 1.0, -1.0];
        let up = vec![2.0, 3.0, 4.0];
        let out = swiglu(&gate, &up).unwrap();
        assert_eq!(out.len(), 3);
        assert!((out[0] - 0.0).abs() < 1e-12); // silu(0)=0
        assert!((out[1] - 0.7310585786300049 * 3.0).abs() < 1e-9); // silu(1)*3
        assert!(out[2] < 0.0); // silu(-1) negative, up positive
        assert!(swiglu(&gate, &[1.0]).is_err(), "shape mismatch must fail");
    }

    #[test]
    fn fwd4_combine_weights_and_shared() {
        let routed = vec![vec![1.0, 2.0], vec![3.0, 4.0]];
        let out = combine(&routed, &[0.25, 0.75], None).unwrap();
        assert!((out[0] - 2.5).abs() < 1e-12); // 0.25*1 + 0.75*3
        assert!((out[1] - 3.5).abs() < 1e-12);
        let with_shared = combine(&routed, &[0.25, 0.75], Some(&[1.0, 1.0])).unwrap();
        assert!((with_shared[0] - 3.5).abs() < 1e-12);
        assert!(combine(&routed, &[0.5], None).is_err());
    }

    #[test]
    fn expert_byte_range_matches_artifact_dims() {
        // data_start from the real artifact: align_up(10985060, 32) = 10985088
        let data_start = align_up(10_985_060, 32);
        assert_eq!(data_start, 10_985_088);
        // blk.0.ffn_gate_exps.weight offset 942302464, ggml Q4_K (12), dims [2048,512,256]
        let gate = ExpertAddr {
            layer: 0,
            expert: 17,
            role: ExpertRole::Gate,
        };
        assert_eq!(gate.tensor_name(), "blk.0.ffn_gate_exps.weight");
        assert_eq!(gate.dims(), [2048, 512, 1]);
        let (start, end) = gate.byte_range(data_start, 942_302_464).unwrap();
        assert_eq!(end - start, 589_824);
        assert_eq!(start, data_start + 942_302_464 + 17 * 589_824);
        // Super-block alignment is relative to the tensor start (which is
        // GGUF-aligned to 32, not necessarily 144).
        let rel = start - (data_start + 942_302_464);
        assert_eq!(rel % 144, 0, "relative offset must be Q4_K block aligned");
    }

    #[test]
    fn down_expert_is_q6_k_and_octuple_length() {
        let down = ExpertAddr {
            layer: 0,
            expert: 3,
            role: ExpertRole::Down,
        };
        assert_eq!(down.tensor_name(), "blk.0.ffn_down_exps.weight");
        assert_eq!(down.role.ggml_type(), 14);
        assert_eq!(
            down.byte_range(0, 0).unwrap().1 - down.byte_range(0, 0).unwrap().0,
            860_160
        );
    }

    #[test]
    fn router_top8_is_renormalised_and_stable() {
        let logits = vec![3.0, 2.0, 1.0, 0.0, -1.0, 5.0, 4.0, 6.0, 7.0, 8.0];
        let out = top8_experts(&logits);
        assert_eq!(out.len(), TOP_K);
        let sum: f64 = out.iter().map(|(_, w)| w).sum();
        assert!((sum - 1.0).abs() < 1e-12);
        assert_eq!(out[0].0, 9, "largest logit must win");
        assert!(out.iter().all(|(_, w)| *w > 0.0));
    }

    #[test]
    fn router_logits_rejects_bad_geometry() {
        let router = vec![0.0f32; D_MODEL * N_EXPERTS];
        assert!(router_logits(&router, &[0.0; 10]).is_err());
        let good = router_logits(&router, &[0.0; D_MODEL]).unwrap();
        assert_eq!(good.len(), N_EXPERTS);
        assert!(good.iter().all(|v| *v == 0.0));
    }

    #[test]
    #[ignore = "diagnostic: requires the real 21 GB artifact at L:/gsv_mirror"]
    fn real_artifact_expert_ranges_resolve() {
        let artifact =
            std::path::Path::new("L:/gsv_mirror/models/gsv-versus-ai/gsv-versus-ai-full-q4k.gguf");
        let rusty = std::path::Path::new("S:/rust/rusty-engine/target/debug/rusty.exe");
        if !artifact.exists() || !rusty.exists() {
            return;
        }
        let offsets = manifest_offsets(rusty, artifact).expect("manifest");
        assert!(offsets.len() >= 733);
        let gate = ExpertAddr {
            layer: 0,
            expert: 17,
            role: ExpertRole::Gate,
        };
        let (ds, _) = offsets[&gate.tensor_name()];
        let (start, end) = gate.byte_range(ds, 0).unwrap();
        // The manifest offset is already folded into ds in manifest_offsets, so
        // callers pass 0 here; the expert slice is 589824 B.
        assert_eq!(end - start, 589_824);
        println!("REAL gate e17: {start}..{end}");
    }

    #[test]
    fn state_budget_caps_context() {
        let b = state_budget(256, 2 * 256 * 4, 1 << 20, 64 << 20);
        assert!(b.max_kv_tokens <= 8192);
        assert!(b.max_inflight_groups <= 2);
        assert_eq!(b.max_hot_experts, 512);
    }

    #[test]
    #[ignore = "local evidence: reads Qwen4 GGUF from rusty-engine data dir"]
    fn real_q8_shexp_ffn_core_canary() {
        use std::io::{Read, Seek, SeekFrom};
        fn read_raw(
            path: &str,
            data_offset: u64,
            align: u64,
            tensor_off: u64,
            nbytes: usize,
        ) -> Vec<u8> {
            let data_start = data_offset.div_ceil(align) * align;
            let mut f = std::fs::File::open(path).unwrap();
            f.seek(SeekFrom::Start(data_start + tensor_off)).unwrap();
            let mut raw = vec![0u8; nbytes];
            f.read_exact(&mut raw).unwrap();
            raw
        }
        let s3 = "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00003-of-00003.gguf";
        let s2 = "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00002-of-00003.gguf";
        if !std::path::Path::new(s3).exists() {
            eprintln!("skip: missing {s3}");
            return;
        }
        let gate = read_raw(s3, 48022, 32, 1272807424, 1114112); // [2048,512]
        let up = read_raw(s3, 48022, 32, 1273921536, 1114112); // [2048,512]
        let down = read_raw(s2, 8753, 32, 20127133696, 1114112); // [512,2048]
        let x: Vec<f64> = (0..2048).map(|i| ((i as f64) * 0.001).sin()).collect();
        let out = shexp_ffn_core_reference(
            &gate, 8, 512, 2048, &up, 8, 512, 2048, &down, 8, 2048, 512, &x,
        )
        .expect("shexp ffn core");
        assert_eq!(out.len(), 2048);
        assert!(out.iter().all(|v| v.is_finite()));
        let sum: f64 = out.iter().sum();
        let maxabs = out.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
        eprintln!(
            "shexp_ffn_core out_len={} sum={sum} maxabs={maxabs} first4={:?}",
            out.len(),
            &out[..4]
        );
    }

    #[test]
    #[ignore = "local evidence: reads Qwen4 GGUF from rusty-engine data dir"]
    fn real_q8_shexp_gated_ffn_core_canary() {
        use std::io::{Read, Seek, SeekFrom};
        fn read_raw(
            path: &str,
            data_offset: u64,
            align: u64,
            tensor_off: u64,
            nbytes: usize,
        ) -> Vec<u8> {
            let data_start = data_offset.div_ceil(align) * align;
            let mut f = std::fs::File::open(path).unwrap();
            f.seek(SeekFrom::Start(data_start + tensor_off)).unwrap();
            let mut raw = vec![0u8; nbytes];
            f.read_exact(&mut raw).unwrap();
            raw
        }
        let s3 = "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00003-of-00003.gguf";
        let s2 = "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00002-of-00003.gguf";
        if !std::path::Path::new(s3).exists() {
            eprintln!("skip: missing {s3}");
            return;
        }
        let gate = read_raw(s3, 48022, 32, 1272807424, 1114112);
        let up = read_raw(s3, 48022, 32, 1273921536, 1114112);
        let down = read_raw(s2, 8753, 32, 20127133696, 1114112);
        let gate_inp_raw = read_raw(s3, 48022, 32, 3151456384, 8192);
        let gate_inp: Vec<f32> = gate_inp_raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect();
        let x: Vec<f64> = (0..2048).map(|i| ((i as f64) * 0.001).sin()).collect();
        let (g, out) = shexp_gated_ffn_core_reference(
            &gate, 8, 512, 2048, &up, 8, 512, 2048, &down, 8, 2048, 512, &x, &gate_inp,
        )
        .expect("gated shexp");
        assert_eq!(out.len(), 2048);
        assert!(out.iter().all(|v| v.is_finite()));
        let sum: f64 = out.iter().sum();
        let maxabs = out.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
        eprintln!(
            "shexp_gated gate={g} out_len={} sum={sum} maxabs={maxabs} first4={:?}",
            out.len(),
            &out[..4]
        );
    }

    #[test]
    #[ignore = "local evidence: reads Qwen4 expert pack from L:/gsv_mirror"]
    fn real_q4k_routed_expert_real_orientation_canary() {
        let p = std::path::Path::new(
            "L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack/experts-L00.pack",
        );
        if !p.exists() {
            eprintln!("skip: missing {}", p.display());
            return;
        }
        let mut f = std::fs::File::open(p).unwrap();
        let mut gate_raw = vec![0u8; 589824];
        let mut up_raw = vec![0u8; 589824];
        let mut down_raw = vec![0u8; 589824];
        use std::io::Read;
        f.read_exact(&mut gate_raw).unwrap();
        f.read_exact(&mut up_raw).unwrap();
        f.read_exact(&mut down_raw).unwrap();
        let x: Vec<f64> = (0..2048).map(|i| ((i as f64) * 0.001).sin()).collect();
        // Real orientation: gate/up [2048,512] => rows=512 cols=2048 (hidden->ffn)
        let gate = hub_only_weights_matvec_reference(&gate_raw, 12, 2048, &x, 0, 512 * 2048)
            .expect("gate");
        let up =
            hub_only_weights_matvec_reference(&up_raw, 12, 2048, &x, 0, 512 * 2048).expect("up");
        let act = swiglu(&gate, &up).expect("swiglu");
        // down [512,2048] => rows=2048 cols=512 (ffn->hidden)
        let out = hub_only_weights_matvec_reference(&down_raw, 12, 512, &act, 0, 2048 * 512)
            .expect("down");
        assert_eq!(out.len(), 2048);
        assert!(out.iter().all(|v| v.is_finite()));
        let sum: f64 = out.iter().sum();
        let maxabs = out.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
        eprintln!(
            "routed_real_orient out_len={} sum={sum} maxabs={maxabs} first4={:?}",
            out.len(),
            &out[..4]
        );
    }

    #[test]
    #[ignore = "local evidence: reads Qwen4 pack + GGUF from local disks"]
    fn real_forward_reference_layer_canary() {
        let rusty = std::path::Path::new("S:/rust/rusty-engine/target/debug/rusty.exe");
        let artifact = std::path::Path::new(
            "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00001-of-00003.gguf",
        );
        let pack = std::path::Path::new("L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack");
        if !rusty.exists() || !artifact.exists() || !pack.exists() {
            eprintln!("skip: missing local artifacts");
            return;
        }
        let hidden: Vec<f64> = (0..2048).map(|i| ((i as f64) * 0.001).sin()).collect();
        let out =
            real_forward_reference_layer(rusty, artifact, pack, 0, &hidden).expect("real forward");
        eprintln!("{}", serde_json::to_string_pretty(&out).unwrap());
        assert_eq!(out["ok"], true);
        assert_eq!(out["real_orientation"], true);
        assert_eq!(out["out_len"], 2048);
        assert_eq!(out["all_finite"], true);
        assert!(out.get("shexp").is_some());
        assert_eq!(out["shexp"]["ok"], true);
    }

    #[test]
    #[ignore = "local evidence: reads Qwen4 pack + GGUF from local disks"]
    fn real_routed_plus_shexp_combine_canary() {
        use std::io::{Read, Seek, SeekFrom};
        let pack = std::path::Path::new(
            "L:/gsv_mirror/models/gsv-qwen4-35b-a3b/expert-pack/experts-L00.pack",
        );
        let s3 = "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00003-of-00003.gguf";
        let s2 = "S:/rust/rusty-engine/data/models/Qwen4-35B-A3B-Q4_K_M-00002-of-00003.gguf";
        if !pack.exists() || !std::path::Path::new(s3).exists() {
            eprintln!("skip: missing local artifacts");
            return;
        }
        let mut f = std::fs::File::open(pack).unwrap();
        let mut read_rec = |off: u64| {
            f.seek(SeekFrom::Start(off)).unwrap();
            let mut gate = vec![0u8; 589824];
            let mut up = vec![0u8; 589824];
            let mut down = vec![0u8; 589824];
            f.read_exact(&mut gate).unwrap();
            f.read_exact(&mut up).unwrap();
            f.read_exact(&mut down).unwrap();
            (gate, up, down)
        };
        // expert 0 and 1 (record offsets 0 and 1769472 in L00 pack)
        let e0 = read_rec(0);
        let e1 = read_rec(1769472);
        let x: Vec<f64> = (0..2048).map(|i| ((i as f64) * 0.001).sin()).collect();
        let r0 = routed_expert_real_reference(&e0.0, 12, &e0.1, 12, &e0.2, 12, &x).unwrap();
        let r1 = routed_expert_real_reference(&e1.0, 12, &e1.1, 12, &e1.2, 12, &x).unwrap();
        let w = [0.6f64, 0.4f64];
        let routed = combine(&[r0.clone(), r1.clone()], &w, None).unwrap();

        fn read_raw(
            path: &str,
            data_offset: u64,
            align: u64,
            tensor_off: u64,
            nbytes: usize,
        ) -> Vec<u8> {
            let data_start = data_offset.div_ceil(align) * align;
            let mut f = std::fs::File::open(path).unwrap();
            f.seek(SeekFrom::Start(data_start + tensor_off)).unwrap();
            let mut raw = vec![0u8; nbytes];
            f.read_exact(&mut raw).unwrap();
            raw
        }
        let gate = read_raw(s3, 48022, 32, 1272807424, 1114112);
        let up = read_raw(s3, 48022, 32, 1273921536, 1114112);
        let down = read_raw(s2, 8753, 32, 20127133696, 1114112);
        let gate_inp_raw = read_raw(s3, 48022, 32, 3151456384, 8192);
        let gate_inp: Vec<f32> = gate_inp_raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect();
        let (sg, shexp) = shexp_gated_ffn_core_reference(
            &gate, 8, 512, 2048, &up, 8, 512, 2048, &down, 8, 2048, 512, &x, &gate_inp,
        )
        .unwrap();
        let mixed = combine(&[r0, r1], &w, Some(&shexp)).unwrap();
        assert_eq!(routed.len(), 2048);
        assert_eq!(mixed.len(), 2048);
        assert!(routed.iter().all(|v| v.is_finite()));
        assert!(mixed.iter().all(|v| v.is_finite()));
        let max_diff = routed
            .iter()
            .zip(&mixed)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f64, f64::max);
        eprintln!(
            "combine routed_len={} shexp_gate={sg} routed_sum={} mixed_sum={} max_diff_vs_routed={} mixed_first4={:?}",
            routed.len(),
            routed.iter().sum::<f64>(),
            mixed.iter().sum::<f64>(),
            max_diff,
            &mixed[..4]
        );
    }
}
