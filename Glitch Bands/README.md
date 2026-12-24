# Glitch Bands

An EffectCraft effect plug-in for digital glitch looks: horizontal bands of the image jump sideways and split their red/blue channels, changing over time.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Amount | 50 | How many bands glitch, and how far they jump. |
| Block Size | 16 | The height of one glitch band in pixels. |
| RGB Split | 30 | Red/blue channel separation inside a glitched band. |
| Speed | 50 | How fast the glitches change over time. |
| Seed | 0 | Changes the random pattern. |
| Amount Mix | 100 | Blends the glitched result over the original. |

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/glitch_bands.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc Glitch Bands.iss
```

This writes `dist/GlitchBands-1.0.0-setup.exe`, which copies `glitch_bands.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/glitch_bands.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
