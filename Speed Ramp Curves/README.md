# Speed Ramp Curves

A speed-ramp panel for EffectCraft: enables time remapping on the selected layers and writes an eased speed ramp (start speed → end speed) as one key per frame on the Time Remap property.

Speed Ramp Curves is a ScriptUI panel (JavaScript/ExtendScript).

## What it does

- **Apply Ramp** - from the start speed % to the end speed %, linear or ease in-out, one key per frame so the ramp is exact. 100% is normal speed, 50% is slow motion, 200% double speed, 0% holds, negative speeds play backwards.
- **Clear Remap** - turns time remapping off again on the selected layers.

Works on footage and composition layers (EffectCraft's time remapping doesn't apply to solids, text or shape layers). The source time is clamped to the layer's duration, so a ramp past the end freezes on the last frame.

## Using it

1. Put `Speed Ramp Curves.jsx` in the `Scripts/ScriptUI Panels` folder of EffectCraft's settings folder (`%APPDATA%\EffectCraft` on Windows), or run the installer.
2. Open it from the **Window** menu.
3. Select one or more layers in the timeline, set the speeds and press **Apply Ramp**.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc Speed Ramp Curves.iss
```

This writes `dist/SpeedRampCurves-1.0.0-setup.exe`, which installs `Speed Ramp Curves.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`.

**By hand:** copy `Speed Ramp Curves.jsx` into that folder (or use File ▸ Scripts ▸ Install ScriptUI Panel…).

## License

MIT. EffectCraft scripting API by the EffectCraft project.
