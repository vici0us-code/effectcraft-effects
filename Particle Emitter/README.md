# Particle Emitter

A particle-system effect for EffectCraft: seeded particles are emitted from bright pixels (or a chosen point), fly out along a direction with spread and gravity, fade in and out, and add their light over the layer.

Written in Rust, compiled to WebAssembly (EffectCraft plug-in ABI 2, time-animated).

## Parameters

| Parameter | Default | What it does |
|---|---|---|
| Particles | 180 | Number of looping particles (10–1000). |
| Lifetime (s) | 1.6 | Seconds each particle lives before re-emitting (0.2–6). |
| Emitter X / Y | 50 / 50 | Point emitter position, used when Emit From Bright Pixels is off (0–100%). |
| Direction | −90 | Emission angle in degrees (0 = right, 90 = down, −90 = up). |
| Spread | 55 | Total cone width of the emission, in degrees (0–180). |
| Velocity | 110 | Launch speed in pixels per second (0–500). |
| Gravity | 140 | Downward acceleration in pixels/s² (−600 to 600; negative floats upward). |
| Particle Size | 6 | Soft-disc size of each particle, in pixels (1–40). |
| Emit From Bright Pixels | on | When checked, each particle is emitted from a random pixel brighter than the threshold; when off, particles emit from Emitter X/Y. |
| Bright Threshold | 55 | Luminance needed for a pixel to be an emitter (0–100%). |
| Particle Color | Warm gold | Tint blended into each particle's color (RGBA). |

## How it works

- Each particle `i` has a fixed hash-derived phase; its age is `(time / Lifetime + phase) mod Lifetime`, so particles continuously emit, travel and fade without any stored state.
- When Emit From Bright Pixels is on, up to ten hash-chosen pixels are tested per particle and the first bright one becomes its emitter, taking its color. On a dark frame no particles are emitted.
- Position is ballistic: `origin + v·age + ½·gravity·age²`, with a per-particle speed and angle within the spread cone.
- Each particle is a Gaussian soft disc splatted additively (color and alpha), with a quick fade-in and a longer fade-out over its life.

## Building

Requires Rust (stable) with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo test
```

The plug-in is `target/wasm32-unknown-unknown/release/particle_emitter.wasm`.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Particle Emitter.iss"
```

This writes `dist/ParticleEmitter-1.0.0-setup.exe`, which copies `particle_emitter.wasm` into the EffectCraft `Plug-ins` folder (`%APPDATA%\EffectCraft\Plug-ins` on Windows). Restart EffectCraft and the effect appears under **Particles** in Effects & Presets.

**By hand:** copy the `.wasm` into the `Plug-ins` folder next to EffectCraft's settings, or use Effect ▸ Install Effect Plug-in….

## Trying it without installing

```sh
effectcraft-cli exec effect.plugins.load '{"path": "target/wasm32-unknown-unknown/release/particle_emitter.wasm"}'
```

## License

MIT. EffectCraft plug-in ABI by the EffectCraft project.
