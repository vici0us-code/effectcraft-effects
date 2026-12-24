# Chromatic Displacement

A chromatic displacement effect for EffectCraft: the red and blue channels are displaced in opposite directions — radially away from a chosen center and along an adjustable angle — while green stays put. The result is colored fringing along high-contrast edges and a lens-like radial split.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 1).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Center X | 50 | Horizontal center of the radial split (0–100%). |
| Center Y | 50 | Vertical center of the radial split (0–100%). |
| Radial Split | 10 | Strength of the radial channel displacement (0–200). |
| Angle | 0 | Direction of the directional split, in degrees (−180 to 180). |
| Directional Split | 4 | Strength of the angled channel displacement (0–200). |
| Edge Falloff | 100 | How strongly the split scales with distance from the center (0–200%; 100 = linear, higher = fringe only near the edges). |

## How it works

For each output pixel the effect computes a displacement vector from the radial direction (origin at Center X/Y) plus the Angle direction, scaled by `(distance / half-diagonal) ^ (Edge Falloff / 100)`.

- **Red** is sampled from slightly *toward* the center / against the angle, so the red image is magnified.
- **Blue** is sampled from slightly *away*, so the blue image shrinks.
- **Green** is sampled at the original position.

Samples use bilinear filtering with clamped edges. Alpha covers every fringe (`max` of the three samples), so the split also shows over transparent backgrounds.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/chromatic_displacement.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Chromatic Displacement.iss"
```

This writes `dist/ChromaticDisplacement-1.0.0-setup.exe`, which copies `chromatic_displacement.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Distort** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/chromatic_displacement.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
