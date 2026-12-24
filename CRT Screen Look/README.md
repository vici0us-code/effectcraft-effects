# CRT Screen Look

An EffectCraft effect plug-in that gives footage an old CRT monitor look: barrel screen curvature with chromatic aberration, scanlines, glow, vignette, noise and flicker.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Curvature | 30 | How strongly the screen bulges (0 = flat). |
| Scanline Count | 240 | Scanlines across the frame height. |
| Scanline Strength | 50 | How dark the gaps between scanlines are. |
| Chromatic Aberration | 25 | Red/blue channel split toward the edges. |
| Glow | 30 | Bloom around bright areas. |
| Vignette | 40 | Corner darkening. |
| Noise | 10 | Per-pixel grain, animated over time. |
| Flicker | 10 | Brightness flicker over time. |

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/crt_screen_look.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "CRT Screen Look.iss"
```

This writes `dist/CRTScreenLook-1.0.0-setup.exe`, which copies `crt_screen_look.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/crt_screen_look.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
