# Wiggle Distortion

An EffectCraft effect plug-in for organic wiggle displacement: rows drift sideways and up/down with smooth noise that changes over time.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Amount | 25 | How far pixels are displaced. |
| Speed | 50 | How fast the wiggle changes over time. |
| Wiggle Size | 40 | The size of the wobble features, in pixels of a row. |
| Seed | 0 | Changes the noise pattern. |
| Amount Mix | 100 | Blends the displaced result over the original. |

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/wiggle_distortion.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc Wiggle Distortion.iss
```

This writes `dist/WiggleDistortion-1.0.0-setup.exe`, which copies `wiggle_distortion.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Distort** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/wiggle_distortion.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
