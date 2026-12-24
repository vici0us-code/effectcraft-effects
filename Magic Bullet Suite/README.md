# Magic Bullet Suite

A cinematic finishing look for EffectCraft in the spirit of Magic Bullet Looks and Mojo: an S-curve contrast and saturation lift, teal shadows and orange highlights, a warm/cool balance control, a soft optical vignette and animated film grain.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2, time-animated).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Warmth | 25 | Overall warm (+) / cool (−) balance (−100 to 100). |
| Teal & Orange | 55 | Strength of the split-tone grade: teal in shadows, orange in highlights (0–100). |
| Contrast | 115 | S-curve contrast around mid-grey (100 = unchanged, 0–200). |
| Saturation | 105 | Color intensity around luminance (100 = unchanged, 0–200). |
| Vignette | 35 | Corner darkening (0–100). |
| Film Grain | 30 | Strength of animated film grain (0–100). |
| Grain Size | 2 | Size of the grain cells in pixels (1–8). |

## How it works

1. **Contrast** — a smoothstep S-curve blended by the Contrast amount, darkening low values and lifting high values.
2. **Saturation** — pushes each pixel away from its luminance.
3. **Teal & Orange** — shadows (weight `(1 − L)²`) lose red and gain green/blue; highlights (weight `L²`) gain red and lose blue, classified by the *original* luminance so the split stays stable.
4. **Warmth** — scales red up and blue down (or the reverse).
5. **Vignette** — smooth radial falloff toward the corners.
6. **Film Grain** — smooth value noise (re-seeded at 24 fps) at Grain Size, strongest in midtones, added premultiplied.

The effect works in unpremultiplied color and re-premultiplies at the end, so transparent pixels stay clear and soft edges keep their alpha.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/magic_bullet_suite.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Magic Bullet Suite.iss"
```

This writes `dist/MagicBulletSuite-1.0.0-setup.exe`, which copies `magic_bullet_suite.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Color Correction** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/magic_bullet_suite.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
