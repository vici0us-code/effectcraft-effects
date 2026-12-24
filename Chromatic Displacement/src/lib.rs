//! Chromatic Displacement: an EffectCraft effect plug-in (WebAssembly ABI 1, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Chromatic displacement: the red and blue
//! channels are displaced in opposite directions, both radially away from a
//! chosen center and along an adjustable angle, while green stays put. The
//! result is colored fringing along high-contrast edges and a prism-like
//! radial split.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/chromatic_displacement.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: center_x, center_y, radial, angle, directional, falloff).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.chromatic-displacement",
  "name": "Chromatic Displacement",
  "category": "Distort",
  "version": "1.0.0",
  "author": "Chromatic Displacement contributors",
  "description": "Chromatic displacement: red and blue channels split radially and directionally for prism fringes along edges.",
  "params": [
    {"id": "center_x", "name": "Center X", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "center_y", "name": "Center Y", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "radial", "name": "Radial Split", "type": "slider", "default": 10, "min": 0, "max": 200, "decimals": 1},
    {"id": "angle", "name": "Angle", "type": "slider", "default": 0, "min": -180, "max": 180, "decimals": 1},
    {"id": "directional", "name": "Directional Split", "type": "slider", "default": 4, "min": 0, "max": 200, "decimals": 1},
    {"id": "falloff", "name": "Edge Falloff", "type": "slider", "default": 100, "min": 0, "max": 200, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares (all sliders).
const NPARAMS: usize = 6;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static SRC: RefCell<Vec<[f32; 4]>> = const { RefCell::new(Vec::new()) };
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

/// Bilinear sample of `src` at pixel-space position `(x, y)`, clamped to edges.
fn sample(src: &[[f32; 4]], w: usize, h: usize, x: f32, y: f32) -> [f32; 4] {
    let fx = x - 0.5;
    let fy = y - 0.5;
    let x0 = fx.floor() as isize;
    let y0 = fy.floor() as isize;
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let cx = |v: isize| v.clamp(0, w as isize - 1) as usize;
    let cy = |v: isize| v.clamp(0, h as isize - 1) as usize;
    let (xa, xb) = (cx(x0), cx(x0 + 1));
    let (ya, yb) = (cy(y0), cy(y0 + 1));
    let p00 = src[ya * w + xa];
    let p10 = src[ya * w + xb];
    let p01 = src[yb * w + xa];
    let p11 = src[yb * w + xb];
    let mut out = [0.0f32; 4];
    for c in 0..4 {
        let top = p00[c] + (p10[c] - p00[c]) * tx;
        let bot = p01[c] + (p11[c] - p01[c]) * tx;
        out[c] = top + (bot - top) * ty;
    }
    out
}

/// Split the channels of `px` (`w × h`, premultiplied RGBA) with flattened `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64]) {
    let cx = (p[0] / 100.0) as f32 * w as f32;
    let cy = (p[1] / 100.0) as f32 * h as f32;
    let radial = p[2].max(0.0) as f32;
    let angle = p[3].to_radians() as f32;
    let directional = p[4].max(0.0) as f32;
    let falloff = (p[5] / 100.0).max(0.0) as f32;
    if radial <= 0.0 && directional <= 0.0 {
        return;
    }
    let (dx, dy) = (angle.cos(), angle.sin());
    // Frames over zero-size quadrants: half-diagonal as the reference radius.
    let ref_r = ((w as f32).hypot(h as f32)) * 0.5;

    SRC.with(|s| {
        let mut src = s.borrow_mut();
        src.clear();
        src.extend_from_slice(px);

        for y in 0..h {
            let py = y as f32 + 0.5;
            for x in 0..w {
                let px_c = x as f32 + 0.5;
                let rx = px_c - cx;
                let ry = py - cy;
                let dist = (rx * rx + ry * ry).sqrt();
                // Fringe grows toward the frame edge when falloff > 1, and
                // pulls toward the center when falloff < 1.
                let k = (dist / ref_r).powf(falloff.max(0.01));
                let unit_x = if dist > 1e-4 { rx / dist } else { 0.0 };
                let unit_y = if dist > 1e-4 { ry / dist } else { 0.0 };
                // Red samples from slightly toward the center / -angle, blue
                // from slightly outward / +angle.
                let ox = (unit_x * radial + dx * directional) * k;
                let oy = (unit_y * radial + dy * directional) * k;
                let r = sample(&src, w, h, px_c - ox, py - oy);
                let g = sample(&src, w, h, px_c, py);
                let b = sample(&src, w, h, px_c + ox, py + oy);
                // Cover the fringes with alpha so they show over transparency.
                let a = r[3].max(g[3]).max(b[3]).min(1.0);
                px[y * w + x] = [r[0], g[1], b[2], a];
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // Center at 50/50, radial 18, angle 0, directional 8, falloff 100.
    const DEFAULTS: [f64; 6] = [50.0, 50.0, 18.0, 0.0, 8.0, 100.0];
    // No split: identity.
    const NONE: [f64; 6] = [50.0, 50.0, 0.0, 0.0, 0.0, 100.0];

    fn gradient(w: usize, h: usize) -> Vec<[f32; 4]> {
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
    fn zero_split_is_identity() {
        let (w, h) = (32, 32);
        let mut buf = gradient(w, h);
        let before = buf.clone();
        process(&mut buf, w, h, &NONE);
        assert_eq!(buf, before);
    }

    #[test]
    fn red_and_blue_split_in_opposite_directions() {
        // Vertical edge: left half white, right half dark. Red is pulled
        // inward (magnified, like a real lens) and blue pushed outward, so
        // just right of the edge red sees the bright side, blue the dark side.
        let (w, h) = (64, 64);
        let mut buf = vec![[0.0f32, 0.0, 0.0, 1.0]; w * h];
        for y in 0..h {
            for x in 0..w {
                buf[y * w + x] = if x < 32 {
                    [1.0, 1.0, 1.0, 1.0]
                } else {
                    [0.05, 0.05, 0.05, 1.0]
                };
            }
        }
        let before = buf.clone();
        process(&mut buf, w, h, &[50.0, 50.0, 0.0, 0.0, 10.0, 100.0]);
        // Row away from vertical center so the radial term is small and the
        // directional split dominates.
        let y = 14;
        let right = buf[y * w + 33]; // just right of the edge
        let orig = before[y * w + 33];
        assert!(
            right[0] > orig[0] + 0.1,
            "red was not pulled across the edge: {orig:?} -> {right:?}"
        );
        assert!(
            right[2] < orig[2] + 0.05,
            "blue should see the dark side: {orig:?} -> {right:?}"
        );
        // Green stays at the original position.
        let g_on = buf[y * w + 31][1];
        let g_off = buf[y * w + 50][1];
        assert!((g_on - 1.0).abs() < 1e-4 && g_off < 0.1);
    }

    #[test]
    fn radial_split_fringes_edges_from_the_center() {
        // Small bright square at the center of a dark field: the red image is
        // magnified and blue shrunk, so a red halo appears outside both edges
        // while blue drops out just inside the edges.
        let (w, h) = (64, 64);
        let mut buf = vec![[0.0f32, 0.0, 0.0, 1.0]; w * h];
        for y in 28..36 {
            for x in 28..36 {
                buf[y * w + x] = [1.0, 1.0, 1.0, 1.0];
            }
        }
        let before = buf.clone();
        process(&mut buf, w, h, &[50.0, 50.0, 40.0, 0.0, 0.0, 100.0]);
        let left_out = 32 * w + 23; // outside the left edge
        let right_out = 32 * w + 41; // outside the right edge
        let inside_edge = 32 * w + 35; // just inside the right edge
        assert!(
            buf[left_out][0] > buf[left_out][2] + 0.05,
            "left halo should lean red: {:?}",
            buf[left_out]
        );
        assert!(
            buf[right_out][0] > buf[right_out][2] + 0.05,
            "right halo should lean red: {:?}",
            buf[right_out]
        );
        assert!(
            buf[inside_edge][2] < buf[inside_edge][1] - 0.05,
            "blue should drop out inside the edge: {:?}",
            buf[inside_edge]
        );
        let _ = before;
    }

    #[test]
    fn transparent_areas_stay_transparent() {
        let (w, h) = (32, 32);
        let mut buf = vec![[0.0f32; 4]; w * h];
        for y in 12..20 {
            for x in 12..20 {
                buf[y * w + x] = [1.0, 1.0, 1.0, 1.0];
            }
        }
        process(&mut buf, w, h, &DEFAULTS);
        assert_eq!(buf[0], [0.0, 0.0, 0.0, 0.0], "corner should stay clear");
        assert!(buf[16 * w + 10][3] > 0.05, "alpha should follow the fringe");
    }
}
