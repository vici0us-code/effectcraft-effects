//! Particle Emitter: an EffectCraft effect plug-in (WebAssembly ABI 2, see
//! EffectCraft's `docs/plugins.md`).
//!
//! A particle system: seeded particles are
//! emitted from bright pixels (or a chosen point), fly out along a direction
//! with spread and gravity, fade in and out, and add their light over the
//! layer. Particles loop on their own lifetimes, so the effect is fully
//! deterministic from `time` alone.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/particle_emitter.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: count, lifetime, emitter_x, emitter_y, direction, spread,
/// velocity, gravity, size, emit_bright, threshold, color).
const MANIFEST: &str = r#"{
  "api": 2,
  "id": "org.effectcraft.community.particle-emitter",
  "name": "Particle Emitter",
  "category": "Particles",
  "version": "1.0.0",
  "author": "Particle Emitter contributors",
  "description": "Particles emitted from bright areas (or a point), flying out with spread and gravity and fading over their lifetime.",
  "params": [
    {"id": "count", "name": "Particles", "type": "slider", "default": 180, "min": 10, "max": 1000, "decimals": 0},
    {"id": "lifetime", "name": "Lifetime (s)", "type": "slider", "default": 1.6, "min": 0.2, "max": 6, "decimals": 2},
    {"id": "emitter_x", "name": "Emitter X", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "emitter_y", "name": "Emitter Y", "type": "slider", "default": 50, "min": 0, "max": 100, "decimals": 1},
    {"id": "direction", "name": "Direction", "type": "slider", "default": -90, "min": -180, "max": 180, "decimals": 1},
    {"id": "spread", "name": "Spread", "type": "slider", "default": 55, "min": 0, "max": 180, "decimals": 1},
    {"id": "velocity", "name": "Velocity", "type": "slider", "default": 110, "min": 0, "max": 500, "decimals": 1},
    {"id": "gravity", "name": "Gravity", "type": "slider", "default": 140, "min": -600, "max": 600, "decimals": 1},
    {"id": "size", "name": "Particle Size", "type": "slider", "default": 6, "min": 1, "max": 40, "decimals": 1},
    {"id": "emit_bright", "name": "Emit From Bright Pixels", "type": "checkbox", "default": true},
    {"id": "threshold", "name": "Bright Threshold", "type": "slider", "default": 55, "min": 0, "max": 100, "decimals": 1},
    {"id": "color", "name": "Particle Color", "type": "color", "default": [1.0, 0.85, 0.55, 1.0]}
  ]
}"#;

/// Number of flattened parameter values the manifest declares (10 sliders + 1 checkbox + one color).
const NPARAMS: usize = 15;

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

/// Deterministic hash of three integers into `[0, 1)`.
fn hash3(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(b.wrapping_mul(0x85EB_CA77))
        .wrapping_add(c.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// Emit and splat particles over `px` (`w × h`, premultiplied RGBA).
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64], time: f64, scale: f64) {
    let count = p[0].clamp(1.0, 2000.0) as usize;
    let lifetime = p[1].max(0.05) as f32;
    let emit_x = (p[2] / 100.0) as f32 * w as f32;
    let emit_y = (p[3] / 100.0) as f32 * h as f32;
    let direction = p[4].to_radians() as f32;
    let spread = p[5].to_radians() as f32;
    let velocity = p[6].max(0.0) as f32;
    let gravity = p[7] as f32;
    let size = (p[8].max(0.5) as f32) * scale.max(0.05) as f32;
    let emit_bright = p[9] > 0.5;
    let threshold = (p[10] / 100.0).clamp(0.0, 1.0) as f32;
    let tint = [p[11] as f32, p[12] as f32, p[13] as f32, p[14] as f32];
    if tint[3] <= 0.0 {
        return;
    }
    let t = time as f32;
    // Gaussian radius of a particle's soft disc, and the splat reach.
    let sigma = (size * 0.4).max(0.6);
    let reach = (sigma * 3.0).ceil() as isize;
    let inv_two_sigma2 = 0.5 / (sigma * sigma);

    // Sample the source before splatting so particles don't feed themselves.
    let src = px.to_vec();
    let src_lum_ok = |x: usize, y: usize| -> bool {
        let c = src[y * w + x];
        let lum = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
        lum > threshold && c[3] > 0.02
    };

    for i in 0..count {
        let fi = i as u32;
        // Each particle has its own phase offset and looping cycle.
        let phase = hash3(fi, 1, 0);
        let travel = t / lifetime + phase;
        let cycle = travel.floor() as i32;
        let mut age = (travel - travel.floor()) * lifetime;
        if age < 0.0 {
            age += lifetime;
        }
        let ci = cycle as u32;

        // Choose the emission point.
        let (ox, oy, mut base_col) = if emit_bright {
            let mut chosen: Option<(usize, usize)> = None;
            for k in 0..10u32 {
                let x = (hash3(fi, ci, 10 + k * 2) * w as f32) as usize;
                let y = (hash3(fi, ci, 11 + k * 2) * h as f32) as usize;
                let x = x.min(w - 1);
                let y = y.min(h - 1);
                if src_lum_ok(x, y) {
                    chosen = Some((x, y));
                    break;
                }
            }
            match chosen {
                Some((x, y)) => {
                    let c = src[y * w + x];
                    let m = c[0].max(c[1]).max(c[2]).max(1e-4);
                    (
                        x as f32 + 0.5,
                        y as f32 + 0.5,
                        [c[0] / m, c[1] / m, c[2] / m],
                    )
                }
                None => continue,
            }
        } else {
            // A clean point emitter.
            (emit_x, emit_y, [1.0, 1.0, 1.0])
        };
        // Keep the emission color from being too saturated/dull: blend slightly
        // toward the requested tint's hue.
        base_col = [
            (base_col[0] * 0.55 + tint[0] * 0.45).min(1.0),
            (base_col[1] * 0.55 + tint[1] * 0.45).min(1.0),
            (base_col[2] * 0.55 + tint[2] * 0.45).min(1.0),
        ];

        // Velocity: base direction ± spread, with a per-particle speed spread.
        let ang = direction + (hash3(fi, ci, 31) * 2.0 - 1.0) * spread * 0.5;
        let speed = velocity * (0.45 + 0.9 * hash3(fi, ci, 32));
        let vx = ang.cos() * speed;
        let vy = ang.sin() * speed;

        // Ballistic position: origin + v·age + ½·g·age² (y down = positive g).
        let x = ox + vx * age;
        let y = oy + vy * age + 0.5 * gravity * age * age;

        // Life envelope: quick fade-in, slow fade-out, smooth sin-like profile.
        let u = (age / lifetime).clamp(0.0, 1.0);
        let life = (u * std::f32::consts::PI).sin().powf(0.8);
        // Small size variation per particle, shrinking a little as it ages.
        let r_scale = (0.75 + 0.5 * hash3(fi, ci, 41)) * (1.0 - 0.25 * u);
        let s2 = inv_two_sigma2 / (r_scale * r_scale);
        let amp = life * tint[3];

        // Splat the additive soft disc.
        let cx = x.floor() as isize;
        let cy = y.floor() as isize;
        let r2 = reach * 2;
        for py in (cy - r2).max(0)..=(cy + r2).min(h as isize - 1) {
            let dy = py as f32 + 0.5 - y;
            for px_i in (cx - r2).max(0)..=(cx + r2).min(w as isize - 1) {
                let dx = px_i as f32 + 0.5 - x;
                let d2 = dx * dx + dy * dy;
                if d2 > (r2 as f32 + 0.5) * (r2 as f32 + 0.5) {
                    continue;
                }
                let g = amp * (-d2 * s2).exp();
                if g <= 0.0008 {
                    continue;
                }
                let c = &mut px[py as usize * w + px_i as usize];
                c[0] = (c[0] + base_col[0] * g).min(1.0);
                c[1] = (c[1] + base_col[1] * g).min(1.0);
                c[2] = (c[2] + base_col[2] * g).min(1.0);
                c[3] = (c[3] + g).min(1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // count, lifetime, emit_x, emit_y, direction (0 = right), spread,
    // velocity, gravity, size, emit_bright, threshold, r, g, b, a
    const BASE: [f64; 15] = [
        200.0, 2.0, 50.0, 50.0, 0.0, 0.0, 20.0, 0.0, 5.0, 1.0, 55.0, 1.0, 0.9, 0.7, 1.0,
    ];

    fn with_bright_dot(w: usize, h: usize, cx: usize, cy: usize) -> Vec<[f32; 4]> {
        let mut buf = vec![[0.02f32, 0.02, 0.03, 1.0]; w * h];
        for y in cy - 1..=cy + 1 {
            for x in cx - 1..=cx + 1 {
                buf[y * w + x] = [1.0, 1.0, 1.0, 1.0];
            }
        }
        buf
    }

    #[test]
    fn particles_fly_outward_from_the_bright_spot() {
        let (w, h) = (64, 64);
        let mut buf = with_bright_dot(w, h, 32, 32);
        let before = buf.clone();
        // Time 0.5s: some particles have aged far enough to sit right of the
        // dot; faded ones with age near lifetime have moved further.
        process(&mut buf, w, h, &BASE, 0.5, 1.0);
        let right: f32 = (36..50).map(|x| buf[32 * w + x][0]).fold(0.0, f32::max);
        let left: f32 = (5..25).map(|x| buf[32 * w + x][0]).fold(0.0, f32::max);
        assert!(
            right > before[32 * w + 40][0] + 0.1,
            "no particles downstream: {right}"
        );
        assert!(left < 0.1, "particles leaked upstream: {left}");
    }

    #[test]
    fn dark_frame_emits_nothing() {
        let (w, h) = (32, 32);
        let mut buf = vec![[0.02f32, 0.02, 0.03, 1.0]; w * h];
        let before = buf.clone();
        process(&mut buf, w, h, &BASE, 0.4, 1.0);
        assert_eq!(buf, before, "a dark frame should pass through untouched");
    }

    #[test]
    fn gravity_pulls_particles_down() {
        let (w, h) = (64, 64);
        let mut buf = with_bright_dot(w, h, 32, 14);
        // No velocity, strong downward gravity, point emitter.
        let mut params = BASE;
        params[4] = 0.0; // direction (irrelevant at zero velocity)
        params[6] = 0.0; // velocity
        params[7] = 400.0; // gravity
        params[9] = 0.0; // emit_bright off → use emitter point
        params[2] = 50.0;
        params[3] = 20.0; // emitter near the top
        process(&mut buf, w, h, &params, 0.35, 1.0);
        let below: f32 = (36..60).map(|y| buf[y * w + 32][0]).fold(0.0, f32::max);
        let above: f32 = (2..7).map(|y| buf[y * w + 32][0]).fold(0.0, f32::max);
        assert!(below > 0.15, "particles did not fall: {below}");
        assert!(above < 0.1, "particles went up against gravity: {above}");
    }

    #[test]
    fn time_animates_the_particles() {
        let (w, h) = (64, 64);
        let mut a = with_bright_dot(w, h, 32, 32);
        let mut b = with_bright_dot(w, h, 32, 32);
        process(&mut a, w, h, &BASE, 0.3, 1.0);
        process(&mut b, w, h, &BASE, 0.8, 1.0);
        let sum = |buf: &[[f32; 4]]| -> f32 { buf.iter().map(|c| c[0]).sum() };
        assert!(
            (sum(&a) - sum(&b)).abs() > 1.0,
            "particles should move over time"
        );
        // And the layer itself is still there underneath.
        assert!(a[32 * w + 32][3] >= 0.99);
    }
}
