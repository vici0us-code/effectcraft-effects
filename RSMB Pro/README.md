# RSMB Pro

A motion-blur control panel for EffectCraft: sets the comp's shutter angle, shutter phase and per-frame sample count, and switches motion blur on for the comp and the selected layers. In the spirit of the AE plugin of the same name.

RSMB Pro is a ScriptUI panel (After Effects-style scripting).

## What it does

- **Shutter Angle** - 0–720°. 180° is the film look, 360° blurs across the whole frame interval.
- **Shutter Phase** - −720–720°, where the shutter opens relative to the frame.
- **Samples / frame** - 4–64. More samples = smoother blur on fast motion, slower renders.
- **Also enable blur on selected layers** - turns the motion-blur switch on for every selected layer as well as the comp.
- **Apply** - writes the settings and enables comp + layer motion blur.
- **Motion Blur Off** - disables motion blur on the comp and the selected layers.

The blur itself is EffectCraft's renderer-side motion blur; this panel is the one-place control surface for it (in the GUI these settings live in Composition Settings ▸ Advanced and the layer switches).

## Using it

1. Put `RSMB Pro.jsx` in the `Scripts/ScriptUI Panels` folder of EffectCraft's settings folder (`%APPDATA%\EffectCraft` on Windows), or run the installer.
2. Open it from the **Window** menu.
3. Open the comp, set the shutter values and press **Apply**.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "RSMB Pro.iss"
```

This writes `dist/RSMBPro-1.0.0-setup.exe`, which installs `RSMB Pro.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`.

**By hand:** copy `RSMB Pro.jsx` into that folder (or use File ▸ Scripts ▸ Install ScriptUI Panel…).

## License

MIT. EffectCraft scripting API by the EffectCraft project.
