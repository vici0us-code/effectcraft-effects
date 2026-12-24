# Wide Halo Glow 2

An EffectCraft effect plug-in that blooms bright areas with a deep, smooth exponential falloff: the halo saturates softly and reaches far without hard rings.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 1).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Threshold | 60 | Luminance above which pixels glow (0–100). |
| Radius | 40 | How far the halo spreads, in pixels (1–200). |
| Intensity | 150 | Strength of the glow (0–400). |
| Tint | Warm white | Color of the halo (RGBA). |

## How it works

Each frame keeps the pixels brighter than the threshold, blurs them with three wide box-blur passes (an O(n) approximation of a large Gaussian), then passes the result through an exponential shoulder (`1 - e^-x`) so the core saturates smoothly and the tail stays faint and long — that is the "deep" part. The tinted glow is composited over the layer with premultiplied alpha, so halos spill correctly over transparency.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/wide_halo_glow_2.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Wide Halo Glow 2.iss"
```

This writes `dist/WideHaloGlow2-1.0.0-setup.exe`, which copies `wide_halo_glow_2.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/wide_halo_glow_2.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
