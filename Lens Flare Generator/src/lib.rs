//! Lens Flare Generator: an EffectCraft effect plug-in (WebAssembly ABI 1, see
//! EffectCraft's `docs/plugins.md`).
//!
//! A lens flare: a hot core, a tinted halo ring, horizontal and vertical
//! streaks and a mirrored ghost, placed at a point and scaled by the
//! brightness of the source under it.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/lens_flare_generator.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: position x y, intensity, size, streak, color r g b a, mix).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.lens-flare-generator",
  "name": "Lens Flare Generator",
  "category": "Generate",
  "version": "1.0.0",
  "author": "Lens Flare Generator contributors",
  "description": "A lens flare: core, halo, streaks and ghost, scaled by the source brightness.",
  "params": [
    {"id": "position", "name": "Position", "type": "point", "default": [0.5, 0.5]},
    {"id": "intensity", "name": "Intensity", "type": "slider", "default": 60, "min": 0, "max": 100, "decimals": 1},
    {"id": "size", "name": "Size", "type": "slider", "default": 40, "min": 1, "max": 100, "decimals": 1},
    {"id": "streak", "name": "Streaks", "type": "slider", "default": 40, "min": 0, "max": 100, "decimals": 1},
    {"id": "color", "name": "Color", "type": "color", "default": [0.4, 0.65, 1.0, 1.0]},
    {"id": "mix", "name": "Amount Mix", "type": "slider", "default": 100, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares (point = 2,
/// intensity, size, streak, colour = 4, mix).
const NPARAMS: usize = 10;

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

/// A pixel's straight (un-premultiplied) colour.
fn straight(c: [f32; 4]) -> [f32; 3] {
    if c[3] > 0.0 {
        [c[0] / c[3], c[1] / c[3], c[2] / c[3]]
    } else {
        [0.0; 3]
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

/// Add the flare to `px` (`w × h`, premultiplied RGBA) with flattened parameters `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64]) {
    let pos = [p[0] as f32, p[1] as f32];
    let intensity = (p[2] / 100.0) as f32 * 2.0;
    let size = (p[3] / 100.0) as f32 * w.min(h) as f32 * 0.5;
    let streak = (p[4] / 100.0) as f32;
    let color = [p[5] as f32, p[6] as f32, p[7] as f32];
    let mix = (p[9] / 100.0).clamp(0.0, 1.0) as f32;
    let center = [w as f32 / 2.0, h as f32 / 2.0];
    let ghost = [center[0] * 2.0 - pos[0], center[1] * 2.0 - pos[1]];

    // The flare is as bright as the source under its position.
    let sx = (pos[0] as isize).clamp(0, w as isize - 1) as usize;
    let sy = (pos[1] as isize).clamp(0, h as isize - 1) as usize;
    let c = straight(px[sy * w + sx]);
    let bright = (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]).clamp(0.3, 1.5);

    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - pos[0];
            let dy = y as f32 - pos[1];
            let d = (dx * dx + dy * dy).sqrt();
            let core = (-d / (size * 0.15).max(1.0)).exp();
            let halo = (-((d - size) * (d - size)) / (2.0 * (size * 0.08).max(1.0).powi(2))).exp();
            let streak_h = (-dy.abs() / (size * 0.025).max(0.5)).exp()
                * (-dx.abs() / (size * 0.9).max(1.0)).exp();
            let streak_v = (-dx.abs() / (size * 0.025).max(0.5)).exp()
                * (-dy.abs() / (size * 0.9).max(1.0)).exp();
            let gdx = x as f32 - ghost[0];
            let gdy = y as f32 - ghost[1];
            let gd = (gdx * gdx + gdy * gdy).sqrt();
            let ghost_val = (-gd / (size * 0.12).max(1.0)).exp() * 0.35;
            let value = (core + halo * 0.6 + (streak_h + streak_v) * streak * 0.5 + ghost_val)
                * intensity
                * bright;

            let dst = &mut px[y * w + x];
            let a0 = dst[3];
            let orig = straight(*dst);
            let tint = [color[0], color[1], color[2]];
            let a = (a0 + value * mix).min(1.0);
            let mut out = [0.0f32; 3];
            for c in 0..3 {
                let lit = orig[c] + tint[c] * value + core * value * 0.5;
                out[c] = (orig[c] * (1.0 - mix) + lit * mix).max(0.0);
            }
            *dst = [out[0] * a, out[1] * a, out[2] * a, a];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dark(w: usize, h: usize) -> Vec<[f32; 4]> {
        vec![[0.05, 0.05, 0.05, 1.0]; w * h]
    }

    #[test]
    fn zero_intensity_keeps_the_image() {
        let mut buf = dark(16, 8);
        let before = buf.clone();
        process(
            &mut buf,
            16,
            8,
            &[8.0, 4.0, 0.0, 40.0, 40.0, 0.4, 0.65, 1.0, 1.0, 100.0],
        );
        assert_eq!(buf, before);
    }

    #[test]
    fn the_flare_is_brightest_at_its_position() {
        let mut buf = dark(32, 16);
        process(
            &mut buf,
            32,
            16,
            &[16.0, 8.0, 100.0, 40.0, 40.0, 0.4, 0.65, 1.0, 1.0, 100.0],
        );
        let at = buf[8 * 32 + 16][2];
        let far = buf[2 * 32 + 2][2];
        assert!(at > far, "at {at} far {far}");
    }

    #[test]
    fn shows_on_a_transparent_layer() {
        let mut buf = vec![[0.0, 0.0, 0.0, 0.0]; 16 * 8];
        process(
            &mut buf,
            16,
            8,
            &[8.0, 4.0, 100.0, 40.0, 40.0, 0.4, 0.65, 1.0, 1.0, 100.0],
        );
        let at = buf[4 * 16 + 8];
        assert!(at[3] > 0.0 && at[2] > 0.0, "pixel {at:?}");
    }

    #[test]
    fn is_deterministic() {
        let mut a = dark(16, 8);
        let mut b = dark(16, 8);
        let params = [8.0, 4.0, 70.0, 30.0, 60.0, 1.0, 0.5, 0.2, 1.0, 100.0];
        process(&mut a, 16, 8, &params);
        process(&mut b, 16, 8, &params);
        assert_eq!(a, b);
    }
}
