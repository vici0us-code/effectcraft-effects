//! Luminance Pixel Sort: an EffectCraft effect plug-in (WebAssembly ABI 1, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Sorts pixels along rows or columns: each maximal run of pixels whose luminance
//! falls inside a threshold window is sorted by the chosen key (luminance, hue,
//! saturation or an RGB channel), optionally reversed and blended back by amount.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/luminance_pixel_sort.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: direction, key, low, high, reverse, mix).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.luminance-pixel-sort",
  "name": "Luminance Pixel Sort",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "Luminance Pixel Sort contributors",
  "description": "Sorts pixels along rows or columns within a luminance window.",
  "params": [
    {"id": "direction", "name": "Direction", "type": "popup", "options": ["Rows", "Columns"], "default": 0},
    {"id": "key", "name": "Sort By", "type": "popup", "options": ["Luminance", "Hue", "Saturation", "Red", "Green", "Blue"], "default": 0},
    {"id": "low", "name": "Threshold Low", "type": "slider", "default": 0, "min": 0, "max": 100, "decimals": 1},
    {"id": "high", "name": "Threshold High", "type": "slider", "default": 100, "min": 0, "max": 100, "decimals": 1},
    {"id": "reverse", "name": "Reverse", "type": "checkbox", "default": false},
    {"id": "mix", "name": "Amount", "type": "slider", "default": 100, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares.
const NPARAMS: usize = 6;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static RUN: RefCell<Vec<(f32, [f32; 4])>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn ec_api_version() -> i32 {
    1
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

/// Un-premultiply a pixel's colour (alpha 0 reads as black).
fn rgb(c: [f32; 4]) -> [f32; 3] {
    let a = c[3];
    if a > 0.0 {
        [c[0] / a, c[1] / a, c[2] / a]
    } else {
        [0.0; 3]
    }
}

fn luminance(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn hue(c: [f32; 3]) -> f32 {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    let d = max - min;
    if d <= 0.0 {
        return 0.0;
    }
    let h = if max == c[0] {
        ((c[1] - c[2]) / d).rem_euclid(6.0)
    } else if max == c[1] {
        (c[2] - c[0]) / d + 2.0
    } else {
        (c[0] - c[1]) / d + 4.0
    };
    h * 60.0
}

fn saturation(c: [f32; 3]) -> f32 {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    if max > 0.0 { (max - min) / max } else { 0.0 }
}

/// The sort key of a pixel; `mode` is the `key` popup index.
fn sort_key(c: [f32; 3], mode: i32) -> f32 {
    match mode {
        1 => hue(c),
        2 => saturation(c),
        3 => c[0],
        4 => c[1],
        5 => c[2],
        _ => luminance(c),
    }
}

/// Whether a pixel's luminance is inside the threshold window.
fn in_window(c: [f32; 4], lo: f32, hi: f32) -> bool {
    let y = luminance(rgb(c));
    y >= lo && y <= hi
}

/// Index of step `i` of `line` in the pixel buffer.
fn at(i: usize, line: usize, width: usize, by_rows: bool) -> usize {
    if by_rows {
        line * width + i
    } else {
        i * width + line
    }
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
    _time: f64,
    _scale: f64,
) -> i32 {
    if nparams < NPARAMS as i32 || width <= 0 || height <= 0 {
        return 1;
    }
    let p = unsafe { std::slice::from_raw_parts(params as *const f64, nparams as usize) };
    let (w, h) = (width as usize, height as usize);
    let px = unsafe { std::slice::from_raw_parts_mut(pixels as *mut [f32; 4], w * h) };
    process(px, w, h, p);
    0
}

/// Sort `px` (`w × h`, premultiplied RGBA) with the flattened parameters `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64]) {
    let by_rows = p[0] < 0.5;
    let key_mode = p[1].round() as i32;
    let (mut lo, mut hi) = ((p[2] / 100.0) as f32, (p[3] / 100.0) as f32);
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
    }
    let reverse = p[4] != 0.0;
    let mix = (p[5] / 100.0).clamp(0.0, 1.0) as f32;

    let lines = if by_rows { h } else { w };
    let len = if by_rows { w } else { h };
    RUN.with(|run| {
        let mut run = run.borrow_mut();
        for line in 0..lines {
            let mut i = 0;
            while i < len {
                // Skip pixels outside the window.
                while i < len && !in_window(px[at(i, line, w, by_rows)], lo, hi) {
                    i += 1;
                }
                let start = i;
                while i < len && in_window(px[at(i, line, w, by_rows)], lo, hi) {
                    i += 1;
                }
                if i - start > 1 {
                    run.clear();
                    run.extend((start..i).map(|j| {
                        let c = px[at(j, line, w, by_rows)];
                        (sort_key(rgb(c), key_mode), c)
                    }));
                    run.sort_by(|a, b| {
                        if reverse {
                            b.0.total_cmp(&a.0)
                        } else {
                            a.0.total_cmp(&b.0)
                        }
                    });
                    for (k, j) in (start..i).enumerate() {
                        let dst = &mut px[at(j, line, w, by_rows)];
                        let sorted = run[k].1;
                        for c in 0..4 {
                            dst[c] = dst[c] * (1.0 - mix) + sorted[c] * mix;
                        }
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px(v: f32) -> [f32; 4] {
        [v, v, v, 1.0]
    }

    #[test]
    fn sorts_a_row_by_luminance() {
        let mut buf = [px(0.9), px(0.1), px(0.5), px(0.3)];
        // Rows, luminance, full window, ascending, full amount.
        process(&mut buf, 4, 1, &[0.0, 0.0, 0.0, 100.0, 0.0, 100.0]);
        let values: Vec<f32> = buf.iter().map(|c| c[0]).collect();
        assert_eq!(values, vec![0.1, 0.3, 0.5, 0.9]);
    }

    #[test]
    fn threshold_window_leaves_outside_pixels_in_place() {
        // The 10–50% window holds 0.1..=0.5: the 0.9 pixel stays, the rest sorts.
        let mut buf = [px(0.9), px(0.4), px(0.1), px(0.3)];
        process(&mut buf, 4, 1, &[0.0, 0.0, 10.0, 50.0, 0.0, 100.0]);
        assert_eq!(buf[0][0], 0.9);
        assert_eq!(buf[1][0], 0.1);
        assert_eq!(buf[2][0], 0.3);
        assert_eq!(buf[3][0], 0.4);
    }

    #[test]
    fn columns_and_reverse() {
        // One column of two pixels, sorted descending.
        let mut buf = [px(0.2), px(0.8)];
        process(&mut buf, 1, 2, &[1.0, 0.0, 0.0, 100.0, 1.0, 100.0]);
        assert_eq!(buf[0][0], 0.8);
        assert_eq!(buf[1][0], 0.2);
    }
}
