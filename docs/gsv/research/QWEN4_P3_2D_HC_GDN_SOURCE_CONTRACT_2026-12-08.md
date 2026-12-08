# QWEN4 P3-2d — HC/GDN source-grounded contract (minimal)

**Date:** 2026-12-08  
**Status:** source-grounded evidence (no runtime oracle, no MTP, no quality claim)  
**Source:** vendored llama.cpp b12969 (74e7f446) src/models/qwen4exp.cpp in S:/rust/llama-rs/vendor/llama-cpp-sys-2-0.1.161/llama.cpp.

## Scope
Structural semantics needed for Rusty P3-1/P3-2 block-graph wiring. Does **not** prove numeric parity.

## Block structure (per layer)
- Residual stream: [n_embd, hc, T], hc=4 (dsv4_hc_mult), init = repeat embedding over hc.
- If is_ple(il): es_hc = build_ple(...) before attn mix.
- **Attn HC:** ttn_mix = build_hc_mix(res_hc, hc_attn_norm, hc_attn_down, hc_attn_up, hc_attn_inject, hc_attn_down_inject)
  - cur = attn_mix.cur ([n_embd,T]) -> uild_layer_attn_linear if recurrent else uild_layer_attn.
  - es_hc = build_hc_combine(res_hc, cur, attn_mix.inject).
- **FFN HC:** same mix/combine pattern with hc_ffn_*.
  - cur = ffn_mix.cur -> uild_layer_ffn (MoE routed+shared, SiLU, softmax, scale) -> combine.
- uild_hc_mix: grouped RMSNorm (eps=f_norm_rms_eps) scaled by [n_embd,hc] gamma (converter folded 1+w), reshape to [hc_dim,T]; down+SiLU+up gate; sigmoid(gate) * norm; mean collapse over hc streams => [n_embd,T]. Inject path gives [hc,T] scatter weights (scaled 1/hc).
- uild_hc_combine: w = 2*sigmoid(inject) reshaped [1,hc,T]; esidual + block_out*broadcast*w (identity comb; zero inject => plain residual add).

## Linear-attn / GDN (recurrent layers)
- qkvz = mm(wqkv_z,x) -> [qkv_mixed|z], 
_z=ssm_d_state*ssm_dt_rank=4096, 
_qkv=8192.
- eta_alpha = mm(ssm_beta_alpha_cat,x) -> beta rows then alpha rows (dt_rank each); eta=sigmoid(beta).
- gate = -A_log.exp() * softplus(alpha + ssm_dt_bias) (shape [1,num_v_heads,T,S]).
- conv: input is qkv_mixed with conv_channels=2*head_k_dim*num_k_heads + head_v_dim*num_v_heads=8192, kernel [conv_kernel,8192]; conv then SiLU.
- split conv output: q [head_k_dim,num_k_heads,T,S], k same, v [head_v_dim,num_v_heads,T,S].
- q,k = GDN L2 norm (eps=f_norm_rms_eps).
- recurrent state [head_v_dim,head_v_dim,num_v_heads,S]; output = build_recurrent_attn(...) updates state.
- gated norm: msnorm(output, ssm_norm) * sigmoid(z_2d), reshape to [inner,T*S], then ssm_out proj.

## Full-attn layers
- Q proj outputs [q|gate] interleaved per head (
_embd_head_k*n_head*2); split q/gate views.
- q/k RMSNorm, RoPE (IMRoPE), optional QSA selection.
- attn output gated by sigmoid(gate) then wo.
- qwen4exp.attention.key_length/value_length=256, head_count=16, head_count_kv=2.

## Dims (this model, metadata-grounded)
embd=2048 inner=4096 state=128 groups=16 dt_rank=32 heads=16 kv=2 key=256 val=256 conv=4 hc=4 hc_lr=256 experts=256 used=8 ffn=512 ple=128 full_attn_interval=4 pattern [T,T,T,F]x10.

## Remaining for P3
- Runtime oracle parity for GDN recurrence/state math and HC numerics (RAM-safe node).
- PLE integration semantics (per_layer_token_embd / ple tensors) and final norm/lm_head wiring.
- qwen4exp tokenizer/chat-template/decode loop.
