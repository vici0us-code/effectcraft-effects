//! Tracery: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Draws animated glowing strokes along a layer's edges: a Sobel edge pass on
//! alpha and luminance, thickened into a stroke, dashed with a flow that moves
//! over time, plus a soft glow around the line. In the spirit of the AE plugin
//! covering Stroke and Beam effects.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/tracery.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: width, color, flow, glow).
const MANIFEST: &str = r#"{
  "api": 2,
  "id": "org.effectcraft.community.tracery",
  "name": "Tracery",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "Tracery contributors",
  "description": "Animated glowing strokes along the layer's edges, with flowing dashes and a soft glow.",
  "params": [
    {"id": "width", "name": "Stroke Width", "type": "slider", "default": 2, "min": 1, "max": 10, "decimals": 0},
    {"id": "color", "name": "Color", "type": "color", "default": [1.0, 0.85, 0.2, 1.0]},
    {"id": "flow", "name": "Flow", "type": "slider", "default": 40, "min": -100, "max": 100, "decimals": 1},
    {"id": "glow", "name": "Glow", "type": "slider", "default": 60, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares.
const NPARAMS: usize = 4;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static EDGE: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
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

/// "Detail" of a pixel: alpha weighted over luminance, so both a cut-out shape
/// and a bright object on a dark background produce edges.
fn detail(c: &[f32; 4]) -> f32 {
    let lum = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
    c[3] * 0.7 + lum * 0.3
}

/// Sobel edge magnitude into `edge` (`w × h`).
fn edge_pass(src: &[[f32; 4]], edge: &mut [f32], w: usize, h: usize) {
    for y in 0..h {
        for x in 0..w {
            if x == 0 || y == 0 || x + 1 >= w || y + 1 >= h {
                edge[y * w + x] = 0.0;
                continue;
            }
            let d = |dx: isize, dy: isize| {
                detail(&src[((y as isize + dy) as usize) * w + ((x as isize + dx) as usize)])
            };
            let gx = -d(-1, -1) - 2.0 * d(-1, 0) - d(-1, 1) + d(1, -1) + 2.0 * d(1, 0) + d(1, 1);
            let gy = -d(-1, -1) - 2.0 * d(0, -1) - d(1, -1) + d(-1, 1) + 2.0 * d(0, 1) + d(1, 1);
            edge[y * w + x] = (gx * gx + gy * gy).sqrt();
        }
    }
}

/// Stroke and glow into `px` (`w × h`, premultiplied RGBA).
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64, _scale: f64) {
    let width = (p[0].round().max(1.0) as usize).min(10);
    let color = [p[1] as f32, p[2] as f32, p[3] as f32, p[4] as f32];
    let flow = (p[5] / 100.0) as f32;
    let glow = (p[6] / 100.0).clamp(0.0, 1.0) as f32;
    let t = time as f32;

    EDGE.with(|cell| {
        let mut edge = cell.borrow_mut();
        edge.clear();
        edge.resize(w * h, 0.0);
        edge_pass(px, &mut edge, w, h);

        // The stroke is a band of ±width/2 around the edge, so thin letterforms
        // keep their interior instead of being flooded.
        let radius = ((width as isize) + 1) / 2;
        let glow_r = ((width as f32 + glow * 14.0).ceil() as isize).max(radius);
        let mut out: Vec<[f32; 4]> = px.to_vec();

        for y in 0..h {
            for x in 0..w {
                // Stroke: strongest edge within the width radius.
                let mut best = 0.0f32;
                for dy in -radius..=radius {
                    let sy = y as isize + dy;
                    if sy < 0 || sy >= h as isize {
                        continue;
                    }
                    for dx in -radius..=radius {
                        let sx = x as isize + dx;
                        if sx < 0 || sx >= w as isize {
                            continue;
                        }
                        let e = edge[sy as usize * w + sx as usize];
                        if e > best {
                            best = e;
                        }
                    }
                }
                let stroke = if best > 0.25 { 1.0 } else { 0.0 };

                // Flowing dashes along the stroke (diagonal phase reads as travel).
                let phase = (x as f32 + y as f32) * 0.18 - t * flow * 14.0;
                let dash = if (phase.sin() * 0.5 + 0.5) > 0.35 {
                    1.0
                } else {
                    0.0
                };

                // Glow: strongest nearby edge, decayed by distance, so it fades
                // out smoothly instead of flooding the shape's interior.
                let mut g = 0.0f32;
                if glow > 0.01 && stroke < 0.5 {
                    let gr = glow_r;
                    for dy in -gr..=gr {
                        let sy = y as isize + dy;
                        if sy < 0 || sy >= h as isize {
                            continue;
                        }
                        for dx in -gr..=gr {
                            let sx = x as isize + dx;
                            if sx < 0 || sx >= w as isize {
                                continue;
                            }
                            let dist = ((dx * dx + dy * dy) as f32).sqrt();
                            if dist > gr as f32 {
                                continue;
                            }
                            let e = edge[sy as usize * w + sx as usize];
                            if e > 0.25 {
                                let fall = 1.0 - dist / gr as f32;
                                g = g.max(e * fall * fall);
                            }
                        }
                    }
                    g *= glow;
                }

                let a_line = (stroke * dash * color[3]).clamp(0.0, 1.0);
                let a_glow = (g * color[3] * 0.6).clamp(0.0, 1.0);
                if a_line < 0.004 && a_glow < 0.004 {
                    continue;
                }
                // Stroke sits over glow sits over the original.
                let (a, br) = if a_line >= a_glow {
                    (a_line, 1.0)
                } else {
                    (a_glow, 0.55)
                };
                let col = [color[0] * br, color[1] * br, color[2] * br, a];
                let dst = &mut out[y * w + x];
                let inv = 1.0 - col[3];
                dst[0] = col[0] * col[3] + dst[0] * inv;
                dst[1] = col[1] * col[3] + dst[1] * inv;
                dst[2] = col[2] * col[3] + dst[2] * inv;
                dst[3] = col[3] + dst[3] * inv;
            }
        }
        px.copy_from_slice(&out);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(w: usize, h: usize) -> Vec<[f32; 4]> {
        let mut buf = vec![[0.0, 0.0, 0.0, 0.0]; w * h];
        for y in h / 4..h * 3 / 4 {
            for x in w / 4..w * 3 / 4 {
                buf[y * w + x] = [1.0, 1.0, 1.0, 1.0];
            }
        }
        buf
    }

    fn lit(buf: &[[f32; 4]]) -> usize {
        buf.iter().filter(|c| c[0] > 0.3 && c[3] > 0.3).count()
    }

    #[test]
    fn draws_a_stroke_around_the_shape() {
        let mut buf = shape(48, 32);
        let before = lit(&buf);
        process(
            &mut buf,
            48,
            32,
            &[3.0, 1.0, 0.85, 0.2, 1.0, 40.0, 60.0],
            1.0,
            1.0,
        );
        assert!(
            lit(&buf) > before,
            "stroke should light up pixels: {before} -> {}",
            lit(&buf)
        );
    }

    #[test]
    fn dashes_move_over_time() {
        let params = [3.0, 1.0, 0.85, 0.2, 1.0, 40.0, 60.0];
        let mut a = shape(48, 32);
        let mut b = shape(48, 32);
        process(&mut a, 48, 32, &params, 0.5, 1.0);
        process(&mut b, 48, 32, &params, 1.5, 1.0);
        assert!(a != b, "the flowing dashes must change over time");
    }

    #[test]
    fn a_wider_stroke_covers_more_pixels() {
        let mut thin = shape(48, 32);
        let mut thick = shape(48, 32);
        process(
            &mut thin,
            48,
            32,
            &[1.0, 1.0, 0.85, 0.2, 1.0, 0.0, 0.0],
            1.0,
            1.0,
        );
        process(
            &mut thick,
            48,
            32,
            &[8.0, 1.0, 0.85, 0.2, 1.0, 0.0, 0.0],
            1.0,
            1.0,
        );
        assert!(
            lit(&thick) > lit(&thin),
            "thin {} thick {}",
            lit(&thin),
            lit(&thick)
        );
    }
}
