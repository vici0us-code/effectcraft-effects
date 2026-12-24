# Deep Glow

The classic color-preserving glow for EffectCraft: pixels above the threshold bloom in their own colors with a wide gaussian halo, screened back over the layer. No tint, no exponential shoulder — that is what the sibling **Deep Glow 2** adds. In the spirit of the AE plugin of the same name.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 1).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Threshold | 70 | Luminance above which pixels glow (0–100). Lower it for saturated colors, which have less luminance than white. |
| Radius | 60 | How far the halo spreads, in pixels (1–200). |
| Intensity | 100 | Strength of the glow (0–300). |

## How it works

Each frame keeps the bright pixels with their own RGB, blurs every channel with three wide box passes (an O(n) Gaussian approximation), amplifies the bloom, and screens it over the layer with premultiplied alpha.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/deep_glow.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Deep Glow.iss"
```

This writes `dist/DeepGlow-1.0.0-setup.exe`, which copies `deep-glow.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/deep_glow.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
