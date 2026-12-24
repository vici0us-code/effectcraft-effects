# EffectCraft Effects

A collection of original EffectCraft extensions for common compositing, finishing, and motion-graphics tasks. Each extension has its own source folder, documentation, MIT license, and Inno Setup installer script.

## Contents

The collection covers 37 extensions: 21 Rust/WebAssembly effect plug-ins and 16 ScriptUI panels.

### WebAssembly effects

| Extension | Description |
|---|---|
| Glint Sweep | Animated light-sweep band with soft glow, bright core, and trailing echo. |
| Aperture Blur | Camera-lens blur with circular, hexagonal, or octagonal bokeh discs. |
| CRT Screen Look | CRT monitor look: curvature, chromatic aberration, scanlines, glow, vignette, noise, and flicker. |
| Wide Halo Glow | Color-preserving glow with a wide Gaussian halo. |
| Wide Halo Glow 2 | Deep exponential-falloff glow with soft saturation. |
| Extruded Layer 3D | Extrudes a layer into a 3D slab with shaded side walls. |
| Film Stock Grade | Film-emulation grade with exposure, contrast, saturation, temperature, grain, and halation. |
| Glitch Bands | Animated horizontal glitch bands with RGB channel separation. |
| Data Viz Overlay | Animated data-visualization overlay with bars, lines, or dots. |
| Cinematic Finish Suite | Cinematic finishing look: S-curve contrast, teal/orange split tone, vignette, and animated grain. |
| Lens Flare Generator | Lens flare with core, halo ring, streaks, and ghost. |
| Luminance Pixel Sort | Sorts pixels along rows or columns within a luminance threshold window. |
| Surface Shader Pack 1 | Shaded material presets: chrome, gold, glass, plastic, and brushed metal. |
| Surface Shader Pack 2 | Procedural surface shaders: holographic, hammered, ripple, brushed, and carbon fiber. |
| Energy Beam | Turns bright areas into glowing energy beams with core, bloom, and flicker. |
| Volumetric Light Rays | Volumetric radial light rays from a source point. |
| Edge Stroke Glow | Animated glowing strokes along layer edges with flowing dashes and halo. |
| Particle Emitter | Deterministic particle system emitted from bright pixels or a chosen point. |
| Wiggle Distortion | Organic wiggle displacement with smooth noise over time. |
| Hologram Scan | Hologram projection with scanlines, edge glow, interference bands, and flicker. |
| Chromatic Displacement | Radial and directional chromatic displacement with animated lens-style fringing. |

### ScriptUI panels

| Extension | Description |
|---|---|
| Quick Export | Queue/export the active comp with tuned codec settings. |
| Beat Marker | Detect beats in audio and place markers on the composition or layers. |
| Project Cleanup | Cleanup utilities for caches, memory, unused footage, and markers. |
| Keyframe Helper | Keyframe utilities: Easy Ease, add keyframe, reveal, freeze frames. |
| Speed Ramp Curves | Speed-ramp panel that writes eased time-remap keys. |
| Rapid Retime | Speed, reverse, freeze, and time-remapping controls. |
| Lock and Stabilize | Layer locking and stabilization workflow tools. |
| Planar Track and Mask | Planar tracking and roto-mask tracking panel. |
| Motion Utilities Classic | Classic easing and keyframe helpers. |
| Motion Utilities Pro | Advanced time stretching, time remapping, and keyframe shifting. |
| Shape Builder Suite | Shape-layer creation, roundness, and JSON export. |
| Motion Blur Pro | Motion-blur controls for the composition and selected layers. |
| Production Utility Suite | Composition scale/crop, work area, markers, and frame export utilities. |
| Animation Expression Presets | Animation-expression presets for wiggle, loop, and smooth. |
| Optical Retime Pro | Layer retiming with frame blending and motion blur. |
| Expand Precomps | Expands selected pre-composition layers back into the current comp. |

## Repository layout

Each extension lives in its own folder and contains:

- Source code (`src/lib.rs` for wasm effects, or `<Name>.jsx` for ScriptUI panels)
- `README.md` with usage and build notes
- `LICENSE` (MIT)
- `.iss` Inno Setup installer script
- `.gitignore` for build output

`extension-catalog.csv` lists every extension with its type and a short description.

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
