//! Energy Beam: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Turns the bright areas of a layer into glowing energy beams: a hot core,
//! a coloured bloom and a flicker. Works on anything bright: strokes, beams,
//! text, footage highlights. ABI 2 keys the render cache on layer time, so the
//! flicker animates.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/energy_beam.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: color r g b a, threshold, intensity, radius, flicker, mix).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.energy-beam",
  "name": "Energy Beam",
  "category": "Generate",
  "version": "1.0.0",
  "author": "Energy Beam contributors",
  "description": "Turns bright areas into glowing energy beams with a coloured bloom and flicker.",
  "params": [
    {"id": "color", "name": "Color", "type": "color", "default": [0.35, 0.7, 1.0, 1.0]},
    {"id": "threshold", "name": "Threshold", "type": "slider", "default": 30, "min": 0, "max": 100, "decimals": 1},
    {"id": "intensity", "name": "Intensity", "type": "slider", "default": 60, "min": 0, "max": 100, "decimals": 1},
    {"id": "radius", "name": "Glow Radius", "type": "slider", "default": 12, "min": 0, "max": 64, "sliderMax": 32, "decimals": 0},
    {"id": "flicker", "name": "Flicker", "type": "slider", "default": 20, "min": 0, "max": 100, "decimals": 1},
    {"id": "mix", "name": "Amount Mix", "type": "slider", "default": 100, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares (color = 4, then 5 sliders).
const NPARAMS: usize = 9;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static GLOW: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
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

/// Box blur RGBA with clamped edges, running sums (horizontal then vertical).
fn box_blur(buf: &mut [f32], w: usize, h: usize, radius: usize) {
    if radius == 0 || w == 0 || h == 0 {
        return;
    }
    let r = radius as isize;
    let n = (2 * radius + 1) as f32;
    let mut tmp = vec![0.0f32; buf.len()];
    let clamp = |i: isize, max: usize| i.clamp(0, max as isize - 1) as usize;
    for y in 0..h {
        let row = y * w;
        let mut acc = [0.0f32; 4];
        for xx in -r..=r {
            let i = clamp(xx, w);
            for c in 0..4 {
                acc[c] += buf[(row + i) * 4 + c];
            }
        }
        for x in 0..w {
            if x > 0 {
                let out = clamp(x as isize - 1 - r, w);
                let inn = clamp(x as isize + r, w);
                for c in 0..4 {
                    acc[c] += buf[(row + inn) * 4 + c] - buf[(row + out) * 4 + c];
                }
            }
            for c in 0..4 {
                tmp[(row + x) * 4 + c] = acc[c] / n;
            }
        }
    }
    for x in 0..w {
        let mut acc = [0.0f32; 4];
        for yy in -r..=r {
            let i = clamp(yy, h);
            for c in 0..4 {
                acc[c] += tmp[(i * w + x) * 4 + c];
            }
        }
        for y in 0..h {
            if y > 0 {
                let out = clamp(y as isize - 1 - r, h);
                let inn = clamp(y as isize + r, h);
                for c in 0..4 {
                    acc[c] += tmp[(inn * w + x) * 4 + c] - tmp[(out * w + x) * 4 + c];
                }
            }
            for c in 0..4 {
                buf[(y * w + x) * 4 + c] = acc[c] / n;
            }
        }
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

/// ABI 2 entry point: the same glow, ignoring the neighbouring frames. ABI 2
/// keys the render cache on layer time, so the flicker animates.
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

/// Add the beam glow to `px` (`w × h`, premultiplied RGBA) with flattened parameters `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64) {
    let color = [p[0] as f32, p[1] as f32, p[2] as f32];
    let threshold = (p[4] / 100.0) as f32;
    let intensity = (p[5] / 100.0) as f32 * 3.0;
    let radius = p[6] as usize;
    let flicker = (p[7] / 100.0) as f32;
    let mix = (p[8] as f32 / 100.0).clamp(0.0, 1.0);

    GLOW.with(|g| {
        let mut g = g.borrow_mut();
        g.clear();
        g.resize(w * h * 4, 0.0);
        for (i, c) in px.iter().enumerate() {
            let rgb = straight(*c);
            let lum = rgb[0].max(rgb[1]).max(rgb[2]);
            let f = ((lum - threshold) / (1.0 - threshold).max(0.05)).max(0.0);
            g[i * 4] = rgb[0] * f;
            g[i * 4 + 1] = rgb[1] * f;
            g[i * 4 + 2] = rgb[2] * f;
        }
        box_blur(&mut g, w, h, radius);

        let t = time as f32;
        let flick = 1.0 + flicker * 0.25 * ((t * 61.0).sin() * 0.5 + (t * 173.0).sin() * 0.5);
        for y in 0..h {
            for x in 0..w {
                let dst = &mut px[y * w + x];
                let a = dst[3];
                let rgb = straight(*dst);
                let lum = rgb[0].max(rgb[1]).max(rgb[2]);
                let core = ((lum - threshold * 1.4) / 0.6).max(0.0);
                let gi = (y * w + x) * 4;
                let mut out = [0.0f32; 3];
                for c in 0..3 {
                    let beam = (g[gi + c] * intensity + color[c] * core * intensity * 0.7) * flick;
                    out[c] = (rgb[c] + beam).max(0.0);
                }
                let orig = [dst[0], dst[1], dst[2]];
                let blended = [
                    orig[0] * (1.0 - mix) + out[0] * a * mix,
                    orig[1] * (1.0 - mix) + out[1] * a * mix,
                    orig[2] * (1.0 - mix) + out[2] * a * mix,
                ];
                dst[0] = blended[0];
                dst[1] = blended[1];
                dst[2] = blended[2];
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base(w: usize, h: usize) -> Vec<[f32; 4]> {
        (0..w * h)
            .map(|i| {
                if i == w * h / 2 {
                    [1.0, 1.0, 1.0, 1.0]
                } else {
                    [0.2, 0.2, 0.2, 1.0]
                }
            })
            .collect()
    }

    #[test]
    fn zero_intensity_keeps_the_image() {
        let mut buf = base(16, 8);
        let before = buf.clone();
        process(
            &mut buf,
            16,
            8,
            &[0.35, 0.7, 1.0, 1.0, 30.0, 0.0, 12.0, 20.0, 100.0, 0.0],
            0.0,
        );
        assert_eq!(buf, before);
    }

    #[test]
    fn bright_areas_glow() {
        let mut buf = base(16, 8);
        process(
            &mut buf,
            16,
            8,
            &[0.35, 0.7, 1.0, 1.0, 50.0, 100.0, 2.0, 0.0, 100.0, 0.0],
            0.0,
        );
        // The white pixel's glow spreads blue light around it; a far corner stays dark.
        let lit = buf.iter().filter(|c| c[2] > 0.25).count();
        assert!(lit > 5, "lit pixels {lit}");
        assert!(buf[15][2] <= 0.2 + 1e-6);
    }

    #[test]
    fn flicker_changes_over_time() {
        let mut a = base(16, 8);
        let mut b = base(16, 8);
        process(
            &mut a,
            16,
            8,
            &[0.35, 0.7, 1.0, 1.0, 30.0, 100.0, 4.0, 100.0, 100.0, 0.0],
            0.0,
        );
        process(
            &mut b,
            16,
            8,
            &[0.35, 0.7, 1.0, 1.0, 30.0, 100.0, 4.0, 100.0, 100.0, 0.0],
            0.123,
        );
        assert_ne!(a, b);
    }
}
