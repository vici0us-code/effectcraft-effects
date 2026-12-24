//! Wide Halo Glow: an EffectCraft effect plug-in (WebAssembly ABI 1, see
//! EffectCraft's `docs/plugins.md`).
//!
//! The classic version of the glow: pixels above the threshold stay in their
//! own colors, get a wide gaussian blur (three box passes per channel) and are
//! screened back over the layer. No tint, no shoulder — plain color-true bloom.
//! See the sibling Wide Halo Glow 2 for the tinted, exponential-falloff variant.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/wide_halo_glow.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: threshold, radius, intensity).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.wide-halo-glow",
  "name": "Wide Halo Glow",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "Wide Halo Glow contributors",
  "description": "Classic color-preserving bloom: bright pixels glow in their own colors with a wide gaussian halo.",
  "params": [
    {"id": "threshold", "name": "Threshold", "type": "slider", "default": 70, "min": 0, "max": 100, "decimals": 1},
    {"id": "radius", "name": "Radius", "type": "slider", "default": 60, "min": 1, "max": 200, "decimals": 1},
    {"id": "intensity", "name": "Intensity", "type": "slider", "default": 100, "min": 0, "max": 300, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares.
const NPARAMS: usize = 3;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static A: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    static B: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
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

/// One separable box blur: horizontal `a` → `b`, then vertical `b` → `a`, so
/// the result ends up in `a`. Edge pixels are clamped. `col` is scratch space.
fn box_blur_pass(a: &mut [f32], b: &mut [f32], col: &mut [f32], w: usize, h: usize, r: usize) {
    let r = r.min(w.max(h) - 1) as isize;
    let inv = 1.0 / (2 * r + 1) as f32;

    // Horizontal pass: a -> b.
    for y in 0..h {
        let row = &a[y * w..(y + 1) * w];
        let out = &mut b[y * w..(y + 1) * w];
        let mut sum = 0.0f32;
        for k in -r..=r {
            sum += row[k.clamp(0, w as isize - 1) as usize];
        }
        for x in 0..w {
            out[x] = sum * inv;
            let add = row[(x as isize + r + 1).clamp(0, w as isize - 1) as usize];
            let rem = row[(x as isize - r).clamp(0, w as isize - 1) as usize];
            sum += add - rem;
        }
    }

    // Vertical pass: b -> a.
    for x in 0..w {
        for y in 0..h {
            col[y] = b[y * w + x];
        }
        let mut sum = 0.0f32;
        for k in -r..=r {
            sum += col[k.clamp(0, h as isize - 1) as usize];
        }
        for y in 0..h {
            a[y * w + x] = sum * inv;
            let add = col[(y as isize + r + 1).clamp(0, h as isize - 1) as usize];
            let rem = col[(y as isize - r).clamp(0, h as isize - 1) as usize];
            sum += add - rem;
        }
    }
}

/// Bloom `px` (`w × h`, premultiplied RGBA) with flattened parameters `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64]) {
    let thr = (p[0] / 100.0).clamp(0.0, 1.0) as f32;
    let radius = p[1].clamp(1.0, 200.0) as usize;
    let intensity = (p[2] / 100.0).max(0.0) as f32;
    let r = (radius / 2).max(1);

    A.with(|a_cell| {
        B.with(|b_cell| {
            let mut a = a_cell.borrow_mut();
            let mut b = b_cell.borrow_mut();
            a.clear();
            a.resize(w * h, 0.0);
            b.clear();
            b.resize(w * h, 0.0);
            let mut col = vec![0.0f32; h];
            let mut glow = vec![[0.0f32; 3]; w * h];

            for ch in 0..3 {
                // Bright pass into channel `ch`, keeping its own color.
                for (i, c) in px.iter().enumerate() {
                    let lum = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
                    a[i] = if lum > thr {
                        let k = (lum - thr) / lum.max(1e-5);
                        (c[ch] * k).max(0.0)
                    } else {
                        0.0
                    };
                }
                for _ in 0..3 {
                    box_blur_pass(&mut a, &mut b, &mut col, w, h, r);
                }
                for (i, g) in glow.iter_mut().enumerate() {
                    // Gain: a normalized blur of thin highlights comes out faint,
                    // so the bloom is amplified before screening.
                    g[ch] = a[i] * intensity * 8.0;
                }
            }

            // Screen the colored glow over the layer (premultiplied).
            for (i, c) in px.iter_mut().enumerate() {
                let g = glow[i];
                let peak = g[0].max(g[1]).max(g[2]).min(1.0);
                let inv_a = 1.0 - c[3];
                c[0] = (c[0] + g[0] * (1.0 - c[0])).min(1.0);
                c[1] = (c[1] + g[1] * (1.0 - c[1])).min(1.0);
                c[2] = (c[2] + g[2] * (1.0 - c[2])).min(1.0);
                c[3] = (c[3] + peak * inv_a).min(1.0);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dark(w: usize, h: usize) -> Vec<[f32; 4]> {
        vec![[0.0, 0.0, 0.05, 1.0]; w * h]
    }

    fn red_block(w: usize, h: usize) -> Vec<[f32; 4]> {
        let mut buf = dark(w, h);
        for y in h / 2 - 3..=h / 2 + 3 {
            for x in w / 2 - 3..=w / 2 + 3 {
                buf[y * w + x] = [1.0, 0.05, 0.05, 1.0];
            }
        }
        buf
    }

    #[test]
    fn glow_keeps_the_source_color() {
        let (w, h) = (64, 64);
        let mut buf = red_block(w, h);
        process(&mut buf, w, h, &[20.0, 20.0, 150.0]);
        let probe = buf[(h / 2) * w + w / 2 + 6];
        assert!(probe[0] > probe[1] + 0.02, "red glow expected: {probe:?}");
    }

    #[test]
    fn threshold_hides_dark_pixels() {
        let (w, h) = (32, 32);
        let mut buf = dark(w, h);
        let before = buf.clone();
        process(&mut buf, w, h, &[50.0, 10.0, 300.0]);
        assert_eq!(buf, before, "dark frame must stay untouched");
    }

    #[test]
    fn brighter_intensity_glows_more() {
        let (w, h) = (64, 64);
        let mut lo = red_block(w, h);
        let mut hi = red_block(w, h);
        process(&mut lo, w, h, &[20.0, 20.0, 40.0]);
        process(&mut hi, w, h, &[20.0, 20.0, 300.0]);
        let at = |b: &[[f32; 4]]| b[(h / 2) * w + w / 2 + 6][0];
        assert!(at(&hi) > at(&lo), "hi {} lo {}", at(&hi), at(&lo));
    }
}
