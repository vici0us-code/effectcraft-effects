# Energy Beam

An EffectCraft effect plug-in that turns the bright areas of a layer into glowing energy beams: a hot core, a coloured bloom and a flicker. Works on anything bright: strokes, beams, text, footage highlights.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Color | light blue | The colour of the bloom. |
| Threshold | 30 | Brightness above which a pixel starts to glow. |
| Intensity | 60 | Glow strength. |
| Glow Radius | 12 | Bloom spread in pixels. |
| Flicker | 20 | Energy flicker over time. |
| Amount Mix | 100 | Blends the result over the original. |

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/energy_beam.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc Energy Beam.iss
```

This writes `dist/EnergyBeam-1.0.0-setup.exe`, which copies `energy_beam.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Generate** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/energy_beam.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
