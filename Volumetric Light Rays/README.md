# Volumetric Light Rays

A volumetric light-rays effect for EffectCraft: bright pixels above a threshold are streaked outward, away from a chosen source point, and the tinted rays are screened over the layer.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 1).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Source X | 50 | Horizontal position of the light source (0–100%). |
| Source Y | 50 | Vertical position of the light source (0–100%). |
| Threshold | 55 | Luminance above which pixels emit rays (0–100%). |
| Ray Length | 60 | How far rays reach from the source (1–200%). |
| Intensity | 130 | Strength of the rays (0–400%). |
| Ray Color | Cool blue-white | Tint of the rays (RGBA). |

## How it works

1. Every pixel brighter than the threshold contributes its own color, scaled by how far above the threshold it is.
2. For each pixel, 25 samples are taken along the line from that pixel back toward the source point, up to `Ray Length` of the distance. Bright pixels along that line feed the pixel's ray.
3. The accumulated light is tinted and screened (1 − (1 − base)(1 − ray)) over the layer. Rays also carry alpha, so they show over transparent areas.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/volumetric_light_rays.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Volumetric Light Rays.iss"
```

This writes `dist/VolumetricLightRays-1.0.0-setup.exe`, which copies `volumetric_light_rays.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/volumetric_light_rays.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
