# Surface Shader Pack 1

An EffectCraft effect plug-in with shaded material presets: the layer's luminance becomes a height field whose normals catch a light, giving chrome, gold, glass, matte plastic and brushed metal looks.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Preset | Chrome | Chrome, Gold, Glass, Matte Plastic or Brushed Metal. |
| Relief | 60 | How strongly luminance raises the surface. |
| Light Angle | 135° | Direction of the light. |
| Gloss | 50 | Specular highlight strength. |
| Tint | white | Multiplies the material colour. |
| Amount Mix | 100 | Blends the shader over the original. |

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/surface_shader_pack_1.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Surface Shader Pack 1.iss"
```

This writes `dist/SurfaceShaderPack1-1.0.0-setup.exe`, which copies `surface_shader_pack_1.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/surface_shader_pack_1.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
