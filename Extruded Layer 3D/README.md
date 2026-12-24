# Extruded Layer 3D

An EffectCraft effect plug-in that extrudes a layer into a 3D slab: the layer's silhouette is repeated along a direction with shaded side walls, so flat art, text or logos get depth.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 1).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Depth | 12 | How many pixels deep the extrusion is (1–48). |
| Direction | 45° | Which way the slab extends. |
| Side Shading | 60 | How dark the side walls get toward the back. |
| Amount Mix | 100 | Blends the extruded result over the original. |

Tips: put it after text or a masked layer so the extrusion follows the silhouette. The front face stays crisp; only the walls are resampled.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/extruded_layer_3d.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Extruded Layer 3D.iss"
```

This writes `dist/ExtrudedLayer3D-1.0.0-setup.exe`, which copies `extruded_layer_3d.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Perspective** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/extruded_layer_3d.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
