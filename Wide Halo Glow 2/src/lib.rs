//! Wide Halo Glow 2: an EffectCraft effect plug-in (WebAssembly ABI 1, see
//! EffectCraft's `docs/plugins.md`).
//!
//! A bloom with a deep, smooth falloff: pixels above the threshold are blurred
//! with a wide three-pass box blur, passed through an exponential shoulder so
//! the halo saturates softly and reaches far without hard rings, tinted and
//! composited over the layer.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/wide_halo_glow_2.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: threshold, radius, intensity, color).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.wide-halo-glow-2",
  "name": "Wide Halo Glow 2",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "Wide Halo Glow 2 contributors",
  "description": "Bloom with a smooth exponential falloff that reaches far without hard rings.",
  "params": [
    {"id": "threshold", "name": "Threshold", "type": "slider", "default": 60, "min": 0, "max": 100, "decimals": 1},
    {"id": "radius", "name": "Radius", "type": "slider", "default": 40, "min": 1, "max": 200, "decimals": 1},
    {"id": "intensity", "name": "Intensity", "type": "slider", "default": 150, "min": 0, "max": 400, "decimals": 1},
    {"id": "color", "name": "Tint", "type": "color", "default": [1.0, 0.92, 0.8, 1.0]}
  ]
}"#;

/// Number of flattened parameter values the manifest declares.
const NPARAMS: usize = 7;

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
    let color = [p[3] as f32, p[4] as f32, p[5] as f32, p[6] as f32];

    A.with(|a_cell| {
        B.with(|b_cell| {
            let mut a = a_cell.borrow_mut();
            let mut b = b_cell.borrow_mut();
            a.clear();
            a.resize(w * h, 0.0);
            b.clear();
            b.resize(w * h, 0.0);
            let mut col = vec![0.0f32; h];

            // Bright pass: luminance above the threshold glows.
            for (i, c) in px.iter().enumerate() {
                let lum = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
                if lum > thr {
                    a[i] = lum - thr;
                }
            }
            // Three box passes approximate a wide Gaussian; each pass uses about
            // half the radius so the halo reaches roughly `radius` pixels.
            let r = (radius / 2).max(1);
            for _ in 0..3 {
                box_blur_pass(&mut a, &mut b, &mut col, w, h, r);
            }

            // Exponential shoulder: soft saturation and a long faint tail.
            for (i, c) in px.iter_mut().enumerate() {
                let e = a[i];
                if e <= 0.0 {
                    continue;
                }
                let g = (1.0 - (-e * intensity * 3.0).exp()).clamp(0.0, 1.0);
                if g <= 0.001 {
                    continue;
                }
                let add = [color[0] * g, color[1] * g, color[2] * g, g * color[3]];
                // Glow over original (premultiplied).
                let inv = 1.0 - add[3];
                c[0] = add[0] + c[0] * inv;
                c[1] = add[1] + c[1] * inv;
                c[2] = add[2] + c[2] * inv;
                c[3] = add[3] + c[3] * inv;
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dark(w: usize, h: usize) -> Vec<[f32; 4]> {
        vec![[0.0, 0.0, 0.1, 1.0]; w * h]
    }

    #[test]
    fn glow_spreads_around_a_bright_block() {
        let (w, h) = (64, 64);
        let mut buf = dark(w, h);
        for y in h / 2 - 3..=h / 2 + 3 {
            for x in w / 2 - 3..=w / 2 + 3 {
                buf[y * w + x] = [1.0, 1.0, 1.0, 1.0];
            }
        }
        let probe = (h / 2) * w + w / 2 + 6;
        let before = buf[probe][0];
        process(&mut buf, w, h, &[50.0, 20.0, 200.0, 1.0, 1.0, 1.0, 1.0]);
        assert!(
            buf[probe][0] > before + 0.05,
            "halo missing: {} -> {}",
            before,
            buf[probe][0]
        );
    }

    #[test]
    fn threshold_hides_dark_pixels() {
        let (w, h) = (32, 32);
        let mut buf = dark(w, h); // luminance ~0.01, below threshold
        let before = buf.clone();
        process(&mut buf, w, h, &[50.0, 10.0, 400.0, 1.0, 1.0, 1.0, 1.0]);
        assert_eq!(buf, before, "dark frame must stay untouched");
    }

    #[test]
    fn intensity_and_radius_scale_the_glow() {
        let (w, h) = (64, 64);
        let mut lo = dark(w, h);
        let mut hi = dark(w, h);
        for buf in [&mut lo, &mut hi] {
            buf[(h / 2) * w + w / 2] = [1.0, 1.0, 1.0, 1.0];
        }
        process(&mut lo, w, h, &[50.0, 10.0, 50.0, 1.0, 1.0, 1.0, 1.0]);
        process(&mut hi, w, h, &[50.0, 30.0, 400.0, 1.0, 1.0, 1.0, 1.0]);
        let at = |b: &[[f32; 4]]| b[(h / 2) * w + w / 2 + 8][0];
        assert!(at(&hi) > at(&lo), "hi {} lo {}", at(&hi), at(&lo));
    }
}
