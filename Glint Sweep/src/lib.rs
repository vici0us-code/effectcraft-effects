//! Glint Sweep: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! A moving sweep of light: a soft band of
//! light with a bright core and a faint trailing echo slides diagonally across
//! the layer over time, adding a warm glint wherever the layer has pixels.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/glint_sweep.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: angle, width, intensity, speed, phase, color).
const MANIFEST: &str = r#"{
  "api": 2,
  "id": "org.effectcraft.community.glint-sweep",
  "name": "Glint Sweep",
  "category": "Stylize",
  "version": "1.0.0",
  "author": "Glint Sweep contributors",
  "description": "A moving sweep of light with a soft glow and a bright core that glints across the layer.",
  "params": [
    {"id": "angle", "name": "Angle", "type": "slider", "default": 30, "min": -90, "max": 90, "decimals": 1},
    {"id": "width", "name": "Width", "type": "slider", "default": 70, "min": 2, "max": 400, "decimals": 1},
    {"id": "intensity", "name": "Intensity", "type": "slider", "default": 160, "min": 0, "max": 400, "decimals": 1},
    {"id": "speed", "name": "Speed", "type": "slider", "default": 0.5, "min": 0, "max": 5, "decimals": 2},
    {"id": "phase", "name": "Phase", "type": "slider", "default": 35, "min": 0, "max": 100, "decimals": 1},
    {"id": "color", "name": "Color", "type": "color", "default": [1.0, 0.96, 0.86, 1.0]}
  ]
}"#;

/// Number of flattened parameter values the manifest declares (5 sliders + one color).
const NPARAMS: usize = 9;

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

/// A soft band of light sweeping across `px` (`w × h`, premultiplied RGBA).
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64, scale: f64) {
    let angle = p[0].to_radians() as f32;
    let width = (p[1].max(2.0) * scale.max(0.05)) as f32;
    let intensity = (p[2] / 100.0).max(0.0) as f32;
    let speed = p[3] as f32;
    let phase = (p[4] / 100.0) as f32;
    let color = [p[5] as f32, p[6] as f32, p[7] as f32, p[8] as f32];
    if intensity <= 0.0 || color[3] <= 0.0 {
        return;
    }

    // Normal pointing across the band; the band is the line s = center.
    let (nx, ny) = (angle.cos(), angle.sin());
    let proj = |x: f32, y: f32| x * nx + y * ny;

    // Projection range of the frame's corners, so the sweep enters and leaves
    // the frame completely.
    let (mut min_s, mut max_s) = (f32::INFINITY, f32::NEG_INFINITY);
    for &(cx, cy) in &[
        (0.0, 0.0),
        (w as f32, 0.0),
        (0.0, h as f32),
        (w as f32, h as f32),
    ] {
        let s = proj(cx, cy);
        min_s = min_s.min(s);
        max_s = max_s.max(s);
    }

    // Travel position 0..1, wrapping each cycle. With speed 0 the band holds.
    let cycle = time as f32 * speed + phase;
    let pos = cycle - cycle.floor();
    let travel = (max_s - min_s) + 2.0 * width;
    let center = min_s - width + travel * pos;

    // Half-widths of the three parts of the beam, in projection units.
    let half = width.max(0.5);
    let core_w = (half * 0.3).max(0.5);
    let echo_w = (half * 0.55).max(0.5);
    let echo_off = half * 1.6;

    for y in 0..h {
        let py = y as f32 + 0.5;
        for x in 0..w {
            let c = &mut px[y * w + x];
            let a = c[3];
            if a <= 0.0 {
                continue;
            }
            let d = proj(x as f32 + 0.5, py) - center;
            let soft = (-(d / half) * (d / half)).exp();
            let core = (-(d / core_w) * (d / core_w)).exp();
            // Faint echo trailing behind the main beam.
            let e = (d + echo_off) / echo_w;
            let echo = 0.22 * (-e * e).exp();
            let g = (0.62 * soft + 0.38 * core + echo) * intensity * color[3];
            if g <= 0.0005 {
                continue;
            }
            // Add light where the layer is present, staying premultiplied.
            let k = g * a;
            c[0] = (c[0] + color[0] * k).min(1.0);
            c[1] = (c[1] + color[1] * k).min(1.0);
            c[2] = (c[2] + color[2] * k).min(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mid(w: usize, h: usize) -> Vec<[f32; 4]> {
        vec![[0.35, 0.35, 0.45, 1.0]; w * h]
    }

    // Defaults: angle 0, width 10, intensity 200, speed 0, phase 50.
    const STATIC_MID: [f64; 9] = [0.0, 10.0, 200.0, 0.0, 50.0, 1.0, 1.0, 1.0, 1.0];

    #[test]
    fn band_brightens_along_its_line() {
        let (w, h) = (64, 64);
        let mut buf = mid(w, h);
        let before = buf[10 * w + 32][0];
        process(&mut buf, w, h, &STATIC_MID, 0.0, 1.0);
        let center = buf[10 * w + 32][0];
        let outside = buf[10 * w + 2][0];
        assert!(center > before + 0.1, "band missing: {before} -> {center}");
        // The trailing echo is faint, so well outside the band stays near the base.
        assert!(outside <= before + 0.01, "band leaked outside: {outside}");
        assert!(
            center > outside + 0.1,
            "band has no core: {center} vs {outside}"
        );
    }

    #[test]
    fn sweep_moves_with_time() {
        let (w, h) = (64, 64);
        // angle 0, width 10, intensity 200, speed 1, phase 0.
        let params = [0.0, 10.0, 200.0, 1.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let mut early = mid(w, h);
        let mut late = mid(w, h);
        process(&mut early, w, h, &params, 0.25, 1.0);
        process(&mut late, w, h, &params, 0.75, 1.0);
        let probe = 10 * w + 11;
        assert!(
            early[probe][0] > late[probe][0] + 0.1,
            "band did not move: early {} late {}",
            early[probe][0],
            late[probe][0]
        );
    }

    #[test]
    fn transparent_pixels_stay_clear() {
        let (w, h) = (32, 32);
        let mut buf = vec![[0.0, 0.0, 0.0, 0.0]; w * h];
        process(&mut buf, w, h, &STATIC_MID, 0.0, 1.0);
        assert!(
            buf.iter().all(|c| c[3] == 0.0 && c[0] == 0.0),
            "transparent pixels were painted"
        );
    }

    #[test]
    fn angle_rotates_the_band() {
        let (w, h) = (64, 64);
        // angle 90: horizontal band, varying with y.
        let params = [90.0, 10.0, 200.0, 0.0, 50.0, 1.0, 1.0, 1.0, 1.0];
        let mut buf = mid(w, h);
        process(&mut buf, w, h, &params, 0.0, 1.0);
        let at_line = buf[32 * w + 5][0];
        let off_line = buf[2 * w + 32][0];
        assert!(
            at_line > off_line + 0.1,
            "rotated band missing: {at_line} vs {off_line}"
        );
    }
}
