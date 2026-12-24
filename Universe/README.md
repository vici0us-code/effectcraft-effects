# Universe

A hologram-projection effect for EffectCraft in the spirit of Universe's Holomatrix: the layer becomes a tinted, emissive projection striped with drifting scanlines, lit along its edges, torn by occasional horizontal interference bands and flickered over time.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2, time-animated).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Hologram Color | Cyan | Tint of the projection (RGBA; alpha scales overall opacity). |
| Scanlines | 55 | Strength of the horizontal scanline stripes (0–100). |
| Scan Speed | 0.6 | Drift of the scanlines, lines per second (−5 to 5; negative rolls the other way). |
| Flicker | 30 | Strength of the time-varying brightness flicker (0–100). |
| Interference | 30 | Chance and strength of horizontal tear bands (0–100). |
| Edge Glow | 70 | Boost along luminance edges, outlining the hologram (0–200). |
| Brightness | 110 | Overall projection brightness (0–300). |

## How it works

- **Projection:** each pixel's luminance is multiplied by the hologram color, with a faint moving horizontal sweep and a per-pixel red/blue shimmer for an iridescent look.
- **Scanlines:** a sine profile along the vertical axis (scaled to resolution so previews match full renders) drifts at Scan Speed and leaves soft dark gaps between bright lines.
- **Edge glow:** the luminance gradient magnitude adds light along the shapes' outlines.
- **Interference:** hash-driven horizontal bands flash and shift sideways for a frame, leaving transparent gaps where the shift pulls from outside the frame.
- **Flicker:** multi-frequency sine wobble over time flickers both brightness and alpha.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/universe.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Universe.iss"
```

This writes `dist/Universe-1.0.0-setup.exe`, which copies `universe.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/universe.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
