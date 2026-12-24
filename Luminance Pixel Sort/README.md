# Luminance Pixel Sort

An EffectCraft effect plug-in (WebAssembly ABI 1) that sorts pixels along rows or columns, within a luminance threshold window.

Pixel runs whose luminance falls between **Threshold Low** and **Threshold High** are sorted by the chosen key; everything outside the window is left alone. The result can be reversed and blended back over the original.

## Parameters

| Parameter | Type | Default | What it does |
|---|---|---|---|
| Direction | Rows / Columns | Rows | The axis each run is sorted along. |
| Sort By | Luminance / Hue / Saturation / Red / Green / Blue | Luminance | The key a run is sorted by. |
| Threshold Low | 0–100 | 0 | Runs start where luminance enters this window. |
| Threshold High | 0–100 | 100 | Runs end where luminance leaves it. |
| Reverse | checkbox | off | Sorts each run descending instead of ascending. |
| Amount | 0–100 | 100 | Blends the sorted pixels over the original. |

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
```

The plug-in is `target/wasm32-unknown-unknown/release/luminance_pixel_sort.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Luminance Pixel Sort.iss"
```

This writes `dist/LuminancePixelSort-1.0.0-setup.exe`, which copies `luminance_pixel_sort.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/luminance_pixel_sort.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
