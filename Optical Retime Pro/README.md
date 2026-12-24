# Optical Retime Pro

A retiming panel for EffectCraft: speed-ramps the selected layers by stretching them and turns on motion-based frame blending (Pixel Motion) plus motion blur for smooth slow motion.

Optical Retime Pro is a ScriptUI panel (JavaScript/ExtendScript).

## What it does

- **Speed %** - 100 is normal speed, 50 is half speed (slow motion), 200 double speed. The layer's stretch is set to the matching duration multiplier.
- **Blending** - Pixel Motion (motion-based, best for slow motion), Frame Mix (simple cross-dissolve) or Off.
- **Motion blur** - checkbox; also switches the comp's motion blur on when applied.
- **Apply** - retimes every selected layer with the settings above and enables the comp's frame-blending switch when needed.
- **Reset** - back to 100% speed, blending off, motion blur off.

Note: EffectCraft's Pixel Motion blending is engine-side frame interpolation — results depend on the footage, and very large speed changes may show artifacts. For precise re-timing with ramps, combine with the Speed Ramp Curves panel (Time Remap keys).

## Using it

1. Put `Optical Retime Pro.jsx` in the `Scripts/ScriptUI Panels` folder of EffectCraft's settings folder (`%APPDATA%\EffectCraft` on Windows), or run the installer.
2. Open it from the **Window** menu.
3. Select the layers to retime, set the speed and press **Apply**.

## Installing

**Installer (Inno Setup 6):**

```sh
iscc "Optical Retime Pro.iss"
```

This writes `dist/OpticalRetimePro-1.0.0-setup.exe`, which installs `Optical Retime Pro.jsx` into `%APPDATA%\EffectCraft\Scripts\ScriptUI Panels`.

**By hand:** copy `Optical Retime Pro.jsx` into that folder (or use File ▸ Scripts ▸ Install ScriptUI Panel…).

## License

MIT. EffectCraft scripting API by the EffectCraft project.
