//! CRT Screen Look: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Gives footage an old CRT monitor look: barrel screen curvature with
//! chromatic aberration, scanlines, glow, vignette, noise and flicker. ABI 2
//! keys the render cache on layer time, so noise and flicker animate.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/crt_screen_look.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: curvature, lines, scanlines, aberration, glow, vignette, noise, flicker).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.crt-screen-look",
  "name": "CRT Screen Look",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "CRT Screen Look contributors",
  "description": "An old CRT monitor look: curvature, scanlines, aberration, glow, vignette, noise and flicker.",
  "params": [
    {"id": "curvature", "name": "Curvature", "type": "slider", "default": 30, "min": 0, "max": 100, "decimals": 1},
    {"id": "lines", "name": "Scanline Count", "type": "slider", "default": 240, "min": 20, "max": 2000, "sliderMax": 480, "decimals": 0},
    {"id": "scanlines", "name": "Scanline Strength", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "aberration", "name": "Chromatic Aberration", "type": "slider", "default": 25, "min": 0, "max": 100, "decimals": 1},
    {"id": "glow", "name": "Glow", "type": "slider", "default": 30, "min": 0, "max": 100, "decimals": 1},
    {"id": "vignette", "name": "Vignette", "type": "slider", "default": 40, "min": 0, "max": 100, "decimals": 1},
    {"id": "noise", "name": "Noise", "type": "slider", "default": 10, "min": 0, "max": 100, "decimals": 1},
    {"id": "flicker", "name": "Flicker", "type": "slider", "default": 10, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares.
const NPARAMS: usize = 8;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static SRC: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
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

/// Deterministic value noise in 0..1 from pixel coordinates and time.
fn hash(x: usize, y: usize, t: f32) -> f32 {
    let v = (x as f32 * 12.9898 + y as f32 * 78.233 + t * 37.719).sin() * 43758.5453;
    v - v.floor()
}

/// Bilinear sample of premultiplied RGBA at `(x, y)`, clamped to the edges.
fn sample(px: &[f32], w: usize, h: usize, x: f32, y: f32) -> [f32; 4] {
    let x = x.clamp(0.0, (w - 1) as f32);
    let y = y.clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let mut out = [0.0f32; 4];
    for c in 0..4 {
        let top = px[(y0 * w + x0) * 4 + c] * (1.0 - fx) + px[(y0 * w + x1) * 4 + c] * fx;
        let bot = px[(y1 * w + x0) * 4 + c] * (1.0 - fx) + px[(y1 * w + x1) * 4 + c] * fx;
        out[c] = top * (1.0 - fy) + bot * fy;
    }
    out
}

/// A pixel's straight (un-premultiplied) colour.
fn straight(c: [f32; 4]) -> [f32; 3] {
    if c[3] > 0.0 { [c[0] / c[3], c[1] / c[3], c[2] / c[3]] } else { [0.0; 3] }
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
pub unsafe extern "C" fn ec_render(pixels: i32, width: i32, height: i32, params: i32, nparams: i32, time: f64, _scale: f64) -> i32 {
    if nparams < NPARAMS as i32 || width <= 0 || height <= 0 {
        return 1;
    }
    let p = unsafe { std::slice::from_raw_parts(params as *const f64, nparams as usize) };
    let (w, h) = (width as usize, height as usize);
    let px = unsafe { std::slice::from_raw_parts_mut(pixels as *mut [f32; 4], w * h) };
    process(px, w, h, p, time);
    0
}

/// ABI 2 entry point: the same look, ignoring the neighbouring frames. ABI 2
/// keys the render cache on layer time, so time-driven parts (noise, flicker) animate.
///
/// # Safety
/// The host passes pointers into the buffer `ec_alloc` returned.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ec_render2(pixels: i32, width: i32, height: i32, params: i32, nparams: i32, time: f64, scale: f64, _prev: i32, _prev_time: f64, _next: i32, _next_time: f64, _flags: i32) -> i32 {
    unsafe { ec_render(pixels, width, height, params, nparams, time, scale) }
}

/// Apply the CRT look to `px` (`w × h`, premultiplied RGBA) with flattened parameters `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64) {
    let curvature = (p[0] / 100.0) as f32;
    let lines = (p[1] as f32).max(2.0);
    let scan = (p[2] / 100.0) as f32 * 0.7;
    let aberration = (p[3] / 100.0) as f32;
    let glow_amount = (p[4] / 100.0) as f32;
    let vignette = (p[5] / 100.0) as f32;
    let noise = (p[6] / 100.0) as f32;
    let flicker = (p[7] / 100.0) as f32;

    SRC.with(|src| {
        let mut src = src.borrow_mut();
        src.clear();
        src.reserve(w * h * 4);
        for c in px.iter() {
            src.extend_from_slice(c);
        }
        GLOW.with(|g| {
            let mut g = g.borrow_mut();
            if glow_amount > 0.0 {
                g.clear();
                g.resize(w * h * 4, 0.0);
                for (i, c) in src.chunks_exact(4).enumerate() {
                    if c[3] <= 0.0 {
                        continue;
                    }
                    let rgb = straight([c[0], c[1], c[2], c[3]]);
                    let lum = rgb[0].max(rgb[1]).max(rgb[2]);
                    let f = ((lum - 0.35) / 0.65).max(0.0);
                    g[i * 4] = rgb[0] * f;
                    g[i * 4 + 1] = rgb[1] * f;
                    g[i * 4 + 2] = rgb[2] * f;
                }
                box_blur(&mut g, w, h, (w.min(h) / 100).max(1));
            }
            let glow: &[f32] = if glow_amount > 0.0 { &g } else { &[] };
            let t = time as f32;
            let two_pi = std::f32::consts::PI * 2.0;
            let flick = 1.0 + flicker * 0.12 * ((t * 83.0).sin() * 0.5);
            for y in 0..h {
                for x in 0..w {
                    let u = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
                    let v = (y as f32 + 0.5) / h as f32 * 2.0 - 1.0;
                    let r2 = u * u + v * v;
                    let s = 1.0 + curvature * r2 * 0.35;
                    let sx = (u * s + 1.0) / 2.0 * w as f32 - 0.5;
                    let sy = (v * s + 1.0) / 2.0 * h as f32 - 0.5;
                    if sx < -0.5 || sy < -0.5 || sx > w as f32 - 0.5 || sy > h as f32 - 0.5 {
                        px[y * w + x] = [0.0; 4];
                        continue;
                    }
                    let d = aberration * r2 * 4.0;
                    let cg = sample(&src, w, h, sx, sy);
                    let a = cg[3];
                    let mut rgb = [
                        straight(sample(&src, w, h, sx + d, sy))[0],
                        straight(cg)[1],
                        straight(sample(&src, w, h, sx - d, sy))[2],
                    ];
                    // Scanlines: darken toward the middle of each line gap.
                    let m = 0.5 + 0.5 * (two_pi * lines * y as f32 / h as f32).cos();
                    let scan_mul = 1.0 - scan * m;
                    let vig = 1.0 - vignette * (r2 * 0.55).min(1.0);
                    let mul = scan_mul * vig * flick;
                    let n = (hash(x, y, t) - 0.5) * noise * 0.2;
                    for ch in 0..3 {
                        let mut val = rgb[ch] * mul + n;
                        if !glow.is_empty() {
                            val += glow[(y * w + x) * 4 + ch] * glow_amount * 0.8;
                        }
                        rgb[ch] = val.max(0.0);
                    }
                    px[y * w + x] = [rgb[0] * a, rgb[1] * a, rgb[2] * a, a];
                }
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn white(w: usize, h: usize) -> Vec<[f32; 4]> {
        vec![[1.0, 1.0, 1.0, 1.0]; w * h]
    }

    #[test]
    fn zero_parameters_keep_the_image() {
        let mut buf = white(8, 4);
        let before = buf.clone();
        process(&mut buf, 8, 4, &[0.0, 240.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0);
        assert_eq!(buf, before);
    }

    #[test]
    fn scanlines_darken_the_line_gap() {
        let mut buf = white(8, 4);
        // 2 lines over 4 rows: adjacent rows are half a line apart, in and out of phase.
        process(&mut buf, 8, 4, &[0.0, 2.0, 100.0, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0);
        assert!(buf[0][0] < buf[8][0], "row 0 {} row 1 {}", buf[0][0], buf[8][0]);
    }

    #[test]
    fn curvature_blackens_the_corners() {
        let mut buf = white(16, 16);
        process(&mut buf, 16, 16, &[100.0, 240.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0);
        assert_eq!(buf[0], [0.0; 4]);
        assert!(buf[8 * 16 + 8][0] > 0.5);
    }
}
