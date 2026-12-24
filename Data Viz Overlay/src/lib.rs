//! Data Viz Overlay: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Draws an animated data-visualization overlay on the layer: a seeded chart
//! (bars, line or dots) whose values drift over time and grow in from zero,
//! with an optional glow, in the layer's chosen color.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/data_viz_overlay.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: bars, style, color, glow).
const MANIFEST: &str = r#"{
  "api": 2,
  "id": "org.effectcraft.community.data-viz-overlay",
  "name": "Data Viz Overlay",
  "category": "Data Visualization",
  "version": "1.0.0",
  "author": "Data Viz Overlay contributors",
  "description": "Animated data-visualization overlay: bars, line or dots that drift and grow in.",
  "params": [
    {"id": "bars", "name": "Bars", "type": "slider", "default": 12, "min": 3, "max": 48, "decimals": 0},
    {"id": "style", "name": "Style", "type": "slider", "default": 0, "min": 0, "max": 2, "decimals": 0},
    {"id": "color", "name": "Color", "type": "color", "default": [0.2, 0.9, 1.0, 1.0]},
    {"id": "glow", "name": "Glow", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares.
const NPARAMS: usize = 4;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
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

/// Stable pseudo-random in `[0, 1)` from an index and a seed.
fn hash(i: usize, seed: u32) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9E37_79B9) ^ seed.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// Value of bar `i` at time `t`: a seeded random walk that drifts smoothly.
fn bar_value(i: usize, t: f32, bars: usize) -> f32 {
    let f = t * 0.35;
    let a = hash(i, 1);
    let b = hash(i, 2);
    let c = hash(i, 3);
    let v = 0.5
        + 0.30 * ((f * (0.6 + a) + a * 6.28).sin())
        + 0.15 * ((f * (1.7 + b) + b * 6.28).cos())
        + 0.05 * ((f * (3.1 + c) + c * 6.28).sin());
    // Neighbour bars lean on each other so the chart reads as a series.
    let prev = if i > 0 { hash(i - 1, 1) } else { a };
    let _ = bars;
    (v * 0.75 + prev * 0.25).clamp(0.04, 1.0)
}

/// Blend `src` over `dst` (both premultiplied RGBA).
fn over(dst: &mut [f32; 4], src: [f32; 4]) {
    let inv = 1.0 - src[3];
    dst[0] = src[0] + dst[0] * inv;
    dst[1] = src[1] + dst[1] * inv;
    dst[2] = src[2] + dst[2] * inv;
    dst[3] = src[3] + dst[3] * inv;
}

/// Stamp a soft dot of `color` at `(cx, cy)` with the given radius, in pixels.
fn stamp(px: &mut [[f32; 4]], w: usize, h: usize, cx: f32, cy: f32, r: f32, color: [f32; 4]) {
    let x0 = ((cx - r).floor().max(0.0)) as usize;
    let x1 = ((cx + r).ceil().min(w as f32 - 1.0)) as usize;
    let y0 = ((cy - r).floor().max(0.0)) as usize;
    let y1 = ((cy + r).ceil().min(h as f32 - 1.0)) as usize;
    for y in y0..=y1.min(h - 1) {
        for x in x0..=x1.min(w - 1) {
            let d = (((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt()) / r;
            if d > 1.0 {
                continue;
            }
            let a = (1.0 - d * d).powi(2) * color[3];
            over(
                &mut px[y * w + x],
                [color[0] * a, color[1] * a, color[2] * a, a],
            );
        }
    }
}

/// Draw the overlay into `px` (`w × h`, premultiplied RGBA).
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64, _scale: f64) {
    let bars = (p[0].round().max(3.0) as usize).min(48);
    let style = p[1].round().clamp(0.0, 2.0) as u32;
    let color = [p[2] as f32, p[3] as f32, p[4] as f32, p[5] as f32];
    let glow = (p[6] / 100.0).clamp(0.0, 1.0) as f32;
    let t = time as f32;

    // Chart occupies the lower 45% of the frame with a small margin.
    let margin = (w as f32 * 0.06).max(4.0);
    let chart_top = h as f32 * 0.52;
    let chart_h = (h as f32 - chart_top - margin).max(8.0);
    let chart_w = w as f32 - margin * 2.0;

    // Grow-in over the first 1.2 s, plus a subtle idle breathing.
    let grow = (t / 1.2).clamp(0.0, 1.0);
    let grow = grow * grow * (3.0 - 2.0 * grow);
    let breathe = 1.0 + 0.03 * (t * 1.4).sin();

    // Baseline grid: three faint horizontal rules.
    let grid = [color[0] * 0.35, color[1] * 0.35, color[2] * 0.35, 0.35];
    for row in 0..3 {
        let gy = chart_top + chart_h * (row as f32 + 1.0) / 4.0;
        let y = gy as usize;
        if y < h {
            for x in (margin as usize)..((w as f32 - margin) as usize).min(w) {
                if x % 6 < 4 {
                    let a = grid[3] * 0.6;
                    over(
                        &mut px[y * w + x],
                        [grid[0] * a, grid[1] * a, grid[2] * a, a],
                    );
                }
            }
        }
    }

    let slot = chart_w / bars as f32;
    let bar_w = (slot * 0.62).max(1.0);
    let points: Vec<(f32, f32)> = (0..bars)
        .map(|i| {
            let v = bar_value(i, t, bars) * grow * breathe;
            let cx = margin + slot * (i as f32 + 0.5);
            let cy = chart_top + chart_h * (1.0 - v);
            (cx, cy)
        })
        .collect();

    match style {
        1 => {
            // Line chart: connect consecutive points with soft segments.
            for pair in points.windows(2) {
                let (x0, y0) = pair[0];
                let (x1, y1) = pair[1];
                let steps = ((x1 - x0).abs().max((y1 - y0).abs()).ceil() as usize).max(1);
                for s in 0..=steps {
                    let u = s as f32 / steps as f32;
                    stamp(
                        px,
                        w,
                        h,
                        x0 + (x1 - x0) * u,
                        y0 + (y1 - y0) * u,
                        (slot * 0.16).max(1.5),
                        color,
                    );
                }
            }
        }
        2 => {
            // Dot chart: a glowing marker per value.
            for &(cx, cy) in &points {
                stamp(px, w, h, cx, cy, (bar_w * 0.5).max(2.0), color);
            }
        }
        _ => {
            // Bar chart: filled columns rising from the baseline.
            let base = (chart_top + chart_h) as usize;
            for &(cx, cy) in &points {
                let x0 = (cx - bar_w * 0.5).round().clamp(0.0, (w - 1) as f32) as usize;
                let x1 = (cx + bar_w * 0.5).round().clamp(0.0, (w - 1) as f32) as usize;
                let y0 = (cy.round().clamp(0.0, (h - 1) as f32)) as usize;
                for x in x0..=x1 {
                    for y in y0..base.min(h) {
                        // Brighter toward the top of each bar.
                        let f =
                            0.55 + 0.45 * (1.0 - (y as f32 - chart_top) / chart_h).clamp(0.0, 1.0);
                        let a = color[3];
                        over(
                            &mut px[y * w + x],
                            [color[0] * f * a, color[1] * f * a, color[2] * f * a, a],
                        );
                    }
                }
            }
        }
    }

    // Glow: re-stamp the tops with a wider, softer pass.
    if glow > 0.01 {
        let r = (slot * 0.35 + glow * 6.0).max(2.0);
        let g = [color[0], color[1], color[2], color[3] * glow * 0.5];
        for &(cx, cy) in &points {
            stamp(px, w, h, cx, cy, r, g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(n: usize) -> Vec<[f32; 4]> {
        vec![[0.0, 0.0, 0.0, 1.0]; n]
    }

    #[test]
    fn draws_the_chart() {
        let mut buf = flat(64 * 32);
        process(
            &mut buf,
            64,
            32,
            &[8.0, 0.0, 0.2, 0.9, 1.0, 1.0, 50.0],
            2.0,
            1.0,
        );
        let lit = buf.iter().filter(|c| c[2] > 0.2).count();
        assert!(lit > 50, "lit pixels: {lit}");
    }

    #[test]
    fn animates_over_time() {
        let params = [8.0, 0.0, 0.2, 0.9, 1.0, 1.0, 50.0];
        let mut a = flat(64 * 32);
        let mut b = flat(64 * 32);
        process(&mut a, 64, 32, &params, 0.2, 1.0);
        process(&mut b, 64, 32, &params, 4.0, 1.0);
        assert!(a != b, "frames must differ over time");
    }

    #[test]
    fn grows_in_from_zero() {
        let params = [8.0, 0.0, 0.2, 0.9, 1.0, 1.0, 50.0];
        let mut early = flat(64 * 32);
        let mut late = flat(64 * 32);
        process(&mut early, 64, 32, &params, 0.0, 1.0);
        process(&mut late, 64, 32, &params, 3.0, 1.0);
        let sum = |b: &[[f32; 4]]| b.iter().map(|c| c[2]).sum::<f32>();
        assert!(
            sum(&late) > sum(&early) * 2.0,
            "early {} late {}",
            sum(&early),
            sum(&late)
        );
    }
}
