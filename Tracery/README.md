# Tracery

An animated stroke-and-beam effect for EffectCraft: draws glowing strokes along a layer's edges with flowing dashes and a soft halo. In the spirit of the AE plugin covering Stroke and Beam effects.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2, time-animated).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Stroke Width | 2 | Thickness of the stroke band around edges (1–10). |
| Color | Gold | Color of the stroke and its glow (RGBA). |
| Flow | 40 | Speed and direction of the flowing dashes (−100 to 100; negative reverses, 0 holds). |
| Glow | 60 | Soft halo around the stroke (0–100). |

## How it works

Each frame runs a Sobel edge pass over the layer's alpha and luminance, thickens the edges into a stroke band, breaks it into diagonal dashes that slide over time, and adds a distance-falloff glow. Because edges come from contrast inside the layer, it works on layers that have transparency or brightness variation: text, shape layers, PNGs with transparency, keyed footage, logos. A flat opaque solid has no edges to trace.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/tracery.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Tracery.iss"
```

This writes `dist/Tracery-1.0.0-setup.exe`, which copies `tracery.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/tracery.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
