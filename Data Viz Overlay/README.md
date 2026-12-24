# Data Viz Overlay

An animated data-visualization overlay for EffectCraft: a seeded chart (bars, line or dots) whose values drift over time and grow in from zero, with a glow, in the color of your choice.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2, time-animated).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Bars | 12 | Number of values in the chart (3–48). |
| Style | Bars | 0 = Bars, 1 = Line, 2 = Dots. |
| Color | Cyan | Chart and glow color (RGBA). |
| Glow | 50 | Soft glow around each value (0–100). |

Behavior: the chart occupies the lower half of the layer, sits on a faint grid, grows in over the first 1.2 seconds and then drifts continuously (it is time-animated, so RAM preview and render show motion). Values are a seeded smooth random walk, so a given bar index always behaves the same across frames.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/data_viz_overlay.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Data Viz Overlay.iss"
```

This writes `dist/DataVizOverlay-1.0.0-setup.exe`, which copies `data_viz_overlay.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Data Visualization** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/data_viz_overlay.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
