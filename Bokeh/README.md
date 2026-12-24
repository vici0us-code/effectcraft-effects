# Bokeh

A camera-lens blur for EffectCraft with a selectable aperture shape: circular, hexagonal or octagonal. Bright pixels above the highlight threshold are lifted into soft bokeh discs and screened over the blurred layer. In the spirit of the AE plugin of the same name.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 1).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Radius | 6 | Size of the lens blur / bokeh discs, in pixels (1–32). |
| Aperture | Circle | 0 = circle, 1 = hexagon, 2 = octagon. |
| Highlight Threshold | 65 | Luminance above which pixels feed the bokeh discs (0–100). |
| Highlight Boost | 120 | Strength of the highlight discs (0–400). |

## How it works

Each frame averages every pixel over an aperture-shaped kernel (circle, hexagon or octagon) clamped to the frame edges. Alongside the base blur, samples brighter than the threshold contribute their excess color to a highlight accumulator; that excess is passed through an exponential shoulder and screened over the base, so isolated highlights bloom into round, faceted or octagonal discs and bright areas glow softly without clipping.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/bokeh.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Bokeh.iss"
```

This writes `dist/Bokeh-1.0.0-setup.exe`, which copies `bokeh.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Blur & Sharpen** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/bokeh.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
