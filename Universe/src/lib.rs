//! Universe: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! A hologram treatment in the spirit of Universe's Holomatrix: the layer is
//! reduced to a tinted monochrome projection, brightened along its edges,
//! striped with drifting scanlines, torn by occasional horizontal
//! interference bands and flickered over time.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/universe.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: color, scanlines, scan_speed, flicker, interference, edge_glow, brightness).
const MANIFEST: &str = r#"{
  "api": 2,
  "id": "org.effectcraft.community.universe",
  "name": "Universe",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "Universe contributors",
  "description": "Hologram projection: tinted monochrome scanlines, edge glow, interference tears and a flicker over time.",
  "params": [
    {"id": "color", "name": "Hologram Color", "type": "color", "default": [0.25, 0.85, 1.0, 1.0]},
    {"id": "scanlines", "name": "Scanlines", "type": "slider", "default": 55, "min": 0, "max": 100, "decimals": 1},
    {"id": "scan_speed", "name": "Scan Speed", "type": "slider", "default": 0.6, "min": -5, "max": 5, "decimals": 2},
    {"id": "flicker", "name": "Flicker", "type": "slider", "default": 30, "min": 0, "max": 100, "decimals": 1},
    {"id": "interference", "name": "Interference", "type": "slider", "default": 30, "min": 0, "max": 100, "decimals": 1},
    {"id": "edge_glow", "name": "Edge Glow", "type": "slider", "default": 70, "min": 0, "max": 200, "decimals": 1},
    {"id": "brightness", "name": "Brightness", "type": "slider", "default": 110, "min": 0, "max": 300, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares (one color + 6 sliders).
const NPARAMS: usize = 10;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static SRC: RefCell<Vec<[f32; 4]>> = const { RefCell::new(Vec::new()) };
    static LUM: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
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
    if nparams < NPARAMS as i32 || width <= 0 || height <= 0 {
        return 1;
    }
    let p = unsafe { std::slice::from_raw_parts(params as *const f64, nparams as usize) };
    let (w, h) = (width as usize, height as usize);
    let px = unsafe { std::slice::from_raw_parts_mut(pixels as *mut [f32; 4], w * h) };
    process(px, w, h, p, time, scale);
    0
}

/// Cheap deterministic hash of two integers into `[0, 1)`.
fn hash2(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65536.0
}

/// Apply the hologram treatment to `px` (`w × h`, premultiplied RGBA).
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64, scale: f64) {
    let tint = [p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32];
    let scanlines = (p[4] / 100.0).clamp(0.0, 1.0) as f32;
    let scan_speed = p[5] as f32;
    let flicker = (p[6] / 100.0).clamp(0.0, 1.0) as f32;
    let interference = (p[7] / 100.0).clamp(0.0, 1.0) as f32;
    let edge_glow = (p[8] / 100.0).max(0.0) as f32;
    let brightness = (p[9] / 100.0).max(0.0) as f32;
    let s = scale.max(0.05) as f32;
    let t = time as f32;

    SRC.with(|s_cell| {
        LUM.with(|l_cell| {
            let mut src = s_cell.borrow_mut();
            src.clear();
            src.extend_from_slice(px);

            // Luminance of the premultiplied source (weighted so the alpha of
            // transparent pixels doesn't matter: premultiplied color is 0 there).
            let mut lum = l_cell.borrow_mut();
            lum.clear();
            lum.extend(
                src.iter()
                    .map(|c| (c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114).max(0.0)),
            );

            // Whole-frame flicker: a deterministic multi-sine wobble.
            let flick = if flicker > 0.0 {
                let n = 0.55 * (t * 13.7).sin()
                    + 0.30 * (t * 31.3 + 1.7).sin()
                    + 0.15 * (t * 57.1 + 0.4).sin();
                1.0 + flicker * 0.35 * n
            } else {
                1.0
            };
            // Slow horizontal interference tear across a few bands.
            let tear_time = (t * 2.2).floor() as i32;
            // Scanline phase drifting upward with time (in scanlines).
            let drift = t * scan_speed * 60.0;
            // Lines per frame scaled to resolution: 160 at 1080p, min 12.
            let lines = ((h as f32 / 6.75) * s).max(12.0);

            for y in 0..h {
                let fy = y as f32 / s;
                // Per-scanline horizontal tear: a narrow slice of rows shifts at
                // random intervals when interference is on.
                let slot = (fy * 0.045).floor() as i32;
                let tear_rand = hash2(slot, tear_time);
                let tearing = interference > 0.0 && tear_rand > 1.0 - interference * 0.35;
                let tear_shift = if tearing {
                    let dir = if hash2(slot, tear_time + 7) > 0.5 {
                        1.0
                    } else {
                        -1.0
                    };
                    dir * (0.03 + 0.12 * hash2(slot, tear_time + 13))
                        * (w as f32 / s)
                        * (0.4 + interference)
                } else {
                    0.0
                };
                // Brightness boost for a torn row (the band flashes slightly).
                let tear_gain = if tearing {
                    1.15 + 0.35 * hash2(slot, tear_time + 3)
                } else {
                    1.0
                };

                // Scanline profile for this row, phase drifting over time.
                let wave = ((fy + drift) / lines * std::f32::consts::TAU).sin();
                // Map sin to 0..1 dark gap shape with a bright center; soften so
                // the lines have a glow instead of hard bars.
                let line = 0.5 + 0.5 * wave;
                let scan = match 1.0 - scanlines {
                    v if v <= 0.0 => 1.0,
                    v => v * 0.25 + (1.0 - v) * (0.35 + 0.65 * line.powf(0.7)),
                };

                for x in 0..w {
                    // Tear rows shift horizontally; samples that fall off the frame
                    // become transparent gaps in the band.
                    let sx = x as isize - (tear_shift * s) as isize;
                    if tearing && (sx < 0 || sx >= w as isize) {
                        px[y * w + x] = [0.0, 0.0, 0.0, 0.0];
                        continue;
                    }
                    let idx = y * w + if tear_shift == 0.0 { x } else { sx as usize };
                    let sc = src[idx];
                    let sc_lum = lum[idx];

                    // Edge glow: gradient magnitude of luminance in source space,
                    // lighting up the hologram's outline.
                    let mut edge = 0.0f32;
                    if edge_glow > 0.0 {
                        let xm = x.saturating_sub(1);
                        let xp = (x + 1).min(w - 1);
                        let ym = y.saturating_sub(1);
                        let yp = (y + 1).min(h - 1);
                        let gx = lum[y * w + xp] - lum[y * w + xm];
                        let gy = lum[yp * w + x] - lum[ym * w + x];
                        edge = (gx * gx + gy * gy).sqrt();
                    }

                    // Monochrome projection, with a faint horizontal sweep so the
                    // hologram reads as emissive rather than a flat cutout.
                    let sweep = 0.92 + 0.08 * ((fy * 0.06 - t * 1.3).sin());
                    let base = (sc_lum * brightness + edge * edge_glow * 2.2)
                        * scan
                        * flick
                        * tear_gain
                        * sweep;
                    let out_a = (sc[3] * scan * flick).clamp(0.0, 1.0);
                    // Slight fringe: offset the red/blue gain per pixel for an
                    // iridescent hologram shimmer.
                    let shimmer = 0.075 * ((x as f32 * 0.11 + fy * 0.09 + t * 2.4).sin());
                    let cr = (base * tint[0] * (1.0 + shimmer)).clamp(0.0, out_a);
                    let cg = (base * tint[1]).clamp(0.0, out_a);
                    let cb = (base * tint[2] * (1.0 - shimmer)).clamp(0.0, out_a);
                    px[y * w + x] = [cr, cg, cb, out_a * tint[3].clamp(0.0, 1.0)];
                }
            }
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // color cyan, scanlines 55, scan speed 0.6, flicker 0, interference 0,
    // edge glow 70, brightness 110.
    const STATIC: [f64; 10] = [0.25, 0.85, 1.0, 1.0, 55.0, 0.6, 0.0, 0.0, 70.0, 110.0];

    fn solid(w: usize, h: usize) -> Vec<[f32; 4]> {
        vec![[1.0, 1.0, 1.0, 1.0]; w * h]
    }

    #[test]
    fn scanlines_stripe_the_frame() {
        let (w, h) = (32, 64);
        let mut buf = solid(w, h);
        process(&mut buf, w, h, &STATIC, 0.0, 1.0);
        let col: Vec<f32> = (0..h).map(|y| buf[y * w + 16][1]).collect();
        let min = col.iter().cloned().fold(f32::MAX, f32::min);
        let max = col.iter().cloned().fold(0.0f32, f32::max);
        assert!(max - min > 0.15, "scanlines too flat: min {min} max {max}");
    }

    #[test]
    fn tints_the_layer_toward_the_hologram_color() {
        let (w, h) = (16, 16);
        let mut buf = solid(w, h);
        process(&mut buf, w, h, &STATIC, 0.0, 1.0);
        // Brightest row should lean cyan: blue > green > red.
        let row = (0..h)
            .max_by(|&a, &b| buf[a * w + 8][2].total_cmp(&buf[b * w + 8][2]))
            .unwrap();
        let c = buf[row * w + 8];
        assert!(c[2] > c[0] + 0.1, "tint not cyan: {c:?}");
        assert!(c[1] > c[0], "green should lead red in cyan: {c:?}");
    }

    #[test]
    fn flicker_changes_brightness_over_time() {
        let (w, h) = (32, 32);
        let mut params = STATIC;
        params[6] = 80.0; // strong flicker
        let mut a = solid(w, h);
        let mut b = solid(w, h);
        process(&mut a, w, h, &params, 0.0, 1.0);
        process(&mut b, w, h, &params, 0.031, 1.0);
        let sum_a: f32 = a.iter().map(|c| c[2]).sum();
        let sum_b: f32 = b.iter().map(|c| c[2]).sum();
        assert!(
            (sum_a - sum_b).abs() > sum_a * 0.02,
            "no flicker: {sum_a} vs {sum_b}"
        );
    }

    #[test]
    fn transparent_pixels_stay_transparent() {
        let (w, h) = (16, 16);
        let mut buf = vec![[0.0f32; 4]; w * h];
        // A small white block in the middle.
        for y in 6..10 {
            for x in 6..10 {
                buf[y * w + x] = [1.0, 1.0, 1.0, 1.0];
            }
        }
        process(&mut buf, w, h, &STATIC, 0.0, 1.0);
        assert_eq!(buf[0], [0.0, 0.0, 0.0, 0.0], "clear corner painted");
        assert!(buf[8 * w + 8][3] > 0.05, "layer body lost its alpha");
    }
}
