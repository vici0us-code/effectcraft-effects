//! Magic Bullet Suite: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! A cinematic finishing look in the spirit of Magic Bullet Looks/Mojo: an
//! S-curve contrast and saturation lift, teal shadows and orange highlights,
//! a warm/cool balance control, a soft optical vignette and animated film
//! grain over time.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/magic_bullet_suite.wasm` with
//! Effect ▸ Install Effect Plug-in… or drop it in the `Plug-ins` folder next to
//! the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: warmth, split, contrast, saturation, vignette, grain, grain_size).
const MANIFEST: &str = r#"{
  "api": 2,
  "id": "org.effectcraft.community.magic-bullet-suite",
  "name": "Magic Bullet Suite",
  "category": "Color Correction",
  "version": "1.0.0",
  "author": "Magic Bullet Suite contributors",
  "description": "Cinematic finishing look: teal shadows and orange highlights, S-curve contrast, vignette and animated film grain.",
  "params": [
    {"id": "warmth", "name": "Warmth", "type": "slider", "default": 25, "min": -100, "max": 100, "decimals": 1},
    {"id": "split", "name": "Teal & Orange", "type": "slider", "default": 55, "min": 0, "max": 100, "decimals": 1},
    {"id": "contrast", "name": "Contrast", "type": "slider", "default": 115, "min": 0, "max": 200, "decimals": 1},
    {"id": "saturation", "name": "Saturation", "type": "slider", "default": 105, "min": 0, "max": 200, "decimals": 1},
    {"id": "vignette", "name": "Vignette", "type": "slider", "default": 35, "min": 0, "max": 100, "decimals": 1},
    {"id": "grain", "name": "Film Grain", "type": "slider", "default": 30, "min": 0, "max": 100, "decimals": 1},
    {"id": "grain_size", "name": "Grain Size", "type": "slider", "default": 2, "min": 1, "max": 8, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares (all sliders).
const NPARAMS: usize = 7;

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

/// Hash of three integers into `[0, 1)`.
fn hash3(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(b.wrapping_mul(0x85EB_CA77))
        .wrapping_add(c.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// Smooth value noise at pixel `(x, y)` for a grain cell of `size` pixels and
/// a `frame` seed, in `[0, 1]`.
fn value_noise(x: f32, y: f32, size: f32, frame: u32) -> f32 {
    let fx = x / size;
    let fy = y / size;
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    // Smoothstep interpolation gives soft film-like grain instead of blocks.
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);
    let n = |ix: i32, iy: i32| hash3(ix as u32, iy as u32, frame);
    let top = n(x0, y0) + (n(x0 + 1, y0) - n(x0, y0)) * sx;
    let bot = n(x0, y0 + 1) + (n(x0 + 1, y0 + 1) - n(x0, y0 + 1)) * sx;
    top + (bot - top) * sy
}

/// Apply the cinematic look to `px` (`w × h`, premultiplied RGBA).
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64, scale: f64) {
    let warmth = (p[0] / 100.0).clamp(-1.0, 1.0) as f32;
    let split = (p[1] / 100.0).clamp(0.0, 1.0) as f32;
    let contrast = ((p[2] / 100.0) - 1.0).clamp(-1.0, 1.0) as f32;
    let saturation = (p[3] / 100.0).max(0.0) as f32;
    let vignette = (p[4] / 100.0).clamp(0.0, 1.0) as f32;
    let grain = (p[5] / 100.0).clamp(0.0, 1.0) as f32;
    let grain_size = ((p[6].max(1.0) as f32) * scale.max(0.05) as f32).max(1.0);
    // Grain re-seeds at 24 fps (and every render scale step so previews match).
    let frame = (time * 24.0).floor().max(0.0) as u32;

    let cx = w as f32 * 0.5;
    let cy = h as f32 * 0.5;
    let ref_r = (cx * cx + cy * cy).sqrt().max(1.0);

    for y in 0..h {
        let py = y as f32 + 0.5;
        for x in 0..w {
            let c = &mut px[y * w + x];
            let a = c[3];
            if a <= 0.0005 {
                continue;
            }
            // Work in unpremultiplied color, then re-premultiply.
            let inv_a = 1.0 / a;
            let mut rgb = [c[0] * inv_a, c[1] * inv_a, c[2] * inv_a];
            let orig_lum = (0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]).clamp(0.0, 1.0);

            // S-curve contrast around 0.5.
            if contrast != 0.0 {
                for v in rgb.iter_mut() {
                    let t = v.clamp(0.0, 1.0);
                    let s = t * t * (3.0 - 2.0 * t);
                    *v = *v + contrast * 0.5 * (s - t);
                }
            }

            // Saturation around each pixel's luminance.
            let lum = (0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]).max(0.0);
            for v in rgb.iter_mut() {
                *v = lum + (*v - lum) * saturation;
            }

            // Teal shadows / orange highlights, classified by original luminance.
            if split > 0.0 {
                let ws = (1.0 - orig_lum).powi(2);
                let wh = orig_lum * orig_lum;
                let s = split * 0.22;
                // Orange highlights: lift red, warm green, pull blue.
                rgb[0] += s * wh * 0.55;
                rgb[1] += s * wh * 0.18;
                rgb[2] -= s * wh * 0.45;
                // Teal shadows: pull red, lift green and blue.
                rgb[0] -= s * ws * 0.35;
                rgb[1] += s * ws * 0.12;
                rgb[2] += s * ws * 0.32;
            }

            // Warmth balance.
            if warmth != 0.0 {
                rgb[0] *= 1.0 + 0.16 * warmth;
                rgb[2] *= 1.0 - 0.16 * warmth;
                rgb[1] *= 1.0 + 0.03 * warmth;
            }

            // Optical vignette: smooth falloff toward the corners.
            if vignette > 0.0 {
                let dx = (x as f32 + 0.5 - cx) / ref_r;
                let dy = (py - cy) / ref_r;
                let r2 = dx * dx + dy * dy;
                let v = 1.0 - vignette * 0.85 * (r2 * r2).min(1.0);
                rgb[0] *= v;
                rgb[1] *= v;
                rgb[2] *= v;
            }

            // Film grain: strongest in the midtones, none on pure black/white.
            let mut g = 0.0f32;
            if grain > 0.0 {
                let n = value_noise(x as f32, py, grain_size, frame) * 2.0 - 1.0;
                let resp = 0.45 + 0.55 * (1.0 - (2.0 * orig_lum - 1.0).abs());
                g = n * grain * 0.20 * resp;
            }

            // Clamp, re-premultiply, add grain premultiplied.
            let out_a = a.min(1.0);
            c[0] = (rgb[0].clamp(0.0, 1.0) * a + g * a).clamp(0.0, out_a);
            c[1] = (rgb[1].clamp(0.0, 1.0) * a + g * a).clamp(0.0, out_a);
            c[2] = (rgb[2].clamp(0.0, 1.0) * a + g * a).clamp(0.0, out_a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // warmth, split, contrast, saturation, vignette, grain, grain_size
    const STATIC: [f64; 7] = [0.0, 60.0, 0.0, 100.0, 0.0, 0.0, 2.0];

    fn ramp(w: usize, h: usize) -> Vec<[f32; 4]> {
        let mut buf = vec![[0.0f32; 4]; w * h];
        for y in 0..h {
            for x in 0..w {
                let v = x as f32 / (w - 1) as f32;
                buf[y * w + x] = [v, v, v, 1.0];
            }
        }
        buf
    }

    #[test]
    fn shadows_go_teal_and_highlights_orange() {
        let (w, h) = (64, 8);
        let mut buf = ramp(w, h);
        process(&mut buf, w, h, &STATIC, 0.0, 1.0);
        let shadow = buf[4 * w + 4];
        let highlight = buf[4 * w + 60];
        assert!(
            shadow[2] > shadow[0] + 0.05,
            "shadows should lean teal: {shadow:?}"
        );
        assert!(
            highlight[0] > highlight[2] + 0.05,
            "highlights should lean orange: {highlight:?}"
        );
    }

    #[test]
    fn vignette_darkens_the_corners() {
        let (w, h) = (32, 32);
        let mut params = STATIC;
        params[1] = 0.0; // no split
        params[4] = 80.0; // vignette
        let mut buf = vec![[0.5f32, 0.5, 0.5, 1.0]; w * h];
        process(&mut buf, w, h, &params, 0.0, 1.0);
        let center = buf[16 * w + 16][0];
        let corner = buf[0][0];
        assert!(
            center > corner + 0.15,
            "corner should be darker: center {center} corner {corner}"
        );
    }

    #[test]
    fn grain_animates_over_time() {
        let (w, h) = (32, 32);
        let mut params = STATIC;
        params[1] = 0.0;
        params[5] = 70.0; // grain
        let base: Vec<[f32; 4]> = vec![[0.4, 0.4, 0.4, 1.0]; w * h];
        let mut a = base.clone();
        let mut b = base.clone();
        process(&mut a, w, h, &params, 0.0, 1.0);
        process(&mut b, w, h, &params, 1.0 / 24.0, 1.0);
        assert_ne!(a, b, "grain must change between frames");
        let diff: f32 = a.iter().zip(&base).map(|(c, o)| (c[0] - o[0]).abs()).sum();
        assert!(diff > 1.0, "grain should perturb the image: {diff}");
    }

    #[test]
    fn transparent_pixels_stay_transparent() {
        let (w, h) = (16, 16);
        let mut buf = vec![[0.0f32; 4]; w * h];
        for y in 4..12 {
            for x in 4..12 {
                buf[y * w + x] = [0.4, 0.4, 0.4, 1.0];
            }
        }
        let mut params = STATIC;
        params[5] = 60.0;
        process(&mut buf, w, h, &params, 0.0, 1.0);
        assert_eq!(buf[0], [0.0, 0.0, 0.0, 0.0], "clear pixel painted");
        assert!((buf[8 * w + 8][3] - 1.0).abs() < 1e-6, "alpha changed");
    }
}
