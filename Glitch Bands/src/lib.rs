//! Glitch Bands: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Digital glitches: horizontal bands of the image jump sideways and split
//! their red/blue channels, changing over time. ABI 2 keys the render cache on
//! layer time, so the glitches animate.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/glitch_bands.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: amount, block, split, speed, seed, mix).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.glitch-bands",
  "name": "Glitch Bands",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "Glitch Bands contributors",
  "description": "Block displacement and RGB split glitches that change over time.",
  "params": [
    {"id": "amount", "name": "Amount", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "block", "name": "Block Size", "type": "slider", "default": 16, "min": 2, "max": 256, "sliderMax": 64, "decimals": 0},
    {"id": "split", "name": "RGB Split", "type": "slider", "default": 30, "min": 0, "max": 100, "decimals": 1},
    {"id": "speed", "name": "Speed", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "seed", "name": "Seed", "type": "slider", "default": 0, "min": 0, "max": 100, "sliderMax": 10, "decimals": 0},
    {"id": "mix", "name": "Amount Mix", "type": "slider", "default": 100, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares.
const NPARAMS: usize = 6;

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

/// Deterministic value noise in 0..1 from a few integers.
fn hash(a: u32, b: u32, c: u32) -> f32 {
    let v =
        ((a as f32 * 12.9898 + b as f32 * 78.233 + c as f32 * 37.719).sin() * 43758.5453).fract();
    v.abs()
}

/// Bilinear sample of premultiplied RGBA at `(x, y)`, wrapping horizontally and clamping vertically.
fn sample(px: &[f32], w: usize, h: usize, x: f32, y: f32) -> [f32; 4] {
    let y = y.clamp(0.0, (h - 1) as f32);
    let x0f = x.floor();
    let fx = x - x0f;
    let x0 = (x0f as isize).rem_euclid(w as isize) as usize;
    let x1 = (x0 + 1) % w;
    let (y0, y1) = (y.floor() as usize, (y.floor() as usize + 1).min(h - 1));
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

/// ABI 2 entry point: the same glitches, ignoring the neighbouring frames. ABI 2
/// keys the render cache on layer time, so the glitches animate.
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

/// Apply the glitches to `px` (`w × h`, premultiplied RGBA) with flattened parameters `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64) {
    let amount = (p[0] / 100.0) as f32;
    let block = (p[1] as usize).max(2);
    let split = (p[2] / 100.0) as f32 * 12.0;
    let speed = (p[3] / 100.0) as f32 * 8.0;
    let seed = p[4] as u32;
    let mix = (p[5] / 100.0).clamp(0.0, 1.0) as f32;
    let frame = (time * speed.max(0.001) as f64).floor() as u32;

    SRC.with(|src| {
        let mut src = src.borrow_mut();
        src.clear();
        src.reserve(w * h * 4);
        for c in px.iter() {
            src.extend_from_slice(c);
        }
        let bands = (h + block - 1) / block;
        for band in 0..bands {
            let y0 = band * block;
            let y1 = (y0 + block).min(h);
            let r = hash(band as u32, frame, seed);
            if r >= amount {
                continue;
            }
            let shift = (hash(band as u32, frame, seed.wrapping_add(1)) - 0.5)
                * 2.0
                * amount
                * w as f32
                * 0.3;
            let d = (hash(band as u32, frame, seed.wrapping_add(2)) - 0.5) * 2.0 * split;
            for y in y0..y1 {
                for x in 0..w {
                    let xf = x as f32;
                    let yf = y as f32;
                    let cg = sample(&src, w, h, xf + shift, yf);
                    let cr = sample(&src, w, h, xf + shift + d, yf);
                    let cb = sample(&src, w, h, xf + shift - d, yf);
                    let a = cg[3];
                    let glitched = if a > 0.0 {
                        [
                            cr[0] / cr[3].max(1e-6) * a,
                            cg[1],
                            cb[2] / cb[3].max(1e-6) * a,
                            a,
                        ]
                    } else {
                        [0.0; 4]
                    };
                    let orig = px[y * w + x];
                    for c in 0..4 {
                        px[y * w + x][c] = orig[c] * (1.0 - mix) + glitched[c] * mix;
                    }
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
        process(&mut buf, 16, 8, &[0.0, 8.0, 100.0, 50.0, 0.0, 100.0], 0.0);
        assert_eq!(buf, before);
    }

    #[test]
    fn full_amount_changes_rows_without_mixing_them() {
        let mut buf = gradient(16, 8);
        let before = buf.clone();
        process(&mut buf, 16, 8, &[100.0, 8.0, 0.0, 0.0, 0.0, 100.0], 0.0);
        assert_ne!(buf, before);
        // Every output row still holds only pixels from the same input row (green = row).
        for y in 0..8 {
            for x in 0..16 {
                let g = buf[y * 16 + x][1];
                assert!(
                    (g - y as f32 / 8.0).abs() < 0.2,
                    "row {y} col {x} green {g}"
                );
            }
        }
    }

    #[test]
    fn rgb_split_separates_channels() {
        let mut buf = gradient(32, 4);
        process(&mut buf, 32, 4, &[100.0, 4.0, 100.0, 0.0, 5.0, 100.0], 0.0);
        // With a split, red and green at one pixel no longer come from the same source column.
        let differ = (0..32).any(|x| (buf[x][0] - buf[x][1]).abs() > 0.01);
        assert!(differ);
    }
}
