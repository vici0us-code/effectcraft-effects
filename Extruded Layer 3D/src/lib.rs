//! Extruded Layer 3D: an EffectCraft effect plug-in (WebAssembly ABI 1, see
//! EffectCraft's `docs/plugins.md`).
//!
//! Extrudes a layer into a 3D slab: the layer's silhouette is repeated along a
//! direction with darker side walls, so flat art, text or logos get depth.
//!
//! Build: `cargo build --release --target wasm32-unknown-unknown`, then install
//! `target/wasm32-unknown-unknown/release/extruded_layer_3d.wasm` with Effect ▸ Install
//! Effect Plug-in… or drop it in the `Plug-ins` folder next to the settings.

use std::cell::RefCell;

/// The manifest: id, name, Effects & Presets category, parameters (flattened in
/// this order: depth, angle, shade, mix).
const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.community.extruded-layer-3d",
  "name": "Extruded Layer 3D",
  "category": "Perspective",
  "version": "1.0.0",
  "author": "Extruded Layer 3D contributors",
  "description": "Extrudes a layer into a 3D slab with shaded side walls.",
  "params": [
    {"id": "depth", "name": "Depth", "type": "slider", "default": 12, "min": 1, "max": 48, "decimals": 0},
    {"id": "angle", "name": "Direction", "type": "angle", "default": 45},
    {"id": "shade", "name": "Side Shading", "type": "slider", "default": 60, "min": 0, "max": 100, "decimals": 1},
    {"id": "mix", "name": "Amount Mix", "type": "slider", "default": 100, "min": 0, "max": 100, "decimals": 1}
  ]
}"#;

/// Number of flattened parameter values the manifest declares.
const NPARAMS: usize = 4;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static SRC: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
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

/// Bilinear sample of premultiplied RGBA at `(x, y)`, clamped to the edges.
fn sample(src: &[f32], w: usize, h: usize, x: f32, y: f32) -> [f32; 4] {
    let x = x.clamp(0.0, (w - 1) as f32);
    let y = y.clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let mut out = [0.0f32; 4];
    for c in 0..4 {
        let top = src[(y0 * w + x0) * 4 + c] * (1.0 - fx) + src[(y0 * w + x1) * 4 + c] * fx;
        let bot = src[(y1 * w + x0) * 4 + c] * (1.0 - fx) + src[(y1 * w + x1) * 4 + c] * fx;
        out[c] = top * (1.0 - fy) + bot * fy;
    }
    out
}

/// Extrude `px` (`w × h`, premultiplied RGBA) with flattened parameters `p`.
fn process(px: &mut [[f32; 4]], w: usize, h: usize, p: &[f64]) {
    let depth = (p[0].round().max(0.0) as usize).min(48);
    let angle = (p[1] as f32).to_radians();
    let shade = (p[2] / 100.0) as f32;
    let mix = (p[3] / 100.0).clamp(0.0, 1.0) as f32;
    let (dx, dy) = (angle.cos(), angle.sin());

    SRC.with(|src| {
        let mut src = src.borrow_mut();
        src.clear();
        src.reserve(w * h * 4);
        for c in px.iter() {
            src.extend_from_slice(c);
        }
        for y in 0..h {
            for x in 0..w {
                // Back to front: the deepest copy first, the layer itself last.
                let mut acc = [0.0f32; 4];
                for k in (1..=depth).rev() {
                    let sx = x as f32 - dx * k as f32;
                    let sy = y as f32 - dy * k as f32;
                    if sx < 0.0 || sy < 0.0 || sx > (w - 1) as f32 || sy > (h - 1) as f32 {
                        continue;
                    }
                    let c = sample(&src, w, h, sx, sy);
                    if c[3] <= 0.001 {
                        continue;
                    }
                    // Side walls fall off toward the back.
                    let f = 1.0 - shade * (k as f32 / depth as f32);
                    let col = [c[0] * f, c[1] * f, c[2] * f, c[3]];
                    let inv = 1.0 - col[3];
                    acc = [
                        col[0] + acc[0] * inv,
                        col[1] + acc[1] * inv,
                        col[2] + acc[2] * inv,
                        col[3] + acc[3] * inv,
                    ];
                }
                // The front face stays crisp: copy the layer's own pixel.
                let i = (y * w + x) * 4;
                let c = [src[i], src[i + 1], src[i + 2], src[i + 3]];
                let inv = 1.0 - c[3];
                acc = [
                    c[0] + acc[0] * inv,
                    c[1] + acc[1] * inv,
                    c[2] + acc[2] * inv,
                    c[3] + acc[3] * inv,
                ];
                let orig = px[y * w + x];
                for k in 0..4 {
                    px[y * w + x][k] = orig[k] * (1.0 - mix) + acc[k] * mix;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(w: usize, h: usize) -> Vec<[f32; 4]> {
        let mut buf = vec![[0.0, 0.0, 0.0, 0.0]; w * h];
        buf[(h / 2) * w + w / 2] = [1.0, 1.0, 1.0, 1.0];
        buf
    }

    #[test]
    fn zero_mix_keeps_the_image() {
        let mut buf = dot(16, 8);
        let before = buf.clone();
        process(&mut buf, 16, 8, &[12.0, 45.0, 60.0, 0.0]);
        assert_eq!(buf, before);
    }

    #[test]
    fn extrusion_extends_the_silhouette() {
        let mut buf = dot(16, 8);
        process(&mut buf, 16, 8, &[4.0, 0.0, 60.0, 100.0]);
        // Angle 0 extrudes to the right of the source pixel.
        let right = buf[(8 / 2) * 16 + 16 / 2 + 2];
        assert!(right[3] > 0.0, "right pixel {right:?}");
    }

    #[test]
    fn side_walls_are_shaded() {
        let mut buf = dot(16, 8);
        process(&mut buf, 16, 8, &[4.0, 0.0, 100.0, 100.0]);
        let front = buf[(8 / 2) * 16 + 16 / 2][0];
        let side = buf[(8 / 2) * 16 + 16 / 2 + 2][0];
        assert!(side < front, "front {front} side {side}");
    }
}
