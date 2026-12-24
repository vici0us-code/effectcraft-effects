//! Aperture Blur: an EffectCraft effect plug-in (WebAssembly ABI 1, see
//! EffectCraft's `docs/plugins.md`).
//!
//! A camera-lens blur with an aperture-shaped kernel (circle, hexagon or
//! octagon). Bright pixels above the threshold are lifted out and spread as
//! visible bokeh discs, the way out-of-focus highlights look through a lens.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/aperture_blur.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: radius, shape, threshold, boost).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.aperture-blur",
  "name": "Aperture Blur",
  "category": "Blur & Sharpen",
  "version": "1.0.0",
  "author": "Aperture Blur contributors",
  "description": "Camera-lens blur with circular, hexagonal or octagonal bokeh and highlight discs.",
  "params": [
    {"id": "radius", "name": "Radius", "type": "slider", "default": 6, "min": 1, "max": 32, "decimals": 1},
    {"id": "shape", "name": "Aperture", "type": "slider", "default": 0, "min": 0, "max": 2, "decimals": 0},
    {"id": "threshold", "name": "Highlight Threshold", "type": "slider", "default": 65, "min": 0, "max": 100, "decimals": 1},
    {"id": "boost", "name": "Highlight Boost", "type": "slider", "default": 120, "min": 0, "max": 400, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares.
const NPARAMS: usize = 4;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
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

/// Whether an offset fits inside the aperture shape of radius `r`.
fn inside(shape: u32, dx: f32, dy: f32, r: f32) -> bool {
    match shape {
        1 => {
            // Pointy-top hexagon (flat sides left and right).
            let (x, y) = (dx.abs(), dy.abs());
            x <= r * 0.92 && y <= r * 0.80 && (x * 0.866 + y * 0.5) <= r * 0.92
        }
        2 => {
            // Octagon.
            let (x, y) = (dx.abs(), dy.abs());
            x <= r * 0.92 && y <= r * 0.92 && (x + y) <= r * 1.28
        }
        _ => dx * dx + dy * dy <= r * r,
    }
}

/// Kernel offsets inside the aperture of `r` pixels.
fn kernel(shape: u32, r: usize) -> Vec<(isize, isize)> {
    let r = r.max(1) as isize;
    let rf = r as f32;
    let mut out = Vec::new();
    for dy in -r..=r {
        for dx in -r..=r {
            if inside(shape, dx as f32, dy as f32, rf) {
                out.push((dx, dy));
            }
        }
    }
    if out.is_empty() {
        out.push((0, 0));
    }
    out
}

/// Aperture-shaped blur for `px` (`w × h`, premultiplied RGBA) with flattened params `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64]) {
    let radius = (p[0].round() as isize).clamp(1, 32) as usize;
    let shape = (p[1].round().clamp(0.0, 2.0)) as u32;
    let thr = (p[2] / 100.0).clamp(0.0, 1.0) as f32;
    let boost = (p[3] / 100.0).max(0.0) as f32;

    let offsets = kernel(shape, radius);
    let n = offsets.len() as f32;
    let src = px.to_vec();
    let mut out = vec![[0.0f32; 4]; w * h];

    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            let mut hi = [0.0f32; 4];
            for &(dx, dy) in &offsets {
                let sx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                let sy = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                let c = src[sy * w + sx];
                for k in 0..4 {
                    acc[k] += c[k];
                }
                // Above the threshold, the excess is lifted into bokeh discs.
                let lum = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
                if lum > thr {
                    let e = (lum - thr) / lum.max(1e-5);
                    for k in 0..4 {
                        hi[k] += c[k] * e;
                    }
                }
            }
            let inv = 1.0 / n;
            let mut c = [acc[0] * inv, acc[1] * inv, acc[2] * inv, acc[3] * inv];
            // Screen the bokeh highlights over the blurred base. `hi` is the
            // summed excess above the threshold in the aperture; the
            // exponential shoulder keeps small point highlights visible and
            // lets bright areas bloom softly instead of clipping to flat discs.
            for k in 0..4 {
                let g = 1.0 - (-hi[k] * inv * boost * 6.0).exp();
                c[k] = (c[k] + g * (1.0 - c[k])).min(1.0);
            }
            c[3] = c[3].min(1.0);
            out[y * w + x] = c;
        }
    }
    px.copy_from_slice(&out);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canvas(w: usize, h: usize) -> Vec<[f32; 4]> {
        vec![[0.02, 0.02, 0.03, 1.0]; w * h]
    }

    #[test]
    fn radius_spreads_an_edge() {
        let (w, h) = (48, 48);
        let mut small = canvas(w, h);
        let mut big = canvas(w, h);
        for y in 0..h {
            for x in 0..w / 2 {
                small[y * w + x] = [0.8, 0.8, 0.8, 1.0];
                big[y * w + x] = [0.8, 0.8, 0.8, 1.0];
            }
        }
        process(&mut small, w, h, &[3.0, 0.0, 99.0, 0.0]);
        process(&mut big, w, h, &[10.0, 0.0, 99.0, 0.0]);
        let probe = |b: &[[f32; 4]]| b[24 * w + w / 2 + 4][0];
        assert!(
            probe(&big) > probe(&small) + 0.05,
            "big {} small {}",
            probe(&big),
            probe(&small)
        );
    }

    #[test]
    fn highlights_form_bokeh_discs() {
        let (w, h) = (48, 48);
        let mut plain = canvas(w, h);
        let mut lit = canvas(w, h);
        for y in 22..=26 {
            for x in 22..=26 {
                lit[y * w + x] = [0.95, 0.9, 0.75, 1.0];
            }
        }
        process(&mut plain, w, h, &[8.0, 0.0, 65.0, 120.0]);
        process(&mut lit, w, h, &[8.0, 0.0, 65.0, 120.0]);
        // Around the bright block a disc of glow appears.
        let around = lit[24 * w + 29][0];
        let base = plain[24 * w + 29][0];
        assert!(around > base + 0.03, "disc missing: {base} -> {around}");
    }

    #[test]
    fn aperture_shape_changes_the_kernel() {
        let c = kernel(0, 8);
        let h6 = kernel(1, 8);
        let o = kernel(2, 8);
        assert!(
            c.len() != h6.len() && h6.len() != o.len(),
            "{} {} {}",
            c.len(),
            h6.len(),
            o.len()
        );
    }
}
