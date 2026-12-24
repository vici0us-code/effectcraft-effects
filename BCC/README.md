# BCC

A moving sweep of light for EffectCraft, in the spirit of Boris Continuum Complete's Light Sweep: a soft band of light with a bright core and a faint trailing echo slides across the layer over time, adding a warm glint wherever the layer has pixels.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2, time-animated).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Angle | 30 | Direction of the sweep, in degrees (−90 to 90). |
| Width | 70 | Width of the light band, in pixels (2–400). |
| Intensity | 160 | Strength of the glint (0–400). |
| Speed | 0.5 | Sweeps per second (0 holds the band in place; 0–5). |
| Phase | 35 | Where the band starts in its travel (0–100%). |
| Color | Warm white | Color of the light (RGBA). |

## How it works

Each frame projects every pixel onto the axis perpendicular to the sweep angle (scaled by render scale so previews match full resolution), places the band's center from `time × speed + phase` so it wraps around and fully enters and leaves the frame, and sums three profiles: a wide soft glow, a tight bright core and a faint trailing echo. The result is multiplied by the pixel's alpha and added to its premultiplied color, so transparent areas stay clear and existing colors brighten toward the light.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/bcc.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "BCC.iss"
```

This writes `dist/BCC-1.0.0-setup.exe`, which copies `bcc.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Stylize** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/bcc.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
