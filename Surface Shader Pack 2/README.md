# Surface Shader Pack 2

An EffectCraft effect plug-in with procedural surface shaders: a generated height field is lit like a material and blended over the layer. Presets: Holographic, Hammered, Ripple, Brushed, Carbon Fiber.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Preset | Holographic | Which surface pattern is generated. |
| Scale | 24 | The size of the pattern features. |
| Intensity | 70 | Shading strength and blend amount. |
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

The plug-in is `target/wasm32-unknown-unknown/release/surface_shader_pack_2.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Surface Shader Pack 2.iss"
```

This writes `dist/SurfaceShaderPack2-1.0.0-setup.exe`, which copies `surface_shader_pack_2.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/surface_shader_pack_2.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
