# QWEN4 P3-2e — PLE source-grounded contract (minimal)

**Date:** 2026-12-08  
**Status:** source-grounded evidence (no runtime oracle, no MTP, no quality claim)  
**Source:** vendored llama.cpp b12969 (74e7f446) src/models/qwen4exp.cpp (uild_inp_ple, uild_ple).

## What PLE is (structural)
Per-layer embedding gate/conv augmentation for layers where is_ple(il) is true (ple_per_layer=128 in this model). Runs before attn HC mix.

## Input
- per_layer_tok_embd rows gathered by token/head indices (
_heads * n_tokens I32), scaled by per_layer_tok_embd_scale if present.
- Reshaped to [ple_head_dim * n_heads, n_tokens] (emb).

## build_ple(hidden=[n_embd,hc,T], emb, il)
- key = mm(ple_key, emb); alue = mm(ple_value, emb).
- Grouped RMSNorm (per hc stream, gamma [n_embd,hc], eps=_norm_rms_eps): key_n = norm(key, ple_norm_key), query_n = norm(hidden, ple_norm_query).
- Gate: s = sum_rows(key_n * query_n) / sqrt(n_embd); gate = sigmoid(sgn(s) * sqrt(clamp(abs(s),1e-6,inf))) (signed sqrt then sigmoid).
- Value broadcast over hc streams: 3=[n_embd,1,T] -> repeat hc -> gated = v3*gate.
- Conv branch: grouped norm(gated, ple_norm_conv) -> depthwise causal conv with dilation ple_ngram_size, kernel ple_conv_kernel, history (kern-1)*dil from recurrent state p_l; SiLU -> reshape [n_embd,hc,T].
- Output: hidden + gated + conv_out.

## Notes
- Shapes depend on dsv4_hc_mult (hc=4), 
_embd=2048, PLE tensors present in GGUF (ple_key/value/norm_*/conv1d, per_layer_token_embd ggml_type 20 BF16 per earlier evidence).
- Full numeric parity still needs oracle/runtime fixtures.
