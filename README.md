# EffectCraft Effects

A collection of EffectCraft extensions built in the spirit of popular After Effects plug-ins and panels. Each extension has its own source folder, documentation, MIT license, and Inno Setup installer script.

## Contents

The collection covers 37 extensions: 21 Rust/WebAssembly effect plug-ins and 16 ScriptUI panels.

### WebAssembly effects

| Extension | Description |
|---|---|
| BCC | Animated light-sweep band with soft glow, bright core, and trailing echo. |
| Bokeh | Camera-lens blur with circular, hexagonal, or octagonal bokeh discs. |
| CRT Emulator | CRT monitor look: curvature, chromatic aberration, scanlines, glow, vignette, noise, and flicker. |
| Deep Glow | Color-preserving glow with a wide Gaussian halo. |
| Deep Glow 2 | Deep exponential-falloff glow with soft saturation. |
| Element 3D | Extrudes a layer into a 3D slab with shaded side walls. |
| FilmConvert Nitrate | Film-emulation grade with exposure, contrast, saturation, temperature, grain, and halation. |
| Glitchify | Animated horizontal glitch bands with RGB channel separation. |
| Influx | Animated data-visualization overlay with bars, lines, or dots. |
| Magic Bullet Suite | Cinematic finishing look: S-curve contrast, teal/orange split tone, vignette, and animated grain. |
| Optical Flares | Lens flare with core, halo ring, streaks, and ghost. |
| Pixel Sorter 3 | Sorts pixels along rows or columns within a luminance threshold window. |
| Pro Shaders 1 | Shaded material presets: chrome, gold, glass, plastic, and brushed metal. |
| Pro Shaders 2 | Procedural surface shaders: holographic, hammered, ripple, brushed, and carbon fiber. |
| Saber | Turns bright areas into glowing energy beams with core, bloom, and flicker. |
| Sapphire | Volumetric radial light rays from a source point. |
| Tracery | Animated glowing strokes along layer edges with flowing dashes and halo. |
| Trapcode | Deterministic particle system emitted from bright pixels or a chosen point. |
| Twitch | Organic wiggle displacement with smooth noise over time. |
| Universe | Hologram projection with scanlines, edge glow, interference bands, and flicker. |
| VFX Suite | Radial and directional chromatic displacement with animated lens-style fringing. |

### ScriptUI panels

| Extension | Description |
|---|---|
| AfterCodecs | Queue/export the active comp with tuned codec settings. |
| BeatEdit | Detect beats in audio and place markers on the composition or layers. |
| ClearPlus | Cleanup utilities for caches, memory, unused footage, and markers. |
| EZ Tools | Keyframe utilities: Easy Ease, add keyframe, reveal, freeze frames. |
| Flow | Speed-ramp panel that writes eased time-remap keys. |
| Hyper Speed | Speed, reverse, freeze, and time-remapping controls. |
| Lockdown 3 | Layer locking and stabilization workflow tools. |
| Mocha Pro | Planar tracking and roto-mask tracking panel. |
| Motion Tools Classic | Classic easing and keyframe helpers. |
| Motion Tools Pro | Advanced time stretching, time remapping, and keyframe shifting. |
| Omino Suite | Shape-layer creation, roundness, and JSON export. |
| RSMB Pro | Motion-blur controls for the composition and selected layers. |
| Shooter Suite | Composition scale/crop, work area, markers, and frame export utilities. |
| Signal | Animation-expression presets for wiggle, loop, and smooth. |
| Twixtor Pro | Layer retiming with frame blending and motion blur. |
| Un-Precompose | Expands selected pre-composition layers back into the current comp. |

## Repository layout

Each extension lives in its own folder and contains:

- Source code (`src/lib.rs` for wasm effects, or `<Name>.jsx` for ScriptUI panels)
- `README.md` with usage and build notes
- `LICENSE` (MIT)
- `.iss` Inno Setup installer script
- `.gitignore` for build output

## Installation

Prebuilt Windows installers are attached to the repository's Releases. Download and run the installer for the extension you want, or build from source.

### Installing a prebuilt setup

1. Download the `<Extension>-1.0.0-setup.exe` from **Releases**.
2. Run the installer (silent install is supported with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`).
3. EffectCraft installs wasm plug-ins into `%APPDATA%\EffectCraft\Plug-ins` and ScriptUI panels into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`.
4. Restart EffectCraft.

### Building from source

For a WebAssembly effect:

```sh
cargo build --release --target wasm32-unknown-unknown
iscc "<Name>.iss"
```

For a ScriptUI panel:

```sh
iscc "<Name>.iss"
```

The compiled setup is written to the extension's `dist/` folder.

## License

MIT. See `LICENSE` for details.
