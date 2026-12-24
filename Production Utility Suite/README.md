# Production Utility Suite

A workflow ScriptUI panel for EffectCraft, providing composition utilities for production and finishing tasks:

- Scale the composition.
- Crop to selected layer bounds or to the region of interest.
- Set and trim the work area.
- Add or delete composition markers.
- Export a single frame as PNG.

The panel is installed into EffectCraft's `Scripts\ScriptUI Panels` folder via the generated Inno Setup installer.

## Using it

1. Open a composition in EffectCraft.
2. Use the **Composition** controls to adjust size, crop, or work‑area.
3. Use **Markers** to add a comment marker at the current time or delete all markers.
4. Use **Export Frame** to write a PNG at a specific time.
5. The status line reports success or error messages.

## Installing

```sh
iscc "Production Utility Suite.iss"
```

The installer copies `Production Utility Suite.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`. Restart EffectCraft and open the panel via **Window ▸ Extensions** (or the ScriptUI Panels menu).

## License

MIT.
