//! GSV mesh browser WASM SIMD math kernels.
//!
//! The `/wgpu` hub page ships a small WebGPU runner whose JS CPU reference
//! checks (REF) are also written in plain JS. This module replaces those hot
//! reference paths with WASM SIMD128 kernels so the phone/Pi browser lane
//! spends its cycles in native WASM, not the (slower, harder to optimise) JS
//! interpreter loop.
//!
//! Build (MSYS2 bash, from repo root):
//!   cargo build --release -p mesh-wasm --target wasm32-unknown-unknown
//!   cp target/wasm32-unknown-unknown/release/mesh_wasm.wasm ui/assets/mesh-wasm.wasm
//!
//! The browser feature-detects SIMD at instantiation time; if `WebAssembly`
//! rejects the module (no SIMD128), the page falls back to its JS reference.
//!
//! ABI: all pointers are into this module's exported linear memory (`memory`).
//! JS writes f32 inputs via `mesh_alloc` + (Float32Array view on
//! `memory.buffer`), calls the kernel, reads the outputs, then `mesh_free`s.
//! No side effects, no globals, no threads.

#![allow(clippy::missing_safety_doc)]

use std::alloc::{alloc, dealloc, Layout};
#[cfg(target_arch = "wasm32")]
use std::arch::wasm32::{
    f32x4, f32x4_add, f32x4_convert_u32x4, f32x4_mul, f32x4_splat, f32x4_sub,
    u16x8_extend_high_u8x16, u16x8_extend_low_u8x16, u32x4_extend_high_u16x8,
    u32x4_extend_low_u16x8, u8x16_shr, u8x16_splat, v128, v128_and, v128_load, v128_store,
};
// Native builds (unit tests) only compile the scalar Q4_K kernel; SIMD math is
// wasm32-only by design. These stubs keep native `cargo test` compiling.
#[cfg(not(target_arch = "wasm32"))]
#[allow(non_camel_case_types, dead_code)]
type v128 = u128;
#[cfg(not(target_arch = "wasm32"))]
#[allow(non_snake_case, dead_code)]
fn f32x4(_v: f32) -> v128 {
    0
}
#[cfg(target_arch = "wasm32")]
#[inline(always)]
fn make4(a: f32, b: f32, c: f32, d: f32) -> v128 {
    f32x4(a, b, c, d)
}
#[cfg(not(target_arch = "wasm32"))]
fn make4(_a: f32, _b: f32, _c: f32, _d: f32) -> v128 {
    0
}
#[cfg(not(target_arch = "wasm32"))]
fn f32x4_add(a: v128, _b: v128) -> v128 {
    a
}
#[cfg(not(target_arch = "wasm32"))]
fn f32x4_mul(a: v128, _b: v128) -> v128 {
    a
}
#[cfg(not(target_arch = "wasm32"))]
fn f32x4_splat(_v: f32) -> v128 {
    0
}
#[cfg(not(target_arch = "wasm32"))]
fn f32x4_sub(a: v128, _b: v128) -> v128 {
    a
}

const ALIGN: usize = 4;

/// Raw byte allocator hook used by the JS side. Returns a pointer to `size`
/// uninitialised bytes aligned to 4, or 0 on failure.
#[no_mangle]
pub extern "C" fn mesh_alloc(size: usize) -> *mut u8 {
    let Ok(layout) = Layout::from_size_align(size.max(ALIGN), ALIGN) else {
        return std::ptr::null_mut();
    };
    unsafe { alloc(layout) }
}

/// Companion to `mesh_alloc`. `size` must match the earlier call exactly.
#[no_mangle]
pub unsafe extern "C" fn mesh_free(ptr: *mut u8, size: usize) {
    if ptr.is_null() || size == 0 {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(size.max(ALIGN), ALIGN) {
        dealloc(ptr, layout);
    }
}

#[inline(always)]
unsafe fn loadx4(p: *const f32) -> v128 {
    p.cast::<v128>().read_unaligned()
}

#[inline(always)]
unsafe fn lanes(v: v128) -> [f32; 4] {
    std::mem::transmute(v)
}

#[inline(always)]
unsafe fn sumx4(v: v128) -> f32 {
    let l = lanes(v);
    l[0] + l[1] + l[2] + l[3]
}

/// y[r] = Σ_k W[r*kK + k] * X[k] for r in [0, rows).
#[no_mangle]
#[cfg_attr(target_arch = "wasm32", target_feature(enable = "simd128"))]
pub unsafe extern "C" fn mesh_matvec(
    w: *const f32,
    x: *const f32,
    y: *mut f32,
    rows: usize,
    k_: usize,
) {
    mesh_matvec_partial(w, x, y, rows, k_, 0, k_);
}

/// y[r] = Σ_{k in [k0, k1)} W[r*row_stride + k] * X[k] — partial-K matvec used by
/// the `matvec_shard` op (row-major W with arbitrary row stride; X is indexed
/// with an absolute base at k0). Enables sharded reductions on mesh peers.
#[no_mangle]
#[cfg_attr(target_arch = "wasm32", target_feature(enable = "simd128"))]
pub unsafe extern "C" fn mesh_matvec_partial(
    w: *const f32,
    x: *const f32,
    y: *mut f32,
    rows: usize,
    row_stride: usize,
    k0: usize,
    k1: usize,
) {
    if k1 <= k0 {
        for r in 0..rows {
            *y.add(r) = 0.0;
        }
        return;
    }
    for r in 0..rows {
        let row = w.add(r * row_stride);
        let mut acc = f32x4_splat(0.0);
        let mut base = k0;
        while base + 4 <= k1 {
            let wv = loadx4(row.add(base));
            let xv = loadx4(x.add(base));
            acc = f32x4_add(acc, f32x4_mul(wv, xv));
            base += 4;
        }
        let mut sum = sumx4(acc);
        while base < k1 {
            sum += *row.add(base) * *x.add(base);
            base += 1;
        }
        *y.add(r) = sum;
    }
}

/// f16 -> f32 widening (same field math as GSV `wgpu_dequant::f16_to_f32`).
#[inline(always)]
fn f16_to_f32(h: u16) -> f32 {
    let sign = ((h >> 15) as u32) << 31;
    let exp = ((h >> 10) & 0x1F) as u32;
    let frac = (h & 0x3FF) as u32;
    let bits = match exp {
        0 => {
            if frac == 0 {
                sign
            } else {
                // Match GSV wgpu_dequant::f16_to_f32 exactly: start the
                // subnormal exponent at 113 (bias-1), not at `exp` (0),
                // otherwise `d`/`min` scales blow up by ~2^14.
                let mut e = 113u32;
                let mut f = frac;
                while f & 0x400 == 0 {
                    f <<= 1;
                    e -= 1;
                }
                sign | (e << 23) | ((f & 0x3FF) << 13)
            }
        }
        0x1F => sign | 0x7F80_0000 | (frac << 13),
        _ => sign | ((exp + 112) << 23) | (frac << 13),
    };
    f32::from_bits(bits)
}

#[inline(always)]
fn scale_min_k4(j: usize, q: &[u8]) -> (u8, u8) {
    if j < 4 {
        (q[j] & 63, q[j + 4] & 63)
    } else {
        (
            (q[j + 4] & 0xF) | ((q[j - 4] >> 6) << 4),
            (q[j + 4] >> 4) | ((q[j] >> 6) << 4),
        )
    }
}

/// GASV WASM lane: dequantize `blocks` Q4_K super-blocks (144 B -> 256 f32)
/// natively instead of in the JS interpreter. Same math as
/// `gsv::boxes::wgpu_dequant::dequant_q4_k`.
///
/// # Safety
/// `src` must point to `blocks * 144` readable bytes and `dst` to
/// `blocks * 256` writable f32 slots, both from `mesh_alloc`.
#[no_mangle]
pub unsafe extern "C" fn mesh_dequant_q4_k(src: *const u8, dst: *mut f32, blocks: usize) {
    for b in 0..blocks {
        let base = b * 144;
        let block = std::slice::from_raw_parts(src.add(base), 144);
        let d = f16_to_f32(u16::from_le_bytes([block[0], block[1]]));
        let dmin = f16_to_f32(u16::from_le_bytes([block[2], block[3]]));
        let scales = &block[4..16];
        let qs = &block[16..144];
        let mut o = b * 256;
        for grp in 0..4 {
            let (sc0, m0) = scale_min_k4(grp * 2, scales);
            let (sc1, m1) = scale_min_k4(grp * 2 + 1, scales);
            let d1 = d * sc0 as f32;
            let dm1 = dmin * m0 as f32;
            let d2 = d * sc1 as f32;
            let dm2 = dmin * m1 as f32;
            let qb = grp * 32;
            #[cfg(target_arch = "wasm32")]
            {
                // FIX-3: 32 qs bytes -> 32 low values (d1) + 32 high values (d2)
                // in four SIMD128 widen+store passes (16 lanes each).
                for half in 0..2usize {
                    let bytes = v128_load(qs.as_ptr().add(qb + half * 16).cast::<v128>());
                    let lo = v128_and(bytes, u8x16_splat(0x0F));
                    let hi = v128_and(u8x16_shr(bytes, 4), u8x16_splat(0x0F));
                    dequant_widen_store(lo, d1, dm1, dst.add(o + half * 16));
                    dequant_widen_store(hi, d2, dm2, dst.add(o + 32 + half * 16));
                }
                o += 64;
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                for l in 0..32 {
                    let q = qs[qb + l];
                    *dst.add(o) = d1 * (q & 0xF) as f32 - dm1;
                    o += 1;
                }
                for l in 0..32 {
                    let q = qs[qb + l];
                    *dst.add(o) = d2 * (q >> 4) as f32 - dm2;
                    o += 1;
                }
            }
        }
    }
}

/// FIX-3 (wasm32 only): widen 16 u8 lane values to 16 f32 and write
/// `scale * value - min` to `dst` (16 contiguous f32 slots).
#[cfg(target_arch = "wasm32")]
#[target_feature(enable = "simd128")]
unsafe fn dequant_widen_store(bytes: v128, scale: f32, min: f32, dst: *mut f32) {
    let lo8 = u16x8_extend_low_u8x16(bytes);
    let hi8 = u16x8_extend_high_u8x16(bytes);
    let pairs = [
        (u32x4_extend_low_u16x8(lo8), 0usize),
        (u32x4_extend_high_u16x8(lo8), 4),
        (u32x4_extend_low_u16x8(hi8), 8),
        (u32x4_extend_high_u16x8(hi8), 12),
    ];
    let vs = f32x4_splat(scale);
    let vm = f32x4_splat(min);
    for (u32s, off) in pairs {
        let f = f32x4_convert_u32x4(u32s);
        let y = f32x4_sub(f32x4_mul(f, vs), vm);
        v128_store(dst.add(off).cast::<v128>(), y);
    }
}

/// Dot product of `n` f32 pairs: SIMD128 accumulate on wasm, scalar natively
/// (the native stubs only exist to keep the module compiling for tests).
#[cfg(target_arch = "wasm32")]
#[inline(always)]
unsafe fn dot_f32(a: *const f32, b: *const f32, n: usize) -> f32 {
    let mut acc = f32x4_splat(0.0);
    let mut base = 0usize;
    while base + 4 <= n {
        acc = f32x4_add(acc, f32x4_mul(loadx4(a.add(base)), loadx4(b.add(base))));
        base += 4;
    }
    let mut sum = sumx4(acc);
    while base < n {
        sum += *a.add(base) * *b.add(base);
        base += 1;
    }
    sum
}

#[cfg(not(target_arch = "wasm32"))]
#[inline(always)]
unsafe fn dot_f32(a: *const f32, b: *const f32, n: usize) -> f32 {
    let mut sum = 0.0f32;
    for i in 0..n {
        sum += *a.add(i) * *b.add(i);
    }
    sum
}

/// y[r] = Σ_k W[r,k] · X[k] for a row-major Q4_K matrix W: `cols` elements per
/// row stored as `cols/256` super-blocks of 144 B. Fused dequant+dot: each
/// super-block goes through the golden `mesh_dequant_q4_k` math into a 256-f32
/// stack scratch and is dotted with the matching X slice, so a phone never
/// materialises the full f32 row.
///
/// # Safety
/// `src` must point to `rows * (cols/256) * 144` readable bytes, `x` to `cols`
/// readable f32 and `y` to `rows` writable f32. `cols` must be a positive
/// multiple of 256; otherwise nothing is written.
#[no_mangle]
#[cfg_attr(target_arch = "wasm32", target_feature(enable = "simd128"))]
pub unsafe extern "C" fn mesh_matvec_q4_k(
    src: *const u8,
    x: *const f32,
    y: *mut f32,
    rows: usize,
    cols: usize,
) {
    if cols == 0 || !cols.is_multiple_of(256) {
        return;
    }
    let blocks = cols / 256;
    let mut scratch = [0f32; 256];
    for r in 0..rows {
        let row = src.add(r * blocks * 144);
        let mut acc = 0.0f32;
        for b in 0..blocks {
            mesh_dequant_q4_k(row.add(b * 144), scratch.as_mut_ptr(), 1);
            acc += dot_f32(scratch.as_ptr(), x.add(b * 256), 256);
        }
        *y.add(r) = acc;
    }
}

/// In-place LoRA sidecar delta on a finished projection (P4-M2):
/// `y[o] += scale · Σ_r B[o,r] · mid[r]`, `mid[r] = Σ_i A[r,i] · x[i]`.
///
/// `A` is `rank × in_dim` and `B` is `out_dim × rank`, row-major f32. The base
/// projection already in `y` is never rewritten by the sidecar itself.
///
/// # Safety
/// `x` must point to `in_dim` readable f32, `y` to `out_dim` writable f32, `a`
/// to `rank * in_dim` and `b` to `out_dim * rank` readable f32.
///
/// Returns `0` on success, `-1` on a null pointer or a zero dimension (nothing
/// is written in that case).
#[no_mangle]
pub unsafe extern "C" fn mesh_lora_delta(
    x: *const f32,
    y: *mut f32,
    in_dim: usize,
    out_dim: usize,
    rank: usize,
    scale: f32,
    a: *const f32,
    b: *const f32,
) -> i32 {
    if in_dim == 0 || out_dim == 0 || rank == 0 {
        return -1;
    }
    if x.is_null() || y.is_null() || a.is_null() || b.is_null() {
        return -1;
    }
    let mut mid = vec![0f32; rank];
    for (r, m) in mid.iter_mut().enumerate() {
        let row = a.add(r * in_dim);
        let mut acc = 0f32;
        for i in 0..in_dim {
            acc += *row.add(i) * *x.add(i);
        }
        *m = acc;
    }
    for o in 0..out_dim {
        let row = b.add(o * rank);
        let mut acc = 0f32;
        for (r, m) in mid.iter().enumerate() {
            acc += *row.add(r) * m;
        }
        *y.add(o) += scale * acc;
    }
    0
}

/// ABI marker for the JS side (bump on breaking kernel signature changes).
#[no_mangle]
pub extern "C" fn mesh_version() -> u32 {
    1
}

/// C[y*64 + x] = Σ_k A[y*64+k] * B[k*64+x] — classic 64×64 f32 matmul.
#[no_mangle]
#[cfg_attr(target_arch = "wasm32", target_feature(enable = "simd128"))]
pub unsafe extern "C" fn mesh_matmul64(a: *const f32, b: *const f32, c: *mut f32) {
    const N: usize = 64;
    for y in 0..N {
        for x in 0..N {
            let mut acc = f32x4_splat(0.0);
            let mut k = 0usize;
            while k < N {
                let av = loadx4(a.add(y * N + k));
                let bv = make4(
                    *b.add(k * N + x),
                    *b.add((k + 1) * N + x),
                    *b.add((k + 2) * N + x),
                    *b.add((k + 3) * N + x),
                );
                acc = f32x4_add(acc, f32x4_mul(av, bv));
                k += 4;
            }
            *c.add(y * N + x) = sumx4(acc);
        }
    }
}

/// In-place numerically-stable softmax over `len` elements.
#[no_mangle]
pub unsafe extern "C" fn mesh_softmax(x: *mut f32, len: usize) {
    if len == 0 {
        return;
    }
    let mut maxv = *x;
    for i in 1..len {
        let v = *x.add(i);
        if v > maxv {
            maxv = v;
        }
    }
    let mut sum = 0.0f32;
    for i in 0..len {
        let e = (*x.add(i) - maxv).exp();
        *x.add(i) = e;
        sum += e;
    }
    let inv = 1.0 / sum;
    for i in 0..len {
        *x.add(i) *= inv;
    }
}

/// y[i] = (x[i] - mean) / sqrt(var + 1e-5) over `len` elements.
#[no_mangle]
#[cfg_attr(target_arch = "wasm32", target_feature(enable = "simd128"))]
pub unsafe extern "C" fn mesh_layernorm(x: *const f32, y: *mut f32, len: usize) {
    if len == 0 {
        return;
    }
    let mut acc = f32x4_splat(0.0);
    let mut base = 0usize;
    while base + 4 <= len {
        acc = f32x4_add(acc, loadx4(x.add(base)));
        base += 4;
    }
    let mut sum = sumx4(acc);
    while base < len {
        sum += *x.add(base);
        base += 1;
    }
    let mean = sum / len as f32;
    let meanv = f32x4_splat(mean);
    let mut vacc = f32x4_splat(0.0);
    let mut base = 0usize;
    while base + 4 <= len {
        let d = f32x4_sub(loadx4(x.add(base)), meanv);
        vacc = f32x4_add(vacc, f32x4_mul(d, d));
        base += 4;
    }
    let mut varsum = sumx4(vacc);
    while base < len {
        let d = *x.add(base) - mean;
        varsum += d * d;
        base += 1;
    }
    let inv = 1.0 / (varsum / len as f32 + 1e-5).sqrt();
    for i in 0..len {
        *y.add(i) = (*x.add(i) - mean) * inv;
    }
}

/// Transformer-style MLP block reference:
/// hid[h] = s / (1 + exp(-s)) with s = dot(w1[h*k + :], x)
/// y[o]   = Σ_h w2[o*hidden + h] * hid[h]
#[no_mangle]
#[allow(clippy::needless_range_loop)]
#[cfg_attr(target_arch = "wasm32", target_feature(enable = "simd128"))]
pub unsafe extern "C" fn mesh_mlpblock(
    w1: *const f32,
    x: *const f32,
    w2: *const f32,
    y: *mut f32,
    hidden: usize,
    out: usize,
    k: usize,
) {
    let mut hid = vec![0.0f32; hidden];
    for h2 in 0..hidden {
        let row = w1.add(h2 * k);
        let mut acc = f32x4_splat(0.0);
        let mut base = 0usize;
        while base + 4 <= k {
            let wv = loadx4(row.add(base));
            let xv = loadx4(x.add(base));
            acc = f32x4_add(acc, f32x4_mul(wv, xv));
            base += 4;
        }
        let mut s = sumx4(acc);
        while base < k {
            s += *row.add(base) * *x.add(base);
            base += 1;
        }
        hid[h2] = s / (1.0 + (-s).exp());
    }
    for o in 0..out {
        let row = w2.add(o * hidden);
        let mut acc = f32x4_splat(0.0);
        let mut base = 0usize;
        while base + 4 <= hidden {
            let wv = loadx4(row.add(base));
            let hv = loadx4(hid.as_ptr().add(base));
            acc = f32x4_add(acc, f32x4_mul(wv, hv));
            base += 4;
        }
        let mut sum = sumx4(acc);
        while base < hidden {
            sum += *row.add(base) * hid[base];
            base += 1;
        }
        *y.add(o) = sum;
    }
}

// ---------------------------------------------------------------------------
// FP4 (E2M1) + ue8m0 block scales
//
// The DeepSeek-V4.1-Flash config declares FP8 weights with 32x32 block scales
// in `ue8m0` form and FP4 experts (read 2026-12-15). These kernels are our own
// contract for that pair: 32 FP4 values (16 packed bytes, low nibble first)
// and one ue8m0 scale byte per block. The exact tensor layout of the released
// model is not public; this is the format we test and reuse locally.
// ---------------------------------------------------------------------------

/// Magnitudes of the eight non-sign E2M1 codes, indexed by `e*2 + m`:
/// `[0, 0.5, 1, 1.5, 2, 3, 4, 6]`.
const E2M1: [f32; 8] = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0];

/// Decode one E2M1 nibble (sign in bit 3; code 8 is negative zero).
#[inline(always)]
fn e2m1(n: u8) -> f32 {
    let v = E2M1[(n & 7) as usize];
    if n & 8 != 0 {
        -v
    } else {
        v
    }
}

/// Decode one ue8m0 scale byte: exponent only, `2^(e-127)`; `255` is NaN
/// (OCP MX). `2^-127` is subnormal, so compute it as a power, not by bits.
#[inline(always)]
fn ue8m0(e: u8) -> f32 {
    if e == 255 {
        f32::NAN
    } else {
        2f32.powi(e as i32 - 127)
    }
}

/// Dequantize `blocks` FP4 blocks: 16 packed bytes (32 nibbles, low first) and
/// one ue8m0 scale byte each -> 32 f32 per block.
///
/// # Safety
/// `src` must point to `blocks * 16` readable bytes, `scales` to `blocks`
/// readable bytes and `dst` to `blocks * 32` writable f32 slots, all from
/// `mesh_alloc`.
#[no_mangle]
pub unsafe extern "C" fn mesh_dequant_fp4(
    src: *const u8,
    scales: *const u8,
    dst: *mut f32,
    blocks: usize,
) {
    for b in 0..blocks {
        let s = ue8m0(*scales.add(b));
        let packed = std::slice::from_raw_parts(src.add(b * 16), 16);
        let out = dst.add(b * 32);
        for (i, &byte) in packed.iter().enumerate() {
            *out.add(i * 2) = e2m1(byte & 0x0F) * s;
            *out.add(i * 2 + 1) = e2m1(byte >> 4) * s;
        }
    }
}

/// Dot product of `blocks` FP4 blocks with `blocks * 32` f32 values.
/// Canonical order: block ascending, then element ascending, `acc += v * s * x`
/// (same expression in the tests), so the result is bitwise reproducible.
///
/// # Safety
/// `src` must point to `blocks * 16` readable bytes, `scales` to `blocks`
/// readable bytes and `x` to `blocks * 32` readable f32.
#[no_mangle]
pub unsafe extern "C" fn mesh_dot_fp4_f32(
    src: *const u8,
    scales: *const u8,
    x: *const f32,
    blocks: usize,
) -> f32 {
    let mut acc = 0.0f32;
    for b in 0..blocks {
        let s = ue8m0(*scales.add(b));
        let packed = std::slice::from_raw_parts(src.add(b * 16), 16);
        for (i, &byte) in packed.iter().enumerate() {
            acc += e2m1(byte & 0x0F) * s * *x.add(b * 32 + i * 2);
            acc += e2m1(byte >> 4) * s * *x.add(b * 32 + i * 2 + 1);
        }
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q4_k_dequant_kernel_matches_scalar_expectation() {
        // d=1.0, dmin=0, all scales=1 => y = q nibble (low half first).
        let mut block = [0u8; 144];
        block[0..2].copy_from_slice(&0x3c00u16.to_le_bytes());
        for s in block.iter_mut().take(16).skip(4) {
            *s = 1;
        }
        block[16] = 5;
        block[17] = 7;
        let mut out = [0f32; 256];
        unsafe { mesh_dequant_q4_k(block.as_ptr(), out.as_mut_ptr(), 1) };
        assert_eq!(out[0], 5.0);
        assert_eq!(out[1], 7.0);
        assert_eq!(out[32], 0.0); // high nibble of qs[0]

        // Subnormal f16 scale must match GSV's bias-1 path, not blow up.
        let mut sub = [0u8; 144];
        sub[0..2].copy_from_slice(&0x0001u16.to_le_bytes()); // d = 2^-24
        for s in sub.iter_mut().take(16).skip(4) {
            *s = 1;
        }
        sub[16] = 5;
        let mut sub_out = [0f32; 256];
        unsafe { mesh_dequant_q4_k(sub.as_ptr(), sub_out.as_mut_ptr(), 1) };
        assert!(
            (sub_out[0] - 5.0 * 2f32.powi(-24)).abs() < 1e-12,
            "subnormal d must be 2^-24, got {}",
            sub_out[0]
        );

        // Byte-for-byte golden from GSV `dequant_q4_k` (diag_wasm_q4k_golden):
        // subnormal d, min=0.5, packed scales 0x21, q nibbles 1..16.
        let mut golden_block = [0u8; 144];
        golden_block[0..2].copy_from_slice(&0x0001u16.to_le_bytes());
        golden_block[2..4].copy_from_slice(&0x3800u16.to_le_bytes());
        for s in golden_block.iter_mut().take(16).skip(4) {
            *s = 0x21;
        }
        for (q, b) in golden_block.iter_mut().enumerate().skip(16) {
            *b = ((q - 16) % 16) as u8 + 1;
        }
        let mut golden_out = [0f32; 256];
        unsafe { mesh_dequant_q4_k(golden_block.as_ptr(), golden_out.as_mut_ptr(), 1) };
        let expected = [
            -16.499998, -16.499996, -16.499994, -16.499992, -16.49999, -16.499989, -16.499987,
            -16.499985, -16.499983, -16.49998, -16.499979, -16.499977, -16.499975, -16.499973,
            -16.499971, -16.5,
        ];
        for (i, want) in expected.iter().enumerate() {
            assert!(
                (golden_out[i] - want).abs() < 1e-5,
                "golden idx {i}: got {} want {want}",
                golden_out[i]
            );
        }
    }

    /// FIX-3: host-side emulation of the wasm SIMD nibble-widen path. The
    /// wasm kernel uses v128_and / u8x16_shr + u8->u16->u32->f32 widening;
    /// this checks the nibble/scale/min math is bit-identical to the scalar
    /// kernel (which re-goldens against GSV dequant_q4_k).
    #[test]
    fn simd_nibble_widen_matches_scalar_q4_k() {
        let mut block = [0u8; 144];
        block[0..2].copy_from_slice(&0x3c00u16.to_le_bytes()); // d = 1.0
        block[2..4].copy_from_slice(&0x3800u16.to_le_bytes()); // min = 0.5
        for s in block.iter_mut().take(16).skip(4) {
            *s = 0x21;
        }
        for (i, q) in block[16..144].iter_mut().enumerate() {
            *q = (i % 16) as u8 + 1;
        }
        let mut scalar = [0f32; 256];
        unsafe { mesh_dequant_q4_k(block.as_ptr(), scalar.as_mut_ptr(), 1) };
        let mut simd = [0f32; 256];
        for grp in 0..4 {
            let (sc0, m0) = scale_min_k4(grp * 2, &block[4..16]);
            let (sc1, m1) = scale_min_k4(grp * 2 + 1, &block[4..16]);
            let d = f16_to_f32(u16::from_le_bytes([block[0], block[1]]));
            let dmin = f16_to_f32(u16::from_le_bytes([block[2], block[3]]));
            let (d1, dm1, d2, dm2) = (
                d * sc0 as f32,
                dmin * m0 as f32,
                d * sc1 as f32,
                dmin * m1 as f32,
            );
            let qb = grp * 32;
            for half in 0..2 {
                for l in 0..16 {
                    let q = block[16 + qb + half * 16 + l];
                    let lo = (q & 0x0F) as f32;
                    let hi = (q >> 4) as f32;
                    simd[grp * 64 + half * 16 + l] = d1 * lo - dm1;
                    simd[grp * 64 + 32 + half * 16 + l] = d2 * hi - dm2;
                }
            }
        }
        assert_eq!(
            simd, scalar,
            "SIMD nibble-widen math must match scalar kernel"
        );
    }

    /// Two distinct Q4_K super-blocks reused by the matvec tests: a plain
    /// `d=1, scales=1` block with nibbles 5/7 and the subnormal golden block.
    fn matvec_blocks() -> ([u8; 144], [u8; 144]) {
        let mut b1 = [0u8; 144];
        b1[0..2].copy_from_slice(&0x3c00u16.to_le_bytes()); // d = 1.0
        for s in b1.iter_mut().take(16).skip(4) {
            *s = 1;
        }
        b1[16] = 5;
        b1[17] = 7;
        let mut b2 = [0u8; 144];
        b2[0..2].copy_from_slice(&0x0001u16.to_le_bytes()); // subnormal d
        b2[2..4].copy_from_slice(&0x3800u16.to_le_bytes()); // min = 0.5
        for s in b2.iter_mut().take(16).skip(4) {
            *s = 0x21;
        }
        for (i, q) in b2[16..144].iter_mut().enumerate() {
            *q = (i % 16) as u8 + 1;
        }
        (b1, b2)
    }

    #[test]
    fn q4_k_matvec_fused_matches_dequant_then_dot() {
        let (b1, b2) = matvec_blocks();
        // 2 rows x 2 blocks, rows use the blocks in opposite order so a
        // row-stride bug cannot cancel.
        let mut src = Vec::new();
        src.extend_from_slice(&b1);
        src.extend_from_slice(&b2);
        src.extend_from_slice(&b2);
        src.extend_from_slice(&b1);
        let rows = 2usize;
        let cols = 512usize;
        let x: Vec<f32> = (0..cols).map(|i| ((i % 13) as f32) * 0.37 - 1.0).collect();
        let mut y = [f32::NAN; 2];
        unsafe { mesh_matvec_q4_k(src.as_ptr(), x.as_ptr(), y.as_mut_ptr(), rows, cols) };
        for (r, got) in y.iter().enumerate() {
            let mut want = 0f32;
            for b in 0..2 {
                let mut dq = [0f32; 256];
                unsafe {
                    mesh_dequant_q4_k(src.as_ptr().add((r * 2 + b) * 144), dq.as_mut_ptr(), 1)
                };
                for k in 0..256 {
                    want += dq[k] * x[b * 256 + k];
                }
            }
            assert!(
                (got - want).abs() <= 1e-4 * want.abs().max(1.0),
                "row {r}: got {got} want {want}"
            );
        }
        assert!(y.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn q4_k_matvec_rejects_unaligned_cols_without_writing() {
        let (b1, _) = matvec_blocks();
        let x = [1f32; 512];
        let mut y = [42f32; 2];
        unsafe { mesh_matvec_q4_k(b1.as_ptr(), x.as_ptr(), y.as_mut_ptr(), 2, 500) };
        assert_eq!(y, [42f32; 2], "invalid cols must not write y");
    }

    #[test]
    fn q4_k_matvec_zero_block_row_is_zero() {
        let zero = [0u8; 144]; // d = 0, scales 0 => all values 0
        let x = [1f32; 256];
        let mut y = [f32::NAN; 1];
        unsafe { mesh_matvec_q4_k(zero.as_ptr(), x.as_ptr(), y.as_mut_ptr(), 1, 256) };
        assert_eq!(y[0], 0.0);
    }

    /// in 3, out 2, rank 2: A = [[1,0,-1],[0.5,2,0]], B = [[1,0],[0,1]].
    fn lora_ab() -> (Vec<f32>, Vec<f32>) {
        (
            vec![1.0, 0.0, -1.0, 0.5, 2.0, 0.0],
            vec![1.0, 0.0, 0.0, 1.0],
        )
    }

    #[test]
    fn lora_delta_matches_explicit_low_rank_product() {
        let (a, b) = lora_ab();
        let x = [1f32, 2.0, 3.0];
        // A x = [-2, 4.5]; B (A x) = [-2, 4.5]; scale 0.25 => [-0.5, 1.125].
        let mut y = [10f32, 20.0];
        let rc = unsafe {
            mesh_lora_delta(
                x.as_ptr(),
                y.as_mut_ptr(),
                3,
                2,
                2,
                0.25,
                a.as_ptr(),
                b.as_ptr(),
            )
        };
        assert_eq!(rc, 0);
        assert!((y[0] - 9.5).abs() < 1e-6, "y0 = {}", y[0]);
        assert!((y[1] - 21.125).abs() < 1e-6, "y1 = {}", y[1]);
    }

    #[test]
    fn lora_delta_scale_multiplies_the_delta() {
        let (a, b) = lora_ab();
        let x = [1f32, 2.0, 3.0];
        let mut y = [0f32; 2];
        unsafe {
            mesh_lora_delta(
                x.as_ptr(),
                y.as_mut_ptr(),
                3,
                2,
                2,
                1.0,
                a.as_ptr(),
                b.as_ptr(),
            )
        };
        assert!((y[0] + 2.0).abs() < 1e-6);
        assert!((y[1] - 4.5).abs() < 1e-6);
    }

    #[test]
    fn lora_delta_rejects_zero_rank_without_writing() {
        let (a, b) = lora_ab();
        let x = [1f32, 2.0, 3.0];
        let mut y = [7f32, 7.0];
        let rc = unsafe {
            mesh_lora_delta(
                x.as_ptr(),
                y.as_mut_ptr(),
                3,
                2,
                0,
                1.0,
                a.as_ptr(),
                b.as_ptr(),
            )
        };
        assert_eq!(rc, -1);
        assert_eq!(y, [7f32, 7.0]);
    }

    #[test]
    fn lora_delta_rejects_null_pointers() {
        let (a, b) = lora_ab();
        let x = [1f32, 2.0, 3.0];
        let mut y = [7f32, 7.0];
        let rc = unsafe {
            mesh_lora_delta(
                std::ptr::null(),
                y.as_mut_ptr(),
                3,
                2,
                2,
                1.0,
                a.as_ptr(),
                b.as_ptr(),
            )
        };
        assert_eq!(rc, -1);
        let rc = unsafe {
            mesh_lora_delta(
                x.as_ptr(),
                y.as_mut_ptr(),
                3,
                2,
                2,
                1.0,
                std::ptr::null(),
                b.as_ptr(),
            )
        };
        assert_eq!(rc, -1);
        assert_eq!(y, [7f32, 7.0]);
    }

    // -- FP4 (E2M1) + ue8m0 ---------------------------------------------------

    /// Independent oracle: decode from the bit fields, not from the table.
    fn e2m1_oracle(n: u8) -> f32 {
        let sign = if n & 8 != 0 { -1.0 } else { 1.0 };
        let e = ((n >> 1) & 3) as i32;
        let m = (n & 1) as f32;
        let mag = if e == 0 {
            m * 0.5
        } else {
            (1.0 + m * 0.5) * 2f32.powi(e - 1)
        };
        sign * mag
    }

    #[test]
    fn fp4_nibble_table_is_the_e2m1_sequence() {
        let want = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0];
        for (n, w) in want.iter().enumerate() {
            assert_eq!(e2m1(n as u8), *w);
            assert_eq!(e2m1(n as u8), e2m1_oracle(n as u8));
            assert_eq!(e2m1((n as u8) | 8), -*w);
            assert_eq!(e2m1((n as u8) | 8), e2m1_oracle((n as u8) | 8));
        }
        assert!(e2m1(8).is_sign_negative(), "code 8 is negative zero");
    }

    #[test]
    fn ue8m0_scales_are_powers_of_two() {
        assert_eq!(ue8m0(127), 1.0);
        assert_eq!(ue8m0(126), 0.5);
        assert_eq!(ue8m0(128), 2.0);
        assert_eq!(ue8m0(0), 2f32.powi(-127));
        assert!(ue8m0(0) > 0.0);
        assert!(ue8m0(255).is_nan());
    }

    #[test]
    fn fp4_dequant_matches_the_oracle() {
        // Two blocks of 16 packed bytes; every nibble value appears.
        let packed: Vec<u8> = (0..32u8).map(|i| i.wrapping_mul(37) ^ 0x5A).collect();
        let scales = [127u8, 122u8];
        let mut out = [0f32; 64];
        unsafe { mesh_dequant_fp4(packed.as_ptr(), scales.as_ptr(), out.as_mut_ptr(), 2) };
        for b in 0..2 {
            let s = 2f32.powi(scales[b] as i32 - 127);
            for i in 0..16 {
                let byte = packed[b * 16 + i];
                let lo = e2m1_oracle(byte & 0x0F) * s;
                let hi = e2m1_oracle(byte >> 4) * s;
                assert_eq!(out[b * 32 + i * 2].to_bits(), lo.to_bits());
                assert_eq!(out[b * 32 + i * 2 + 1].to_bits(), hi.to_bits());
            }
        }
    }

    #[test]
    fn fp4_dot_matches_the_oracle_bitwise() {
        let packed: Vec<u8> = (0..16u8).map(|i| i.wrapping_mul(29) ^ 0x3C).collect();
        let scales = [127u8];
        let x: Vec<f32> = (0..32).map(|i| (i as f32) * 0.25 - 3.0).collect();
        let got = unsafe { mesh_dot_fp4_f32(packed.as_ptr(), scales.as_ptr(), x.as_ptr(), 1) };
        let mut want = 0.0f32;
        let s = 1.0f32;
        for i in 0..16 {
            let byte = packed[i];
            want += e2m1_oracle(byte & 0x0F) * s * x[i * 2];
            want += e2m1_oracle(byte >> 4) * s * x[i * 2 + 1];
        }
        assert_eq!(got.to_bits(), want.to_bits());
    }

    #[test]
    fn fp4_kernels_handle_zero_blocks() {
        let mut out = [7f32; 1];
        unsafe { mesh_dequant_fp4(std::ptr::null(), std::ptr::null(), out.as_mut_ptr(), 0) };
        assert_eq!(out, [7.0]);
        let got =
            unsafe { mesh_dot_fp4_f32(std::ptr::null(), std::ptr::null(), std::ptr::null(), 0) };
        assert_eq!(got, 0.0);
    }
}
