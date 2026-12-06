// New Year WASM benchmark: animated bauble + Christmas tree + snow.
// Build (MSYS2): rustc --target wasm32-unknown-unknown -O --crate-type=cdylib ui/newyear/newyear.rs -o ui/newyear/newyear.wasm
// No wasm-bindgen; JS reads linear memory.

const W: usize = 320;
const H: usize = 240;
static mut BUF: [u32; W * H] = [0; W * H];
static mut SNOW: [Snow; 180] = [Snow {
    x: 0,
    y: 0,
    vy: 1,
    drift: 0,
    r: 1,
}; 180];
static mut FRAME: u32 = 0;
static mut SEED: u32 = 0xC0FFEE;

#[derive(Copy, Clone)]
struct Snow {
    x: i16,
    y: i16,
    vy: u8,
    drift: i8,
    r: u8,
}

#[no_mangle]
pub extern "C" fn width() -> u32 {
    W as u32
}
#[no_mangle]
pub extern "C" fn height() -> u32 {
    H as u32
}
#[no_mangle]
pub extern "C" fn buf_ptr() -> *const u32 {
    core::ptr::addr_of!(BUF) as *const u32
}
#[no_mangle]
pub extern "C" fn frame() -> u32 {
    unsafe { FRAME }
}

fn rnd() -> u32 {
    unsafe {
        // xorshift32
        let mut x = SEED;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        SEED = x;
        x
    }
}

fn px(x: i32, y: i32, c: u32) {
    if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
        return;
    }
    unsafe {
        BUF[y as usize * W + x as usize] = c;
    }
}

fn blend_px(x: i32, y: i32, c: u32, a: u8) {
    if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
        return;
    }
    let idx = y as usize * W + x as usize;
    unsafe {
        let dst = BUF[idx];
        let inv = 255u32 - a as u32;
        let aa = a as u32;
        let r = (((dst >> 16) & 0xff) * inv + ((c >> 16) & 0xff) * aa) / 255;
        let g = (((dst >> 8) & 0xff) * inv + ((c >> 8) & 0xff) * aa) / 255;
        let b = ((dst & 0xff) * inv + (c & 0xff) * aa) / 255;
        BUF[idx] = 0xFF00_0000 | (r << 16) | (g << 8) | b;
    }
}

fn fill(c: u32) {
    unsafe {
        for p in BUF.iter_mut() {
            *p = c;
        }
    }
}

fn fill_rect(x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
    let xa = x0.max(0);
    let ya = y0.max(0);
    let xb = x1.min(W as i32 - 1);
    let yb = y1.min(H as i32 - 1);
    for y in ya..=yb {
        for x in xa..=xb {
            px(x, y, c);
        }
    }
}

fn circle(cx: i32, cy: i32, r: i32, c: u32) {
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy <= r * r {
                px(cx + dx, cy + dy, c);
            }
        }
    }
}

fn ring(cx: i32, cy: i32, r: i32, t: i32, c: u32) {
    let ro = r * r;
    let ri = (r - t).max(0);
    let ri2 = ri * ri;
    for dy in -r..=r {
        for dx in -r..=r {
            let d = dx * dx + dy * dy;
            if d <= ro && d >= ri2 {
                px(cx + dx, cy + dy, c);
            }
        }
    }
}

fn line(x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
    let mut x = x0;
    let mut y = y0;
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        px(x, y, c);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

fn tri(cx: i32, top: i32, half: i32, bottom: i32, c: u32) {
    for y in top..=bottom {
        let h = (bottom - top).max(1);
        let w = half * (y - top) / h;
        for x in (cx - w)..=(cx + w) {
            px(x, y, c);
        }
    }
}

#[no_mangle]
pub extern "C" fn init(seed: u32) {
    unsafe {
        SEED = if seed == 0 { 0xC0FFEE } else { seed };
        FRAME = 0;
        for i in 0..SNOW.len() {
            SNOW[i] = Snow {
                x: (rnd() % W as u32) as i16,
                y: (rnd() % H as u32) as i16,
                vy: 1 + (rnd() % 3) as u8,
                drift: ((rnd() % 3) as i8) - 1,
                r: 1 + (rnd() % 2) as u8,
            };
        }
    }
}

fn draw_background(f: u32) {
    // night sky gradient
    for y in 0..H as i32 {
        let t = y * 40 / H as i32;
        let b = 28u32 + (t as u32) * 2;
        let g = 12u32 + (t as u32);
        let r = 8u32 + (t as u32 / 2);
        let c = 0xFF00_0000 | ((r.min(255)) << 16) | ((g.min(255)) << 8) | b.min(255);
        for x in 0..W as i32 {
            px(x, y, c);
        }
    }
    // stars
    let mut s = 0x1234_5678u32 ^ f;
    for _ in 0..70 {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        let x = (s % W as u32) as i32;
        s ^= s << 13;
        let y = (s % (H as u32 / 2)) as i32;
        let tw = ((s >> 8) ^ f) % 20 == 0;
        px(x, y, if tw { 0xFFFF_FFD0 } else { 0xFFCC_DDEE });
    }
    // ground snow
    for y in 200..H as i32 {
        let d = y - 200;
        let r = 220u32.saturating_sub(d as u32 * 1);
        let g = 230u32.saturating_sub(d as u32);
        let b = 245u32.saturating_sub(d as u32 / 2);
        for x in 0..W as i32 {
            let bump = ((x * 7 + (x / 23) * 13) % 5) as i32;
            if y >= 200 + bump / 2 {
                px(x, y, 0xFF00_0000 | (r << 16) | (g << 8) | b);
            }
        }
    }
}

fn draw_tree(f: u32) {
    let cx = 160i32;
    // trunk
    fill_rect(cx - 10, 170, cx + 10, 205, 0xFF6B_3A1E);
    // layers
    tri(cx, 70, 52, 130, 0xFF0E_6B2E);
    tri(cx, 95, 62, 155, 0xFF10_7A35);
    tri(cx, 120, 74, 182, 0xFF0D_5F29);
    // snow on branches
    for i in 0..7 {
        let x = cx - 58 + i * 18;
        let y = 178 - ((i as i32 - 3).abs() * 2);
        circle(x, y, 4, 0xFFF2_F7_FF);
    }
    // garland
    for i in 0..80 {
        let x = cx - 50 + i;
        let y = 132 + ((i as i32 * 13) % 17) - 8;
        let on = ((i as u32 + f / 6) % 6) < 3;
        if on {
            let c = match i % 4 {
                0 => 0xFFFF_D24A,
                1 => 0xFFFF_5A5A,
                2 => 0xFF6A_EBFF,
                _ => 0xFF9A_FF7A,
            };
            px(x, y, c);
            px(x, y + 1, c);
        }
    }
    // ornaments
    let ornaments = [
        (cx - 28, 150, 0xFFFF_4D6D),
        (cx + 20, 145, 0xFFFF_D166),
        (cx - 8, 118, 0xFF6E_C6FF),
        (cx + 34, 164, 0xFF66_D9FF),
        (cx - 42, 168, 0xFFFF_8A5B),
        (cx + 6, 98, 0xFFFF_5FA2),
    ];
    for (i, (ox, oy, c)) in ornaments.iter().enumerate() {
        circle(*ox, *oy, 4, *c);
        px(*ox - 1, *oy - 1, 0xFFFF_FFFF);
        if ((f / 10) as usize + i) % 3 == 0 {
            ring(*ox, *oy, 6, 1, 0x55FF_FFCC);
        }
    }
    // star
    let sy = 62i32;
    let pulse = ((f % 30) as i32 - 15).abs() / 5;
    let sc = if pulse == 0 {
        0xFFFF_F6A0
    } else {
        0xFFFF_D84A
    };
    for d in -8..=8 {
        px(cx + d, sy, sc);
        px(cx, sy + d, sc);
    }
    for d in -5..=5 {
        px(cx + d, sy + d, sc);
        px(cx + d, sy - d, sc);
    }
    circle(cx, sy, 3, 0xFFFF_FBE0);
}

fn f32_like() -> u32 {
    0
}

fn draw_bauble(f: u32) {
    // hanging bauble on the left
    let swing = ((f as i32 / 6) % 13) - 6;
    let cx = 70 + swing / 2;
    let top = 48;
    let cy = 110;
    // string
    for i in 0..(cy - 20 - top) {
        let x = 70 + (swing * i) / (cy - 20 - top).max(1);
        px(x, top + i, 0xFFD8_D8_D8);
    }
    // cap
    fill_rect(cx - 8, cy - 24, cx + 8, cy - 14, 0xFFCC_A84A);
    fill_rect(cx - 4, cy - 30, cx + 4, cy - 24, 0xFFDD_C36A);
    ring(cx, cy - 32, 4, 1, 0xFFFF_E08A);
    // ball
    let r = 26i32;
    for dy in -r..=r {
        for dx in -r..=r {
            let d2 = dx * dx + dy * dy;
            if d2 <= r * r {
                let shade = 255i32 - (dx + dy + r * 2) * 2;
                let rr = (170 + shade / 8).clamp(40, 255) as u32;
                let gg = (30 + shade / 20).clamp(0, 120) as u32;
                let bb = (50 + shade / 16).clamp(10, 140) as u32;
                px(cx + dx, cy + dy, 0xFF00_0000 | (rr << 16) | (gg << 8) | bb);
            }
        }
    }
    // highlight
    circle(cx - 9, cy - 8, 5, 0x88FF_FFFF);
    circle(cx - 11, cy - 10, 2, 0xCCFF_FFFF);
    // ornament pattern
    for a in 0..36 {
        let x = cx - 18 + a;
        let y = cy + ((a as i32 * 7) % 9) - 4;
        if (x - cx) * (x - cx) + (y - cy) * (y - cy) < (r - 2) * (r - 2) {
            px(x, y, 0xFFFF_DD88);
            px(x, y + 8, 0xFFFF_DD88);
        }
    }
    // tiny tree reflection in bauble
    tri(cx + 7, cy - 2, 5, cy + 8, 0xAA55_DD88);
    fill_rect(cx + 6, cy + 8, cx + 8, cy + 11, 0xAA8B_5A2B);
    let tw = ((f / 8) % 2) == 0;
    if tw {
        px(cx + 7, cy - 3, 0xFFFF_F6A0);
    }
}

fn draw_snow(f: u32) {
    unsafe {
        let n = SNOW.len();
        for i in 0..n {
            let mut s = SNOW[i];
            // draw
            let c = if s.r > 1 {
                0xEEFF_FFFF
            } else {
                0xCCDD_EEFF
            };
            px(s.x as i32, s.y as i32, c);
            if s.r > 1 {
                px(s.x as i32 + 1, s.y as i32, c);
                px(s.x as i32, s.y as i32 + 1, c);
                px(s.x as i32 + 1, s.y as i32 + 1, 0xAAFF_FFFF);
            }
            // update
            let wiggle = ((f as i32 + i as i32 * 13) % 9) - 4;
            let dx = if wiggle == 0 { s.drift as i32 } else { wiggle / 4 };
            s.y += s.vy as i16;
            s.x += dx as i16;
            if s.y >= H as i16 {
                s.y = -2;
                s.x = (rnd() % W as u32) as i16;
                s.vy = 1 + (rnd() % 3) as u8;
                s.r = 1 + (rnd() % 2) as u8;
            }
            if s.x < -2 {
                s.x = W as i16 - 2;
            }
            if s.x > W as i16 + 2 {
                s.x = 0;
            }
            SNOW[i] = s;
        }
    }
}

fn draw_label(_f: u32) {
    // simple "2027" sparkle markers (no font dependency)
    // top-right small sparkles
    for i in 0..12 {
        let x = 250 + (i * 5);
        let y = 20 + ((i * 7) % 11);
        blend_px(x, y, 0xFFFF_E8A0, 160);
    }
}

#[no_mangle]
pub extern "C" fn step() {
    unsafe {
        FRAME = FRAME.wrapping_add(1);
        let f = FRAME;
        draw_background(f);
        draw_bauble(f);
        draw_tree(f);
        draw_snow(f);
        draw_label(f);
    }
}
