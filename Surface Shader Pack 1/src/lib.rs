//! Surface Shader Pack 1: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Shaded material presets: the layer's luminance becomes a height field whose
//! normals catch a light, giving chrome, gold, glass, matte plastic and brushed
//! metal looks.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/surface_shader_pack_1.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: preset, relief, angle, gloss, tint r g b a, mix).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.surface-shader-pack-1",
  "name": "Surface Shader Pack 1",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "Surface Shader Pack 1 contributors",
  "description": "Shaded material presets from the layer's luminance: chrome, gold, glass, plastic, brushed metal.",
  "params": [
    {"id": "preset", "name": "Preset", "type": "popup", "options": ["Chrome", "Gold", "Glass", "Matte Plastic", "Brushed Metal"], "default": 0},
    {"id": "relief", "name": "Relief", "type": "slider", "default": 60, "min": 0, "max": 100, "decimals": 1},
    {"id": "angle", "name": "Light Angle", "type": "angle", "default": 135},
    {"id": "gloss", "name": "Gloss", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "tint", "name": "Tint", "type": "color", "default": [1.0, 1.0, 1.0, 1.0]},
    {"id": "mix", "name": "Amount Mix", "type": "slider", "default": 100, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares (preset, relief,
/// angle, gloss, tint = 4, mix).
const NPARAMS: usize = 9;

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

/// A pixel's straight (un-premultiplied) colour.
fn straight(c: [f32; 4]) -> [f32; 3] {
    if c[3] > 0.0 {
        [c[0] / c[3], c[1] / c[3], c[2] / c[3]]
    } else {
        [0.0; 3]
    }
}

/// Luminance of a pixel in the source buffer, clamped to the edges.
fn lum(px: &[f32], w: usize, h: usize, x: isize, y: isize) -> f32 {
    let x = x.clamp(0, w as isize - 1) as usize;
    let y = y.clamp(0, h as isize - 1) as usize;
    let i = (y * w + x) * 4;
    let c = straight([px[i], px[i + 1], px[i + 2], px[i + 3]]);
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / len, v[1] / len, v[2] / len]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Deterministic value noise in 0..1 for the brushed streaks.
fn hash(i: i32) -> f32 {
    ((i as f32 * 127.1).sin() * 43758.5453).fract().abs()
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

/// ABI 2 entry point: the same shading, ignoring the neighbouring frames. ABI 2
/// keys the render cache on layer time, so the brushed streaks can vary.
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

/// Apply the material preset to `px` (`w × h`, premultiplied RGBA) with flattened parameters `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], _time: f64) {
    let preset = p[0].round().max(0.0) as usize;
    let relief = (p[1] / 100.0) as f32;
    let angle = (p[2] as f32).to_radians();
    let gloss = (p[3] / 100.0) as f32 * 2.0;
    let tint = [p[4] as f32, p[5] as f32, p[6] as f32];
    let mix = (p[8] / 100.0).clamp(0.0, 1.0) as f32;

    // Preset constants: shininess, specular colour, diffuse gain, ambient.
    let (shin, spec_col, diff_gain, ambient): (f32, [f32; 3], f32, f32) = match preset {
        1 => (30.0, [1.0, 0.9, 0.6], 1.0, 0.25),
        2 => (90.0, [1.0, 1.0, 1.0], 0.4, 0.4),
        3 => (12.0, [1.0, 1.0, 1.0], 0.9, 0.45),
        4 => (20.0, [1.0, 1.0, 1.0], 1.1, 0.2),
        _ => (40.0, [1.0, 1.0, 1.0], 1.0, 0.3),
    };
    let light = normalize([angle.cos() * 0.8, angle.sin() * 0.8, 0.6]);
    let half = normalize([light[0], light[1], light[2] + 1.0]);

    SRC.with(|src| {
        let mut src = src.borrow_mut();
        src.clear();
        src.reserve(w * h * 4);
        for c in px.iter() {
            src.extend_from_slice(c);
        }
        for y in 0..h {
            for x in 0..w {
                let (xi, yi) = (x as isize, y as isize);
                let dx = (lum(&src, w, h, xi + 1, yi) - lum(&src, w, h, xi - 1, yi)) * 0.5;
                let dy = (lum(&src, w, h, xi, yi + 1) - lum(&src, w, h, xi, yi - 1)) * 0.5;
                let bump = relief * 12.0;
                let n = normalize([-dx * bump, -dy * bump, 1.0]);
                let diff = dot(n, light).max(0.0);
                let spec = dot(n, half).max(0.0).powf(shin);

                let dst = &mut px[y * w + x];
                let a = dst[3];
                let orig = straight(*dst);
                let l = 0.2126 * orig[0] + 0.7152 * orig[1] + 0.0722 * orig[2];
                let base = match preset {
                    1 => [l, l * 0.75, l * 0.3],
                    2 => [orig[0] * 0.6, orig[1] * 0.6, orig[2] * 0.6],
                    4 => {
                        let streak = 0.9 + 0.1 * hash(y as i32);
                        [l * streak, l * streak, l * streak]
                    }
                    _ => [l, l, l],
                };
                let mut shaded = [0.0f32; 3];
                for c in 0..3 {
                    let b = base[c] * tint[c];
                    shaded[c] = b * (ambient + diff * diff_gain * (0.5 + relief))
                        + spec_col[c] * spec * gloss;
                }
                let out = [
                    orig[0] * (1.0 - mix) + shaded[0] * mix,
                    orig[1] * (1.0 - mix) + shaded[1] * mix,
                    orig[2] * (1.0 - mix) + shaded[2] * mix,
                ];
                *dst = [
                    out[0].max(0.0) * a,
                    out[1].max(0.0) * a,
                    out[2].max(0.0) * a,
                    a,
                ];
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp(w: usize, h: usize) -> Vec<[f32; 4]> {
        (0..w * h)
            .map(|i| [(i % w) as f32 / w as f32, 0.5, 0.5, 1.0])
            .collect()
    }

    #[test]
    fn zero_mix_keeps_the_image() {
        let mut buf = ramp(16, 8);
        let before = buf.clone();
        process(
            &mut buf,
            16,
            8,
            &[0.0, 60.0, 135.0, 50.0, 1.0, 1.0, 1.0, 1.0, 0.0],
            0.0,
        );
        assert_eq!(buf, before);
    }

    #[test]
    fn shading_changes_the_image_and_keeps_alpha() {
        let mut buf = ramp(16, 8);
        let before = buf.clone();
        process(
            &mut buf,
            16,
            8,
            &[0.0, 60.0, 135.0, 50.0, 1.0, 1.0, 1.0, 1.0, 100.0],
            0.0,
        );
        assert_ne!(buf, before);
        assert!(buf.iter().all(|c| c[3] == 1.0));
    }

    #[test]
    fn is_deterministic() {
        let mut a = ramp(16, 8);
        let mut b = ramp(16, 8);
        let params = [4.0, 80.0, 45.0, 70.0, 0.9, 0.8, 0.7, 1.0, 100.0];
        process(&mut a, 16, 8, &params, 0.0);
        process(&mut b, 16, 8, &params, 0.0);
        assert_eq!(a, b);
    }
}
