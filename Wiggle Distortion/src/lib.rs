//! Wiggle Distortion: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Organic wiggle displacement: rows drift sideways and up/down with smooth
//! noise that changes over time. ABI 2 keys the render cache on layer time, so
//! the wiggle animates.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/wiggle_distortion.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: amount, speed, size, seed, mix).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.wiggle-distortion",
  "name": "Wiggle Distortion",
  "category": "Distort",
  "version": "1.0.0",
  "author": "Wiggle Distortion contributors",
  "description": "Organic wiggle displacement that changes over time.",
  "params": [
    {"id": "amount", "name": "Amount", "type": "slider", "default": 25, "min": 0, "max": 100, "decimals": 1},
    {"id": "speed", "name": "Speed", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "size", "name": "Wiggle Size", "type": "slider", "default": 40, "min": 1, "max": 400, "sliderMax": 120, "decimals": 0},
    {"id": "seed", "name": "Seed", "type": "slider", "default": 0, "min": 0, "max": 100, "sliderMax": 10, "decimals": 0},
    {"id": "mix", "name": "Amount Mix", "type": "slider", "default": 100, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares.
const NPARAMS: usize = 5;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static SRC: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn ec_api_version() -> i32 {
    2
}

#[unsafe(no_mangle)]
pub extern "C" fn ec_manifest_ptr() -> i32 {
    MANIFEST.as_ptr() as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn ec_manifest_len() -> i32 {
    MANIFEST.len() as i32
}

/// One reusable, 8-byte-aligned buffer for the parameters and pixels.
#[unsafe(no_mangle)]
pub extern "C" fn ec_alloc(bytes: i32) -> i32 {
    BUF.with(|b| {
        let mut b = b.borrow_mut();
        let words = (bytes.max(0) as usize).div_ceil(8);
        if b.len() < words {
            b.resize(words, 0);
        }
        b.as_mut_ptr() as i32
    })
}

/// Deterministic value noise in 0..1 from an integer lattice point.
fn hash(i: i32, seed: u32) -> f32 {
    let v = ((i as f32 * 127.1 + seed as f32 * 311.7).sin() * 43758.5453).fract();
    v.abs()
}

/// Smooth 1D value noise in 0..1.
fn noise(x: f32, seed: u32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash(i as i32, seed);
    let b = hash(i as i32 + 1, seed);
    a + (b - a) * s
}

/// Bilinear sample of premultiplied RGBA at `(x, y)`, wrapping horizontally and clamping vertically.
fn sample(px: &[f32], w: usize, h: usize, x: f32, y: f32) -> [f32; 4] {
    let y = y.clamp(0.0, (h - 1) as f32);
    let x0f = x.floor();
    let fx = x - x0f;
    let x0 = (x0f as isize).rem_euclid(w as isize) as usize;
    let x1 = (x0 + 1) % w;
    let y0 = y.floor() as usize;
    let y1 = (y0 + 1).min(h - 1);
    let fy = y - y0 as f32;
    let mut out = [0.0f32; 4];
    for c in 0..4 {
        let top = px[(y0 * w + x0) * 4 + c] * (1.0 - fx) + px[(y0 * w + x1) * 4 + c] * fx;
        let bot = px[(y1 * w + x0) * 4 + c] * (1.0 - fx) + px[(y1 * w + x1) * 4 + c] * fx;
        out[c] = top * (1.0 - fy) + bot * fy;
    }
    out
}

/// # Safety
/// The host passes pointers into the buffer `ec_alloc` returned.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ec_render(
    pixels: i32,
    width: i32,
    height: i32,
    params: i32,
    nparams: i32,
    time: f64,
    _scale: f64,
) -> i32 {
    if nparams < NPARAMS as i32 || width <= 0 || height <= 0 {
        return 1;
    }
    let p = unsafe { std::slice::from_raw_parts(params as *const f64, nparams as usize) };
    let (w, h) = (width as usize, height as usize);
    let px = unsafe { std::slice::from_raw_parts_mut(pixels as *mut [f32; 4], w * h) };
    process(px, w, h, p, time);
    0
}

/// ABI 2 entry point: the same wiggle, ignoring the neighbouring frames. ABI 2
/// keys the render cache on layer time, so the wiggle animates.
///
/// # Safety
/// The host passes pointers into the buffer `ec_alloc` returned.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ec_render2(
    pixels: i32,
    width: i32,
    height: i32,
    params: i32,
    nparams: i32,
    time: f64,
    scale: f64,
    _prev: i32,
    _prev_time: f64,
    _next: i32,
    _next_time: f64,
    _flags: i32,
) -> i32 {
    unsafe { ec_render(pixels, width, height, params, nparams, time, scale) }
}

/// Apply the wiggle to `px` (`w × h`, premultiplied RGBA) with flattened parameters `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64) {
    let amount = (p[0] / 100.0) as f32;
    let speed = (p[1] / 100.0) as f32 * 4.0;
    let size = (p[2] as f32).max(1.0);
    let seed = p[3] as u32;
    let mix = (p[4] / 100.0).clamp(0.0, 1.0) as f32;
    let t = time as f32 * speed;

    SRC.with(|src| {
        let mut src = src.borrow_mut();
        src.clear();
        src.reserve(w * h * 4);
        for c in px.iter() {
            src.extend_from_slice(c);
        }
        // Two octaves of smooth noise per row, plus a slower vertical wobble.
        for y in 0..h {
            let row = y as f32 / size;
            let nx =
                (noise(row, seed) - 0.5) * 2.0 + (noise(row * 2.7, seed.wrapping_add(9)) - 0.5);
            let ny = (noise(row * 0.6 + 13.1, seed.wrapping_add(3)) - 0.5) * 2.0;
            let dx = (nx + t.sin() * 0.3) * amount * w as f32 * 0.08;
            let dy = ny * amount * h as f32 * 0.06;
            for x in 0..w {
                let c = sample(&src, w, h, x as f32 + dx, y as f32 + dy);
                let orig = px[y * w + x];
                for k in 0..4 {
                    px[y * w + x][k] = orig[k] * (1.0 - mix) + c[k] * mix;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient(w: usize, h: usize) -> Vec<[f32; 4]> {
        (0..w * h)
            .map(|i| {
                [
                    (i % w) as f32 / w as f32,
                    (i / w) as f32 / h as f32,
                    0.5,
                    1.0,
                ]
            })
            .collect()
    }

    #[test]
    fn zero_amount_keeps_the_image() {
        let mut buf = gradient(16, 8);
        let before = buf.clone();
        process(&mut buf, 16, 8, &[0.0, 50.0, 40.0, 0.0, 100.0], 1.0);
        assert_eq!(buf, before);
    }

    #[test]
    fn displacement_changes_the_image() {
        let mut buf = gradient(16, 8);
        let before = buf.clone();
        process(&mut buf, 16, 8, &[100.0, 50.0, 4.0, 0.0, 100.0], 1.0);
        assert_ne!(buf, before);
    }

    #[test]
    fn is_deterministic() {
        let mut a = gradient(16, 8);
        let mut b = gradient(16, 8);
        process(&mut a, 16, 8, &[60.0, 30.0, 6.0, 4.0, 100.0], 0.5);
        process(&mut b, 16, 8, &[60.0, 30.0, 6.0, 4.0, 100.0], 0.5);
        assert_eq!(a, b);
    }
}
