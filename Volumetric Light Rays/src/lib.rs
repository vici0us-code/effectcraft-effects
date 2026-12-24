//! Volumetric Light Rays: an EffectCraft effect plug-in (WebAssembly ABI 1, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Volumetric light rays: bright pixels above
//! the threshold are streaked outward, away from a chosen source point, by
//! accumulating samples along the line back toward that point. The tinted rays
//! are screened over the layer.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/volumetric_light_rays.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: center_x, center_y, threshold, length, intensity, color).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.volumetric-light-rays",
  "name": "Volumetric Light Rays",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "Volumetric Light Rays contributors",
  "description": "Volumetric light rays streaming from bright areas away from a chosen source point.",
  "params": [
    {"id": "center_x", "name": "Source X", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "center_y", "name": "Source Y", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "threshold", "name": "Threshold", "type": "slider", "default": 55, "min": 0, "max": 100, "decimals": 1},
    {"id": "length", "name": "Ray Length", "type": "slider", "default": 60, "min": 1, "max": 200, "decimals": 1},
    {"id": "intensity", "name": "Intensity", "type": "slider", "default": 130, "min": 0, "max": 400, "decimals": 1},
    {"id": "color", "name": "Ray Color", "type": "color", "default": [0.78, 0.88, 1.0, 1.0]}
  ]
}"#;

/// Number of flattened parameter values the manifest declares (5 sliders + one color).
const NPARAMS: usize = 9;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static BRIGHT: RefCell<Vec<[f32; 3]>> = const { RefCell::new(Vec::new()) };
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

/// Accumulate rays over `px` (`w × h`, premultiplied RGBA) with flattened `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64]) {
    let cx = (p[0] / 100.0) as f32 * w as f32;
    let cy = (p[1] / 100.0) as f32 * h as f32;
    let thr = (p[2] / 100.0).clamp(0.0, 1.0) as f32;
    let len = (p[3] / 100.0).clamp(0.01, 2.0) as f32;
    let intensity = (p[4] / 100.0).max(0.0) as f32;
    let tint = [p[5] as f32, p[6] as f32, p[7] as f32, p[8] as f32];
    if intensity <= 0.0 || tint[3] <= 0.0 {
        return;
    }

    BRIGHT.with(|b_cell| {
        let mut bright = b_cell.borrow_mut();
        bright.clear();
        bright.resize(w * h, [0.0; 3]);

        // Bright pass, keeping each bright pixel's own color.
        let mut any = false;
        for (i, c) in px.iter().enumerate() {
            let lum = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
            if lum > thr {
                let k = (lum - thr) / lum.max(1e-5);
                bright[i] = [c[0] * k, c[1] * k, c[2] * k];
                any = true;
            }
        }
        if !any {
            return;
        }

        const STEPS: usize = 24;
        let inv_steps = 1.0 / STEPS as f32;
        let cols = w as isize;
        let rows = h as isize;
        let mut out = vec![[0.0f32; 4]; w * h];

        for y in 0..h {
            for x in 0..w {
                let c = px[y * w + x];
                let (mut r, mut g, mut b) = (0.0f32, 0.0f32, 0.0f32);
                // Sample back toward the source point along this pixel's ray.
                let dx = cx - (x as f32 + 0.5);
                let dy = cy - (y as f32 + 0.5);
                for s in 0..=STEPS {
                    let t = len * s as f32 * inv_steps;
                    let sx =
                        ((x as f32 + 0.5 + dx * t).floor() as isize).clamp(0, cols - 1) as usize;
                    let sy =
                        ((y as f32 + 0.5 + dy * t).floor() as isize).clamp(0, rows - 1) as usize;
                    let e = bright[sy * w + sx];
                    r += e[0];
                    g += e[1];
                    b += e[2];
                }
                let inv = inv_steps;
                // Ray color = accumulated light × tint × gain; rays are
                // amplified because the radial average of thin sources is dim.
                let gain = intensity * 2.4 * tint[3];
                let add = [
                    (r * inv) * tint[0] * gain,
                    (g * inv) * tint[1] * gain,
                    (b * inv) * tint[2] * gain,
                ];
                let add_a = add[0].max(add[1]).max(add[2]).min(1.0);
                if add_a <= 0.0005 {
                    out[y * w + x] = c;
                    continue;
                }
                // Screen the rays over the layer (premultiplied).
                let inv_l = 1.0 - c[0];
                let inv_m = 1.0 - c[1];
                let inv_n = 1.0 - c[2];
                out[y * w + x] = [
                    (c[0] + add[0].min(1.0) * inv_l).min(1.0),
                    (c[1] + add[1].min(1.0) * inv_m).min(1.0),
                    (c[2] + add[2].min(1.0) * inv_n).min(1.0),
                    (c[3] + add_a * (1.0 - c[3])).min(1.0),
                ];
            }
        }
        px.copy_from_slice(&out);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // Source at the frame center, threshold 50, length 60, intensity 130, cool tint.
    const DEFAULTS: [f64; 9] = [50.0, 50.0, 50.0, 60.0, 130.0, 0.78, 0.88, 1.0, 1.0];

    fn dark(w: usize, h: usize) -> Vec<[f32; 4]> {
        vec![[0.02, 0.02, 0.03, 1.0]; w * h]
    }

    fn with_block(w: usize, h: usize, x0: usize, x1: usize) -> Vec<[f32; 4]> {
        let mut buf = dark(w, h);
        for y in h / 2 - 3..=h / 2 + 3 {
            for x in x0..=x1 {
                buf[y * w + x] = [1.0, 1.0, 1.0, 1.0];
            }
        }
        buf
    }

    #[test]
    fn rays_stream_outward_from_a_bright_source() {
        let (w, h) = (64, 64);
        let mut buf = with_block(w, h, 22, 26); // left of center (32, 32)
        let outside_probe = (h / 2) * w + 8; // further left: its ray passes the block
        let inside_probe = (h / 2) * w + 54; // right: its ray toward center never reaches the block
        let base = dark(w, h)[outside_probe][0];
        process(&mut buf, w, h, &DEFAULTS);
        assert!(
            buf[outside_probe][0] > base + 0.05,
            "no ray outward: {base} -> {}",
            buf[outside_probe][0]
        );
        assert!(
            buf[inside_probe][0] < buf[outside_probe][0] - 0.05,
            "rays should point away from the source: inner {} outer {}",
            buf[inside_probe][0],
            buf[outside_probe][0]
        );
    }

    #[test]
    fn threshold_filters_dim_pixels() {
        let (w, h) = (32, 32);
        let mut buf = dark(w, h); // luminance ~0.02, below the threshold
        let before = buf.clone();
        process(&mut buf, w, h, &DEFAULTS);
        assert_eq!(buf, before, "dim frame must stay untouched");
    }

    #[test]
    fn ray_length_reaches_further() {
        let (w, h) = (64, 64);
        let mut short = with_block(w, h, 22, 26);
        let mut long = with_block(w, h, 22, 26);
        let mut p_short = DEFAULTS;
        p_short[3] = 15.0;
        let mut p_long = DEFAULTS;
        p_long[3] = 90.0;
        process(&mut short, w, h, &p_short);
        process(&mut long, w, h, &p_long);
        let far = (h / 2) * w + 4;
        assert!(
            long[far][0] > short[far][0] + 0.02,
            "longer rays should reach the far probe: short {} long {}",
            short[far][0],
            long[far][0]
        );
    }

    #[test]
    fn transparent_background_receives_rays() {
        let (w, h) = (48, 48);
        let mut buf = vec![[0.0, 0.0, 0.0, 0.0]; w * h];
        for y in 22..=26 {
            for x in 15..=19 {
                buf[y * w + x] = [1.0, 1.0, 1.0, 1.0];
            }
        }
        process(&mut buf, w, h, &DEFAULTS);
        let probe = 24 * w + 4;
        assert!(
            buf[probe][3] > 0.05,
            "ray alpha missing over transparency: {:?}",
            buf[probe]
        );
    }
}
