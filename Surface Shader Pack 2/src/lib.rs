//! Surface Shader Pack 2: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Procedural surface shaders: a generated height field (hologram, hammered
//! metal, ripple, brushed, carbon fibre) is lit like a material and blended
//! over the layer.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/surface_shader_pack_2.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: preset, scale, intensity, angle, gloss, tint r g b a, mix).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.surface-shader-pack-2",
  "name": "Surface Shader Pack 2",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "Surface Shader Pack 2 contributors",
  "description": "Procedural surface shaders: holographic, hammered, ripple, brushed and carbon fibre.",
  "params": [
    {"id": "preset", "name": "Preset", "type": "popup", "options": ["Holographic", "Hammered", "Ripple", "Brushed", "Carbon Fiber"], "default": 0},
    {"id": "scale", "name": "Scale", "type": "slider", "default": 24, "min": 1, "max": 200, "sliderMax": 80, "decimals": 0},
    {"id": "intensity", "name": "Intensity", "type": "slider", "default": 70, "min": 0, "max": 100, "decimals": 1},
    {"id": "angle", "name": "Light Angle", "type": "angle", "default": 135},
    {"id": "gloss", "name": "Gloss", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "tint", "name": "Tint", "type": "color", "default": [1.0, 1.0, 1.0, 1.0]},
    {"id": "mix", "name": "Amount Mix", "type": "slider", "default": 100, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares (preset, scale,
/// intensity, angle, gloss, tint = 4, mix).
const NPARAMS: usize = 10;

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

/// A pixel's straight (un-premultiplied) colour.
fn straight(c: [f32; 4]) -> [f32; 3] {
    if c[3] > 0.0 {
        [c[0] / c[3], c[1] / c[3], c[2] / c[3]]
    } else {
        [0.0; 3]
    }
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / len, v[1] / len, v[2] / len]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Deterministic value noise in 0..1 on an integer lattice.
fn hash2(x: i32, y: i32) -> f32 {
    ((x as f32 * 127.1 + y as f32 * 311.7).sin() * 43758.5453)
        .fract()
        .abs()
}

/// Smooth 2D value noise in 0..1.
fn noise2(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (xi, yi) = (xi as i32, yi as i32);
    let a = hash2(xi, yi);
    let b = hash2(xi + 1, yi);
    let c = hash2(xi, yi + 1);
    let d = hash2(xi + 1, yi + 1);
    a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy
}

/// The height field of a preset at one point.
fn height(preset: usize, x: f32, y: f32, scale: f32, angle: f32) -> f32 {
    match preset {
        1 => noise2(x / scale, y / scale),
        2 => {
            let dx = x - 160.0;
            let dy = y - 120.0;
            ((dx * dx + dy * dy).sqrt() / scale).sin()
        }
        3 => hash2(0, (y / (scale * 0.25)) as i32),
        4 => {
            let cell = ((x / scale).floor() as i32, (y / scale).floor() as i32);
            let weave = ((cell.0 + cell.1) & 1) as f32;
            let fx = (x / scale).fract();
            let fy = (y / scale).fract();
            weave * 0.5 + (fx * fy * 4.0 * (1.0 - fx) * (1.0 - fy)).sqrt()
        }
        _ => (x / scale * angle.cos() + y / scale * angle.sin()).sin(),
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

/// ABI 2 entry point: the same shaders, ignoring the neighbouring frames. ABI 2
/// keys the render cache on layer time, so the hologram can shift.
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

/// Apply the surface shader to `px` (`w × h`, premultiplied RGBA) with flattened parameters `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64) {
    let preset = p[0].round().max(0.0) as usize;
    let scale = (p[1] as f32).max(1.0);
    let intensity = (p[2] / 100.0) as f32;
    let angle = (p[3] as f32).to_radians();
    let gloss = (p[4] / 100.0) as f32 * 2.0;
    let tint = [p[5] as f32, p[6] as f32, p[7] as f32];
    let mix = (p[9] / 100.0).clamp(0.0, 1.0) as f32;
    let light = normalize([angle.cos() * 0.8, angle.sin() * 0.8, 0.6]);
    let half = normalize([light[0], light[1], light[2] + 1.0]);
    let t = time as f32;
    let shin = match preset {
        2 => 60.0,
        3 => 18.0,
        _ => 32.0,
    };

    for (i, dst) in px.iter_mut().enumerate() {
        let (x, y) = ((i % w) as f32, (i / w) as f32);
        let xoff = if preset == 0 { x + t * 4.0 } else { x };
        let hh = height(preset, xoff, y, scale, angle);
        let hx =
            height(preset, x + 1.0, y, scale, angle) - height(preset, x - 1.0, y, scale, angle);
        let hy =
            height(preset, x, y + 1.0, scale, angle) - height(preset, x, y - 1.0, scale, angle);
        let bump = 6.0 * intensity;
        let n = normalize([-hx * bump, -hy * bump, 1.0]);
        let diff = dot(n, light).max(0.0);
        let spec = dot(n, half).max(0.0).powf(shin);

        let a = dst[3];
        let orig = straight(*dst);
        let lum = 0.2126 * orig[0] + 0.7152 * orig[1] + 0.0722 * orig[2];
        // Material colour per preset, modulated by the layer's luminance.
        let mat = match preset {
            0 => {
                let hue = (hh * 0.5 + 0.5 + t * 0.05).fract();
                hsv(hue, 0.55, 1.0)
            }
            1 => [0.8, 0.8, 0.82],
            2 => [0.45, 0.7, 1.0],
            3 => [0.85, 0.82, 0.75],
            _ => [0.25, 0.25, 0.28],
        };
        let mut shaded = [0.0f32; 3];
        for c in 0..3 {
            let base = mat[c] * tint[c] * (0.3 + 0.7 * lum);
            shaded[c] = base * (0.35 + diff * intensity) + spec * gloss * intensity;
        }
        let amt = mix * intensity;
        let out = [
            orig[0] * (1.0 - amt) + shaded[0] * amt,
            orig[1] * (1.0 - amt) + shaded[1] * amt,
            orig[2] * (1.0 - amt) + shaded[2] * amt,
        ];
        *dst = [
            out[0].max(0.0) * a,
            out[1].max(0.0) * a,
            out[2].max(0.0) * a,
            a,
        ];
    }
}

/// HSV (h in 0..1) to RGB.
fn hsv(h: f32, s: f32, v: f32) -> [f32; 3] {
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    match (i as i32).rem_euclid(6) {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(w: usize, h: usize) -> Vec<[f32; 4]> {
        vec![[0.5, 0.5, 0.5, 1.0]; w * h]
    }

    #[test]
    fn zero_mix_keeps_the_image() {
        let mut buf = flat(16, 8);
        let before = buf.clone();
        process(
            &mut buf,
            16,
            8,
            &[0.0, 24.0, 70.0, 135.0, 50.0, 1.0, 1.0, 1.0, 1.0, 0.0],
            0.0,
        );
        assert_eq!(buf, before);
    }

    #[test]
    fn every_preset_changes_a_flat_image() {
        for preset in 0..5 {
            let mut buf = flat(16, 8);
            let before = buf.clone();
            process(
                &mut buf,
                16,
                8,
                &[
                    preset as f64,
                    4.0,
                    100.0,
                    135.0,
                    50.0,
                    1.0,
                    1.0,
                    1.0,
                    1.0,
                    100.0,
                ],
                0.0,
            );
            assert_ne!(buf, before, "preset {preset}");
        }
    }

    #[test]
    fn is_deterministic() {
        let mut a = flat(16, 8);
        let mut b = flat(16, 8);
        let params = [3.0, 6.0, 80.0, 45.0, 70.0, 0.9, 0.8, 0.7, 1.0, 100.0];
        process(&mut a, 16, 8, &params, 1.5);
        process(&mut b, 16, 8, &params, 1.5);
        assert_eq!(a, b);
    }
}
