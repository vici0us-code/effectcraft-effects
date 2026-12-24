# Lens Flare Generator

An EffectCraft effect plug-in that adds a lens flare: a hot core, a tinted halo ring, horizontal and vertical streaks and a mirrored ghost, placed at a point and scaled by the brightness of the source under it.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 1).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Position | centre | Where the flare sits (fraction of the layer). |
| Intensity | 60 | Flare brightness. |
| Size | 40 | Radius of the halo and length of the streaks. |
| Streaks | 40 | Streak strength. |
| Color | light blue | Colour of the halo and streaks (the core stays white-hot). |
| Amount Mix | 100 | Blends the flare over the original. |

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/lens_flare_generator.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Lens Flare Generator.iss"
```

This writes `dist/LensFlareGenerator-1.0.0-setup.exe`, which copies `lens_flare_generator.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Generate** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/lens_flare_generator.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
