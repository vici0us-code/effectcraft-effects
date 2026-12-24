//! FilmConvert Nitrate: an EffectCraft effect plug-in (WebAssembly ABI 2).
//!
//! A film-emulation grade with exposure, contrast, saturation, temperature,
//! animated grain and highlight halation.

use std::cell::RefCell;

const MANIFEST: &str = r#"{
  "api": 2,
  "id": "org.effectcraft.community.filmconvert-nitrate",
  "name": "FilmConvert Nitrate",
  "category": "Color Correction",
  "version": "1.0.0",
  "author": "FilmConvert Nitrate contributors",
  "description": "Film emulation grade with exposure, contrast, saturation, temperature, grain and halation.",
  "params": [
    {"id": "exposure", "name": "Exposure", "type": "slider", "default": 0, "min": -2, "max": 2, "decimals": 2},
    {"id": "contrast", "name": "Contrast", "type": "slider", "default": 100, "min": 0, "max": 200, "decimals": 1},
    {"id": "saturation", "name": "Saturation", "type": "slider", "default": 100, "min": 0, "max": 200, "decimals": 1},
    {"id": "temperature", "name": "Temperature", "type": "slider", "default": 0, "min": -100, "max": 100, "decimals": 1},
    {"id": "grain", "name": "Film Grain", "type": "slider", "default": 25, "min": 0, "max": 100, "decimals": 1},
    {"id": "halation", "name": "Halation", "type": "slider", "default": 20, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

const NPARAMS: usize = 6;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn ec_api_version() -> i32 { 2 }

#[unsafe(no_mangle)]
pub extern "C" fn ec_manifest_ptr() -> i32 { MANIFEST.as_ptr() as i32 }

#[unsafe(no_mangle)]
pub extern "C" fn ec_manifest_len() -> i32 { MANIFEST.len() as i32 }

#[unsafe(no_mangle)]
pub extern "C" fn ec_alloc(bytes: i32) -> i32 {
    BUF.with(|b| {
        let mut b = b.borrow_mut();
        let words = (bytes.max(0) as usize).div_ceil(8);
        if b.len() < words { b.resize(words, 0); }
        b.as_mut_ptr() as i32
    })
}

/// # Safety
/// The host passes pointers into the buffer `ec_alloc` returned.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ec_render2(
    pixels: i32, width: i32, height: i32, params: i32, nparams: i32,
    time: f64, scale: f64, _prev: i32, _prev_time: f64, _next: i32, _next_time: f64, _flags: i32,
) -> i32 {
    if nparams < NPARAMS as i32 || width <= 0 || height <= 0 { return 1; }
    let p = unsafe { std::slice::from_raw_parts(params as *const f64, nparams as usize) };
    let (w, h) = (width as usize, height as usize);
    let px = unsafe { std::slice::from_raw_parts_mut(pixels as *mut [f32; 4], w * h) };
    process(px, w, h, p, time, scale);
    0
}

fn hash3(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1)
        .wrapping_add(b.wrapping_mul(0x85EB_CA77))
        .wrapping_add(c.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

fn value_noise(x: f32, y: f32, size: f32, frame: u32) -> f32 {
    let fx = x / size;
    let fy = y / size;
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);
    let n = |ix: i32, iy: i32| hash3(ix as u32, iy as u32, frame);
    let top = n(x0, y0) + (n(x0 + 1, y0) - n(x0, y0)) * sx;
    let bot = n(x0, y0 + 1) + (n(x0 + 1, y0 + 1) - n(x0, y0 + 1)) * sx;
    top + (bot - top) * sy
}

fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64, scale: f64) {
    let exposure = (2.0f32).powf((p[0] as f32).clamp(-2.0, 2.0));
    let contrast = ((p[1] / 100.0) as f32).clamp(0.0, 2.0);
    let saturation = ((p[2] / 100.0) as f32).clamp(0.0, 2.0);
    let temperature = ((p[3] / 100.0) as f32).clamp(-1.0, 1.0);
    let grain = ((p[4] / 100.0) as f32).clamp(0.0, 1.0);
    let halation = ((p[5] / 100.0) as f32).clamp(0.0, 1.0);
    let grain_size = 2.0f32 * scale.max(0.05) as f32;
    let frame = (time * 24.0).floor().max(0.0) as u32;
    let _ = (w, h);

    for (i, c) in px.iter_mut().enumerate() {
        let x = (i % w) as f32 + 0.5;
        let y = (i / w) as f32 + 0.5;
        let a = c[3];
        if a <= 0.0005 { continue; }
        let inv_a = 1.0 / a;
        let mut rgb = [c[0] * inv_a, c[1] * inv_a, c[2] * inv_a];
        let orig_lum = (0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]).clamp(0.0, 1.0);

        // Exposure.
        for v in rgb.iter_mut() { *v *= exposure; }

        // Film-style contrast around 0.4.
        if (contrast - 1.0).abs() > 1e-4 {
            for v in rgb.iter_mut() {
                let t = v.clamp(0.0, 1.0);
                let s = t * t * (3.0 - 2.0 * t);
                *v = *v + (contrast - 1.0) * 0.55 * (s - t);
            }
        }

        // Saturation.
        let lum = (0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]).max(0.0);
        for v in rgb.iter_mut() { *v = lum + (*v - lum) * saturation; }

        // Temperature (warm/cool).
        if temperature != 0.0 {
            rgb[0] *= 1.0 + 0.15 * temperature;
            rgb[2] *= 1.0 - 0.15 * temperature;
            rgb[1] *= 1.0 + 0.02 * temperature;
        }

        // Halation: warm red-orange bloom on highlights.
        if halation > 0.0 {
            let glow = orig_lum.powf(3.0) * halation * 0.35;
            rgb[0] += glow;
            rgb[1] += glow * 0.45;
            rgb[2] -= glow * 0.15;
        }

        // Grain.
        let mut g = 0.0f32;
        if grain > 0.0 {
            let n = value_noise(x, y, grain_size, frame) * 2.0 - 1.0;
            let resp = 0.35 + 0.65 * (1.0 - (2.0 * orig_lum - 1.0).abs());
            g = n * grain * 0.22 * resp;
        }

        let out_a = a.min(1.0);
        c[0] = (rgb[0].clamp(0.0, 1.0) * a + g * a).clamp(0.0, out_a);
        c[1] = (rgb[1].clamp(0.0, 1.0) * a + g * a).clamp(0.0, out_a);
        c[2] = (rgb[2].clamp(0.0, 1.0) * a + g * a).clamp(0.0, out_a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // exposure, contrast, saturation, temperature, grain, halation
    const STATIC: [f64; 6] = [0.0, 100.0, 100.0, 0.0, 0.0, 0.0];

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
    fn halation_warms_highlights() {
        let (w, h) = (64, 8);
        let mut buf = ramp(w, h);
        let mut params = STATIC;
        params[5] = 80.0;
        process(&mut buf, w, h, &params, 0.0, 1.0);
        let highlight = buf[4 * w + 60];
        assert!(highlight[0] > highlight[2] + 0.05, "highlights should warm: {highlight:?}");
    }

    #[test]
    fn grain_animates_over_time() {
        let (w, h) = (32, 32);
        let mut params = STATIC;
        params[4] = 70.0;
        let base: Vec<[f32; 4]> = vec![[0.4, 0.4, 0.4, 1.0]; w * h];
        let mut a = base.clone();
        let mut b = base.clone();
        process(&mut a, w, h, &params, 0.0, 1.0);
        process(&mut b, w, h, &params, 1.0 / 24.0, 1.0);
        assert_ne!(a, b, "grain must change between frames");
    }

    #[test]
    fn transparent_pixels_stay_transparent() {
        let (w, h) = (16, 16);
        let mut buf = vec![[0.0f32; 4]; w * h];
        for y in 4..12 {
            for x in 4..12 { buf[y * w + x] = [0.4, 0.4, 0.4, 1.0]; }
        }
        let mut params = STATIC;
        params[4] = 60.0;
        process(&mut buf, w, h, &params, 0.0, 1.0);
        assert_eq!(buf[0], [0.0, 0.0, 0.0, 0.0]);
    }
}
